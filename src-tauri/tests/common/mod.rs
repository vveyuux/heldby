#![allow(dead_code)] // each test file uses only some of these

use heldby_lib::chain::extra;
use heldby_lib::scan::{holder, scan, started, Proc, Scan};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// Long, for a slow computer: what works comes back much sooner.
pub const READY: Duration = Duration::from_secs(30);

pub struct Kill(pub Child);

impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Runs node in `dir` and waits for the first line it prints.
pub fn node(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> (Kill, String) {
    let mut child = Kill(
        Command::new("node")
            .args(args)
            .envs(env.iter().copied())
            .current_dir(dir)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut line = String::new();
    BufReader::new(child.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(!line.is_empty(), "node ended before it was ready");
    (child, line.trim().to_string())
}

pub const SERVE: &str = r#"
import net from "node:net";
const listen = (port, host) => new Promise((ok) => net.createServer().listen({ port, host, ipv6Only: host === "::" }, ok));
for (const port of process.argv.slice(2).map(Number).filter(Boolean)) {
  await listen(port, "0.0.0.0");
  await listen(port, "::");
}
setInterval(() => {}, 1000);
console.log("ready");
"#;

pub fn serve(dir: &Path, ports: &[u16], env: &[(&str, &str)]) -> Kill {
    std::fs::write(dir.join("serve.mjs"), SERVE).unwrap();
    let ports: Vec<String> = ports.iter().map(u16::to_string).collect();
    let args: Vec<&str> = std::iter::once("serve.mjs")
        .chain(ports.iter().map(String::as_str))
        .collect();
    node(dir, &args, env).0
}

pub fn free_port() -> u16 {
    // a program that starts in this moment can keep the socket open for a while
    let free = |port: &u16| !heldby_lib::scan::taken().unwrap().contains(port);
    let any = || std::net::TcpListener::bind("0.0.0.0:0").unwrap();
    std::iter::repeat_with(|| any().local_addr().unwrap().port())
        .take(20)
        .find(free)
        .expect("no free port")
}

/// npm in a terminal. On Windows it is a file for cmd.exe, which stays open like the one that someone typed it in.
pub fn npm() -> Command {
    if cfg!(windows) {
        let mut cmd = Command::new("cmd.exe");
        cmd.args(["/d", "/k", "npm"]);
        return cmd;
    }
    Command::new("npm")
}

/// A folder of its own. Every process that runs in it is ended by pid when the test is over, also after a failure.
pub struct Project {
    pub dir: PathBuf,
    _temp: TempDir,
}

impl Project {
    pub fn new(files: &[(&str, &str)]) -> Project {
        // not the name of `tempdir`: its dot has a meaning in the rules
        let temp = tempfile::Builder::new().prefix("heldby").tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        // cmd.exe does not start in a folder that is written this way
        let dir = match dir.to_str().unwrap().strip_prefix(r"\\?\") {
            Some(short) => short.into(),
            None => dir,
        };
        std::fs::create_dir_all(dir.join("node_modules/.bin")).unwrap();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
        Project { dir, _temp: temp }
    }

    /// The commands that run in it, whatever HeldBy thinks it opened.
    pub fn runs(&self) -> Vec<String> {
        let s = scan().ok().unwrap();
        let line = |p: &Proc| p.cmd.join(" ".as_ref()).to_string_lossy().into_owned();
        self.procs(&s).map(line).collect()
    }

    pub fn procs<'a>(&'a self, s: &'a Scan) -> impl Iterator<Item = &'a Proc> {
        let here = |p: &&Proc| p.cwd.as_ref().is_some_and(|c| c.starts_with(&self.dir));
        // Windows opens a conhost for some of them, and closes it itself
        s.procs.values().filter(here).filter(|p| !extra(p))
    }

    /// A program that HeldBy did not open.
    pub fn open(&self, command: &mut Command) {
        let command = command.current_dir(&self.dir).stdin(Stdio::null());
        let quiet = command.stdout(Stdio::null()).stderr(Stdio::null());
        let mut child = quiet.spawn().unwrap();
        std::thread::spawn(move || child.wait());
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        until("a program of the test stays", || {
            let Ok(s) = scan() else { return false };
            let left: Vec<_> = self.procs(&s).map(|p| (p.pid, p.started)).collect();
            left.iter().for_each(|id| kill(*id));
            left.is_empty()
        });
    }
}

pub fn kill((pid, at): (u32, u64)) {
    if started(pid) != Some(at) {
        return;
    }
    #[cfg(unix)]
    unsafe {
        libc::kill(pid as i32, libc::SIGKILL)
    };
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/F", "/PID", &pid.to_string()])
        .output();
}

pub fn until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + READY;
    while !done() {
        if Instant::now() > end {
            // a second panic, while a failed test cleans up, would end all the others
            assert!(std::thread::panicking(), "{what}");
            return eprintln!("{what}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub fn package(script: &str, runs: &str) -> String {
    serde_json::json!({ "name": "shop", "scripts": { script: runs } }).to_string()
}

pub fn listens(port: u16) {
    until("nobody listens", || !holder(port).is_empty());
}

pub fn get(port: u16) -> String {
    let mut to = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    to.write_all(b"GET / HTTP/1.0\r\n\r\n").unwrap();
    let mut answer = String::new();
    to.read_to_string(&mut answer).unwrap();
    answer.split_once("\r\n\r\n").unwrap().1.into()
}
