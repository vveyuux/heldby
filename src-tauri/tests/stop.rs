//! Every program here is opened by its own test, and ended by pid and start time when that test is over.

mod common;

use common::{free_port, listens, npm, package, until, Project, READY};
use heldby_lib::chain::after;
use heldby_lib::docker::{Container, Docker};
use heldby_lib::owner::{entries, Entry};
use heldby_lib::rerun;
use heldby_lib::scan::{alive, scan, taken, Fail, Yes};
use heldby_lib::stop::{back, stop, stop_keeper, stop_many, Step, Stopped};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Answers on each `port` or `port@host`, and opens each `+file argument`. `deaf`: does not hear SIGTERM. `slow`: only closes its ports then.
const SERVER: &str = r#"
import http from "node:http";
import { spawn } from "node:child_process";
const open = [];
for (const word of process.argv.slice(2)) {
  if (word === "deaf") process.on("SIGTERM", () => {});
  else if (word === "slow") process.on("SIGTERM", () => open.forEach((server) => server.close()));
  else if (word[0] === "+") spawn("node", word.slice(1).split(" "), { stdio: "ignore", detached: true, windowsHide: true });
  else {
    const [port, host] = word.split("@");
    open.push(http.createServer((_, answer) => answer.end("ok")).listen(+port, host ?? "127.0.0.1"));
  }
}
if (process.argv.includes("slow")) setInterval(() => {}, 1000);
"#;

/// Opens each argument with node, in the folder `IN`.
const OPENS: &str = r#"
const { spawn } = require("child_process");
const lines = process.argv.slice(2).filter((word) => word[0] !== "-");
const all = lines.map((line) => spawn("node", line.split(" "), { stdio: "ignore", cwd: process.env.IN }));
"#;

/// After `OPENS`: closes all when one of them ends.
const CLOSES: &str = r#"
for (const one of all) one.on("exit", () => { all.forEach((other) => other.kill()); process.exit(); });
"#;

/// Like `OPENS`, and opens each one again when it ends.
const KEEPS: &str = r#"
if (process.argv.includes("deaf")) process.on("SIGTERM", () => {});
const { spawn } = require("child_process");
const run = (line) => spawn("node", line.split(" "), { stdio: "ignore", cwd: process.env.IN })
  .on("exit", () => setTimeout(run, 50, line));
process.argv.slice(2).filter((word) => word !== "deaf").forEach(run);
"#;

/// Holds no port. Says that it runs with a file `<name>.up`.
const IDLE: &str = r#"
setInterval(() => {}, 1000);
import("node:fs").then((fs) => fs.writeFileSync(process.argv[1] + ".up", ""));
"#;

const DOCKER: &str = "node_modules/.bin/docker";
const TURBO: &str = "node_modules/.bin/turbo";
const CONCURRENTLY: &str = "node_modules/.bin/concurrently";

/// Until a stop has to be back when nothing keeps it. Windows opens a program for some of them.
const QUICK: Duration = Duration::from_millis(if cfg!(windows) { 2000 } else { 500 });

/// A project with `SERVER` as server.mjs.
fn shop(files: &[(&str, &str)]) -> Project {
    let own = [("package.json", "{}"), ("server.mjs", SERVER)];
    Project::new(&[&own, files].concat())
}

/// Runs this in the folder with node, and waits until all these ports are held.
fn node(at: &Project, args: &[&str], ports: &[u16]) {
    at.open(Command::new("node").args(args));
    ports.iter().for_each(|port| listens(*port));
}

/// The same for a program outside of `shop` that opens things in it.
fn agent(outside: &Project, shop: &Project, args: &[&str], ports: &[u16]) {
    outside.open(Command::new("node").args(args).env("IN", &shop.dir));
    ports.iter().for_each(|port| listens(*port));
}

fn up(at: &Project, files: &[&str]) {
    let there = |file: &&str| at.dir.join(format!("{file}.up")).exists();
    until("a job never runs", || files.iter().all(there));
}

fn server(port: u16) -> String {
    format!("server.mjs {port}")
}

fn runs(at: &Project, file: &str) -> bool {
    at.runs().iter().any(|line| line.contains(file))
}

/// The rows of the screen.
fn rows() -> impl Iterator<Item = Entry> {
    let scan = scan().ok().unwrap();
    let rows = entries(&scan, &Docker::Missing, &BTreeMap::new(), 0);
    rows.into_iter()
        .flat_map(|e| if e.many.is_empty() { vec![e] } else { e.many })
}

/// The row with this port. Another program can take a free number before the one of the test does, and that one must never be stopped.
fn row(at: &Project, port: u16) -> Entry {
    let e = rows().find(|e| e.ports.contains(&port)).expect("no row");
    assert!(is_in(at, &e), "{port} belongs to a stranger");
    e
}

fn is_in(at: &Project, e: &Entry) -> bool {
    std::path::Path::new(&e.dir).starts_with(&at.dir)
}

fn id(e: &Entry) -> (u32, u64) {
    let (pid, at) = e.id.split_once(':').unwrap();
    (pid.parse().unwrap(), at.parse().unwrap())
}

fn runs_still(e: &Entry) -> bool {
    let (pid, at) = id(e);
    alive(pid, at)
}

/// The port is free a moment before the system has the end of the program.
#[cfg(unix)]
fn gone(e: &Entry) {
    until("it stays", || !runs_still(e));
}

/// The row after this answer.
fn told(e: &Entry, fail: Fail) -> Entry {
    let fail = Some(fail);
    Entry { fail, ..e.clone() }
}

fn free(port: u16) -> bool {
    !taken().unwrap().contains(&port)
}

fn answers(host: &str, port: u16) -> bool {
    let mut text = String::new();
    TcpStream::connect((host, port)).is_ok_and(|mut to| {
        to.write_all(b"GET / HTTP/1.0\r\n\r\n").is_ok()
            && to.read_to_string(&mut text).is_ok()
            && text.ends_with("ok")
    })
}

fn done(result: Result<Stopped, Fail>) -> Stopped {
    result.unwrap_or_else(|fail| panic!("{fail:?}"))
}

fn why(result: Result<Stopped, Fail>) -> Fail {
    result.err().expect("it stopped")
}

/// What each row was told, and after how long.
struct Said {
    ready: Vec<Option<Stopped>>,
    done: Vec<(Result<(), Fail>, Duration)>,
}

fn press(all: &[Entry], yes: Yes) -> Said {
    let all: Vec<_> = all.iter().map(|e| (e.clone(), None)).collect();
    let steps: Mutex<Vec<(usize, Step, Duration)>> = Mutex::default();
    let from = Instant::now();
    stop_many(&all, yes, &|i, step| {
        steps.lock().unwrap().push((i, step, from.elapsed()));
    });
    let mut ready: Vec<Option<Stopped>> = all.iter().map(|_| None).collect();
    let mut done = ready.iter().map(|_| None).collect::<Vec<_>>();
    for (i, step, after) in steps.into_inner().unwrap() {
        assert!(done[i].is_none(), "told something after the end");
        match step {
            Step::Ready(stopped) => ready[i] = Some(stopped),
            Step::Done(result) => done[i] = Some((result, after)),
        }
    }
    let done = done.into_iter().map(|d| d.expect("no answer")).collect();
    Said { ready, done }
}

#[test]
fn a_reused_pid_is_left_alone() {
    let shop = shop(&[]);
    let port = free_port();
    node(&shop, &["server.mjs", &port.to_string()], &[port]);
    let e = row(&shop, port);
    let (pid, at) = id(&e);
    let old = Entry {
        id: format!("{pid}:{}", at - 5),
        ..e.clone()
    };
    for yes in [Yes::No, Yes::Force] {
        assert_eq!(why(stop(&old, None, yes)), Fail::new("changed", ""));
    }
    assert!(runs_still(&e) && answers("127.0.0.1", port));
}

#[test]
fn a_port_with_a_new_holder_is_left_alone() {
    let shop = shop(&[]);
    let (port, more, other) = (free_port(), free_port(), free_port());
    let words = [port.to_string(), more.to_string()];
    node(&shop, &["server.mjs", &words[0], &words[1]], &[port, more]);
    node(&shop, &["server.mjs", &other.to_string()], &[other]);
    let e = row(&shop, port);
    // someone else has it now
    let lost = Entry {
        ports: vec![port, other],
        ..e.clone()
    };
    for yes in [Yes::No, Yes::Force] {
        assert_eq!(why(stop(&lost, None, yes)), Fail::new("changed", ""));
    }
    assert!(answers("127.0.0.1", port) && answers("127.0.0.1", other));
    // it opened `more` after the look at the ports
    let grown = Entry {
        ports: vec![port],
        ..e
    };
    done(stop(&grown, None, Yes::No));
    assert!(free(port) && answers("127.0.0.1", other));
}

#[test]
fn a_locked_row_is_left_alone() {
    let shop = shop(&[]);
    let port = free_port();
    node(&shop, &["server.mjs", &port.to_string()], &[port]);
    let e = Entry {
        locked: Some("docker"),
        ..row(&shop, port)
    };
    for yes in [Yes::No, Yes::Warned, Yes::Force] {
        assert_eq!(why(stop(&e, None, yes)), Fail::new("locked", ""));
    }
    assert!(runs_still(&e) && answers("127.0.0.1", port));
}

#[test]
fn a_connected_client_survives() {
    let client = "const to = require('net').connect(+process.argv[2], '127.0.0.1', () => require('fs').writeFileSync('client.js.up', '')); to.on('error', () => {}); setInterval(() => {}, 1000);";
    let shop = shop(&[("client.js", client)]);
    let port = free_port();
    node(&shop, &["server.mjs", &port.to_string()], &[port]);
    node(&shop, &["client.js", &port.to_string()], &[]);
    up(&shop, &["client.js"]);
    done(stop(&row(&shop, port), None, Yes::No));
    assert!(free(port));
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(shop.runs(), [format!("node client.js {port}")]);
}

#[cfg(unix)]
#[test]
fn stubborn_dev_servers_are_forced_after_3s() {
    let shop = shop(&[]);
    let port = free_port();
    node(&shop, &["server.mjs", "deaf", &port.to_string()], &[port]);
    let e = row(&shop, port);
    assert!(e.dev);
    let from = Instant::now();
    done(stop(&e, None, Yes::No));
    assert!(free(port));
    gone(&e);
    let took = from.elapsed().as_secs_f64();
    assert!((3.0..4.0).contains(&took), "{took}");
}

#[cfg(unix)]
#[test]
fn stubborn_databases_are_not_forced() {
    let shop = shop(&[("node_modules/.bin/mongod.mjs", SERVER)]);
    let port = free_port();
    let args = ["node_modules/.bin/mongod.mjs", "deaf", &port.to_string()];
    node(&shop, &args, &[port]);
    let e = row(&shop, port);
    assert!(e.db && !e.dev);
    // both take 10 seconds
    std::thread::scope(|s| {
        for yes in [Yes::No, Yes::Warned] {
            let e = &e;
            s.spawn(move || {
                let fail = why(stop(e, None, yes));
                assert_eq!((fail.code, fail.ask), ("slow", Yes::Force));
            });
        }
    });
    assert!(runs_still(&e) && answers("127.0.0.1", port));
    done(stop(&e, None, Yes::Force));
    assert!(free(port));
    gone(&e);
}

#[test]
fn frees_every_port_of_the_program() {
    let shop = shop(&[]);
    let ports = [free_port(), free_port(), free_port()];
    let words = ports.map(|port| port.to_string());
    let args = ["server.mjs", &words[0], &words[1], &words[2]];
    node(&shop, &args, &ports);
    let e = row(&shop, ports[0]);
    assert_eq!(e.ports.len(), 3);
    done(stop(&e, None, Yes::No));
    assert!(ports.iter().all(|port| free(*port)));
}

#[test]
fn is_done_as_soon_as_the_port_is_free() {
    let shop = shop(&[]);
    let port = free_port();
    node(&shop, &["server.mjs", &port.to_string()], &[port]);
    let e = row(&shop, port);
    let from = Instant::now();
    done(stop(&e, None, Yes::No));
    let took = from.elapsed();
    assert!(took < QUICK, "{took:?}");
    assert!(free(port));
}

#[test]
fn a_watcher_goes_with_its_server() {
    let shop = shop(&[("node_modules/.bin/nodemon", KEEPS)]);
    let port = free_port();
    let args = ["node_modules/.bin/nodemon", &server(port)];
    node(&shop, &args, &[port]);
    let stopped = done(stop(&row(&shop, port), None, Yes::No));
    let end = Instant::now() + Duration::from_secs(2);
    while Instant::now() < end {
        assert_eq!(back(&stopped.before), None);
        assert!(free(port));
    }
    assert_eq!(shop.runs(), [""; 0]);
}

#[test]
fn says_who_brings_it_back() {
    let shop = shop(&[("keeper.js", KEEPS)]);
    let port = free_port();
    node(&shop, &["keeper.js", &server(port)], &[port]);
    let e = row(&shop, port);
    let before = done(stop(&e, None, Yes::No)).before;
    let mut new = None;
    until("it does not come back", || {
        new = back(&before);
        new.is_some()
    });
    assert_ne!(new, Some(id(&e)));
    assert_eq!(before.above.name, "keeper");
    assert!(before.above.stoppable);
    // not the one that came back
    let old = stop_keeper(&before, id(&e)).unwrap_err();
    assert_eq!(old.code, "locked");
    let (pid, at) = new.unwrap();
    let reused = stop_keeper(&before, (pid, at + 1)).unwrap_err();
    assert_eq!(reused.code, "changed");
    assert!(runs(&shop, "keeper.js") && answers("127.0.0.1", port));
    stop_keeper(&before, new.unwrap()).unwrap();
    assert!(free(port));
    until("something stays", || shop.runs().is_empty());
}

#[cfg(unix)]
#[test]
fn a_keeper_that_stays_is_not_stopped() {
    let shop = shop(&[("keeper.js", KEEPS)]);
    let port = free_port();
    node(&shop, &["keeper.js", "deaf", &server(port)], &[port]);
    let before = done(stop(&row(&shop, port), None, Yes::No)).before;
    let mut new = None;
    until("it does not come back", || {
        new = back(&before);
        new.is_some()
    });
    let fail = stop_keeper(&before, new.unwrap()).unwrap_err();
    assert_eq!(fail, Fail::new("slow", ""));
    assert!(runs(&shop, "keeper.js"));
}

#[test]
fn stopping_the_keeper_spares_others() {
    let shop = shop(&[("keeper.js", KEEPS)]);
    let port = free_port();
    node(&shop, &["server.mjs", &format!("{port}@::1")], &[port]);
    let other = row(&shop, port);
    node(&shop, &["keeper.js", &server(port)], &[]);
    until("nobody answers", || answers("127.0.0.1", port));
    let e = rows().find(|e| e.ports == [port] && e.id != other.id);
    let e = e.filter(|e| is_in(&shop, e)).expect("no row");
    let before = done(stop(&e, None, Yes::No)).before;
    let mut new = None;
    until("it does not come back", || {
        new = back(&before);
        new.is_some()
    });
    assert_eq!(
        stop_keeper(&before, id(&other)).unwrap_err(),
        Fail::new("locked", "")
    );
    stop_keeper(&before, new.unwrap()).unwrap();
    assert!(runs_still(&other) && answers("::1", port));
    assert!(!answers("127.0.0.1", port));
}

#[test]
fn names_a_busy_parent_too() {
    let shop = shop(&[("idle.mjs", IDLE)]);
    let outside = Project::new(&[("agent.js", KEEPS)]);
    let port = free_port();
    let args = ["agent.js", &server(port), "idle.mjs"];
    agent(&outside, &shop, &args, &[port]);
    up(&shop, &["idle.mjs"]);
    let before = done(stop(&row(&shop, port), None, Yes::No)).before;
    let mut new = None;
    until("it does not come back", || {
        new = back(&before);
        new.is_some()
    });
    assert_eq!(before.above.name, "agent");
    assert!(!before.above.stoppable);
    let fail = stop_keeper(&before, new.unwrap()).unwrap_err();
    assert_eq!(fail, Fail::new("locked", ""));
    // it was alone when the row stopped, and has another one by now
    let mut alone = before.clone();
    alone.above.stoppable = true;
    let fail = stop_keeper(&alone, new.unwrap()).unwrap_err();
    assert_eq!(fail, Fail::new("changed", ""));
    assert!(runs(&outside, "agent.js") && runs(&shop, "idle.mjs"));
}

#[test]
fn stops_what_npm_started() {
    let port = free_port();
    let line = format!("node {}", server(port));
    let script = format!("#!/bin/sh\n{line}\n");
    for dev in [&*line, "./dev.sh"] {
        if cfg!(windows) && dev != line {
            continue;
        }
        let shop = shop(&[("package.json", &package("dev", dev)), ("dev.sh", &script)]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = PermissionsExt::from_mode(0o755);
            std::fs::set_permissions(shop.dir.join("dev.sh"), mode).unwrap();
        }
        shop.open(npm().args(["run", "dev"]));
        listens(port);
        done(stop(&row(&shop, port), None, Yes::No));
        assert!(free(port));
        until("something of the chain stays", || {
            let mut left = shop.runs();
            // the terminal it was typed in
            left.retain(|line| !line.contains("/k"));
            left.is_empty()
        });
    }
}

#[test]
fn another_program_on_the_same_port_is_no_failure() {
    let shop = shop(&[]);
    let port = free_port();
    // Windows cannot ask, so there it is gone at once
    node(&shop, &["server.mjs", "slow", &port.to_string()], &[port]);
    let first = row(&shop, port);
    node(&shop, &["server.mjs", &format!("{port}@::1")], &[]);
    until("nobody answers", || answers("::1", port));
    let from = Instant::now();
    let stopped = done(stop(&first, None, Yes::No));
    let took = from.elapsed();
    assert!(took < QUICK, "{took:?}");
    assert!(answers("::1", port) && !answers("127.0.0.1", port));
    assert_eq!(runs_still(&first), cfg!(unix));
    assert_eq!(back(&stopped.before), None);
}

#[test]
fn a_child_with_its_own_port_stays() {
    let shop = shop(&[]);
    let (port, inner) = (free_port(), free_port());
    let child = format!("+{}", server(inner));
    node(
        &shop,
        &["server.mjs", &port.to_string(), &child],
        &[port, inner],
    );
    let e = row(&shop, port);
    let fail = why(stop(&e, None, Yes::No));
    assert_eq!((fail.code, fail.ask), ("shared", Yes::Warned));
    assert_eq!((&*fail.ports, fail.also.len()), (&[inner][..], 0));
    // what was not shown is not accepted
    let other = told(&e, Fail::new("shared", ""));
    assert_eq!(why(stop(&other, None, Yes::Warned)), fail);
    assert!(answers("127.0.0.1", port) && answers("127.0.0.1", inner));
    done(stop(&told(&e, fail), None, Yes::Warned));
    std::thread::sleep(Duration::from_millis(300));
    assert!(free(port) && answers("127.0.0.1", inner));
}

#[cfg(unix)]
#[test]
fn helpers_do_not_linger() {
    let deaf = format!("process.on('SIGTERM', () => {{}}); {IDLE}");
    let shop = shop(&[("esbuild.mjs", &deaf)]);
    let port = free_port();
    let args = ["server.mjs", &port.to_string(), "+esbuild.mjs"];
    node(&shop, &args, &[port]);
    up(&shop, &["esbuild.mjs"]);
    let e = row(&shop, port);
    let from = Instant::now();
    done(stop(&e, None, Yes::No));
    assert!(from.elapsed() < Duration::from_secs(2));
    gone(&e);
    assert_eq!(shop.runs(), ["node esbuild.mjs"]);
    let old = shop.procs(&scan().ok().unwrap()).next().map(|p| p.pid);
    // the same command by hand, before the old helper is ended
    node(&shop, &args, &[port]);
    until("no new helper", || shop.runs().len() == 3);
    until("it stays", || {
        !scan().ok().unwrap().procs.contains_key(&old.unwrap())
    });
    assert!(from.elapsed() < Duration::from_secs(4));
    std::thread::sleep(Duration::from_secs(1));
    assert_eq!(shop.runs().len(), 2);
    assert!(answers("127.0.0.1", port));
}

#[cfg(unix)]
#[test]
fn a_named_job_is_asked_not_forced() {
    let deaf = format!("process.on('SIGTERM', () => {{}}); {IDLE}");
    let shop = shop(&[("train.mjs", &deaf)]);
    let port = free_port();
    // the server is forced, its job is not, also when the user forces the server
    let args = ["server.mjs", "deaf", &port.to_string(), "+train.mjs"];
    for (yes, jobs) in [(Yes::Warned, 1), (Yes::Force, 2)] {
        node(&shop, &args, &[port]);
        until("the job never runs", || shop.runs().len() == jobs + 1);
        up(&shop, &["train.mjs"]);
        let e = row(&shop, port);
        let fail = why(stop(&e, None, Yes::No));
        assert_eq!((fail.code, &*fail.also), ("shared", &["train".into()][..]));
        assert!(answers("127.0.0.1", port) && runs(&shop, "train.mjs"));
        let from = Instant::now();
        done(stop(&told(&e, fail), None, yes));
        // a yes to the warning is no yes to force it
        assert_eq!(from.elapsed() >= Duration::from_secs(3), yes == Yes::Warned);
        assert!(free(port));
        std::thread::sleep(Duration::from_secs(4));
        assert_eq!(shop.runs(), vec!["node train.mjs"; jobs]);
        std::fs::remove_file(shop.dir.join("train.mjs.up")).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn a_job_with_the_port_is_asked_not_forced() {
    let web = "import http from 'node:http'; import { fork } from 'node:child_process';
const server = http.createServer((_, answer) => answer.end('ok'));
server.listen(+process.argv[2], '127.0.0.1', () => fork('train.mjs').send('s', server));";
    let train = "import { writeFileSync } from 'node:fs'; let kept;
for (const deaf of ['SIGTERM', 'disconnect']) process.on(deaf, () => {});
process.on('message', (_, server) => { kept = server; writeFileSync('train.mjs.up', ''); });
setInterval(() => {}, 1000);";
    let shop = shop(&[("server.mjs", web), ("train.mjs", train)]);
    let port = free_port();
    node(&shop, &["server.mjs", &port.to_string()], &[port]);
    up(&shop, &["train.mjs"]);
    until("the job has no port", || {
        heldby_lib::scan::holder(port).len() == 2
    });
    let e = row(&shop, port);
    let fail = why(stop(&e, None, Yes::No));
    assert_eq!((fail.code, &*fail.also), ("shared", &["train".into()][..]));
    assert_eq!(shop.runs().len(), 2);
    let slow = why(stop(&told(&e, fail.clone()), None, Yes::Warned));
    assert_eq!((slow.code, slow.ask), ("slow", Yes::Force));
    assert_eq!(slow.more, [fail]);
    gone(&e);
    let job = row(&shop, port);
    assert!(runs(&shop, "train.mjs") && job.id != e.id);
    done(stop(&job, None, Yes::Force));
    assert!(free(port));
    gone(&job);
}

#[test]
fn a_sibling_server_stays() {
    let shop = shop(&[]);
    let outside = Project::new(&[("agent.js", OPENS)]);
    let (port, other) = (free_port(), free_port());
    let args = ["agent.js", &server(port), &server(other)];
    agent(&outside, &shop, &args, &[port, other]);
    done(stop(&row(&shop, port), None, Yes::No));
    std::thread::sleep(Duration::from_millis(300));
    assert!(free(port) && answers("127.0.0.1", other));
    assert!(runs(&outside, "agent.js"));
}

#[test]
fn a_group_stops_in_one_press() {
    let turbo = format!("{OPENS}{CLOSES}");
    let helper = "tailwindcss.mjs";
    let files = [(TURBO, &*turbo), (CONCURRENTLY, OPENS), (helper, IDLE)];
    let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let (none, both) = (names(&[]), names(&["concurrently", "tailwindcss"]));
    let gone = (names(&["tailwindcss"]), none.clone());
    let all = [
        (TURBO, false, (none.clone(), none.clone())),
        (CONCURRENTLY, true, (none, both)),
        (TURBO, true, gone),
    ];
    for (tool, helps, want) in all {
        let shop = shop(&files);
        let (web, api) = (free_port(), free_port());
        let lines = [server(web), server(api)];
        let mut args = vec![tool, &lines[0], &lines[1]];
        if helps {
            args.push(helper);
        }
        node(&shop, &args, &[web, api]);
        if helps {
            up(&shop, &[helper]);
        }
        let both = [row(&shop, web), row(&shop, api)];
        if tool == TURBO {
            let fail = why(stop(&both[0], None, Yes::No));
            assert_eq!((fail.code, &*fail.detail), ("shared", "turbo"));
            assert_eq!(fail.ports, [api]);
            assert!(answers("127.0.0.1", web) && answers("127.0.0.1", api));
        }
        let said = press(&both, Yes::No);
        let ok = said.done.iter().all(|(result, _)| result.is_ok());
        assert!(ok, "{tool} {:?}", said.done);
        assert!(free(web) && free(api));
        for ready in &said.ready {
            assert!(ready.as_ref().unwrap().ways[0].recipe.is_some());
        }
        std::thread::sleep(Duration::from_secs(2));
        let (now, first) = (scan().ok().unwrap(), said.ready[0].as_ref().unwrap());
        let back = &first.way(&now).chain;
        let rest = after(&now, &first.beside, first.root.as_deref(), back);
        assert_eq!(rest, want, "{tool}");
    }
}

#[test]
fn nothing_of_a_group_stays_behind() {
    let turbo = format!("{OPENS}{CLOSES}");
    let shop = shop(&[(TURBO, &turbo), ("esbuild.mjs", IDLE)]);
    let mut ports: Vec<u16> = vec![];
    while ports.len() < 10 {
        let port = free_port();
        ports.extend(Some(port).filter(|port| !ports.contains(port)));
    }
    let lines = ports.iter().map(|port| server(*port) + " +esbuild.mjs");
    let lines: Vec<String> = lines.collect();
    let mut args = vec![TURBO];
    args.extend(lines.iter().map(String::as_str));
    node(&shop, &args, &ports);
    // turbo, and a helper for each server, which turbo does not know
    until("a helper never runs", || shop.runs().len() == 21);
    let all: Vec<Entry> = ports.iter().map(|port| row(&shop, *port)).collect();
    let from = Instant::now();
    let said = press(&all, Yes::No);
    assert!(said.done.iter().all(|(result, _)| result.is_ok()));
    while !shop.runs().is_empty() {
        assert!(from.elapsed() < Duration::from_secs(5), "{:?}", shop.runs());
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// It does not hear SIGTERM, and its server is back a moment after it closed.
#[cfg(unix)]
#[test]
fn a_deaf_watcher_goes_with_its_last_server() {
    let shop = shop(&[("node_modules/.bin/nodemon", KEEPS)]);
    let port = free_port();
    let args = ["node_modules/.bin/nodemon", "deaf", &server(port)];
    node(&shop, &args, &[port]);
    let from = Instant::now();
    let before = done(stop(&row(&shop, port), None, Yes::No)).before;
    until("it does not come back", || answers("127.0.0.1", port));
    // that is the work of the watcher, not of what opened the watcher
    assert_eq!(back(&before), None);
    while !shop.runs().is_empty() {
        assert!(from.elapsed() < Duration::from_secs(5), "{:?}", shop.runs());
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(free(port));
}

#[test]
fn the_second_one_does_not_bring_back_the_first() {
    let shop = shop(&[(CONCURRENTLY, OPENS)]);
    let (web, api) = (free_port(), free_port());
    let args = [CONCURRENTLY, &server(web), &server(api)];
    node(&shop, &args, &[web, api]);
    done(stop(&row(&shop, web), None, Yes::No));
    let second = done(stop(&row(&shop, api), None, Yes::No));
    assert!(free(web) && free(api));
    let recipe = second.way(&scan().ok().unwrap()).recipe.clone().unwrap();
    let log = shop.dir.join("log.txt");
    let started = rerun::start(&recipe, &log, READY, &|_| ()).ok().unwrap();
    assert!(matches!(started.up, rerun::Up::Ready), "{:?}", started.up);
    assert!(answers("127.0.0.1", api) && free(web));
}

#[cfg(unix)]
#[test]
fn a_quick_one_does_not_wait_for_a_slow_one() {
    let shop = shop(&[("node_modules/.bin/mongod.mjs", SERVER)]);
    let (web, db) = (free_port(), free_port());
    node(&shop, &["server.mjs", &web.to_string()], &[web]);
    let args = ["node_modules/.bin/mongod.mjs", "deaf", &db.to_string()];
    node(&shop, &args, &[db]);
    let both = [row(&shop, web), row(&shop, db)];
    assert!(both[1].db);
    let said = press(&both, Yes::No);
    let (first, took) = &said.done[0];
    assert!(first.is_ok() && *took < Duration::from_secs(1), "{took:?}");
    assert!(said.ready.iter().all(Option::is_some));
    assert_eq!(said.done[1].0.as_ref().unwrap_err().code, "slow");
    assert!(free(web) && answers("127.0.0.1", db));
}

#[test]
fn warns_before_containers_go_too() {
    let turbo = format!("{OPENS}{CLOSES}");
    let api = format!("process.argv.push('+{DOCKER} run redis:8'); await import('./server.mjs');");
    let shop = shop(&[(DOCKER, IDLE), (TURBO, &turbo), ("api.mjs", &api)]);
    let port = free_port();
    let child = format!("+{DOCKER} run redis:8");
    node(&shop, &["server.mjs", &port.to_string(), &child], &[port]);
    up(&shop, &[DOCKER]);
    let e = row(&shop, port);
    let fail = why(stop(&e, None, Yes::No));
    assert_eq!((fail.code, &*fail.detail), ("containers", "docker"));
    assert!(fail.more.is_empty() && fail.ask == Yes::Warned);
    assert!(answers("127.0.0.1", port) && shop.runs().len() == 2);
    done(stop(&told(&e, fail), None, Yes::Warned));
    assert!(free(port));

    std::fs::remove_file(shop.dir.join(format!("{DOCKER}.up"))).unwrap();
    let (web, api) = (free_port(), free_port());
    let compose = format!("{DOCKER} compose up");
    let args = [TURBO, &server(web), &server(api), &compose];
    node(&shop, &args, &[web, api]);
    up(&shop, &[DOCKER]);
    let before = shop.runs().len();
    let said = press(&[row(&shop, web), row(&shop, api)], Yes::No).done;
    // both stay, so each of them names the other one too
    for ((result, _), other) in said.into_iter().zip([api, web]) {
        let fail = result.unwrap_err();
        assert_eq!((fail.code, &*fail.also), ("shared", &["docker".into()][..]));
        assert_eq!(fail.ports, [other]);
    }
    assert!(answers("127.0.0.1", web) && answers("127.0.0.1", api));
    assert_eq!(shop.runs().len(), before);

    // api stays because of its own container, so web has to say that turbo may close api
    std::fs::remove_file(shop.dir.join(format!("{DOCKER}.up"))).unwrap();
    let (web, api) = (free_port(), free_port());
    let args = [TURBO, &server(web), &format!("api.mjs {api}")];
    node(&shop, &args, &[web, api]);
    up(&shop, &[DOCKER]);
    let said = press(&[row(&shop, web), row(&shop, api)], Yes::No).done;
    let [Err(first), Err(second)] = [&said[0].0, &said[1].0] else {
        panic!("one of them stopped: {said:?}")
    };
    // with the container that api holds open, because nobody else names it
    assert_eq!((first.code, &*first.ports), ("shared", &[api][..]));
    assert_eq!(
        (&*first.also, first.more.len()),
        (&["docker".into()][..], 0)
    );
    // and api says all of it at once, because web stays too
    assert_eq!((second.code, &*second.ports), ("shared", &[web][..]));
    assert_eq!(second.more[0].code, "containers");
    assert!(answers("127.0.0.1", web) && answers("127.0.0.1", api));
    let e = told(&row(&shop, api), second.clone());
    let result = stop(&e, None, Yes::Warned);
    if cfg!(windows) {
        // api.mjs is no sign of a dev server, so it is not forced before someone says so
        let force = why(result);
        assert_eq!((force.code, force.ask), ("force", Yes::Force));
        assert!(answers("127.0.0.1", api));
        done(stop(&told(&e, force), None, Yes::Force));
    } else {
        done(result);
    }
    assert!(free(api));
}

/// A smaller press can have fewer warnings: turbo opens api and an unknown program with a port, which opens web.
#[test]
fn a_row_that_stays_says_why() {
    let turbo = format!("{OPENS}{CLOSES}");
    let agent = "const port = +process.argv[2];
require('http').createServer((_, answer) => answer.end('ok')).listen(port, '127.0.0.1');
require('child_process').spawn('node', ['server.mjs', process.argv[3]], { stdio: 'ignore' });";
    let shop = shop(&[(TURBO, &turbo)]);
    let outside = Project::new(&[("agent.js", agent)]);
    let (web, api, own) = (free_port(), free_port(), free_port());
    let agent = outside.dir.join("agent.js");
    let agent = format!("{} {own} {web}", agent.display());
    node(&shop, &[TURBO, &agent, &server(api)], &[web, api, own]);
    let said = press(&[row(&shop, web), row(&shop, own)], Yes::No).done;
    for (result, _) in said {
        let fail = result.unwrap_err();
        assert_eq!((fail.code, &*fail.ports), ("shared", &[api][..]));
    }
    assert!([web, api, own]
        .iter()
        .all(|port| answers("127.0.0.1", *port)));
}

#[test]
fn a_worker_beside_the_server_is_named() {
    let foreman = "node_modules/.bin/foreman";
    for tool in [foreman, CONCURRENTLY] {
        let shop = shop(&[(tool, OPENS), ("worker.mjs", IDLE)]);
        let port = free_port();
        node(&shop, &[tool, &server(port), "worker.mjs"], &[port]);
        up(&shop, &["worker.mjs"]);
        let result = stop(&row(&shop, port), None, Yes::No);
        if tool == foreman {
            let fail = why(result);
            assert_eq!((fail.code, &*fail.detail), ("shared", "foreman"));
            assert_eq!(fail.also, ["worker"]);
            assert!(answers("127.0.0.1", port));
        } else {
            done(result);
            assert!(free(port));
        }
        std::thread::sleep(Duration::from_millis(300));
        assert!(runs(&shop, "node worker.mjs"));
    }
}

#[test]
fn a_container_warns_about_its_neighbours() {
    let turbo = format!("{OPENS}{CLOSES}");
    let shop = shop(&[(CONCURRENTLY, &turbo), (DOCKER, IDLE)]);
    let port = free_port();
    // a name of its own: another `docker run redis:8` on this computer would fit as well
    let name = format!("heldby-test-{port}");
    let docker = format!("{DOCKER} run --name {name} redis:8");
    let args = [CONCURRENTLY, "-k", &server(port), &docker];
    node(&shop, &args, &[port]);
    up(&shop, &[DOCKER]);
    let c = Container {
        id: "0a1b2c3d4e5f".into(),
        name,
        image: "redis:8".into(),
        project: None,
        dir: None,
        cluster: None,
        cmd: vec![],
        ports: vec![6379],
        started: 0,
        rm: false,
        signal: "SIGTERM".into(),
        // refused before any docker runs
        host: String::new(),
    };
    let e = Entry {
        id: format!("docker:{}", c.id),
        ports: vec![6379],
        dev: false,
        ..row(&shop, port)
    };
    let before = shop.runs().len();
    let fail = why(stop(&e, Some(&c), Yes::No));
    assert_eq!((fail.code, &*fail.detail), ("shared", "concurrently"));
    assert_eq!((&*fail.ports, fail.ask), (&[port][..], Yes::Warned));
    assert_eq!(shop.runs().len(), before);
    // and no process gets a signal for a container
    let e = told(&e, fail);
    for yes in [Yes::Warned, Yes::Force] {
        assert_eq!(why(stop(&e, Some(&c), yes)).code, "docker_failed");
    }
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(shop.runs().len(), before);
    assert!(answers("127.0.0.1", port));
}

#[test]
fn warns_before_a_machine_goes_off() {
    let outside = Project::new(&[("VBoxHeadless.mjs", SERVER)]);
    let port = free_port();
    node(&outside, &["VBoxHeadless.mjs", &port.to_string()], &[port]);
    let e = row(&outside, port);
    let fail = why(stop(&e, None, Yes::No));
    assert_eq!((fail.code, &*fail.detail), ("machine", "vboxheadless"));
    assert!(answers("127.0.0.1", port));
    let result = stop(&told(&e, fail.clone()), None, Yes::Warned);
    if cfg!(windows) {
        let force = why(result);
        assert_eq!((force.code, force.ask), ("force", Yes::Force));
        assert_eq!(force.more, [fail]);
        assert!(answers("127.0.0.1", port));
    } else {
        done(result);
        assert!(free(port));
    }
}

#[test]
fn warns_even_when_the_number_is_the_same() {
    let turbo = format!("{OPENS}{CLOSES}");
    let shop = shop(&[(TURBO, &turbo)]);
    let port = free_port();
    let six = format!("server.mjs {port}@::1");
    node(&shop, &[TURBO, &server(port), &six], &[]);
    let both = || ["127.0.0.1", "::1"].iter().all(|host| answers(host, port));
    until("nobody answers", both);
    let all = rows().filter(|e| e.ports == [port] && is_in(&shop, e));
    let all: Vec<Entry> = all.collect();
    assert_eq!(all.len(), 2);
    for e in all {
        let fail = why(stop(&e, None, Yes::No));
        assert_eq!((fail.code, &*fail.ports), ("shared", &[port][..]));
        assert!(both());
    }
}
