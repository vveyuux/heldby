//! Reads the ports while someone looks, and does what the screens ask. Without a window, so that tests can run it.

use crate::docker::{self, Container};
use crate::logs::Logs;
use crate::owner::{self, Entry};
use crate::rerun::{self, Started};
use crate::scan::{same_ports, scan, taken, Fail, Yes};
use crate::state::{State, SWEEP};
use crate::stop::{self, Step, Stopped};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub use crate::state::Snapshot;

/// Between two looks at the ports while a screen is open.
const TICK: Duration = Duration::from_secs(2);
/// An unused window asks for the ports of the system and of other users only every so many looks.
const OTHERS: u32 = 3;
/// Between two looks for who opened a stopped program again.
const BACK: Duration = Duration::from_millis(200);
/// How long Docker may take to tell its containers.
const ANSWER: Duration = Duration::from_secs(5);
/// How long a start may take before it can be cancelled.
const START: Duration = Duration::from_secs(10);
/// Between two looks at the size of the logs.
const LOGS: Duration = Duration::from_secs(30);

/// Can a screen be seen?
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Open,
    /// Open too, but the person uses another app.
    Idle,
    /// Not now, and it can come back without a word: minimized, or hidden with all of HeldBy.
    Away,
    Closed,
}

/// Keeps the screens up to date. Only `tell` sends, under the lock of what it sends: so the events come in the order the ports were read.
// `state` and `logs` are never locked together, and neither while something slow runs.
pub struct Watch {
    state: Mutex<State>,
    logs: Mutex<Logs>,
    /// Is there a screen to be seen? It asks the main thread, so never under a lock.
    open: Box<dyn Fn() -> View + Send + Sync>,
    send: Box<dyn Fn(Snapshot) + Send + Sync>,
    /// true = a screen opened, false = something was stopped.
    bell: Sender<bool>,
    /// Docker has something new.
    ask: Sender<()>,
    /// What became of the look at the start.
    first: OnceLock<Result<(), Fail>>,
}

/// Goes on after a panic: what broke is told by the row, and by the system on stderr. The locks do not stay closed either, see `locked`.
fn caught<T>(work: impl FnOnce() -> T) -> Result<T, Fail> {
    // without the text of the panic, as nobody knows what is in it
    catch_unwind(AssertUnwindSafe(work)).map_err(|_| Fail::new("broken", ""))
}

fn locked<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Like the `at` of the event `shown`.
pub fn clock() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    now.unwrap_or_default().as_millis() as u64
}

impl Watch {
    /// Begins with one look at the ports. names = the file for the names of the projects, cache = the folder for the logs.
    pub fn new(
        names: PathBuf,
        cache: &Path,
        open: impl Fn() -> View + Send + Sync + 'static,
        send: impl Fn(Snapshot) + Send + Sync + 'static,
    ) -> Arc<Watch> {
        let (bell, rung) = mpsc::channel();
        let (ask, asked) = mpsc::channel();
        let watch = Arc::new(Watch {
            state: Mutex::new(State::new(names)),
            logs: Mutex::new(Logs::new(cache)),
            open: Box::new(open),
            send: Box::new(send),
            bell,
            ask,
            first: OnceLock::new(),
        });
        let (ports, docker) = (watch.clone(), watch.clone());
        std::thread::spawn(move || ports.watch(rung));
        std::thread::spawn(move || docker.watch_docker(asked));
        watch
    }

    fn state(&self) -> MutexGuard<'_, State> {
        locked(&self.state)
    }

    /// Changes what the screens show, and sends it.
    fn tell<T>(&self, change: impl FnOnce(&mut State, Instant) -> T) -> T {
        let (mut state, now) = (self.state(), Instant::now());
        let done = change(&mut state, now);
        // what cannot be shown must not end what was changed
        let _ = caught(|| state.snapshot(now).map(&self.send));
        done
    }

    /// Does what was pressed on these rows. When it breaks off, they can be pressed again.
    fn work(&self, ids: &[&str], work: impl FnOnce() -> Result<(), Fail>) -> Result<(), Fail> {
        caught(work).unwrap_or_else(|fail| {
            self.tell(|s, now| ids.iter().for_each(|id| s.broke(id, fail.clone(), now)));
            Err(fail)
        })
    }

    /// Reads the ports. Comes back when the screens have this look or a later one.
    fn look(self: &Arc<Self>) -> Result<(), Fail> {
        let (began, at) = (Instant::now(), clock());
        match scan() {
            Ok(scan) => {
                self.state().read(scan, began, at);
                self.draw();
                Ok(())
            }
            Err(fail) => {
                // what was pressed has changed all the same
                self.tell(|s, _| s.unread(fail.clone()));
                Err(fail)
            }
        }
    }

    /// Makes the rows from what is known now, and sends them.
    fn draw(self: &Arc<Self>) {
        let ended = loop {
            let Some((turn, scan, docker, names)) = self.state().input() else {
                return;
            };
            let rows = owner::flat(&scan, &docker, &names, clock() / 1000);
            if let Some(ended) = self.tell(|s, now| s.settle(turn, rows, now)) {
                break ended;
            }
        };
        for id in ended {
            let watch = self.clone();
            std::thread::spawn(move || {
                let _ = watch.work(&[&id], || {
                    watch.clean(&id);
                    Ok(())
                });
            });
        }
    }

    /// Reads the ports while a screen is open, and a moment longer after a stop. Else it sleeps.
    fn watch(self: Arc<Self>, bell: Receiver<bool>) {
        let first = caught(|| self.look()).unwrap_or_else(Err);
        let _ = self.first.set(first);
        let _ = self.ask.send(());
        let (mut looked, mut logged) = (Instant::now(), Instant::now());
        let mut awake = caught(|| (self.open)()) != Ok(View::Closed);
        let mut turn = 0u32;
        loop {
            let logs = locked(&self.logs).busy().then(|| logged + LOGS);
            let next = [awake.then(|| looked + TICK), logs].into_iter().flatten();
            let rung = match next.min() {
                Some(at) => bell.recv_timeout(at.saturating_duration_since(Instant::now())),
                None => bell.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            if rung == Err(RecvTimeoutError::Disconnected) {
                return;
            }
            // several at once are one
            let opened = bell.try_iter().fold(rung == Ok(true), |all, one| all | one);
            awake |= rung.is_ok();
            let look = opened || awake && Instant::now() >= looked + TICK;
            if look {
                looked = Instant::now();
                // after a panic it tries again, a tick later
                turn = turn.wrapping_add(1);
                awake = caught(|| self.round(opened, turn.is_multiple_of(OTHERS))).unwrap_or(true);
            }
            if logs.is_some_and(|at| Instant::now() >= at) {
                logged = Instant::now();
                let _ = caught(|| scan().map(|scan| locked(&self.logs).check(&scan)));
            }
        }
    }

    /// One look at the ports, when there is someone to see it. False = there is nobody, until the bell rings.
    fn round(self: &Arc<Self>, opened: bool, others: bool) -> bool {
        if opened {
            self.tell(|_, _| ()); // what is known, at once
        }
        // not asked right after it opened: some systems still say no
        let view = if opened { View::Open } else { (self.open)() };
        let now = Instant::now();
        let due = self
            .state()
            .due(matches!(view, View::Open | View::Idle), now);
        let last = self.state().calm(now).filter(|_| view == View::Idle);
        if due && !last.is_some_and(|last| same_ports(&last, others)) {
            let _ = self.look();
            if self.state().asks(now) {
                let _ = self.ask.send(());
            }
        }
        // nobody rings when that window comes back, so it is asked for
        due || view == View::Away
    }

    fn watch_docker(self: Arc<Self>, asked: Receiver<()>) {
        while asked.recv().is_ok() {
            while asked.try_recv().is_ok() {}
            let _ = caught(|| {
                self.read_docker();
                self.draw();
                let host = self.state().docker_host();
                if let Some(host) = host {
                    let mem = docker::memory(&host);
                    self.tell(|s, _| s.memory(mem));
                }
            });
        }
    }

    fn read_docker(&self) {
        let asked = Instant::now();
        let answer = docker::list(ANSWER);
        self.state().docker(answer, asked);
    }

    /// A screen opened.
    pub fn opened(&self) {
        let _ = self.bell.send(true);
    }

    pub fn snapshot(&self) -> Result<Snapshot, Fail> {
        let first = self.first.wait();
        let known = self.state().snapshot(Instant::now());
        known.ok_or_else(|| {
            let fail = first.clone().err();
            fail.unwrap_or_else(|| Fail::new("scan", ""))
        })
    }

    /// Stops these rows in one press. The error is the first of them.
    pub fn stop(self: &Arc<Self>, ids: &[String], yes: Yes) -> Result<(), Fail> {
        // as in a window that was not in use until this press
        let docker = ids.iter().any(|id| id.starts_with("docker:"));
        let mut shown = None;
        if self.state().aged(docker, Instant::now()) {
            shown = Some(self.state().entries());
            if docker {
                self.read_docker();
            }
            let _ = self.look();
        }
        let (mut rows, mut fails) = (vec![], vec![]);
        let yes = self.tell(|s, now| {
            // only a press on a single row agrees to something
            let one = ids.first();
            let yes = one.map_or(Yes::No, |id| s.agreed(id, yes, now));
            for id in ids {
                let row = match &shown {
                    Some(shown) => s.press_seen(id, shown, now),
                    None => s.press(id, now),
                };
                match row {
                    Ok(row) => rows.push(row),
                    Err(fail) => fails.push(fail),
                }
            }
            yes
        });
        let pressed: Vec<&str> = rows.iter().map(|(e, _)| &*e.id).collect();
        self.work(&pressed, || {
            self.stop_rows(&rows, yes, &mut fails);
            fails.into_iter().next().map_or(Ok(()), Err)
        })
    }

    fn stop_rows(
        self: &Arc<Self>,
        rows: &[(Entry, Option<Container>)],
        yes: Yes,
        fails: &mut Vec<Fail>,
    ) {
        let fails = Mutex::new(fails);
        if !rows.is_empty() {
            stop::stop_many(rows, yes, &|n, step| {
                let id = &rows[n].0.id;
                match step {
                    Step::Ready(stopped) => self.state().ready(id, stopped),
                    Step::Done(result) => {
                        locked(&fails).extend(result.clone().err());
                        self.tell(|s, now| s.done(id, result, now));
                        self.guard();
                    }
                }
            });
        }
        let _ = self.bell.send(false);
        if rows.iter().any(|(_, container)| container.is_some()) {
            let _ = self.ask.send(());
        }
        let _ = self.look();
    }

    /// Sees for a moment who opens the stopped programs again. One thread for all of them.
    fn guard(self: &Arc<Self>) {
        if !self.state().guard() {
            return;
        }
        let watch = self.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(BACK);
            let Some(all) = watch.state().watched(Instant::now()) else {
                return;
            };
            let _ = caught(|| {
                let Ok(scan) = scan() else { return };
                for back in all {
                    if let Some(id) = stop::came_back(&back.stopped.before, &scan) {
                        let _ = watch.look();
                        let above = back.stopped.before.opener(&scan);
                        watch.tell(|s, now| s.came_back(&back.id, id, above, now));
                    }
                }
            });
        });
    }

    pub fn stop_keeper(self: &Arc<Self>, id: &str) -> Result<(), Fail> {
        let (before, now) = self.tell(|s, now| s.keeper(id, now))?;
        self.work(&[id], || {
            let result = stop::stop_keeper(&before, now);
            self.tell(|s, now| s.done(id, result.clone(), now));
            let _ = self.look();
            result
        })
    }

    /// Opens a stopped row again.
    pub fn start(self: &Arc<Self>, id: &str) -> Result<(), Fail> {
        let (stopped, container) = self.tell(|s, now| s.open(id, now))?;
        self.work(&[id], || self.start_row(id, &stopped, container.as_ref()))
    }

    fn start_row(
        self: &Arc<Self>,
        id: &str,
        stopped: &Stopped,
        container: Option<&Container>,
    ) -> Result<(), Fail> {
        let started = match container {
            Some(c) => self.start_container(c).map(|_| None),
            None => self.run(id, stopped).map(Some),
        };
        match started {
            Ok(started) => {
                let fail = started.as_ref().and_then(|started| started.fail.clone());
                self.state().answered(id, started, Instant::now());
                if container.is_some() {
                    self.read_docker();
                    let _ = self.ask.send(());
                }
                let _ = self.look();
                fail.map_or(Ok(()), Err)
            }
            Err(fail) => {
                // who has its port now
                let _ = self.look();
                Err(self.tell(|s, now| s.refused(id, fail, now)))
            }
        }
    }

    fn start_container(&self, c: &Container) -> Result<(), Fail> {
        let taken = taken()?;
        if c.ports.iter().any(|port| taken.contains(port)) {
            return Err(Fail::new("taken", ""));
        }
        docker::start(c)
    }

    fn run(&self, id: &str, stopped: &Stopped) -> Result<Started, Fail> {
        let scan = scan()?;
        let recipe = stopped.way(&scan).recipe.as_ref();
        let recipe = recipe.ok_or_else(|| Fail::new("no_start", ""))?;
        let port = recipe.ports[0];
        let log = locked(&self.logs).file(port);
        let started = rerun::start(recipe, &log, START, &|set| {
            self.state().seen(id, recipe, set);
            locked(&self.logs).seen(port, set);
        });
        let _ = self.bell.send(false); // there is a log to look after
        started
    }

    /// Closes what a start opened, and only that.
    pub fn cancel(self: &Arc<Self>, id: &str, yes: Yes) -> Result<(), Fail> {
        let (yes, run) = self.tell(|s, now| (s.agreed(id, yes, now), s.closing(id, now)));
        let (mut set, recipe) = run?;
        self.work(&[id], || {
            let result = rerun::close(&mut set, &recipe, yes);
            self.tell(|s, now| match result.clone() {
                Ok(()) => s.over(id, None, now),
                Err(fail) => s.left(id, set, fail, false, now),
            });
            let _ = self.look();
            result
        })
    }

    /// Closes what is left of a start whose command ended.
    fn clean(self: &Arc<Self>, id: &str) {
        let Some((mut set, recipe)) = self.state().run(id) else {
            return;
        };
        let log = locked(&self.logs).file(recipe.ports[0]);
        let fail = Fail::new("exited", rerun::first_error(&log, set.from));
        let left = rerun::close(&mut set, &recipe, Yes::No).is_err();
        self.tell(|s, now| {
            if left {
                let ask = Yes::Force;
                s.left(id, set, Fail { ask, ..fail }, true, now);
            } else {
                s.over(id, Some(fail), now);
            }
        });
        let _ = self.look();
    }

    pub fn rename(self: &Arc<Self>, group: &str, name: Option<String>) -> Result<(), Fail> {
        self.state().rename(group, name)?;
        self.draw();
        Ok(())
    }

    pub fn line(&self, id: &str) -> Option<(String, bool)> {
        self.state().line(id)
    }

    pub fn exe(&self, id: &str) -> Option<PathBuf> {
        self.state().exe(id)
    }

    pub fn restartable(&self) -> usize {
        self.state().restartable()
    }

    /// For a quit, with the windows gone: waits until a dev server and its helpers are closed. What is slower was asked to close, and nobody forces it then.
    pub fn finish(&self) {
        self.settled(SWEEP);
    }

    /// Waits until no stop is on its way, but not longer than this. False = one still is.
    pub fn settled(&self, limit: Duration) -> bool {
        self.until(limit, |s, now| !s.settling(now))
    }

    /// Like `settled`, and then nobody can stop anything until `reopen`.
    pub fn shut(&self, limit: Duration) -> bool {
        self.until(limit, State::shut)
    }

    pub fn reopen(&self) {
        self.state().reopen();
    }

    fn until(&self, limit: Duration, done: impl Fn(&mut State, Instant) -> bool) -> bool {
        let end = Instant::now() + limit;
        while !done(&mut self.state(), Instant::now()) {
            if Instant::now() >= end {
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        true
    }

    /// Empties the logs. What still runs goes on writing.
    pub fn quit(&self) {
        locked(&self.logs).empty();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::owner::State as Is;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

    /// Something that breaks once must not end the updates, nor leave a row that cannot be pressed.
    #[test]
    fn a_panic_ends_nothing_for_good() {
        // the row of this test itself: nothing here sends a signal
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = port.local_addr().map(|at| (at.port(), port)).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let (asked, got) = (AtomicUsize::new(0), Arc::new(Mutex::new(vec![])));
        let to = got.clone();
        let open = move || {
            assert_ne!(
                asked.fetch_add(1, SeqCst),
                1,
                "this panic is part of the test"
            );
            View::Open
        };
        let watch = Watch::new(dir.path().join("names.json"), dir.path(), open, move |s| {
            locked(&to).push(s.at)
        });
        let row = || {
            let rows = watch.snapshot().ok().unwrap().entries.into_iter();
            let mut rows = rows.flat_map(|e| if e.many.is_empty() { vec![e] } else { e.many });
            rows.find(|e| e.ports.contains(&port.0)).unwrap()
        };
        let id = row().id;
        let press = || watch.tell(|s, now| s.press(&id, now)).is_ok();
        assert!(press() && !press());
        let broken = watch.work(&[&id], || {
            let _state = watch.state();
            panic!("this panic is part of the test")
        });
        assert_eq!(broken.unwrap_err().code, "broken");
        assert!(row().state == Is::Running && row().fail.unwrap().code == "broken");
        assert!(press());
        // the second question about the screens broke, and the ports were still read after it
        std::thread::sleep(TICK * 4);
        let mut looks = locked(&got).clone();
        looks.dedup();
        assert!(looks.len() > 2, "{looks:?}");
    }

    /// A stop that takes longer than a quit waits for.
    #[test]
    fn a_slow_stop_is_waited_for() {
        // the row of this test itself: nothing here sends a signal
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let number = port.local_addr().unwrap().port();
        let dir = tempfile::tempdir().unwrap();
        let names = dir.path().join("names.json");
        let watch = Watch::new(names, dir.path(), || View::Closed, |_| ());
        let rows = watch.snapshot().ok().unwrap().entries.into_iter();
        let mut rows = rows.flat_map(|e| if e.many.is_empty() { vec![e] } else { e.many });
        let id = rows.find(|e| e.ports.contains(&number)).unwrap().id;
        assert!(watch.settled(Duration::ZERO));
        assert!(watch.tell(|s, now| s.press(&id, now)).is_ok());
        assert!(!watch.settled(Duration::from_millis(100)));
        let (slow, long) = (watch.clone(), SWEEP + Duration::from_millis(500));
        let end = std::thread::spawn(move || {
            std::thread::sleep(long);
            slow.tell(|s, now| s.done(&id, Err(Fail::new("slow", "")), now));
        });
        let began = Instant::now();
        assert!(watch.settled(long * 4));
        assert!(began.elapsed() >= SWEEP);
        end.join().unwrap();
    }
}
