//! Stops the program that holds a port, with what belongs to it and nothing else.

use crate::chain::{self, Above, Pair, SHELLS};
use crate::docker::{self, Container};
use crate::owner::{self, Entry, Kind};
use crate::rerun::{self, Recipe};
#[cfg(unix)]
use crate::scan::Miss;
use crate::scan::{self, scan, Fail, Proc, Raw, Scan, Yes};
#[cfg(unix)]
use std::cell::Cell;
#[cfg(target_os = "macos")]
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, OnceLock};
use std::time::{Duration, Instant};

/// A pid and when it started: the pid alone can belong to someone else by now.
type Id = (u32, u64);

/// Between two looks at the ports.
const TICK: Duration = Duration::from_millis(50);
/// How long a dev server gets before it is forced.
const DEV: Duration = Duration::from_secs(3);
/// How long any other program gets. It is never forced unasked.
const ASKED: Duration = Duration::from_secs(10);
/// How long the system may take to end what was forced.
const FORCED: Duration = Duration::from_secs(2);
/// How long the sockets of a program that ended may take to close.
const SETTLE: Duration = Duration::from_millis(300);

/// One of the ways to start it again.
#[derive(Clone)]
pub struct Way {
    pub chain: Vec<u32>,
    /// None = a container, or nobody knows the whole command.
    pub recipe: Option<Recipe>,
    /// See `rerun::line()`, read before the stop.
    pub line: (String, bool),
    /// Helpers that must be gone by then, or there would be two of them.
    pub wait: Vec<Id>,
}

/// What is remembered of a row that is stopped. No Debug, like `Recipe`.
#[derive(Clone)]
pub struct Stopped {
    /// Never empty.
    pub ways: Vec<Way>,
    pub before: Before,
    pub root: Option<PathBuf>,
    /// Of this row only.
    pub pids: Vec<Id>,
    /// See `chain::beside()`.
    pub beside: Vec<Pair>,
    /// What opened all of it, and its command, whether that is whole, and its folder.
    pub by: Option<Id>,
    pub all: (String, bool, String),
}

/// How it was before the first signal.
#[derive(Clone)]
pub struct Before {
    pub ports: Vec<u16>,
    pub exe: Option<PathBuf>,
    pub above: Above,
    /// See `chain::over()`.
    pub over: Vec<Above>,
    /// Everyone who held one of `ports`, also other programs.
    pub holders: Vec<Id>,
    /// Everyone who was asked to stop, or forced. What these open again is not the work of `above`.
    pub asked: Vec<Id>,
}

#[allow(clippy::large_enum_variant)] // two of them for each row, and only for a moment
pub enum Step {
    /// It is still what the screen showed. Comes before any warning and any signal.
    Ready(Stopped),
    /// The last one of a row.
    Done(Result<(), Fail>),
}

impl Before {
    /// Who can have opened it again: `above`, or what is over it when that has ended.
    pub fn opener(&self, scan: &Scan) -> &Above {
        let runs = |a: &&Above| a.parent.is_some_and(|id| find(id, scan).is_some());
        let mut all = std::iter::once(&self.above).chain(&self.over);
        all.find(runs).unwrap_or(&self.above)
    }
}

impl Stopped {
    /// The way to start it again now.
    pub fn way(&self, scan: &Scan) -> &Way {
        let free = |way: &&Way| !way.wait.iter().any(|id| find(*id, scan).is_some());
        // the last one waits for nobody
        let last = &self.ways[self.ways.len() - 1];
        self.ways.iter().find(free).unwrap_or(last)
    }
}

/// The same process, when it still runs.
fn find((pid, at): Id, scan: &Scan) -> Option<&Proc> {
    scan.procs.get(&pid).filter(|p| at != 0 && p.started == at)
}

fn ids(pids: &[u32], scan: &Scan) -> Vec<Id> {
    let procs = pids.iter().filter_map(|pid| scan.procs.get(pid));
    procs.map(|p| (p.pid, p.started)).collect()
}

/// The folder of its project.
fn home(p: &Proc, scan: &Scan) -> Option<PathBuf> {
    owner::root(p.cwd.as_ref()?, owner::dotnet(p, scan))
}

/// Stops one row. The error of a row that needs a yes says what to send next.
pub fn stop(e: &Entry, container: Option<&Container>, yes: Yes) -> Result<Stopped, Fail> {
    let (send, steps) = mpsc::channel();
    stop_many(&[(e.clone(), container.cloned())], yes, &|_, step| {
        let _ = send.send(step);
    });
    let mut ready = None;
    for step in steps.try_iter() {
        match step {
            Step::Ready(stopped) => ready = Some(stopped),
            Step::Done(result) => result?,
        }
    }
    Ok(ready.expect("Ready comes before Done(Ok)"))
}

/// Stops all these rows in one press, each on its own. Tells every step of row n at once, and returns when all are done.
pub fn stop_many(
    all: &[(Entry, Option<Container>)],
    yes: Yes,
    tell: &(dyn Fn(usize, Step) + Sync),
) {
    let no = |n: usize, fail: Fail| tell(n, Step::Done(Err(fail)));
    let scan = match scan() {
        Ok(scan) => scan,
        Err(fail) => return (0..all.len()).for_each(|n| no(n, fail.clone())),
    };
    let (mut rows, system) = (vec![], System::default());
    for (n, (e, container)) in all.iter().enumerate() {
        match Row::of(e, container.as_ref(), &scan, &system) {
            Ok(row) => rows.push((n, row)),
            Err(fail) => no(n, fail),
        }
    }
    // The scan is a moment old. When one of them changed, the warnings of the others can be wrong too.
    let last = scan::scan().ok();
    let last = last.filter(|last| rows.iter().all(|(_, row)| row.holds(last)));
    let Some(last) = last else {
        return rows.iter().for_each(|(n, _)| no(*n, changed()));
    };
    for (n, row) in &rows {
        tell(*n, Step::Ready(row.stopped.clone()));
    }
    // A row that has to be asked about stays, so for the others it is not a part of this press.
    let mut stay = vec![];
    let press = loop {
        let press: Vec<u32> = rows.iter().flat_map(|(_, row)| row.pids()).collect();
        for (_, row) in &mut rows {
            row.warnings = row.warn(&press, &scan);
        }
        let (go, asks): (Vec<_>, Vec<_>) = rows
            .into_iter()
            .partition(|(_, row)| row.accepts(&row.warnings, yes));
        rows = go;
        if asks.is_empty() {
            break press;
        }
        stay.extend(asks);
    };
    for (n, row) in stay {
        let press: Vec<u32> = press.iter().copied().chain(row.pids()).collect();
        let last = row.warn(&press, &scan);
        // a smaller press can have fewer of them, but there was a reason to stay
        let all = if row.accepts(&last, yes) {
            row.warnings
        } else {
            last
        };
        let mut all = all.into_iter();
        let first = all.next().expect("a new warning");
        let more = all.collect();
        no(n, Fail { more, ..first });
    }
    let press = Press {
        from: Instant::now(),
        before: scan.procs.values().map(|p| (p.pid, p.started)).collect(),
        last,
        later: OnceLock::new(),
    };
    let press = Arc::new(press);
    std::thread::scope(|s| {
        for (n, row) in &rows {
            let (scan, press) = (&scan, &press);
            s.spawn(move || tell(*n, Step::Done(row.end(yes, scan, press))));
        }
    });
}

fn changed() -> Fail {
    Fail::new("changed", "")
}

fn locked() -> Fail {
    Fail::new("locked", "")
}

enum What<'a> {
    Program(&'a Raw),
    Container(&'a Container),
}

/// A row that is still what the screen showed.
struct Row<'a> {
    e: &'a Entry,
    what: What<'a>,
    /// The first one that gets a signal, or the command that holds the container open.
    top: Option<u32>,
    /// The command that really stops it, when the system would open it again.
    service: Option<String>,
    stopped: Stopped,
    /// All that this stop needs a yes for.
    warnings: Vec<Fail>,
}

impl<'a> Row<'a> {
    fn of(
        e: &'a Entry,
        container: Option<&'a Container>,
        scan: &'a Scan,
        system: &System,
    ) -> Result<Self, Fail> {
        if e.locked.is_some() {
            return Err(locked());
        }
        let holds = scan.ports.iter();
        let holds = holds.filter(|(_, on)| on.iter().any(|port| e.ports.contains(port)));
        let holders: Vec<u32> = holds.map(|(pid, _)| *pid).collect();
        let before = Before {
            ports: e.ports.clone(),
            exe: None,
            above: Above {
                parent: None,
                name: String::new(),
                stoppable: false,
            },
            holders: ids(&holders, scan),
            asked: vec![],
            over: vec![],
        };
        if let Some(id) = e.id.strip_prefix("docker:") {
            // its group is not compared: whatever that is, only this container is stopped
            let c = container.filter(|c| c.id == id).ok_or_else(changed)?;
            let top = docker::opener(c, scan);
            let way = Way {
                chain: vec![],
                recipe: None,
                line: (format!("docker start {}", c.name), true),
                wait: vec![],
            };
            return Ok(Row {
                e,
                what: What::Container(c),
                top,
                service: None,
                stopped: Stopped {
                    ways: vec![way],
                    before,
                    root: top.and_then(|pid| home(&scan.procs[&pid], scan)),
                    pids: vec![],
                    beside: vec![],
                    by: None,
                    all: Default::default(),
                },
                warnings: vec![],
            });
        }
        // 0 = nobody could say when it started
        let same = |raw: &&Raw| {
            let p = &raw.proc;
            p.started != 0 && e.id == format!("{}:{}", p.pid, p.started)
        };
        let raw = scan.raws.iter().find(same).ok_or_else(changed)?;
        let p = &raw.proc;
        let place = home(p, scan);
        let root = place.as_deref();
        let signals = chain::signals(raw, scan, root);
        let by = owner::relay(p, scan, root);
        let (kind, why, _) = owner::verdict(raw, by, &signals, scan, root);
        let Some((top, _)) = signals.first().copied().filter(|_| why.is_none()) else {
            return Err(locked());
        };
        // Its folder became a project, or is none any more: the chain can be longer than what was on the screen.
        let group = root.filter(|_| kind == Kind::Project);
        if e.group != group.map_or("apps".into(), |root| root.to_string_lossy()) {
            return Err(changed());
        }
        let ways = chain::again(raw, scan, root).into_iter();
        let ways = ways.map(|(chain, wait)| Way {
            recipe: Recipe::of(&chain, scan, &e.ports, e.dev, root),
            line: rerun::line(&chain, scan),
            wait: ids(&wait, scan),
            chain,
        });
        let (by, beside) = chain::beside(top, scan, root);
        let by = by.and_then(|pid| scan.procs.get(&pid));
        let all = by.map(|by| {
            let (line, whole) = rerun::line(&[by.pid], scan);
            let dir = by.cwd.as_ref().map(|dir| dir.to_string_lossy().into());
            (line, whole, dir.unwrap_or_default())
        });
        Ok(Row {
            e,
            what: What::Program(raw),
            top: Some(top),
            service: system.kept_on(raw, scan, root),
            stopped: Stopped {
                ways: ways.collect(),
                before: Before {
                    exe: p.exe.clone(),
                    above: chain::above(top, scan, root),
                    over: chain::over(top, scan, root),
                    asked: signals.clone(),
                    ..before
                },
                pids: ids(&raw.pids, scan),
                beside,
                by: by.map(|by| (by.pid, by.started)),
                all: all.unwrap_or_default(),
                root: place,
            },
            warnings: vec![],
        })
    }

    fn pids(&self) -> impl Iterator<Item = u32> + '_ {
        self.stopped.pids.iter().map(|(pid, _)| *pid)
    }

    /// Is it still the same program, and does it still hold every port that the row shows?
    fn holds(&self, last: &Scan) -> bool {
        let What::Program(raw) = self.what else {
            return true;
        };
        let on = |port: &u16| {
            let mut held = self.pids().filter_map(|pid| last.ports.get(&pid));
            held.any(|held| held.contains(port))
        };
        find((raw.proc.pid, raw.proc.started), last).is_some() && self.e.ports.iter().all(on)
    }

    /// Everything to be said before this stop, the most important first. press = the pids of all rows that stop now
    fn warn(&self, press: &[u32], scan: &Scan) -> Vec<Fail> {
        let warn = |code, detail: &str| Fail {
            ask: Yes::Warned,
            ..Fail::new(code, detail)
        };
        let root = self.stopped.root.as_deref();
        let procs = || self.pids().filter_map(|pid| scan.procs.get(&pid));
        let mut all = vec![];
        if let What::Container(Container { rm: true, name, .. }) = self.what {
            all.push(warn("removes", name));
        }
        if let What::Container(Container {
            cluster: Some((code, name)),
            ..
        }) = self.what
        {
            all.push(warn(code, name));
        }
        all.extend(self.service.iter().map(|line| warn("service", line)));
        if procs().any(|p| chain::machine(p, root)) {
            all.push(warn("machine", &self.e.name));
        }
        let Some(top) = self.top else { return all };
        let named = &scan.procs[&top];
        all.extend(chain::shared(top, press, scan, root).map(|shared| Fail {
            ports: shared.ports,
            also: shared.also,
            ..warn("shared", &shared.by)
        }));
        let closes = match self.what {
            // the command ends with its last container, unless it was told to end with the first
            What::Container(_) => named.cmd.iter().any(|word| {
                const FIRST: &[&str] = &[
                    "--abort-on-container-exit",
                    "--abort-on-container-failure",
                    "--exit-code-from",
                ];
                let word = word.to_string_lossy();
                FIRST.contains(&word.split('=').next().unwrap_or_default())
            }),
            What::Program(raw) => {
                let (ports, also) = chain::left(top, &raw.pids, press, scan, root);
                if !ports.is_empty() || !also.is_empty() {
                    let by = warn("shared", &chain::names(named)[0]);
                    all.push(Fail { ports, also, ..by });
                }
                true
            }
        };
        let docker = chain::containers(top, scan).filter(|_| closes);
        all.extend(docker.map(|name| warn("containers", &name)));
        // no Linux has a way to ask an app to quit
        if cfg!(target_os = "linux") && !self.dev() && procs().any(|p| p.app) {
            all.push(warn("unsaved", &self.e.name));
        }
        all
    }

    fn accepts(&self, all: &[Fail], yes: Yes) -> bool {
        all.iter().all(|new| self.accepted(new, yes))
    }

    /// Did the user say yes to this warning, with all that it names?
    fn accepted(&self, new: &Fail, yes: Yes) -> bool {
        let mut seen = self
            .e
            .fail
            .iter()
            .flat_map(|f| [f].into_iter().chain(&f.more));
        yes != Yes::No
            && seen.any(|old| {
                old.code == new.code
                    && new.ports.iter().all(|port| old.ports.contains(port))
                    && new.also.iter().all(|name| old.also.contains(name))
            })
    }

    fn dev(&self) -> bool {
        self.e.dev && !self.e.db
    }

    /// It has to be forced. Carries the warnings that were accepted, so they are not asked again.
    fn ask(&self, code: &'static str) -> Fail {
        Fail {
            ask: Yes::Force,
            more: self.warnings.clone(),
            ..Fail::new(code, "")
        }
    }

    fn end(&self, yes: Yes, scan: &Scan, press: &Arc<Press>) -> Result<(), Fail> {
        let root = self.stopped.root.as_deref();
        if let Some(top) = self.top {
            let pids: Vec<u32> = self.pids().collect();
            rerun::cut(&chain::cuts(top, &pids, scan, root));
        }
        match self.what {
            What::Container(c) => self.end_container(c, yes)?,
            What::Program(raw) => self.end_program(raw, yes, scan, press)?,
        }
        settle(&self.e.ports);
        Ok(())
    }

    /// Never a signal to a process: the one that holds the port is Docker itself.
    fn end_container(&self, c: &Container, yes: Yes) -> Result<(), Fail> {
        // `docker stop` forces after its own time, which a database may not survive
        if !self.e.db {
            return docker::stop(c, None).map(|_| ());
        }
        if yes == Yes::Force {
            return docker::kill(c);
        }
        match docker::stop(c, Some(ASKED))? {
            true => Ok(()),
            false => Err(self.ask("slow")),
        }
    }

    fn end_program(
        &self,
        raw: &Raw,
        yes: Yes,
        scan: &Scan,
        press: &Arc<Press>,
    ) -> Result<(), Fail> {
        let (dev, root) = (self.dev(), self.stopped.root.as_deref());
        let procs = |ids: &[Id]| -> Vec<&Proc> {
            let procs = ids.iter().filter_map(|id| find(*id, scan));
            procs.filter(|p| !chain::foreign(p)).collect()
        };
        let signals = chain::signals(raw, scan, root);
        let mut force = match (dev, yes) {
            (true, _) => chain::forced(raw, scan, root),
            (false, Yes::Force) => signals.clone(),
            (false, _) => vec![],
        };
        let ports = &self.e.ports;
        let held = |(pid, _): &&Id| {
            let on = scan.ports.get(pid);
            on.is_some_and(|on| on.iter().any(|port| ports.contains(port)))
        };
        let servers: Vec<Id> = force.iter().filter(held).copied().collect();
        if yes == Yes::Force {
            // a child with the same port does not always go down with its parent
            let rest = self.stopped.pids.iter().filter(|id| !force.contains(id));
            force.extend(rest.copied().collect::<Vec<_>>());
        }
        // all of the row that could still be listening
        let mut row = chain::family(signals[0].0, &raw.pids, scan, root);
        row.extend(signals.iter().chain(&self.stopped.pids));
        // The runner of another row of this press closed it already. The helpers of a dev server can still be there.
        if !dev && holding(&row, ports).is_empty() {
            return Ok(());
        }
        let mut force = Force {
            all: procs(&force).into_iter().cloned().collect(),
            ports: servers
                .iter()
                .flat_map(|(pid, _)| scan.ports[pid].iter().copied())
                .collect(),
            servers,
            root: self.stopped.root.clone(),
            press: press.clone(),
        };
        if dev {
            // a worker that was opened since: when its parent is gone nobody can tell whose it is
            force.grow(&press.last);
            row.extend(force.ids());
        }
        // Windows has no way to ask a program without a window
        let at_once = yes == Yes::Force || cfg!(windows) && dev;
        if !at_once {
            let mut asked = procs(&signals);
            asked.extend(
                force
                    .all
                    .iter()
                    .filter(|p| find((p.pid, p.started), scan).is_none()),
            );
            let refused: Vec<_> = asked.iter().filter_map(|p| ask(p, dev).err()).collect();
            if refused.len() == asked.len() && !holding(&row, ports).is_empty() {
                return Err(match refused.first() {
                    Some(&"force") => self.ask("force"),
                    _ => Fail::new("denied", ""),
                });
            }
            if wait(&row, ports, if dev { DEV } else { ASKED }).is_empty() {
                if dev {
                    force.at(press.from + DEV);
                }
                return Ok(());
            }
            if !dev {
                return Err(self.ask("slow"));
            }
        } else if cfg!(unix) {
            // a job that had to be named is asked only
            let jobs = signals.iter().filter(|id| !force.ids().contains(id));
            let jobs = jobs.copied();
            for p in procs(&jobs.collect::<Vec<_>>()) {
                let _ = rerun::send(p, false);
            }
        }
        if !at_once {
            force.look();
        }
        let refused = force.send();
        if !wait(&force.ids(), ports, FORCED).is_empty() {
            let code = refused.unwrap_or("still_there");
            return Err(Fail::new(code, ""));
        }
        if holding(&row, ports).is_empty() {
            return Ok(());
        }
        // only a job that took over the socket is left, and it may still be working
        Err(self.ask("slow"))
    }
}

/// Which of them still listen on one of these ports. When nobody can say, all of them.
fn holding(who: &[Id], ports: &[u16]) -> Vec<Id> {
    let Ok(held) = scan::held() else {
        return who.to_vec();
    };
    let on = |pid: u32| ports.iter().any(|port| held.contains(&(pid, *port)));
    let left = who
        .iter()
        .filter(|(pid, at)| on(*pid) && scan::alive(*pid, *at));
    left.copied().collect()
}

/// Which of them still listen after this time. Comes back as soon as it is nobody.
fn wait(who: &[Id], ports: &[u16], time: Duration) -> Vec<Id> {
    let from = Instant::now();
    let end = from + time;
    loop {
        let left = holding(who, ports);
        if left.is_empty() || Instant::now() >= end {
            return left;
        }
        rest(from, end);
    }
}

/// Until the next look. Most programs end within the first second, and many that do not would keep the computer busy.
fn rest(from: Instant, end: Instant) {
    let tick = if from.elapsed() < Duration::from_secs(1) {
        TICK
    } else {
        5 * TICK
    };
    std::thread::sleep(tick.min(end.saturating_duration_since(Instant::now())));
}

/// Waits until no port has a listener that nobody owns: Linux takes the files from a program that ends a moment before it closes them. Not for long, because it can also be a program of another user.
fn settle(ports: &[u16]) {
    let end = Instant::now() + SETTLE;
    let closing = || {
        let (taken, held) = (scan::taken()?, scan::held()?);
        let owned = |port| held.iter().any(|(_, on)| on == port);
        Ok::<_, Fail>(
            ports
                .iter()
                .any(|port| taken.contains(port) && !owned(port)),
        )
    };
    while closing().unwrap_or(true) && Instant::now() < end {
        std::thread::sleep(TICK / 10);
    }
}

/// What all rows of one press share.
struct Press {
    /// When the signals began.
    from: Instant,
    /// Everything that ran at the first look.
    before: HashSet<Id>,
    /// The look right before the first signal.
    last: Scan,
    /// The one right before the forced signals.
    later: OnceLock<Option<Scan>>,
}

/// What may be forced of one row, top first.
struct Force {
    all: Vec<Proc>,
    /// Those of it that held a port of the row, and all that they held.
    servers: Vec<Id>,
    ports: Vec<u16>,
    root: Option<PathBuf>,
    press: Arc<Press>,
}

impl Force {
    fn ids(&self) -> Vec<Id> {
        self.all.iter().map(|p| (p.pid, p.started)).collect()
    }

    fn runs(&self) -> bool {
        self.all.iter().any(|p| scan::alive(p.pid, p.started))
    }

    /// Forces all of it. The error is the code of a `Fail`.
    fn send(&self) -> Option<&'static str> {
        let refused = self.all.iter().filter_map(|p| rerun::send(p, true).err());
        refused.collect::<Vec<_>>().first().copied()
    }

    /// The same at this time, unless nothing is left by then.
    fn at(mut self, end: Instant) {
        std::thread::spawn(move || {
            let from = Instant::now();
            while Instant::now() < end {
                if !self.runs() {
                    return;
                }
                rest(from, end);
            }
            self.look();
            self.send();
        });
    }

    /// When the time to close is over: what was opened in the meantime?
    fn look(&mut self) {
        let press = self.press.clone();
        if let (true, Some(now)) = (self.runs(), press.later.get_or_init(|| scan().ok())) {
            self.grow(now);
        }
    }

    /// Adds what was opened after the first look, and only what is known to belong to the server: a job that nobody named would lose its work, a server that stays has a row and can be stopped.
    fn grow(&mut self, now: &Scan) {
        let mut found = vec![];
        for p in self.ids().iter().filter_map(|id| find(*id, now)) {
            self.below(p.pid, now, &mut found);
        }
        self.all.extend(found.into_iter().cloned());
    }

    /// The server again, a worker of what is forced, or a helper. What is none of these stays, with all below it.
    fn below<'a>(&self, pid: u32, now: &'a Scan, found: &mut Vec<&'a Proc>) {
        let root = self.root.as_deref();
        for k in self.opened(pid, now) {
            let fits = self.server(k)
                || !self.other(k, now)
                    && (chain::helper(k.pid, now, root)
                        || if self.opens(k) {
                            self.leads(k, now)
                        } else {
                            chain::piece(k.pid, pid, now, root)
                        });
            if fits {
                found.push(k);
                self.below(k.pid, now, found);
            }
        }
    }

    /// The new ones that this one opened, without tools, databases and what is of someone else.
    fn opened<'a>(&self, pid: u32, now: &'a Scan) -> Vec<&'a Proc> {
        let kids = now.kids(pid).iter().filter_map(|k| now.procs.get(k));
        let new = kids.filter(|k| {
            let id = (k.pid, k.started);
            let old = self.press.before.contains(&id) || self.ids().contains(&id);
            !old && !chain::foreign(k) && !chain::barrier(k, self.root.as_deref())
        });
        new.collect()
    }

    /// The same command as one that held a port. Not that of a helper: a job can use the same.
    fn server(&self, p: &Proc) -> bool {
        let old = self.all.iter();
        let mut old = old.filter(|old| self.servers.contains(&(old.pid, old.started)));
        old.any(|old| old.exe == p.exe && old.cmd == p.cmd)
    }

    /// Is there a port in this branch that the server did not have? Then it is a row of its own. The server itself can come back on another one.
    fn other(&self, p: &Proc, now: &Scan) -> bool {
        let mut holders = now
            .holders(p.pid)
            .filter(|pid| !self.server(&now.procs[pid]));
        holders.any(|pid| {
            now.ports[&pid]
                .iter()
                .any(|port| !self.ports.contains(port))
        })
    }

    /// A shell or a runner, which is only as good as what it opens.
    fn opens(&self, p: &Proc) -> bool {
        chain::passes(p) || chain::runner(p, self.root.as_deref())
    }

    fn leads(&self, p: &Proc, now: &Scan) -> bool {
        let mut kids = self.opened(p.pid, now).into_iter();
        kids.any(|k| self.server(k) || self.opens(k) && self.leads(k, now))
    }
}

/// The error is the code of a `Fail`.
fn ask(p: &Proc, _dev: bool) -> Result<(), &'static str> {
    // Like its own Quit, which asks to save. SIGTERM would end it at once.
    #[cfg(target_os = "macos")]
    if p.app && !_dev {
        use objc2_app_kit::NSRunningApplication;
        // None = a program that is only packed in an app
        if let Some(app) =
            NSRunningApplication::runningApplicationWithProcessIdentifier(p.pid as i32)
        {
            let same = scan::started(p.pid) == Some(p.started);
            return if !same || app.terminate() {
                Ok(())
            } else {
                Err("force")
            };
        }
    }
    rerun::send(p, false)
}

fn system(p: &Proc) -> bool {
    ["launchd", "systemd"].contains(&chain::kind(p))
}

/// What launchd or systemd says during one press.
#[derive(Default)]
struct System {
    /// It did not answer once. With many rows the user would wait for each of them.
    #[cfg(unix)]
    late: Cell<bool>,
    #[cfg(target_os = "macos")]
    list: OnceCell<Option<String>>,
}

impl System {
    /// The command that stops it for good, when the system would open it again: of the program itself, of its parent (mysqld_safe), or of the top of its chain (npm run dev).
    fn kept_on(&self, raw: &Raw, scan: &Scan, root: Option<&std::path::Path>) -> Option<String> {
        let p = &raw.proc;
        let top = chain::chain(p.pid, &raw.pids, scan, root)[0];
        let parent = scan.parent(p).map(|a| a.pid);
        let all: BTreeSet<u32> = [Some(p.pid), parent, Some(top)]
            .into_iter()
            .flatten()
            .collect();
        let mut all = all.iter().filter_map(|pid| scan.procs.get(pid));
        all.find_map(|p| self.service(p, scan))
    }

    fn service(&self, p: &Proc, scan: &Scan) -> Option<String> {
        scan.parent(p).filter(|a| system(a))?;
        #[cfg(target_os = "macos")]
        {
            let ask = |args: &[&str]| self.ask("/bin/launchctl", args);
            let list = self.list.get_or_init(|| ask(&["list"]));
            let line = label(list.as_ref()?, p.pid)?;
            // Homebrew keeps all of its services running
            let Some(target) = line.strip_prefix("launchctl bootout ") else {
                return Some(line);
            };
            kept(&ask(&["print", target])?).then_some(line)
        }
        #[cfg(target_os = "linux")]
        {
            let line = unit(&std::fs::read_to_string(format!("/proc/{}/cgroup", p.pid)).ok()?)?;
            let (stop, name) = line.rsplit_once(' ')?;
            let mut args = vec!["show", "-p", "Restart", "-p", "MainPID", name];
            if stop.contains("--user") {
                args.insert(0, "--user");
            }
            // a name such as app-my\x2dshop.service
            let line = format!("{stop} {}", rerun::quoted(name));
            restarts(&self.ask("systemctl", &args)?, &[p.pid]).then_some(line)
        }
        #[cfg(windows)]
        None
    }

    #[cfg(unix)]
    fn ask(&self, program: &str, args: &[&str]) -> Option<String> {
        if self.late.get() {
            return None;
        }
        let answer = scan::run(program.as_ref(), args, Duration::from_secs(2));
        self.late.set(matches!(answer, Err(Miss::Late)));
        answer.ok()
    }
}

/// From `launchctl list`: how to stop the service with this pid. None = it is none, or an app that the user opened.
#[cfg(any(test, target_os = "macos"))]
fn label(list: &str, pid: u32) -> Option<String> {
    let rows = list.lines().map(|l| l.split('\t').collect::<Vec<_>>());
    let mut rows = rows.filter(|r| r.len() == 3 && r[0].parse() == Ok(pid));
    let label = rows.next()?[2];
    if label.starts_with("application.") {
        return None;
    }
    #[cfg(unix)]
    let user = unsafe { libc::getuid() };
    #[cfg(windows)]
    let user = 0;
    Some(match label.strip_prefix("homebrew.mxcl.") {
        Some(name) => format!("brew services stop {name}"),
        None => format!("launchctl bootout gui/{user}/{label}"),
    })
}

/// From `launchctl print`: is it opened again when it ends?
#[cfg(any(test, target_os = "macos"))]
fn kept(print: &str) -> bool {
    let mut lines = print.lines().map(str::trim);
    lines.any(|l| l.starts_with("properties = ") && l.contains("keepalive"))
}

/// From /proc/<pid>/cgroup: how to stop the service that it is in.
#[cfg(any(test, target_os = "linux"))]
fn unit(cgroup: &str) -> Option<String> {
    cgroup.lines().find_map(|line| {
        let mut parts = line.rsplit('/');
        let last = parts.find(|x| x.ends_with(".service") || x.ends_with(".scope"))?;
        let name = Some(last).filter(|x| x.ends_with(".service"))?;
        Some(if line.contains("/user@") {
            format!("systemctl --user stop {name}")
        } else {
            format!("sudo systemctl stop {name}")
        })
    })
}

/// From `systemctl show`: is it opened again, and is one of these its main process? Some desktops open every app as a service.
#[cfg(any(test, target_os = "linux"))]
fn restarts(show: &str, pids: &[u32]) -> bool {
    let value = |key: &str| {
        let mut lines = show.lines();
        lines.find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
    };
    let main = value("MainPID").and_then(|pid| pid.parse().ok());
    value("Restart").is_some_and(|v| v != "no") && main.is_some_and(|pid| pids.contains(&pid))
}

fn above<'a>(p: &'a Proc, scan: &'a Scan) -> impl Iterator<Item = &'a Proc> {
    std::iter::successors(scan.parent(p), |p| scan.parent(p))
}

/// Who holds a port of a stopped row now, when that is the work of what had opened the row.
pub fn back(b: &Before) -> Option<(u32, u64)> {
    came_back(b, &scan().ok()?)
}

/// The same for a look that is there already: one is enough for all rows that were just stopped.
pub fn came_back(b: &Before, scan: &Scan) -> Option<(u32, u64)> {
    let opener = b.opener(scan).parent;
    let parent = |p: &Proc| {
        let mut above = above(p, scan);
        // nearly everything is below launchd or systemd
        above.any(|a| opener == Some((a.pid, a.started)) && !system(a))
    };
    // the same program, opened by the system: directly, or by a script of its own such as mysqld_safe
    let service = |p: &Proc| {
        let typed = |a: &&Proc| {
            let shell = SHELLS.contains(&chain::kind(a));
            shell && chain::runs(a).is_none_or(str::is_empty) || chain::runner(a, None)
        };
        let first = above(p, scan).find(|a| system(a) || typed(a));
        b.exe.is_some() && p.exe == b.exe && first.is_some_and(system)
    };
    let new = |raw: &&Raw| {
        raw.ports.iter().any(|port| b.ports.contains(port))
            && !ids(&raw.pids, scan).iter().any(|id| b.holders.contains(id))
    };
    // such as a watcher that does not hear SIGTERM, for the 3 seconds that it has
    let ours = |p: &Proc| above(p, scan).any(|a| b.asked.contains(&(a.pid, a.started)));
    let mut rows = scan.raws.iter().filter(new).map(|raw| &raw.proc);
    let found = rows.find(|p| !ours(p) && (parent(p) || service(p)))?;
    Some((found.pid, found.started))
}

/// Stops what opens the program again, and `now`, the one that `back()` gave. Nothing else gets a signal.
pub fn stop_keeper(b: &Before, now: (u32, u64)) -> Result<(), Fail> {
    let first = scan()?;
    let opener = b.opener(&first);
    let keeper = opener.parent.filter(|_| opener.stoppable);
    let keeper = keeper.ok_or_else(locked)?;
    if b.holders.iter().any(|id| [keeper, now].contains(id)) {
        return Err(locked());
    }
    let both = [keeper, now].map(|id| find(id, &first));
    let [Some(parent), Some(p)] = both else {
        return Err(changed());
    };
    let root = home(p, &first);
    let root = root.as_deref();
    if [parent, p]
        .iter()
        .any(|p| owner::relay(p, &first, root).is_some() || chain::foreign(p))
    {
        return Err(locked());
    }
    // it can have opened something else by now
    let mut way = std::iter::successors(Some(p), |p| first.parent(p));
    let top = way.find(|p| first.parent(p).is_some_and(|a| a.pid == parent.pid));
    let same = top.is_some_and(|top| chain::above(top.pid, &first, root).stoppable);
    if !same || holding(&[now], &b.ports).is_empty() {
        return Err(changed());
    }
    // The button has its name on it, and Windows cannot ask.
    let sent = [parent, p].map(|p| rerun::send(p, cfg!(windows)));
    if sent.iter().all(Result::is_err) {
        return Err(Fail::new("denied", ""));
    }
    let (mut row, from) = (vec![now], Instant::now());
    let end = from + ASKED;
    loop {
        // as long as it runs it can open one more
        let mut ended = false;
        if let Ok(scan) = scan() {
            let under = find(keeper, &scan).map(|p| scan.under(p.pid));
            ended = under.is_none();
            row.extend(ids(under.unwrap_or_default(), &scan));
        }
        if ended && holding(&row, &b.ports).is_empty() {
            settle(&b.ports);
            return Ok(());
        }
        if Instant::now() >= end {
            let code = if cfg!(windows) { "still_there" } else { "slow" };
            return Err(Fail::new(code, ""));
        }
        rest(from, end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::path::Path;

    /// Added to every pid, so that none of them is the pid of this test.
    const UP: u32 = 1 << 30;

    fn proc(pid: u32, parent: u32, cmd: &str, cwd: &Path) -> Proc {
        let cmd: Vec<&str> = cmd.split(' ').collect();
        Proc {
            pid: pid + UP,
            parent: Some(parent + UP),
            started: 100,
            name: cmd[0].into(),
            exe: Some(Path::new("/x/bin").join(cmd[0])),
            cmd: cmd.iter().map(Into::into).collect(),
            whole: true,
            cwd: Some(cwd.into()),
            env: vec!["A=1".into()],
            mem: 0,
            same_user: true,
            session: None,
            boxed: false,
            app: false,
            memo: Default::default(),
        }
    }

    fn look(procs: Vec<(Proc, &[u16])>) -> Scan {
        let held = procs.iter().filter(|(_, ports)| !ports.is_empty());
        chain::join(chain::raws(Scan {
            raws: vec![],
            ports: held.map(|(p, on)| (p.pid, on.to_vec())).collect(),
            taken: BTreeSet::new(),
            names: HashMap::new(),
            procs: procs.into_iter().map(|(p, _)| (p.pid, p)).collect(),
            cut: HashSet::new(),
            mine: HashMap::new(),
            tree: Default::default(),
        }))
    }

    /// The row on the screen of the program with this port.
    fn shown(scan: &Scan, port: u16) -> Entry {
        let rows = owner::entries(scan, &docker::Docker::Missing, &Default::default(), 0);
        let row = rows.into_iter().find(|e| e.ports.contains(&port));
        row.expect("no row")
    }

    fn container() -> Container {
        Container {
            id: "0a1b2c3d4e5f".into(),
            name: "shop-db".into(),
            image: "redis:8".into(),
            project: None,
            dir: None,
            cluster: None,
            cmd: vec![],
            ports: vec![6379],
            started: 100,
            rm: true,
            // nothing is sent to a container that this would force
            signal: "SIGKILL".into(),
            // refused before any docker runs
            host: String::new(),
        }
    }

    /// A press before which these ran.
    fn press(before: &[Proc]) -> Arc<Press> {
        Arc::new(Press {
            from: Instant::now(),
            before: before.iter().map(|p| (p.pid, p.started)).collect(),
            last: look(vec![]),
            later: OnceLock::new(),
        })
    }

    fn code(row: Result<Row, Fail>) -> &'static str {
        row.map_or_else(|fail| fail.code, |_| "ready")
    }

    #[test]
    fn a_folder_that_became_a_project_is_another_row() {
        let temp = tempfile::Builder::new().prefix("heldby").tempdir().unwrap();
        // as a program that runs there has it
        let at = PathBuf::from(chain::real(&temp.path().to_string_lossy()).unwrap());
        let node = proc(1, 0, "node server.js", &at);
        let scan = look(vec![(node, &[3000])]);
        let e = shown(&scan, 3000);
        assert_eq!(
            (
                &*e.group,
                code(Row::of(&e, None, &scan, &System::default()))
            ),
            ("apps", "ready")
        );
        std::fs::write(at.join("package.json"), "").unwrap();
        assert_eq!(
            code(Row::of(&e, None, &scan, &System::default())),
            "changed"
        );
        let e = shown(&scan, 3000);
        assert_ne!(e.group, "apps");
        assert_eq!(code(Row::of(&e, None, &scan, &System::default())), "ready");
    }

    #[test]
    fn what_only_the_new_look_knows() {
        let at = Path::new("/heldby-none");
        let row = |p: Proc| {
            let id = format!("{}:{}", p.pid, p.started);
            let scan = look(vec![(p, &[3000])]);
            let locked = None;
            let e = Entry {
                id,
                locked,
                ..shown(&scan, 3000)
            };
            code(Row::of(&e, None, &scan, &System::default()))
        };
        let node = || proc(1, 0, "node server.js", at);
        assert_eq!(row(node()), "ready");
        assert_eq!(row(proc(1, 0, "com.docker.backend", at)), "locked");
        assert_eq!(row(proc(1, 0, "limactl", at)), "locked");
        assert_eq!(
            row(Proc {
                same_user: false,
                ..node()
            }),
            "locked"
        );
        assert_eq!(
            row(Proc {
                pid: std::process::id(),
                ..node()
            }),
            "locked"
        );
        // two that nobody could date are not the same one
        assert_eq!(
            row(Proc {
                started: 0,
                ..node()
            }),
            "changed"
        );
    }

    #[test]
    fn what_a_container_takes_with_it() {
        let at = Path::new("/heldby-none");
        let c = container();
        let up = "docker run --name shop-db --exit-code-from=web redis:8";
        let node = || (proc(1, 0, "node server.js", at), &[3000][..]);
        for (docker, want) in [
            (false, &["removes"][..]),
            (true, &["removes", "containers"]),
        ] {
            let opener = docker.then(|| (proc(2, 0, up, at), &[][..]));
            let scan = look([node()].into_iter().chain(opener).collect());
            let e = Entry {
                id: format!("docker:{}", c.id),
                group: "compose:shop".into(),
                db: true,
                ..shown(&scan, 3000)
            };
            let mut row = Row::of(&e, Some(&c), &scan, &System::default())
                .ok()
                .unwrap();
            assert_eq!(
                row.stopped.ways[0].line,
                ("docker start shop-db".into(), true)
            );
            row.warnings = row.warn(&[], &scan);
            let codes: Vec<_> = row.warnings.iter().map(|w| w.code).collect();
            assert_eq!(codes, want);
            // a database is asked, and what was accepted is remembered
            for yes in [Yes::No, Yes::Warned] {
                let fail = row.end(yes, &scan, &press(&[])).unwrap_err();
                assert_eq!((fail.code, fail.ask), ("slow", Yes::Force));
                assert_eq!(fail.more, row.warnings);
            }
            assert_eq!(
                row.end(Yes::Force, &scan, &press(&[])).unwrap_err().code,
                "docker_failed"
            );
            // the container of another row, or one that is gone
            let other = Container {
                id: "f0".into(),
                ..c.clone()
            };
            for c in [Some(&other), None] {
                assert_eq!(code(Row::of(&e, c, &scan, &System::default())), "changed");
            }
        }
    }

    #[test]
    fn a_cluster_is_warned_of() {
        let scan = look(vec![(
            proc(1, 0, "node server.js", Path::new("/heldby-none")),
            &[3000],
        )]);
        for code in ["cluster", "minikube"] {
            let c = Container {
                rm: false,
                cluster: Some((code, "try".into())),
                ..container()
            };
            let e = Entry {
                id: format!("docker:{}", c.id),
                ..shown(&scan, 3000)
            };
            let row = Row::of(&e, Some(&c), &scan, &System::default())
                .ok()
                .unwrap();
            let all = row.warn(&[], &scan);
            assert_eq!((all.len(), all[0].code, &*all[0].detail), (1, code, "try"));
            assert_eq!(all[0].ask, Yes::Warned);
        }
    }

    #[test]
    fn only_what_was_shown_is_accepted() {
        let scan = look(vec![(
            proc(1, 0, "node server.js", Path::new("/heldby-none")),
            &[3000],
        )]);
        let warn = |code, ports: &[u16], also: &[&str]| Fail {
            ports: ports.to_vec(),
            also: also.iter().map(|name| name.to_string()).collect(),
            ..Fail::new(code, "")
        };
        let accepted = |fail: Option<Fail>, new: &Fail, yes| {
            let e = Entry {
                fail,
                ..shown(&scan, 3000)
            };
            Row::of(&e, None, &scan, &System::default())
                .ok()
                .unwrap()
                .accepted(new, yes)
        };
        let new = warn("shared", &[4000], &["worker"]);
        // `slow` carries what was accepted before it
        let slow = Fail {
            more: vec![warn("service", &[], &[]), new.clone()],
            ..warn("slow", &[], &[])
        };
        for seen in [
            new.clone(),
            slow,
            warn("shared", &[4000, 5000], &["worker", "x"]),
        ] {
            assert!(!accepted(Some(seen.clone()), &new, Yes::No));
            assert!(accepted(Some(seen.clone()), &new, Yes::Warned));
            assert!(accepted(Some(seen), &new, Yes::Force));
        }
        let others = [
            None,
            Some(warn("shared", &[], &["worker"])),
            Some(warn("shared", &[4000], &["x"])),
            Some(warn("containers", &[4000], &["worker"])),
        ];
        for seen in others {
            assert!(!accepted(seen.clone(), &new, Yes::Warned));
            assert!(!accepted(seen, &new, Yes::Force));
        }
    }

    #[test]
    fn a_helper_that_runs_is_not_opened_twice() {
        let at = Path::new("/heldby-none");
        let way = |chain: &[u32], wait: &[Id]| Way {
            chain: chain.to_vec(),
            recipe: None,
            line: Default::default(),
            wait: wait.to_vec(),
        };
        let css = proc(3, 0, "tailwindcss", at);
        let mut e = look(vec![(proc(1, 0, "node server.js", at), &[3000])]);
        let shop = shown(&e, 3000);
        let mut stopped = Row::of(&shop, None, &e, &System::default())
            .ok()
            .unwrap()
            .stopped;
        assert!(stopped.ways[0].recipe.is_some());
        stopped.ways = vec![way(&[1, 2], &[(css.pid, 100)]), way(&[2], &[])];
        assert_eq!(stopped.way(&e).chain, [1, 2]);
        e = look(vec![(css.clone(), &[])]);
        assert_eq!(stopped.way(&e).chain, [2]);
        // another program got its pid
        e = look(vec![(
            Proc {
                started: 101,
                ..css
            },
            &[],
        )]);
        assert_eq!(stopped.way(&e).chain, [1, 2]);
    }

    #[test]
    fn what_a_watcher_opened_again_is_forced() {
        let at = Path::new("/heldby-none");
        let web = "node server.mjs 3000";
        let service = "node node_modules/.bin/esbuild --service=0.25.0 --ping";
        let nodemon = proc(1, 0, "node node_modules/.bin/nodemon", at);
        let train = proc(3, 1, "node train.mjs", at);
        // what is added when `first`, which had opened web with its helper, still runs beside these
        let grown = |first: &Proc, all: &[(Proc, &'static [u16])]| {
            let old = [first.clone(), proc(2, 1, web, at), proc(9, 2, service, at)];
            let mut force = Force {
                all: old.to_vec(),
                servers: vec![(old[1].pid, 100)],
                ports: vec![3000],
                root: Some(at.into()),
                press: press(&[&old[..], std::slice::from_ref(&train)].concat()),
            };
            let now = [&[(first.clone(), &[][..])], all].concat();
            // a second look adds nothing twice
            force.grow(&look(now.clone()));
            force.grow(&look(now));
            let added = force.all[3..].iter().map(|p| p.pid - UP);
            added.collect::<Vec<_>>()
        };
        let new = |pid: u32, parent: u32, cmd: &str| {
            let new = proc(pid, parent, cmd, at);
            Proc {
                started: 200,
                ..new
            }
        };
        let (on, none): (&[u16], &[u16]) = (&[3000], &[]);
        // the server with its helper, but no job, no database, and nothing of a job that was spared
        let all = [
            (new(4, 1, web), on),
            (new(5, 4, service), none),
            (new(6, 4, "node import.mjs"), none),
            (new(7, 4, "mongod"), on),
            (train.clone(), none),
            (new(8, 3, web), on),
            (new(11, 3, service), none),
            (new(10, 1, "mongod"), on),
            (new(12, 4, "docker run redis:8"), none),
        ];
        assert_eq!(grown(&nodemon, &all), [4, 5]);
        // before it listens, and through what only opens it
        assert_eq!(grown(&nodemon, &[(new(4, 1, web), none)]), [4]);
        let npm = [
            (new(4, 1, "npm run serve"), none),
            (new(5, 4, "sh -c x"), none),
            (new(6, 5, web), on),
            (new(7, 5, "node import.mjs"), none),
        ];
        assert_eq!(grown(&nodemon, &npm), [4, 5, 6]);
        // a shell or a runner that opened something else
        let seed = [
            (new(4, 1, "sh -c x"), none),
            (new(5, 4, "npm run seed"), none),
            (new(6, 5, "node seed.mjs"), none),
        ];
        assert_eq!(grown(&nodemon, &seed), [0; 0]);
        // also next to a helper that the server had too
        let both = [
            (new(4, 1, "sh -c x"), none),
            (new(5, 4, service), none),
            (new(6, 4, "node import.mjs"), none),
        ];
        assert_eq!(grown(&nodemon, &both), [0; 0]);
        // the user opened it by hand
        let hand = [(proc(20, 0, "zsh", at), none), (new(4, 20, web), on)];
        assert_eq!(grown(&nodemon, &hand), [0; 0]);
        // the watcher ended, and its pid is a shell now
        let shell = Proc {
            started: 150,
            ..proc(1, 0, "zsh", at)
        };
        let mut force = Force {
            all: vec![nodemon.clone(), proc(2, 1, web, at)],
            servers: vec![(UP + 2, 100)],
            ports: vec![3000],
            root: Some(at.into()),
            press: press(std::slice::from_ref(&nodemon)),
        };
        force.grow(&look(vec![(shell, &[]), (new(4, 1, web), on)]));
        assert_eq!(force.all.len(), 2);
        // a new worker of a server that loads itself again, with the socket
        let uvicorn = proc(1, 0, "python -m uvicorn main:app --reload", at);
        let worker = new(4, 1, "python -c spawn_main()");
        assert_eq!(grown(&uvicorn, &[(worker, on)]), [4]);

        // A program with a port of its own has a row of its own, and so has what it opened.
        let server = proc(1, 0, "python server.py", at);
        let other: &[u16] = &[4000];
        let found = [
            grown(
                &server,
                &[(new(4, 1, "node node_modules/mailhog/index.js"), other)],
            ),
            grown(&server, &[(new(4, 1, "python -c serve()"), other)]),
            grown(
                &server,
                &[
                    (new(4, 1, "node node_modules/x/index.js"), none),
                    (new(5, 4, "node api.mjs"), other),
                ],
            ),
            // the server itself can come back on another one
            grown(&nodemon, &[(new(4, 1, web), other)]),
            grown(
                &nodemon,
                &[(new(4, 1, "sh -c x"), none), (new(5, 4, web), other)],
            ),
        ];
        assert_eq!(found, [vec![], vec![], vec![], vec![4], vec![4, 5]]);

        // A job that nobody named, with the same helper that the server has: below a server that is slow to close,
        let vite = proc(1, 0, "node node_modules/.bin/vite", at);
        let job = |parent: u32| {
            let work = new(6, parent, "node import.mjs");
            [(work, none), (new(7, 6, service), none)]
        };
        // below a server that is back,
        let back = [&[(new(4, 1, web), on)], &job(4)[..]].concat();
        // and one that took over the socket, while the server closed its own
        let train = [(new(6, 1, "python train.py"), on)];
        let found = [
            grown(&vite, &job(1)),
            grown(&nodemon, &back),
            grown(&server, &train),
        ];
        assert_eq!(found, [vec![], vec![4], vec![]]);
    }

    #[cfg(unix)]
    #[test]
    fn a_system_that_hangs_is_asked_once() {
        let (system, from) = (System::default(), Instant::now());
        assert_eq!(system.ask("/bin/echo", &["a"]).as_deref(), Some("a\n"));
        assert_eq!(system.ask("/usr/bin/false", &[]), None);
        for _ in 0..5 {
            assert_eq!(system.ask("/bin/sleep", &["9"]), None);
        }
        let took = from.elapsed().as_secs_f64();
        assert!((2.0..4.0).contains(&took), "{took}");
        // it was not asked at all
        assert_eq!(system.ask("/bin/echo", &["a"]), None);
    }

    #[test]
    fn what_the_system_opened_again() {
        let at = Path::new("/heldby-none");
        let before = Before {
            ports: vec![3306],
            exe: Some("/x/bin/mysqld".into()),
            above: Above {
                parent: Some((UP + 2, 100)),
                name: "mysqld_safe".into(),
                stoppable: false,
            },
            holders: vec![(UP + 3, 100)],
            asked: vec![],
            over: vec![],
        };
        let back = |above: &str, new: &str, started: u64| {
            let system = Proc {
                started: 1,
                ..proc(1, 0, "launchd", Path::new("/"))
            };
            let new = Proc {
                started,
                ..proc(3, 5, new, at)
            };
            let all = vec![
                (system, &[][..]),
                (proc(5, 1, above, at), &[]),
                (new, &[3306]),
            ];
            came_back(&before, &look(all)).is_some()
        };
        assert!(back("sh /x/bin/mysqld_safe", "mysqld", 200));
        // the one from before, another program, or a person who typed it
        assert!(!back("sh /x/bin/mysqld_safe", "mysqld", 100));
        assert!(!back("sh /x/bin/mysqld_safe", "node", 200));
        for above in ["zsh", "sh -c mysqld", "npm run db"] {
            assert!(!back(above, "mysqld", 200), "{above}");
        }
        // everything is below launchd, so that says nothing
        let parent = Some((UP + 1, 1));
        let above = Above {
            parent,
            ..before.above.clone()
        };
        let before = Before {
            above,
            ..before.clone()
        };
        let system = Proc {
            started: 1,
            ..proc(1, 0, "launchd", Path::new("/"))
        };
        for (new, found) in [("node server.js", false), ("mysqld", true)] {
            let new = Proc {
                started: 200,
                ..proc(3, 1, new, at)
            };
            let scan = look(vec![(system.clone(), &[]), (new, &[3306])]);
            assert_eq!(came_back(&before, &scan).is_some(), found);
        }
    }

    #[test]
    fn a_shell_that_opens_it_again_itself_is_named() {
        let at = Path::new("/heldby-none");
        let run = || (proc(1, 0, "python run.py", at), &[][..]);
        let old = look(vec![
            run(),
            (proc(2, 1, "sh -c x", at), &[]),
            (proc(3, 2, "node server.js", at), &[3000]),
        ]);
        let before = Before {
            ports: vec![3000],
            exe: None,
            above: chain::above(UP + 3, &old, Some(at)),
            over: chain::over(UP + 3, &old, Some(at)),
            holders: ids(&[UP + 3], &old),
            asked: vec![],
        };
        // a loop in the shell, or a new shell of run.py: only then would its button stop it for good
        for (shell, name, stoppable) in [(2, "sh", false), (4, "run", true)] {
            let now = look(vec![
                run(),
                (proc(shell, 1, "sh -c x", at), &[]),
                (proc(5, shell, "node server.js", at), &[3000]),
            ]);
            assert_eq!(came_back(&before, &now).map(|id| id.0), Some(UP + 5));
            let opener = before.opener(&now);
            assert_eq!((&*opener.name, opener.stoppable), (name, stoppable));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_app_on_linux_may_have_unsaved_work() {
        let mut app = proc(1, 0, "gedit", Path::new("/heldby-none"));
        app.app = true;
        let scan = look(vec![(app, &[3000])]);
        let e = shown(&scan, 3000);
        let all = Row::of(&e, None, &scan, &System::default())
            .ok()
            .unwrap()
            .warn(&[], &scan);
        assert_eq!(all.len(), 1);
        assert_eq!((all[0].code, all[0].ask), ("unsaved", Yes::Warned));
    }

    #[test]
    fn what_launchd_says() {
        let of = |name: &str| {
            label(
                &format!("PID\tStatus\tLabel\n-\t0\tcom.x\n812\t0\t{name}\n"),
                812,
            )
        };
        let brew = of("homebrew.mxcl.postgresql@17");
        assert_eq!(brew.as_deref(), Some("brew services stop postgresql@17"));
        #[cfg(unix)]
        let user = unsafe { libc::getuid() };
        #[cfg(windows)]
        let user = 0;
        let web = format!("launchctl bootout gui/{user}/com.me.web");
        assert_eq!(of("com.me.web"), Some(web));
        assert_eq!(of("application.com.x.1"), None);
        assert_eq!(label("81\t0\tcom.me.web", 812), None);
        assert!(kept("\tproperties = keepalive | runatload"));
        assert!(!kept("\tproperties = runatload | has LWCR"));
        assert!(!kept("\tprogram = /x/keepalive"));
    }

    #[test]
    fn what_systemd_says() {
        let user = "0::/user.slice/user-1000.slice/user@1000.service";
        let of = |end: &str| unit(&format!("{user}{end}"));
        let redis = of("/app.slice/redis.service");
        assert_eq!(
            redis.as_deref(),
            Some("systemctl --user stop redis.service")
        );
        assert_eq!(of("/app.slice/vte-spawn-1.scope"), None);
        assert_eq!(of("/init.scope"), None);
        let system = unit("0::/system.slice/postgresql.service\n");
        let want = "sudo systemctl stop postgresql.service";
        assert_eq!(system.as_deref(), Some(want));
        assert!(restarts("Restart=always\nMainPID=812", &[812, 700]));
        assert!(restarts("Restart=on-failure\nMainPID=812", &[812]));
        assert!(!restarts("Restart=no\nMainPID=812", &[812]));
        assert!(!restarts("Restart=always\nMainPID=5", &[812, 700]));
        assert!(!restarts("", &[812]));
    }
}
