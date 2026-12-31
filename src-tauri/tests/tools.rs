//! Stops one server under a real runner and says what closed with it. docs/proof.md has the results.
//! In the end it ends everything that runs in DIR: only for a throwaway folder.
//! DIR=<project> RUN="turbo dev" WEB=4101 ALL="4101 4102" LOG=out.log cargo test --test tools -- --ignored --nocapture

mod common;

use common::{kill, listens};
use heldby_lib::chain;
use heldby_lib::docker::Docker;
use heldby_lib::owner::{entries, Entry};
use heldby_lib::scan::{holder, scan, Fail, Proc, Scan, Yes};
use heldby_lib::stop::{back, stop};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

type Id = (u32, u64);

/// All that runs in the folder, or was opened by something that did. Ended by pid and start time when the test is over.
struct Tools {
    dir: PathBuf,
    seen: BTreeSet<Id>,
}

impl Tools {
    fn look(&mut self) -> (Scan, Vec<Id>) {
        let s = scan().ok().unwrap();
        let here = |p: &&Proc| p.cwd.as_ref().is_some_and(|c| c.starts_with(&self.dir));
        let mut all: BTreeSet<Id> = s.procs.values().filter(here).map(id).collect();
        let old = self.seen.iter().filter(|(pid, at)| lives(&s, *pid, *at));
        all.extend(old.copied().collect::<Vec<_>>());
        for (pid, _) in all.clone() {
            all.extend(s.under(pid).iter().filter_map(|k| s.procs.get(k)).map(id));
        }
        self.seen.extend(&all);
        (s, all.into_iter().collect())
    }
}

impl Drop for Tools {
    fn drop(&mut self) {
        for _ in 0..40 {
            let (_, left) = self.look();
            if left.is_empty() {
                return;
            }
            left.into_iter().for_each(kill);
            std::thread::sleep(Duration::from_millis(50));
        }
        eprintln!("SOMETHING STAYS");
    }
}

fn id(p: &Proc) -> Id {
    (p.pid, p.started)
}

fn lives(s: &Scan, pid: u32, at: u64) -> bool {
    s.procs.get(&pid).is_some_and(|p| p.started == at)
}

fn line(s: &Scan, (pid, _): Id) -> String {
    let p = &s.procs[&pid];
    let cmd = p
        .cmd
        .join(" ".as_ref())
        .to_string_lossy()
        .replace('\n', " ");
    let up = s.parent(p).map_or(0, |a| a.pid);
    let cmd: String = cmd.chars().take(150).collect();
    let on = s.ports.get(&pid).cloned().unwrap_or_default();
    format!("{pid:>7} <{up:<7} {:<12} {cmd}", format!("{on:?}"))
}

fn say(what: &str, fail: &Fail) {
    println!(
        "{what}: {} {:?} ports {:?} also {:?}",
        fail.code, fail.detail, fail.ports, fail.also
    );
    fail.more.iter().for_each(|f| say("   and", f));
}

fn row(dir: &Path, port: u16) -> Entry {
    let s = scan().ok().unwrap();
    let rows = entries(&s, &Docker::Missing, &BTreeMap::new(), 0);
    let mut rows = rows
        .into_iter()
        .flat_map(|e| if e.many.is_empty() { vec![e] } else { e.many });
    let e = rows.find(|e| e.ports.contains(&port)).expect("no row");
    assert!(
        Path::new(&e.dir).starts_with(dir),
        "{port} belongs to a stranger"
    );
    e
}

#[test]
#[ignore = "needs a real runner"]
fn a_real_runner() {
    // CI runs the ignored tests too, and has no such project
    if std::env::var("DIR").is_err() {
        return;
    }
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let dir = Path::new(&var("DIR")).canonicalize().unwrap();
    let web: u16 = var("WEB").parse().unwrap();
    let all: Vec<u16> = var("ALL")
        .split_whitespace()
        .map(|p| p.parse().unwrap())
        .collect();
    let busy = all.iter().find(|port| !holder(**port).is_empty());
    assert_eq!(busy, None, "is taken");
    let (path, run) = (var("LOG"), format!("exec {}", var("RUN")));
    let here = |p: &&Proc| p.cwd.as_ref().is_some_and(|c| c.starts_with(&dir));
    let first = scan().ok().unwrap();
    let old: Vec<u32> = first.procs.values().filter(here).map(|p| p.pid).collect();
    // all that runs there is ended in the end
    assert!(old.is_empty(), "{old:?} already run in {dir:?}");
    let mut tools = Tools {
        dir: dir.clone(),
        seen: BTreeSet::new(),
    };
    let log = || {
        std::fs::File::options()
            .create(true)
            .append(true)
            .open(&path)
            .unwrap()
    };
    let mut child = Command::new("sh")
        .args(["-c", &run])
        .current_dir(&dir)
        .stdin(Stdio::null())
        .stdout(log())
        .stderr(log())
        .spawn()
        .unwrap();
    std::thread::spawn(move || child.wait());
    all.iter().for_each(|port| listens(*port));
    std::thread::sleep(Duration::from_secs(2)); // helpers open after the server

    let (before, ran) = tools.look();
    println!("before:");
    ran.iter().for_each(|id| println!("{}", line(&before, *id)));
    let mut e = row(&dir, web);
    println!(
        "row: {} {:?} dev {} group {} locked {:?}",
        e.name, e.ports, e.dev, e.group, e.locked
    );
    let raw = before
        .raws
        .iter()
        .find(|r| format!("{}:{}", r.proc.pid, r.proc.started) == e.id)
        .unwrap();
    let root = (e.group != "apps").then(|| PathBuf::from(&e.group));
    let asked: Vec<u32> = chain::signals(raw, &before, root.as_deref())
        .iter()
        .map(|i| i.0)
        .collect();
    println!("asked: {asked:?}");

    let mut said = BTreeSet::new();
    let mut from = Instant::now();
    let mut end = stop(&e, None, Yes::No);
    if let Err(fail) = &end {
        say("said", fail);
        if fail.ask == Yes::Warned {
            std::thread::sleep(Duration::from_millis(500));
            let (now, _) = tools.look();
            assert!(
                ran.iter().all(|(pid, at)| lives(&now, *pid, *at)),
                "closed before the yes"
            );
            said.extend(
                [fail]
                    .into_iter()
                    .chain(&fail.more)
                    .flat_map(|f| f.ports.clone()),
            );
            e.fail = Some(fail.clone());
            from = Instant::now();
            end = stop(&e, None, Yes::Warned);
        }
    }
    let stopped = match end {
        Ok(stopped) => stopped,
        Err(fail) => return say("FAILED", &fail),
    };
    println!("Ok after {:?}", from.elapsed());
    let done = Instant::now();
    std::thread::sleep(Duration::from_secs(2));
    let again = back(&stopped.before);
    std::thread::sleep(Duration::from_secs(4).saturating_sub(done.elapsed()));
    let (now, runs) = tools.look();
    let opener = stopped.before.opener(&now);
    println!("above it: {:?} stoppable {}", opener.name, opener.stoppable);
    println!(
        "back after 2 s: {:?}",
        again.map(|id| if lives(&now, id.0, id.1) {
            line(&now, id)
        } else {
            format!("{id:?}")
        })
    );
    println!("gone after 4 s:");
    let (stay, gone): (Vec<Id>, _) = ran.iter().partition(|(pid, at)| lives(&now, *pid, *at));
    gone.iter()
        .for_each(|id: &Id| println!("{}", line(&before, *id)));
    println!("stays:");
    stay.iter().for_each(|id| println!("{}", line(&now, *id)));
    println!("new:");
    let new = runs.iter().filter(|id| !ran.contains(id));
    new.for_each(|id| println!("{}", line(&now, *id)));

    let open = |port: &u16| !holder(*port).is_empty();
    let own = |port: &&u16| !e.ports.contains(port);
    let closed: BTreeSet<u16> = all
        .iter()
        .filter(own)
        .filter(|p| !open(p))
        .copied()
        .collect();
    println!("web open again: {}", open(&web));
    println!(
        "closed too {closed:?}, warned {said:?}{}",
        if closed == said {
            ""
        } else {
            "  <-- NOT THE SAME"
        }
    );
}
