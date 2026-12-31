//! Reads the ports while someone looks, and does what the screens ask. Without a window, so that tests can run it.

use crate::docker::{self, Container};
use crate::logs::Logs;
use crate::owner;
use crate::rerun::{self, Started};
use crate::scan::{scan, taken, Fail, Yes};
use crate::state::{State, SWEEP};
use crate::stop::{self, Step, Stopped};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub use crate::state::Snapshot;

/// Between two looks at the ports while a screen is open.
const TICK: Duration = Duration::from_secs(2);
/// Between two looks for who opened a stopped program again.
const BACK: Duration = Duration::from_millis(200);
/// How long Docker may take to tell its containers.
const ANSWER: Duration = Duration::from_secs(5);
/// How long a start may take before it can be cancelled.
const START: Duration = Duration::from_secs(10);
/// Between two looks at the size of the logs.
const LOGS: Duration = Duration::from_secs(30);

/// Keeps the screens up to date. Only `tell` sends, under the lock of what it sends: so the events come in the order the ports were read.
// `state` and `logs` are never locked together, and neither while something slow runs.
pub struct Watch {
    state: Mutex<State>,
    logs: Mutex<Logs>,
    /// Is there a screen to be seen? It asks the main thread, so never under a lock.
    open: Box<dyn Fn() -> bool + Send + Sync>,
    send: Box<dyn Fn(Snapshot) + Send + Sync>,
    /// true = a screen opened, false = something was stopped.
    bell: Sender<bool>,
    /// Docker has something new.
    ask: Sender<()>,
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
        open: impl Fn() -> bool + Send + Sync + 'static,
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
        state.snapshot(now).map(&self.send);
        done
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
                self.tell(|_, _| ());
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
            std::thread::spawn(move || watch.clean(&id));
        }
    }

    /// Reads the ports while a screen is open, and a moment longer after a stop. Else it sleeps.
    fn watch(self: Arc<Self>, bell: Receiver<bool>) {
        let _ = self.look();
        let _ = self.ask.send(());
        let (mut looked, mut logged) = (Instant::now(), Instant::now());
        let mut awake = (self.open)();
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
            let opened = rung == Ok(true);
            if opened {
                self.tell(|_, _| ()); // what is known, at once
            }
            awake |= rung.is_ok();
            if opened || awake && Instant::now() >= looked + TICK {
                // not asked right after it opened: some systems still say no
                let open = opened || (self.open)();
                looked = Instant::now();
                awake = self.state().due(open, looked);
                if awake {
                    let _ = self.look();
                    if self.state().asks(looked) {
                        let _ = self.ask.send(());
                    }
                }
            }
            if logs.is_some_and(|at| Instant::now() >= at) {
                logged = Instant::now();
                if let Ok(scan) = scan() {
                    locked(&self.logs).check(&scan);
                }
            }
        }
    }

    fn watch_docker(self: Arc<Self>, asked: Receiver<()>) {
        while asked.recv().is_ok() {
            while asked.try_recv().is_ok() {}
            self.read_docker();
            self.draw();
            let any = self.state().has_containers();
            if any {
                let mem = docker::memory();
                self.tell(|s, _| s.memory(mem));
            }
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

    pub fn snapshot(self: &Arc<Self>) -> Result<Snapshot, Fail> {
        let known = self.state().snapshot(Instant::now());
        if let Some(known) = known {
            return Ok(known);
        }
        self.look()?;
        let first = self.state().snapshot(Instant::now());
        first.ok_or_else(|| Fail::new("scan", ""))
    }

    /// Stops these rows in one press. The error is the first of them.
    pub fn stop(self: &Arc<Self>, ids: &[String], yes: Yes) -> Result<(), Fail> {
        let (mut rows, mut fails) = (vec![], vec![]);
        let yes = self.tell(|s, now| {
            // only a press on a single row agrees to something
            let one = ids.first();
            let yes = one.map_or(Yes::No, |id| s.agreed(id, yes, now));
            for id in ids {
                match s.press(id, now) {
                    Ok(row) => rows.push(row),
                    Err(fail) => fails.push(fail),
                }
            }
            yes
        });
        let fails = Mutex::new(fails);
        if !rows.is_empty() {
            stop::stop_many(&rows, yes, &|n, step| {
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
        let first = locked(&fails).drain(..).next();
        first.map_or(Ok(()), Err)
    }

    /// Sees for a moment who opens the stopped programs again. One thread for all of them.
    // shortcut: each of them is a whole scan, share one when `stop::back` takes a `Scan`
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
            for back in all {
                if let Some(id) = stop::back(&back.stopped.before) {
                    let _ = watch.look();
                    watch.tell(|s, now| s.came_back(&back.id, id, now));
                }
            }
        });
    }

    pub fn stop_keeper(self: &Arc<Self>, id: &str) -> Result<(), Fail> {
        let (before, now) = self.tell(|s, now| s.keeper(id, now))?;
        let result = stop::stop_keeper(&before, now);
        self.tell(|s, now| s.done(id, result.clone(), now));
        let _ = self.look();
        result
    }

    /// Opens a stopped row again.
    pub fn start(self: &Arc<Self>, id: &str) -> Result<(), Fail> {
        let (stopped, container) = self.tell(|s, now| s.open(id, now))?;
        let started = match &container {
            Some(c) => self.start_container(c).map(|_| None),
            None => self.run(id, &stopped).map(Some),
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
        let result = rerun::close(&mut set, &recipe, yes);
        self.tell(|s, now| match result.clone() {
            Ok(()) => s.over(id, None, now),
            Err(fail) => s.left(id, set, fail, false, now),
        });
        let _ = self.look();
        result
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

    /// Waits until the last stop is done with everything, for as long as `stop` can need. For a quit, with the windows gone.
    pub fn finish(&self) {
        let end = Instant::now() + SWEEP;
        while self.state().settling(Instant::now()) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Empties the logs. What still runs goes on writing.
    pub fn quit(&self) {
        locked(&self.logs).empty();
    }
}
