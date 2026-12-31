mod common;

use common::{free_port, npm, serve, SERVE};
use heldby_lib::chain::{again, extra, judge, signals};
use heldby_lib::rerun::{close, cut, now, start, Recipe, Set, Started, Up};
use heldby_lib::scan::{holder, scan, taken, Fail, Proc, Scan, Yes};
use std::cell::RefCell;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// Long, for a slow computer: a start that works comes back much sooner.
const READY: Duration = Duration::from_secs(30);
/// For a start that is meant to wait to the end.
const SHORT: Duration = Duration::from_millis(500);
const STAY: &str = "setInterval(() => {}, 1000);";
#[cfg(unix)]
const DEAF: &str = "process.on('SIGTERM', () => {});";

/// A folder of its own. Every process that runs in it is ended by pid when the test is over, also after a failure.
struct Project {
    dir: PathBuf,
    _temp: TempDir,
}

impl Project {
    fn new(files: &[(&str, &str)]) -> Project {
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
    fn runs(&self) -> Vec<String> {
        let s = scan().ok().unwrap();
        let line = |p: &Proc| p.cmd.join(" ".as_ref()).to_string_lossy().into_owned();
        self.procs(&s).map(line).collect()
    }

    fn procs<'a>(&'a self, s: &'a Scan) -> impl Iterator<Item = &'a Proc> {
        let here = |p: &&Proc| p.cwd.as_ref().is_some_and(|c| c.starts_with(&self.dir));
        // Windows opens a conhost for some of them, and closes it itself
        s.procs.values().filter(here).filter(|p| !extra(p))
    }

    /// A program that HeldBy did not open.
    fn open(&self, command: &mut Command) {
        let command = command.current_dir(&self.dir).stdin(Stdio::null());
        let quiet = command.stdout(Stdio::null()).stderr(Stdio::null());
        let mut child = quiet.spawn().unwrap();
        std::thread::spawn(move || child.wait());
    }

    fn start(&self, r: &Recipe, wait: Duration) -> Result<Started, Fail> {
        start(r, &self.dir.join("log.txt"), wait, &|_| ())
    }

    /// Ends the row with this port, and gives what is remembered of it.
    fn stop(&self, port: u16) -> Recipe {
        let (s, root) = (scan().ok().unwrap(), Some(&*self.dir));
        let mut rows = s.raws.iter();
        let raw = rows.find(|r| r.ports.contains(&port)).expect("no row");
        let (_, dev) = judge(raw.proc.pid, &raw.pids, &s, root);
        let way = &again(raw, &s, root)[0].0;
        let recipe = Recipe::of(way, &s, &raw.ports, dev, root).expect("no recipe");
        for (pid, _) in signals(raw, &s, root) {
            kill(pid);
        }
        until("the port stays taken", || !taken().unwrap().contains(&port));
        recipe
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        until("a program of the test stays", || {
            let Ok(s) = scan() else { return false };
            let left: Vec<u32> = self.procs(&s).map(|p| p.pid).collect();
            left.iter().for_each(|pid| kill(*pid));
            left.is_empty()
        });
    }
}

fn kill(pid: u32) {
    #[cfg(unix)]
    unsafe {
        libc::kill(pid as i32, libc::SIGKILL)
    };
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/F", "/PID", &pid.to_string()])
        .output();
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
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

fn package(script: &str, runs: &str) -> String {
    serde_json::json!({ "name": "shop", "scripts": { script: runs } }).to_string()
}

fn recipe(dir: &Path, cmd: &[&str], port: u16, dev: bool) -> Recipe {
    Recipe {
        cmd: cmd.iter().map(OsString::from).collect(),
        exe: None,
        cwd: dir.into(),
        env: std::env::vars_os()
            .map(|(name, value)| [name, value].join("=".as_ref()))
            .collect(),
        ports: vec![port],
        app: false,
        dev,
        root: Some(dir.into()),
    }
}

fn listens(port: u16) {
    until("nobody listens", || !holder(port).is_empty());
}

fn ready(started: Result<Started, Fail>) -> Set {
    let started = started.unwrap_or_else(|fail| panic!("{fail:?}"));
    assert!(started.fail.is_none(), "{:?}", started.fail);
    assert!(matches!(started.up, Up::Ready), "{:?}", started.up);
    started.set
}

fn get(port: u16) -> String {
    let mut to = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    to.write_all(b"GET / HTTP/1.0\r\n\r\n").unwrap();
    let mut answer = String::new();
    to.read_to_string(&mut answer).unwrap();
    answer.split_once("\r\n\r\n").unwrap().1.into()
}

#[test]
fn comes_back_on_the_same_port_with_the_same_env() {
    let web = "require('http').createServer((_, a) => a.end(process.env.HELDBY_T + process.env.CARGO_PKG_NAME)).listen(+process.argv[2])";
    let shop = Project::new(&[("web.js", web)]);
    let port = free_port();
    let mut node = Command::new("node");
    node.args(["web.js", &port.to_string(), ""])
        .env("HELDBY_T", "ค่า = 'ลับ'")
        // this test has it, so a restart must not get it from here
        .env_remove("CARGO_PKG_NAME");
    shop.open(&mut node);
    listens(port);
    assert_eq!(get(port), "ค่า = 'ลับ'undefined");
    let recipe = shop.stop(port);
    // a log from before, that others could read
    std::fs::write(shop.dir.join("log.txt"), "").unwrap();
    let set = ready(shop.start(&recipe, READY));
    assert_eq!(holder(port), [set.id]);
    assert_eq!(get(port), "ค่า = 'ลับ'undefined");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let log = std::fs::metadata(shop.dir.join("log.txt")).unwrap();
        assert_eq!(log.permissions().mode() & 0o777, 0o600);
    }
}

#[test]
fn comes_back_when_npm_started_it() {
    let package = package("dev", "node serve.mjs");
    let shop = Project::new(&[("package.json", &package), ("serve.mjs", SERVE)]);
    let port = free_port();
    shop.open(npm().args(["run", "dev", "--", &port.to_string()]));
    listens(port);
    for _ in 0..2 {
        let recipe = shop.stop(port);
        assert!(recipe.dev);
        let set = ready(shop.start(&recipe, READY));
        let s = scan().ok().unwrap();
        let web = &s.procs[&holder(port)[0]];
        assert!(set.all.contains(&(web.pid, web.started)));
        assert!(web.env.iter().any(|e| e == "npm_lifecycle_event=dev"));
    }
}

#[test]
fn says_the_first_error_line() {
    let shop = Project::new(&[]);
    for word in ["boom", "bang"] {
        let code = format!("console.error('{word}'); process.exit(1)");
        let recipe = recipe(&shop.dir, &["node", "-e", &code], free_port(), true);
        let fail = shop.start(&recipe, READY).err().unwrap();
        assert_eq!((fail.code, fail.detail.as_str()), ("exited", word));
    }
}

#[test]
fn a_build_step_is_not_the_end() {
    let port = free_port();
    let runs = format!("node node_modules/.bin/tsc && node serve.mjs {port}");
    let shop = Project::new(&[
        ("package.json", &package("start", &runs)),
        ("node_modules/.bin/tsc", "setTimeout(() => {}, 1000)"),
        ("serve.mjs", SERVE),
    ]);
    let cmd: &[&str] = if cfg!(windows) {
        &["cmd.exe", "/d", "/s", "/c", "npm", "start"]
    } else {
        &["npm", "start"]
    };
    ready(shop.start(&recipe(&shop.dir, cmd, port, true), READY));
}

#[test]
fn a_slow_start_is_not_a_failure() {
    let slow = "const wait = setInterval(() => { if (!require('fs').existsSync('go')) return; clearInterval(wait); require('net').createServer().listen(+process.argv[2]) }, 50)";
    let shop = Project::new(&[("slow.js", slow)]);
    let port = free_port();
    let recipe = recipe(
        &shop.dir,
        &["node", "slow.js", &port.to_string()],
        port,
        true,
    );
    let started = shop.start(&recipe, SHORT).ok().unwrap();
    assert!(matches!(started.up, Up::Still) && started.fail.is_none());
    let mut set = started.set;
    assert_eq!(shop.runs().len(), 1);
    std::fs::write(shop.dir.join("go"), "").unwrap();
    until("it never listens", || {
        matches!(
            now(&mut set, &recipe, &scan().ok().unwrap()),
            Some(Up::Ready)
        )
    });
}

#[test]
fn says_when_it_took_another_port() {
    let shop = Project::new(&[("serve.mjs", SERVE)]);
    let (port, other) = (free_port(), free_port());
    let recipe = recipe(
        &shop.dir,
        &["node", "serve.mjs", &other.to_string()],
        port,
        true,
    );
    let wait = Duration::from_secs(if cfg!(windows) { 8 } else { 3 });
    let started = shop.start(&recipe, wait).ok().unwrap();
    assert!(
        matches!(started.up, Up::Moved(p) if p == other),
        "{:?}",
        started.up
    );
    assert_eq!(shop.runs().len(), 1);
}

#[test]
fn says_when_the_folder_is_gone() {
    let shop = Project::new(&[]);
    let recipe = Recipe {
        cwd: shop.dir.join("gone"),
        ..recipe(&shop.dir, &["node"], free_port(), true)
    };
    let fail = start(&recipe, &shop.dir.join("log.txt"), READY, &|_| {
        panic!("opened something")
    });
    assert_eq!(fail.err().unwrap().code, "gone_folder");
}

#[test]
fn leaves_a_taken_port_alone() {
    let shop = Project::new(&[]);
    let port = free_port();
    let server = serve(&shop.dir, &[port], &[]);
    let recipe = recipe(
        &shop.dir,
        &["node", "serve.mjs", &port.to_string()],
        port,
        true,
    );
    let fail = start(&recipe, &shop.dir.join("log.txt"), READY, &|_| {
        panic!("opened something")
    });
    let fail = fail.err().unwrap();
    assert_eq!((fail.code, fail.detail.as_str()), ("taken", "serve"));
    assert_eq!(holder(port), [server.0.id()]);
}

#[test]
fn someone_else_on_the_port_is_not_success() {
    let shop = Project::new(&[("idle.js", STAY)]);
    let (port, other) = (free_port(), RefCell::new(None));
    let recipe = recipe(&shop.dir, &["node", "idle.js"], port, true);
    let fail = start(&recipe, &shop.dir.join("log.txt"), READY, &|_| {
        other
            .borrow_mut()
            .get_or_insert_with(|| serve(&shop.dir, &[port], &[]));
    });
    let fail = fail.err().unwrap();
    assert_eq!((fail.code, fail.detail.as_str()), ("taken", "serve"));
    assert_eq!(shop.runs(), [format!("node serve.mjs {port}")]);
    let other = other.borrow().as_ref().unwrap().0.id();
    assert_eq!(holder(port), [other]);
}

#[test]
fn outlives_its_starter() {
    const PORT: &str = "HELDBY_TEST_PORT";
    // this test again, as the program that starts a server and then ends
    if let Ok(port) = std::env::var(PORT) {
        let dir = std::env::current_dir().unwrap();
        let recipe = recipe(
            &dir,
            &["node", "serve.mjs", &port],
            port.parse().unwrap(),
            true,
        );
        let set = ready(start(&recipe, &dir.join("log.txt"), READY, &|_| ()));
        std::fs::write("pid", set.id.to_string()).unwrap();
        return;
    }
    let shop = Project::new(&[("serve.mjs", SERVE)]);
    let port = free_port();
    let starter = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "outlives_its_starter"])
        .env(PORT, port.to_string())
        .current_dir(&shop.dir)
        // no pipe: on Windows the server gets a copy of it, and the test would wait for the server
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let pid = std::fs::read_to_string(shop.dir.join("pid")).unwrap();
    let pid: u32 = pid.parse().unwrap();
    assert!(starter.unwrap().success());
    assert_eq!(holder(port), [pid]);
    let session = scan().ok().unwrap().procs[&pid].session;
    assert_eq!(session, cfg!(unix).then_some(pid));
}

#[test]
fn a_program_that_reads_stdin_stays() {
    let reads = "process.stdin.on('end', () => process.exit()).resume(); require('net').createServer().listen(+process.argv[2])";
    let shop = Project::new(&[("reads.js", reads)]);
    let port = free_port();
    let recipe = recipe(
        &shop.dir,
        &["node", "reads.js", &port.to_string()],
        port,
        true,
    );
    let set = ready(shop.start(&recipe, READY));
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(holder(port), [set.id]);
}

#[test]
fn a_restart_is_still_a_dev_server() {
    let shop = Project::new(&[("index.mjs", SERVE)]);
    let port = free_port();
    for dev in [false, true] {
        let recipe = recipe(
            &shop.dir,
            &["node", "index.mjs", &port.to_string()],
            port,
            dev,
        );
        let set = ready(shop.start(&recipe, READY));
        let s = scan().ok().unwrap();
        assert_eq!(judge(set.id, &[set.id], &s, Some(&shop.dir)), (true, dev));
        cut(&set.all);
        assert!(!s.cut.contains(&set.id) && scan().ok().unwrap().cut.contains(&set.id));
        assert_eq!(shop.stop(port).dev, dev);
    }
}

#[test]
fn cancel_closes_a_server_that_never_listened() {
    let server = "process.on('SIGTERM', () => {}); setInterval(() => {}, 1000); require('fs').writeFileSync('up', '')";
    let package = package("dev", "node server.js");
    let shop = Project::new(&[("package.json", &package), ("server.js", server)]);
    let cmd: &[&str] = if cfg!(windows) {
        &["cmd.exe", "/d", "/s", "/c", "npm", "run", "dev"]
    } else {
        &["npm", "run", "dev"]
    };
    let recipe = recipe(&shop.dir, cmd, free_port(), true);
    let started = shop.start(&recipe, SHORT).ok().unwrap();
    assert!(matches!(started.up, Up::Still) && started.fail.is_none());
    until("npm never starts it", || shop.dir.join("up").exists());
    let mut set = started.set;
    assert!(shop.runs().len() > 1);
    close(&mut set, &recipe, Yes::No).unwrap();
    assert_eq!(shop.runs(), [""; 0]);
}

#[cfg(unix)]
#[test]
fn cancel_asks_a_job_and_waits() {
    let job = format!("{DEAF} {STAY} require('fs').writeFileSync('up', '')");
    let job = format!("import {{ createRequire }} from 'module'; const require = createRequire(import.meta.url); {job}");
    let shop = Project::new(&[("import.mjs", &job)]);
    let recipe = recipe(&shop.dir, &["node", "import.mjs"], free_port(), false);
    let mut set = shop.start(&recipe, SHORT).ok().unwrap().set;
    until("it never runs", || shop.dir.join("up").exists());
    let fail = close(&mut set, &recipe, Yes::No).err().unwrap();
    assert_eq!((fail.code, fail.ask), ("slow", Yes::Force));
    assert_eq!(shop.runs(), ["node import.mjs"]);
    close(&mut set, &recipe, Yes::Force).unwrap();
    assert_eq!(shop.runs(), [""; 0]);
}

#[cfg(unix)]
#[test]
fn a_second_cancel_still_only_asks_the_job() {
    let server = format!("import {{ spawn }} from 'child_process'; spawn('node', ['train.mjs'], {{ stdio: 'ignore' }}); {STAY}");
    let train =
        format!("import {{ writeFileSync }} from 'fs'; {DEAF} {STAY} writeFileSync('up', '')");
    let shop = Project::new(&[("server.mjs", &server), ("train.mjs", &train)]);
    let recipe = recipe(&shop.dir, &["node", "server.mjs"], free_port(), true);
    let mut set = shop.start(&recipe, SHORT).ok().unwrap().set;
    until("the job never runs", || shop.dir.join("up").exists());
    for _ in 0..2 {
        let fail = close(&mut set, &recipe, Yes::No).err().unwrap();
        assert_eq!((fail.code, fail.ask), ("slow", Yes::Force));
        assert_eq!(shop.runs(), ["node train.mjs"]);
    }
    close(&mut set, &recipe, Yes::Force).unwrap();
    assert_eq!(shop.runs(), [""; 0]);
}

#[cfg(unix)]
#[test]
fn a_failed_start_leaves_no_helper_behind() {
    let helper = format!("if (process.argv[2]) {DEAF} {STAY}");
    let shop = Project::new(&[("node_modules/.bin/tailwindcss", &helper)]);
    let line = "node node_modules/.bin/tailwindcss & exit 1";
    let recipe = recipe(&shop.dir, &["sh", "-c", line], free_port(), true);
    let fail = shop.start(&recipe, READY).err().unwrap();
    assert_eq!(fail.code, "exited");
    assert_eq!(shop.runs(), [""; 0]);
    // one that does not close is not forgotten
    let line = "node node_modules/.bin/tailwindcss deaf & sleep 1; exit 1";
    let recipe = Recipe {
        cmd: ["sh", "-c", line].map(OsString::from).into(),
        dev: false,
        ..recipe
    };
    let mut started = shop.start(&recipe, READY).ok().unwrap();
    let fail = started.fail.unwrap();
    assert_eq!((fail.code, fail.ask), ("exited", Yes::Force));
    assert!(matches!(started.up, Up::Still) && shop.runs().len() == 1);
    close(&mut started.set, &recipe, Yes::Force).unwrap();
    assert_eq!(shop.runs(), [""; 0]);
}

#[cfg(unix)]
#[test]
fn keeps_the_whole_command_the_second_time() {
    let port = free_port();
    let runs = format!("node tailwindcss.mjs & node serve.mjs {port}");
    let shop = Project::new(&[
        ("package.json", &package("dev", &runs)),
        ("tailwindcss.mjs", STAY),
        ("serve.mjs", SERVE),
    ]);
    shop.open(npm().args(["run", "dev"]));
    listens(port);
    let mut recipe = shop.stop(port);
    assert_eq!(shop.runs(), [""; 0]);
    let line = ["sh", "-c", &runs].map(OsString::from);
    for _ in 0..2 {
        assert!(recipe.cmd == line);
        ready(shop.start(&recipe, READY));
        let both = shop.runs();
        for work in runs.split(" & ") {
            assert!(both.iter().any(|line| line == work), "{both:?}");
        }
        recipe = shop.stop(port);
        assert_eq!(shop.runs(), [""; 0]);
    }
}
