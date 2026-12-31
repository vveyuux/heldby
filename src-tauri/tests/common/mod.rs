#![allow(dead_code)] // each test file uses only some of these

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};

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
