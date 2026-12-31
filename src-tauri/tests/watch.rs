//! The whole of `Watch` with real programs. Every one is opened by its own test, and ended by pid and start time when that test is over.

mod common;

use common::{free_port, get, listens, package, until, Project, READY};
use heldby_lib::owner::{Entry, State};
use heldby_lib::scan::{taken, Yes};
use heldby_lib::watch::{Snapshot, View, Watch};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Holds its port while there is a file `hold`. Without it: hears no SIGTERM, opens job.mjs when there is a file `more`, and a helper when there is a file `end`, and ends 5 seconds later.
const JOB: &str = r#"
import fs from "node:fs";
import http from "node:http";
import { spawn } from "node:child_process";
if (fs.existsSync("hold")) http.createServer((_, answer) => answer.end("ok")).listen(+process.argv[2]);
else {
  process.on("SIGTERM", () => {});
  const open = (...args) => spawn("node", args, { stdio: "ignore", detached: true, windowsHide: true });
  if (process.argv[2]) setInterval(() => {
    if (fs.existsSync("more")) { fs.rmSync("more"); open("job.mjs"); }
    if (fs.existsSync("end")) {
      fs.rmSync("end");
      open("node_modules/.bin/tailwindcss", "--watch");
      setTimeout(() => { console.error("Error: boom"); process.exit(1); }, 5000);
    }
  }, 50);
  else { setInterval(() => {}, 1000); fs.writeFileSync("up", ""); }
}
"#;

/// Opens its argument with node, and again when it ends.
const KEEPS: &str = r#"
const { spawn } = require("child_process");
const run = () => spawn("node", process.argv.slice(2), { stdio: "ignore" }).on("exit", () => setTimeout(run, 50));
run();
"#;

const SERVER: &str = r#"
require("http").createServer((_, answer) => answer.end("ok")).listen(+process.argv[2]);
"#;

struct Screen {
    watch: Arc<Watch>,
    view: Arc<Mutex<View>>,
    got: Arc<Mutex<Vec<Snapshot>>>,
}

impl Screen {
    fn new(shop: &Project) -> Screen {
        let (view, got) = (Arc::new(Mutex::new(View::Closed)), Arc::default());
        let (seen, to): (_, Arc<Mutex<Vec<Snapshot>>>) = (view.clone(), Arc::clone(&got));
        let names = shop.dir.join("names.json");
        let watch = Watch::new(
            names,
            &shop.dir.join("logs"),
            move || *seen.lock().unwrap(),
            move |snapshot| to.lock().unwrap().push(snapshot),
        );
        let screen = Screen { watch, view, got };
        until("no first look", || screen.count() > 0);
        screen
    }

    fn show(&self, view: View) {
        *self.view.lock().unwrap() = view;
    }

    fn count(&self) -> usize {
        self.got.lock().unwrap().len()
    }

    /// The row with this port in the last event.
    fn row(&self, port: u16) -> Option<Entry> {
        let got = self.got.lock().unwrap();
        let rows = got.last()?.entries.iter();
        let mut rows = rows.flat_map(|e| {
            if e.many.is_empty() {
                std::slice::from_ref(e)
            } else {
                &e.many
            }
        });
        rows.find(|e| e.ports.contains(&port)).cloned()
    }

    fn id(&self, port: u16) -> String {
        self.row(port).expect("no row").id
    }

    fn is(&self, port: u16, state: State) -> bool {
        self.row(port).is_some_and(|e| e.state == state)
    }

    fn code(&self, port: u16) -> Option<&'static str> {
        Some(self.row(port)?.fail?.code)
    }

    /// Until the row is in this state for this reason. Says what it was instead, as nobody can look at the computer of the CI.
    fn waits(&self, shop: &Project, port: u16, state: State, code: &str) {
        let end = Instant::now() + READY;
        loop {
            let row = self.row(port).map(|e| (e.state, e.cancel, e.fail));
            if matches!(&row, Some((is, _, Some(fail))) if *is == state && fail.code == code) {
                return;
            }
            if Instant::now() > end {
                let log = shop.dir.join(format!("logs/rerun-{port}.log"));
                let (log, runs) = (std::fs::read_to_string(log), shop.runs());
                panic!("never {state:?} with {code}: {row:?}, runs: {runs:?}, log: {log:?}");
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn stop(&self, port: u16) {
        self.watch.stop(&[self.id(port)], Yes::No).unwrap();
        // the event was there before the answer
        assert!(self.is(port, State::Stopped));
        assert!(!self
            .got
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .taken
            .contains(&port));
    }
}

fn free(port: u16) -> bool {
    !taken().unwrap().contains(&port)
}

#[cfg(unix)]
#[test]
fn a_start_that_does_not_come_up_can_be_cancelled() {
    let shop = Project::new(&[("package.json", "{}"), ("job.mjs", JOB), ("hold", "")]);
    let port = free_port();
    shop.open(Command::new("node").args(["job.mjs", &port.to_string()]));
    listens(port);
    let screen = Screen::new(&shop);
    let e = screen.row(port).unwrap();
    assert!(!e.dev);
    screen.stop(port);
    std::fs::remove_file(shop.dir.join("hold")).unwrap();
    screen.watch.start(&e.id).unwrap();
    let e = screen.row(port).unwrap();
    assert!(e.state == State::Starting && e.cancel);
    // opened after the start came back
    std::fs::write(shop.dir.join("more"), "").unwrap();
    // not before it is deaf too
    let up = shop.dir.join("up");
    until("the second one never runs", || up.exists());
    let fail = screen.watch.cancel(&e.id, Yes::No).unwrap_err();
    assert_eq!((fail.code, fail.ask), ("slow", Yes::Force));
    assert!(screen.is(port, State::Starting));
    assert_eq!(screen.code(port), Some("slow"));
    assert_eq!(shop.runs().len(), 2);
    screen.watch.cancel(&e.id, Yes::Force).unwrap();
    assert!(screen.is(port, State::Stopped));
    assert_eq!(shop.runs(), Vec::<String>::new());
    std::fs::write(shop.dir.join("hold"), "").unwrap();
    screen.watch.start(&e.id).unwrap();
    assert!(screen.is(port, State::Running));
    assert_eq!(get(port), "ok");
    screen.stop(port);
}

#[test]
fn a_start_that_ends_later_is_cleaned_up() {
    let css = "setInterval(() => {}, 1000);";
    let shop = Project::new(&[
        ("package.json", "{}"),
        ("job.mjs", JOB),
        ("hold", ""),
        ("node_modules/.bin/tailwindcss", css),
    ]);
    let port = free_port();
    shop.open(Command::new("node").args(["job.mjs", &port.to_string()]));
    listens(port);
    let screen = Screen::new(&shop);
    let id = screen.id(port);
    if cfg!(windows) {
        let _ = screen.watch.stop(std::slice::from_ref(&id), Yes::No);
        screen
            .watch
            .stop(std::slice::from_ref(&id), Yes::Force)
            .unwrap();
    } else {
        screen.stop(port);
    }
    std::fs::remove_file(shop.dir.join("hold")).unwrap();
    screen.watch.start(&id).unwrap();
    assert!(screen.is(port, State::Starting));
    std::fs::write(shop.dir.join("end"), "").unwrap();
    screen.show(View::Open);
    screen.watch.opened();
    if cfg!(windows) {
        // Windows cannot ask, and job.mjs is no sign of a dev server: its helper is not forced before someone says so
        screen.waits(&shop, port, State::Starting, "exited");
        assert_eq!(screen.row(port).unwrap().fail.unwrap().ask, Yes::Force);
        let helper = "node node_modules/.bin/tailwindcss --watch";
        assert_eq!(shop.runs(), [helper]);
        screen.watch.cancel(&id, Yes::Force).unwrap();
    }
    screen.waits(&shop, port, State::Stopped, "exited");
    let fail = screen.row(port).unwrap().fail.unwrap();
    assert_eq!((&*fail.detail, fail.ask), ("Error: boom", Yes::No));
    assert_eq!(shop.runs(), Vec::<String>::new());
}

#[test]
fn stopped_and_started_and_opened_by_someone_else() {
    let package = package("dev", "node server.js");
    let shop = Project::new(&[
        ("package.json", &package),
        ("server.js", SERVER),
        ("keeps.js", KEEPS),
    ]);
    let (web, kept) = (free_port(), free_port());
    shop.open(Command::new("node").args(["server.js", &web.to_string()]));
    shop.open(Command::new("node").args(["keeps.js", "server.js", &kept.to_string()]));
    [web, kept].into_iter().for_each(listens);
    let screen = Screen::new(&shop);

    let id = screen.id(web);
    screen.stop(web);
    assert_eq!(
        screen.watch.line(&id).unwrap(),
        (format!("node server.js {web}"), true)
    );
    assert_eq!(screen.watch.restartable(), 1);
    screen.watch.start(&id).unwrap();
    assert!(screen.is(web, State::Running) && screen.id(web) != id);
    assert_eq!((screen.code(web), get(web)), (None, "ok".into()));
    let logs = shop.dir.join("logs");
    assert!(logs.join(format!("rerun-{web}.log")).exists());
    let pids = std::fs::read_to_string(logs.join("rerun.json")).unwrap();
    assert!(pids.contains(&screen.id(web).replace(':', ",")), "{pids}");
    // another one is on its port, and has a name
    screen.stop(web);
    let old = screen.id(web);
    let other = Project::new(&[("package.json", "{}"), ("server.js", SERVER)]);
    other.open(Command::new("node").args(["server.js", &web.to_string()]));
    listens(web);
    let fail = screen.watch.start(&old).unwrap_err();
    let name = other.dir.file_name().unwrap().to_string_lossy();
    assert_eq!((fail.code, &*fail.detail), ("taken", &*name));

    let id = screen.id(kept);
    screen
        .watch
        .stop(std::slice::from_ref(&id), Yes::No)
        .unwrap();
    until("nobody says who opened it", || {
        screen.code(kept) == Some("came_back")
    });
    let e = screen.row(kept).unwrap();
    assert_ne!(e.id, id);
    assert_eq!(e.keeper.as_deref(), Some("keeps"));
    screen.watch.stop_keeper(&e.id).unwrap();
    assert!(screen.is(kept, State::Stopped) && free(kept));
    assert!(!shop.runs().iter().any(|line| line.contains("keeps")));
}

#[test]
fn reads_only_while_someone_looks() {
    let shop = Project::new(&[("package.json", "{}")]);
    let screen = Screen::new(&shop);
    let last = || screen.got.lock().unwrap().last().unwrap().at;
    let first = last();
    // Docker may answer, but the ports are not read again
    std::thread::sleep(Duration::from_secs(5));
    assert_eq!(last(), first);
    screen.show(View::Open);
    screen.watch.opened();
    let after = |ms: u64| std::thread::sleep(Duration::from_millis(ms));
    after(5000);
    let mut looks: Vec<u64> = screen.got.lock().unwrap().iter().map(|s| s.at).collect();
    assert!(looks.is_sorted());
    looks.dedup();
    assert!((3..=5).contains(&looks.len()), "{looks:?}");
    // nobody rings when a window comes back that was only away
    screen.show(View::Away);
    after(2500);
    let away = last();
    after(4500);
    assert_eq!(last(), away);
    screen.show(View::Open);
    after(2500);
    assert_ne!(last(), away);
    screen.show(View::Closed);
    after(2500);
    let end = last();
    after(4500);
    assert_eq!(last(), end);
}

#[test]
fn a_window_that_nobody_uses_reads_only_what_is_new() {
    let shop = Project::new(&[("package.json", "{}"), ("server.js", SERVER)]);
    let screen = Screen::new(&shop);
    let last = || screen.got.lock().unwrap().last().unwrap().at;
    let quiet = || {
        let before = last();
        std::thread::sleep(Duration::from_millis(4500));
        last() == before
    };
    screen.show(View::Open);
    screen.watch.opened();
    assert!(!quiet());
    screen.show(View::Idle);
    // other programs open and close ports too
    until("it never rests", quiet);
    let port = free_port();
    shop.open(Command::new("node").args(["server.js", &port.to_string()]));
    listens(port);
    until("a new server is not seen", || screen.row(port).is_some());
    until("it never rests again", quiet);
    // what was pressed is read again first
    let before = last();
    screen.stop(port);
    let got = screen.got.lock().unwrap();
    let pressed = got.iter().find(|s| s.at > before).unwrap();
    assert!(pressed.taken.contains(&port));
}
