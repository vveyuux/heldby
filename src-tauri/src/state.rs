//! What the screens show: the last look at the ports, with what became of each row that was pressed. It starts nothing and waits for nothing, that is `watch`.

use crate::chain::{self, Above};
use crate::docker::{Container, Docker};
use crate::logs;
use crate::owner::{self, Again, Entry, Kind, Rest, State as Is};
use crate::rerun::{self, Recipe, Set, Started, Up};
use crate::scan::{Fail, Scan, Yes};
use crate::stop::{Before, Stopped};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

type Id = (u32, u64);
type Names = BTreeMap<String, String>;

/// How long someone can open a stopped program again and be named for it. What went down with it is known by then too.
const AFTER: Duration = Duration::from_secs(2);
/// How long a question stays that nobody answers.
const ASKS: Duration = Duration::from_secs(60);
/// Between two questions to Docker while nothing changes.
const DOCKER: Duration = Duration::from_secs(10);
/// How long everything is read after something has changed: the memory of a new server grows, and helpers end later than their server. Docker is asked once more in it.
const MOVES: Duration = Duration::from_secs(13);
/// Between two whole looks while the window is open and nobody uses it. Whether the ports are the same is read as often as ever.
const CALM: Duration = Duration::from_secs(60);
/// A row this old is read again before it is stopped. In a window that is in use none is.
const AGED: Duration = Duration::from_secs(3);
/// `stop` ends the helpers of a dev server at most this long after the server.
pub const SWEEP: Duration = Duration::from_millis(3200);

#[derive(Serialize)]
pub struct Snapshot {
    pub entries: Vec<Entry>,
    /// Every port in use, also those of the system and of other users.
    pub taken: Vec<u16>,
    pub docker: &'static str,
    /// How many stopped rows have a switch, also those that hide.
    pub restartable: usize,
    /// When the look at the ports began, in ms since 1970.
    pub at: u64,
    /// Why there is no later look, when the last ones failed.
    pub fail: Option<Fail>,
    /// Docker was not heard yet, or not about the memory of its containers.
    pub reading: bool,
}

#[derive(Clone)]
struct Look {
    scan: Arc<Scan>,
    began: Instant,
    at: u64,
}

/// A row that was pressed. No Debug: there is an environment in it.
#[derive(Clone)]
struct Kept {
    /// As it was then. `state`, `fail`, `keeper` and `cancel` are those of now.
    e: Entry,
    /// When its state or its `fail` last changed.
    since: Instant,
    stopped: Option<Stopped>,
    /// `stopped` and `e` are of the server that left it the port, not of this program.
    heir: bool,
    container: Option<Container>,
    keeper: Option<(Before, Id)>,
    run: Option<Run>,
    /// `start` came back.
    answered: bool,
}

#[derive(Clone)]
struct Run {
    set: Set,
    recipe: Recipe,
    /// Its `fail` says why the start failed, so it is true until the end.
    failed: bool,
}

/// A program that was just stopped. Someone may open it again.
#[derive(Clone)]
pub struct Back {
    /// Of its row.
    pub id: String,
    pub stopped: Stopped,
    until: Instant,
}

/// Everything the screens show.
pub struct State {
    /// The names that the user gave to projects, by `Entry.group`.
    names: Names,
    file: PathBuf,
    /// There are names in the file, and nobody can read them.
    broken: bool,
    /// The last one.
    look: Option<Look>,
    /// When a look last found other ports than the one before.
    moved: Option<Instant>,
    /// How many looks in a row failed since then, and why the last one did.
    failed: (u32, Option<Fail>),
    /// Counts what rows are made from.
    turn: u64,
    /// The one that `rows` were made from: its programs, each by itself.
    shown: Option<Look>,
    rows: Vec<Entry>,
    docker: Docker,
    /// The last list that Docker gave, and when it was asked for.
    containers: Vec<Container>,
    listed: Option<Instant>,
    /// When Docker was last asked, and which ports its programs held then.
    asked: Option<(Instant, BTreeSet<u16>)>,
    mem: HashMap<String, u64>,
    /// Docker told the memory of its containers, or that it has none or cannot tell.
    heard: bool,
    /// The one that changed last at the end.
    kept: Vec<Kept>,
    back: Vec<Back>,
    /// Someone looks after `back`.
    guarded: bool,
    /// When something was last stopped.
    ended: Option<Instant>,
    /// Nobody can stop anything now.
    shut: bool,
}

/// None for a container, and for a port that nobody knows.
fn pid(e: &Entry) -> Option<Id> {
    let (pid, at) = e.id.split_once(':')?;
    Some((pid.parse().ok()?, at.parse().ok()?))
}

fn runs((pid, at): Id, scan: &Scan) -> bool {
    scan.procs.get(&pid).is_some_and(|p| p.started == at)
}

/// The same program, opened another time.
fn same(a: &Entry, b: &Entry) -> bool {
    (&a.name, &a.dir, &a.cmd) == (&b.name, &b.dir, &b.cmd)
}

impl Kept {
    fn new(e: Entry, now: Instant) -> Kept {
        Kept {
            e,
            since: now,
            stopped: None,
            heir: false,
            container: None,
            keeper: None,
            run: None,
            answered: false,
        }
    }

    fn port(&self) -> u16 {
        self.e.ports[0]
    }

    fn is(&self, state: Is) -> bool {
        self.e.state == state
    }

    fn set(&mut self, state: Is, fail: Option<Fail>, now: Instant) {
        self.e.state = state;
        self.e.fail = fail;
        self.e.cancel = false;
        self.since = now;
        if state == Is::Stopped {
            self.e.keeper = None;
            (self.keeper, self.run, self.heir) = (None, None, false);
        }
    }

    /// Nothing is left of its start. There is nothing to force any more, but why it failed stays true.
    fn over(&mut self, now: Instant) {
        let failed = self.run.as_ref().is_some_and(|run| run.failed);
        let fail = self.e.fail.take().filter(|_| failed);
        let fail = fail.map(|fail| Fail {
            ask: Yes::No,
            ..fail
        });
        self.set(Is::Stopped, fail, now);
    }

    fn again(&self, scan: &Scan) -> Again {
        let way = self.stopped.as_ref().map(|stopped| stopped.way(scan));
        match way {
            Some(way) if self.container.is_none() && way.recipe.is_none() => Again::Copy,
            _ => self.e.again,
        }
    }
}

impl State {
    /// file = where the names of the projects are.
    pub fn new(file: PathBuf) -> State {
        let names = std::fs::read(&file).ok();
        let names: Option<Names> = names.and_then(|text| serde_json::from_slice(&text).ok());
        State {
            broken: names.is_none() && file.exists(),
            names: names.unwrap_or_default(),
            file,
            look: None,
            moved: None,
            failed: (0, None),
            turn: 0,
            shown: None,
            rows: vec![],
            docker: Docker::Slow,
            containers: vec![],
            listed: None,
            asked: None,
            mem: HashMap::new(),
            heard: false,
            kept: vec![],
            back: vec![],
            guarded: false,
            ended: None,
            shut: false,
        }
    }

    /// None = the name of its folder.
    pub fn rename(&mut self, group: &str, name: Option<String>) -> Result<(), Fail> {
        let name: String = name.unwrap_or_default().trim().chars().take(60).collect();
        let mut names = self.names.clone();
        match name.trim_end() {
            "" => names.remove(group),
            name => names.insert(group.into(), name.into()),
        };
        let failed = |e| Fail::new("not_saved", e);
        if self.broken {
            logs::aside(&self.file).map_err(failed)?;
            self.broken = false;
        }
        let text = serde_json::to_string(&names).unwrap_or_default();
        logs::save(&self.file, &text).map_err(failed)?;
        self.names = names;
        self.turn += 1;
        Ok(())
    }

    /// Takes a look at the ports, unless there is a later one.
    pub fn read(&mut self, scan: Scan, began: Instant, at: u64) {
        if self.look.as_ref().is_none_or(|look| look.began < began) {
            let ports = |scan: &Scan| (scan.taken.clone(), scan.ports.clone());
            if self.look.as_ref().map(|look| ports(&look.scan)) != Some(ports(&scan)) {
                self.moved = Some(began);
            }
            self.failed = (0, None);
            let scan = Arc::new(scan);
            self.look = Some(Look { scan, began, at });
            self.turn += 1;
        }
    }

    /// A look at the ports failed.
    pub fn unread(&mut self, fail: Fail) {
        self.failed = (self.failed.0 + 1, Some(fail));
    }

    /// Takes an answer of Docker, unless there is one that was asked for later.
    pub fn docker(&mut self, answer: Docker, asked: Instant) {
        if self.listed.is_some_and(|at| at > asked) {
            return;
        }
        let none = self.containers.is_empty();
        // a slow one still has those of before
        if !matches!(answer, Docker::Slow) {
            self.containers = match &answer {
                Docker::Ready(all) => all.clone(),
                _ => vec![],
            };
            self.listed = Some(asked);
        }
        self.docker = answer;
        // nobody asks for the memory of none, and the first ones have yet to tell theirs
        if self.containers.is_empty() {
            self.heard = true;
        } else if none && self.mem.is_empty() {
            self.heard = false;
        }
        self.turn += 1;
    }

    /// Where the Docker of the containers is. None when there are none.
    pub fn docker_host(&self) -> Option<String> {
        self.containers.first().map(|c| c.host.clone())
    }

    /// In bytes, by the id of the container. Empty = Docker did not say.
    pub fn memory(&mut self, mem: HashMap<String, u64>) {
        self.heard = true;
        if !mem.is_empty() {
            self.mem = mem;
        }
    }

    /// What `owner::flat` needs, and what `settle` wants to know about it. To be worked out without the lock: a Mac can ask the user for a folder, and wait.
    pub fn input(&self) -> Option<(u64, Arc<Scan>, Docker, Names)> {
        let look = self.look.as_ref()?;
        // it stopped after Docker told this
        let gone = |c: &Container| {
            self.kept.iter().any(|k| {
                let old = self.listed.is_some_and(|at| at < k.since);
                k.is(Is::Stopped) && old && k.container.as_ref().is_some_and(|own| own.id == c.id)
            })
        };
        let all = self.containers.iter().filter(|c| !gone(c)).cloned();
        let docker = match self.docker {
            Docker::Slow if self.containers.is_empty() => Docker::Slow,
            Docker::Slow | Docker::Ready(_) => Docker::Ready(all.collect()),
            Docker::Off => Docker::Off,
            Docker::Missing => Docker::Missing,
        };
        Some((self.turn, look.scan.clone(), docker, self.names.clone()))
    }

    /// Takes the rows that were made from `input`, and sees what became of what was pressed. Gives the rows whose command ended without its port: what is left of them has to be closed. None = there is something newer to make them from.
    pub fn settle(&mut self, turn: u64, rows: Vec<Entry>, now: Instant) -> Option<Vec<String>> {
        let look = self.look.clone().filter(|_| turn == self.turn)?;
        let (scan, began) = (look.scan.clone(), look.began);
        (self.shown, self.rows) = (Some(look), rows);
        let mut ended = vec![];
        let known: Vec<String> = self.kept.iter().map(|k| k.e.id.clone()).collect();
        // not taken out of the list: a panic here would lose them
        for mut k in self.kept.clone() {
            // an older look says nothing about it
            let new = began > k.since;
            if let Some(run) = &mut k.run {
                rerun::grow(&mut run.set, &scan);
            }
            let stays = match k.e.state {
                Is::Running if new && !self.rows.iter().any(|e| e.id == k.e.id) => {
                    self.closed_later(&mut k, &known, now)
                }
                Is::Starting if new && k.answered => self.started(&mut k, &scan, &mut ended, now),
                Is::Stopped if new => {
                    // it listens again itself, or someone opened it another time
                    let back =
                        |e: &Entry| e.id == k.e.id || e.ports.contains(&k.port()) && same(e, &k.e);
                    !self.rows.iter().any(back)
                }
                _ => true,
            };
            if stays {
                self.keep(k);
            } else {
                self.kept.retain(|o| o.e.id != k.e.id);
            }
        }
        Some(ended)
    }

    /// A program is gone that was only asked to close, or warned about. False = its row goes too.
    fn closed_later(&mut self, k: &mut Kept, known: &[String], now: Instant) -> bool {
        let Some(stopped) = &k.stopped else {
            return false;
        };
        let left = self.rows.iter().filter(|e| {
            let own = pid(e).is_some_and(|id| stopped.pids.contains(&id));
            own && e.ports.iter().any(|port| k.e.ports.contains(port))
        });
        let left: Vec<String> = left.map(|e| e.id.clone()).collect();
        if left.is_empty() {
            k.set(Is::Stopped, None, now);
            return true;
        }
        // Jobs that it opened hold its port now. Their rows say what was asked, and bring the server back.
        for id in left.into_iter().filter(|id| !known.contains(id)) {
            let mut heir = k.clone();
            heir.e.id = id;
            heir.heir = true;
            self.keep(heir);
        }
        false
    }

    /// How far a start is that `start` waits for no more. False = its row goes, the program has its own.
    fn started(
        &mut self,
        k: &mut Kept,
        scan: &Scan,
        ended: &mut Vec<String>,
        now: Instant,
    ) -> bool {
        if let Some(c) = &k.container {
            if self.listed.is_none_or(|at| at < k.since) {
                return true;
            }
            if self.containers.iter().any(|one| one.id == c.id) {
                return false;
            }
            k.set(Is::Stopped, Some(Fail::new("exited", "")), now);
            return true;
        }
        let Some(run) = &mut k.run else { return true };
        // an app that the system opened, nobody can say how far it is
        if run.set.all.is_empty() {
            return false;
        }
        match rerun::now(&mut run.set, &run.recipe, scan) {
            Some(Up::Ready) => return false,
            Some(Up::Still) => {}
            Some(Up::Moved(port)) => {
                let own = |e: &&Entry| pid(e).is_some_and(|id| run.set.all.contains(&id));
                let mut rows = self.rows.iter().filter(own);
                if let Some(e) = rows.find(|e| e.ports.contains(&port)) {
                    let mut moved = Kept::new(e.clone(), now);
                    moved.e.fail = Some(Fail::new("moved", k.port()));
                    self.keep(moved);
                    return false;
                }
            }
            // It was asked to close. What still runs of that keeps the row, with its reason and its button.
            None if run.set.ask.is_some() => {
                let mut asked = run.set.ask.iter().flatten();
                if !asked.any(|id| runs(*id, scan)) {
                    k.over(now);
                }
            }
            None => {
                k.set(Is::Stopping, None, now);
                ended.push(k.e.id.clone());
            }
        }
        true
    }

    /// Puts it at the end. Of one program that was stopped two times only the last one counts.
    fn keep(&mut self, k: Kept) {
        let twin = |o: &Kept| {
            let both = o.is(Is::Stopped) && k.is(Is::Stopped);
            both && o.port() == k.port() && same(&o.e, &k.e)
        };
        self.kept.retain(|o| o.e.id != k.e.id && !twin(o));
        self.kept.push(k);
    }

    fn find(&mut self, id: &str) -> Option<&mut Kept> {
        self.kept.iter_mut().find(|k| k.e.id == id)
    }

    /// Does this program of the last look belong to a row that says more about it?
    fn hides(&self, live: &Entry) -> bool {
        let own = |ids: &[Id]| pid(live).is_some_and(|id| ids.contains(&id));
        self.kept.iter().any(|k| {
            let run = k.run.as_ref().is_some_and(|run| own(&run.set.all));
            // the port went to a job of a server that is stopping
            let job = || {
                let gone = !self.rows.iter().any(|e| e.id == k.e.id);
                gone && k.stopped.as_ref().is_some_and(|s| own(&s.pids))
            };
            match k.e.state {
                Is::Starting => run,
                Is::Stopping => run || job(),
                Is::Running => job(),
                // from a look before the stop
                Is::Stopped => k.e.id == live.id,
            }
        })
    }

    /// The rows of now, each program by itself.
    pub fn entries(&self) -> Vec<Entry> {
        let Some(look) = &self.shown else {
            return vec![];
        };
        let live = self.rows.iter().filter(|e| !self.hides(e)).map(|e| {
            let mut e = e.clone();
            if let Some(k) = self.kept.iter().find(|k| k.e.id == e.id) {
                (e.state, e.cancel) = (k.e.state, k.e.cancel);
                (e.fail, e.keeper) = (k.e.fail.clone(), k.e.keeper.clone());
            }
            let container = e.id.strip_prefix("docker:");
            if let Some(mem) = container.and_then(|id| self.mem.get(id)) {
                e.mem = Some(*mem);
            }
            e
        });
        let mut rows: Vec<Entry> = live.collect();
        let shown: BTreeSet<String> = rows.iter().map(|e| e.id.clone()).collect();
        let held: BTreeSet<u16> = rows.iter().flat_map(|e| e.ports.clone()).collect();
        for (n, k) in self.kept.iter().enumerate() {
            let later = |o: &Kept| o.port() == k.port() && !o.is(Is::Running);
            let hidden = held.contains(&k.port()) || self.kept[n + 1..].iter().any(later);
            // who has its number is said in the row itself, for a while
            let taken = k.e.fail.as_ref().is_some_and(|f| f.code == "taken");
            if shown.contains(&k.e.id) || k.is(Is::Stopped) && hidden && !taken {
                continue;
            }
            let mut e = k.e.clone();
            owner::named(&mut e, &self.names);
            if k.is(Is::Stopped) {
                e.again = k.again(&look.scan);
            }
            rows.push(e);
        }
        rows
    }

    /// What else went down with the stopped rows, or still runs for nothing. Rows of one runner say it once.
    fn rest(&self, rows: &mut [Entry]) {
        let Some(Look { scan, began, .. }) = &self.shown else {
            return;
        };
        let mut told = vec![];
        for e in rows.iter_mut().filter(|e| e.state == Is::Stopped) {
            let k = self.kept.iter().find(|k| k.e.id == e.id);
            let k = k.filter(|k| *began >= k.since + AFTER);
            let Some(stopped) = k.and_then(|k| k.stopped.as_ref()) else {
                continue;
            };
            let mut pairs = stopped.beside.clone();
            pairs.retain(|p| !told.contains(&(p.runner, p.helper)));
            let (root, back) = (stopped.root.as_deref(), &stopped.way(scan).chain);
            let (gone, still) = chain::after(scan, &pairs, root, back);
            if gone.is_empty() && still.is_empty() {
                continue;
            }
            told.extend(pairs.iter().map(|p| (p.runner, p.helper)));
            // that command would open a second one of what still runs
            let (line, whole, dir) = if stopped.by.is_some_and(|id| runs(id, scan)) {
                Default::default()
            } else {
                stopped.all.clone()
            };
            e.rest = Some(Rest {
                gone,
                still,
                line,
                whole,
                dir,
            });
        }
    }

    pub fn snapshot(&mut self, now: Instant) -> Option<Snapshot> {
        self.fade(now);
        let look = self.shown.as_ref()?;
        let mut entries = owner::arranged(self.entries());
        self.rest(&mut entries);
        Some(Snapshot {
            entries,
            taken: look.scan.taken.iter().copied().collect(),
            docker: match self.docker {
                Docker::Missing => "missing",
                Docker::Off => "off",
                Docker::Slow => "slow",
                Docker::Ready(_) => "ready",
            },
            restartable: self.restartable(),
            at: look.at,
            // one alone is over before anyone has read about it
            fail: self.failed.1.clone().filter(|_| self.failed.0 > 1),
            reading: !self.heard,
        })
    }

    /// How many would be lost when HeldBy quits.
    pub fn restartable(&self) -> usize {
        let Some(look) = &self.shown else { return 0 };
        let off = self.kept.iter().filter(|k| k.is(Is::Stopped));
        off.filter(|k| k.again(&look.scan) == Again::Switch).count()
    }

    /// Takes away the questions that nobody answered: what would stop too can be something else by now.
    fn fade(&mut self, now: Instant) {
        for k in self.kept.iter_mut().filter(|k| now >= k.since + ASKS) {
            let failed = k.run.as_ref().is_some_and(|run| run.failed);
            let asks = |fail: &mut Fail| fail.ask != Yes::No || fail.code == "taken";
            if !(failed && k.is(Is::Starting)) {
                k.e.fail.take_if(asks);
            }
        }
    }

    /// What the user agreed to, when the row still asks for it. An old button can be pressed a moment after its question went away.
    pub fn agreed(&mut self, id: &str, yes: Yes, now: Instant) -> Yes {
        self.fade(now);
        let fail = self.find(id).and_then(|k| k.e.fail.as_ref());
        let asked = fail.is_some_and(|fail| fail.ask >= yes);
        if asked {
            yes
        } else {
            Yes::No
        }
    }

    /// Like `press`, when the rows were read again since the person saw them as in `shown`.
    pub fn press_seen(
        &mut self,
        id: &str,
        shown: &[Entry],
        now: Instant,
    ) -> Result<(Entry, Option<Container>), Fail> {
        self.may_stop()?;
        if !self.as_shown(id, shown) {
            return Err(Fail::new("changed", ""));
        }
        self.press(id, now)
    }

    /// Begins to stop a row, and gives it as the screen shows it.
    pub fn press(&mut self, id: &str, now: Instant) -> Result<(Entry, Option<Container>), Fail> {
        self.may_stop()?;
        self.fade(now);
        let e = self.entries().into_iter().find(|e| e.id == id);
        let e = e.filter(|e| e.state != Is::Stopped);
        let e = e.ok_or_else(|| Fail::new("changed", ""))?;
        if e.state != Is::Running {
            return Err(Fail::new("busy", ""));
        }
        let old = self.find(id).map(|k| k.clone());
        let mut k = old.unwrap_or_else(|| Kept::new(e.clone(), now));
        if !k.heir {
            k.e = e.clone();
        }
        let mut all = self.containers.iter();
        let container = all.find(|c| Some(&*c.id) == id.strip_prefix("docker:"));
        let container = container.cloned();
        k.container.clone_from(&container);
        k.set(Is::Stopping, None, now);
        self.keep(k);
        Ok((e, container))
    }

    /// It is still what was shown. What is remembered now is there also when the stop fails.
    pub fn ready(&mut self, id: &str, stopped: Stopped) {
        if let Some(k) = self.find(id).filter(|k| !k.heir) {
            k.stopped = Some(stopped);
        }
    }

    /// Ends a stop.
    pub fn done(&mut self, id: &str, result: Result<(), Fail>, now: Instant) {
        let Some(mut k) = self.find(id).map(|k| k.clone()) else {
            return;
        };
        match result {
            Err(fail) => k.set(Is::Running, Some(fail), now),
            Ok(()) => {
                k.set(Is::Stopped, None, now);
                self.ended = Some(now);
                let stopped = k.stopped.clone().filter(|_| k.container.is_none());
                self.back.extend(stopped.map(|stopped| Back {
                    id: id.into(),
                    stopped,
                    until: now + AFTER,
                }));
            }
        }
        self.keep(k);
    }

    /// Is there something in `back`, and nobody who looks after it? Yes = the one who asks does.
    pub fn guard(&mut self) -> bool {
        !self.back.is_empty() && !std::mem::replace(&mut self.guarded, true)
    }

    /// The programs that someone may still open again. None = no more, and nobody looks after them.
    pub fn watched(&mut self, now: Instant) -> Option<Vec<Back>> {
        self.back.retain(|back| now < back.until);
        self.guarded = !self.back.is_empty();
        self.guarded.then(|| self.back.clone())
    }

    /// `above` opened `now_id` in place of the stopped row `id`. False = it was the user, or it is gone already.
    pub fn came_back(&mut self, id: &str, now_id: Id, above: &Above, now: Instant) -> bool {
        let e = self.rows.iter().find(|e| pid(e) == Some(now_id)).cloned();
        let at = self.back.iter().position(|back| back.id == id);
        let (Some(e), Some(at)) = (e, at) else {
            return false;
        };
        if self.find(&e.id).is_some() {
            return false;
        }
        let stopped = self.back.remove(at).stopped;
        self.kept.retain(|k| k.e.id != id);
        let mut k = Kept::new(e, now);
        k.e.fail = Some(Fail::new("came_back", &above.name));
        if above.stoppable {
            k.e.keeper = Some(above.name.clone());
            k.keeper = Some((stopped.before.clone(), now_id));
        }
        // so that its switch works after its keeper is stopped
        k.stopped = Some(stopped);
        self.keep(k);
        true
    }

    /// Begins to stop who opened a row again.
    pub fn keeper(&mut self, id: &str, now: Instant) -> Result<(Before, Id), Fail> {
        self.may_stop()?;
        let k = self.find(id).ok_or_else(|| Fail::new("changed", ""))?;
        if !k.is(Is::Running) {
            return Err(Fail::new("busy", ""));
        }
        let keeper = k.keeper.clone().ok_or_else(|| Fail::new("locked", ""))?;
        k.set(Is::Stopping, None, now);
        Ok(keeper)
    }

    /// Begins to start a stopped row again.
    pub fn open(&mut self, id: &str, now: Instant) -> Result<(Stopped, Option<Container>), Fail> {
        let k = self.find(id).filter(|k| !k.is(Is::Running));
        let mut k = k.ok_or_else(|| Fail::new("changed", ""))?.clone();
        let stopped = k.stopped.clone().filter(|_| k.is(Is::Stopped));
        let stopped = stopped.ok_or_else(|| Fail::new("busy", ""))?;
        let container = k.container.clone();
        k.set(Is::Starting, None, now);
        (k.run, k.answered) = (None, false);
        self.keep(k);
        self.back.retain(|back| back.id != id);
        Ok((stopped, container))
    }

    /// What a start opened until now.
    pub fn seen(&mut self, id: &str, recipe: &Recipe, set: &Set) {
        let Some(k) = self.find(id) else { return };
        let old = k.run.take().map_or(vec![], |run| run.set.all);
        let mut set = set.clone();
        // a look in between can have seen one that `start` did not
        set.all.extend(
            old.iter()
                .filter(|id| !set.all.contains(id))
                .copied()
                .collect::<Vec<_>>(),
        );
        k.run = Some(Run {
            set,
            recipe: recipe.clone(),
            failed: false,
        });
    }

    /// `start` came back, None for a container. The next look says what became of it.
    pub fn answered(&mut self, id: &str, started: Option<Started>, now: Instant) {
        let recipe = self
            .find(id)
            .and_then(|k| Some(k.run.as_ref()?.recipe.clone()));
        if let (Some(started), Some(recipe)) = (&started, &recipe) {
            self.seen(id, recipe, &started.set);
        }
        let Some(k) = self.find(id) else { return };
        k.set(Is::Starting, started.and_then(|started| started.fail), now);
        k.answered = true;
        if let Some(run) = &mut k.run {
            run.failed = k.e.fail.is_some();
            k.e.cancel = !run.set.all.is_empty();
        }
    }

    /// It did not start, and nothing of it is left. Gives the reason, with the name of the row that has its port.
    pub fn refused(&mut self, id: &str, mut fail: Fail, now: Instant) -> Fail {
        let port = self.find(id).map(|k| k.port());
        let mut rows = self.rows.iter().filter(|e| !e.name.is_empty());
        let holder = rows.find(|e| port.is_some_and(|port| e.ports.contains(&port)));
        if let Some(e) = holder.filter(|_| fail.code == "taken") {
            fail.detail.clone_from(&e.name);
        }
        self.over(id, Some(fail.clone()), now);
        fail
    }

    /// Begins to close what a start opened.
    pub fn closing(&mut self, id: &str, now: Instant) -> Result<(Set, Recipe), Fail> {
        self.may_stop()?;
        let k = self.find(id).ok_or_else(|| Fail::new("changed", ""))?;
        let run = k.run.clone().filter(|_| k.e.cancel);
        let run = run.ok_or_else(|| Fail::new("busy", ""))?;
        let fail = k.e.fail.take();
        k.set(Is::Stopping, fail, now);
        Ok((run.set, run.recipe))
    }

    /// Nothing is left of a start.
    pub fn over(&mut self, id: &str, fail: Option<Fail>, now: Instant) {
        let Some(mut k) = self.find(id).map(|k| k.clone()) else {
            return;
        };
        match fail {
            Some(fail) => k.set(Is::Stopped, Some(fail), now),
            None => k.over(now),
        }
        self.keep(k);
    }

    /// What a start opened, and its command.
    pub fn run(&self, id: &str) -> Option<(Set, Recipe)> {
        let run = self.kept.iter().find(|k| k.e.id == id)?.run.clone()?;
        Some((run.set, run.recipe))
    }

    /// Something of a start did not close. failed = `fail` says why the start failed.
    pub fn left(&mut self, id: &str, set: Set, fail: Fail, failed: bool, now: Instant) {
        let Some(k) = self.find(id) else { return };
        k.set(Is::Starting, Some(fail), now);
        k.e.cancel = true;
        if let Some(run) = &mut k.run {
            (run.set, run.failed) = (set, failed);
        }
    }

    /// What was done with a row broke off, nobody knows how far it came. It can be pressed again.
    pub fn broke(&mut self, id: &str, fail: Fail, now: Instant) {
        let Some(k) = self.find(id) else { return };
        let ask = Yes::Force;
        match (k.e.state, k.run.clone()) {
            (Is::Stopping | Is::Starting, Some(run)) if !run.set.all.is_empty() => {
                k.answered = true;
                self.left(id, run.set, Fail { ask, ..fail }, false, now);
            }
            (Is::Starting, _) => self.over(id, Some(fail), now),
            (Is::Stopping, _) => self.done(id, Err(fail), now),
            (Is::Running | Is::Stopped, _) => {}
        }
    }

    /// The command to copy, and whether that is all of it.
    pub fn line(&self, id: &str) -> Option<(String, bool)> {
        let k = self.kept.iter().find(|k| k.e.id == id)?;
        let way = k.stopped.as_ref()?.way(&self.shown.as_ref()?.scan);
        Some(way.line.clone())
    }

    /// The file of the program of a row, or of the first one in a row of several.
    pub fn exe(&self, id: &str) -> Option<PathBuf> {
        let group = id.strip_prefix("group:");
        let mut rows = self.rows.iter();
        let e = rows.find(|e| e.id == id || e.kind == Kind::App && group == Some(&e.name));
        if let Some(e) = e {
            let scan = &self.shown.as_ref()?.scan;
            return scan.procs.get(&pid(e)?.0)?.exe.clone();
        }
        let k = self.kept.iter().find(|k| k.e.id == id)?;
        k.stopped.as_ref()?.before.exe.clone()
    }

    /// Is it time to look at the ports by itself?
    pub fn due(&self, open: bool, now: Instant) -> bool {
        open || self.ended.is_some_and(|at| now < at + AFTER)
    }

    /// The last look, when that is enough as long as the ports are the same: nothing was stopped or started, and no port has changed for a while.
    pub fn calm(&self, now: Instant) -> Option<Arc<Scan>> {
        let on_its_way = |k: &Kept| k.is(Is::Starting) || k.is(Is::Stopping);
        let mut pressed = self.kept.iter();
        let moves = self.moved.is_some_and(|at| now < at + MOVES)
            || pressed.any(|k| on_its_way(k) || now < k.since + MOVES);
        let look = self.look.as_ref().filter(|look| now < look.began + CALM);
        look.filter(|_| !moves).map(|look| look.scan.clone())
    }

    /// Are the rows older than they can be in a window that is in use? docker = also those of the containers.
    pub fn aged(&self, docker: bool, now: Instant) -> bool {
        let old = |at: Option<Instant>, limit| at.is_none_or(|at| now > at + limit);
        old(self.look.as_ref().map(|look| look.began), AGED) || docker && old(self.listed, MOVES)
    }

    /// Is this row what it was in `shown`, in all that decides how it is stopped and what closes with it?
    fn as_shown(&self, id: &str, shown: &[Entry]) -> bool {
        let find = |rows: &[Entry]| {
            let e = rows.iter().find(|e| e.id == id)?;
            Some((e.group.clone(), e.ports.clone(), e.locked, e.dev, e.db))
        };
        let old = find(shown);
        old.is_some() && old == find(&self.entries())
    }

    /// Is it time to ask Docker? Yes = it is asked now.
    pub fn asks(&mut self, now: Instant) -> bool {
        // On Linux nobody can say that a port is Docker's.
        let relay = |e: &&Entry| {
            let hidden = cfg!(target_os = "linux") && e.id.starts_with("port:");
            e.id.starts_with("docker:") || e.locked == Some("docker") || hidden
        };
        let ports = self.rows.iter().filter(relay);
        let ports = ports.flat_map(|e| e.ports.clone()).collect();
        let old = self.asked.as_ref();
        let asks = old.is_none_or(|(at, before)| now >= *at + DOCKER || *before != ports);
        if asks {
            self.asked = Some((now, ports));
        }
        asks
    }

    /// Would something stay half stopped when HeldBy quits now?
    pub fn settling(&self, now: Instant) -> bool {
        let sweeps = self.ended.is_some_and(|at| now < at + SWEEP);
        sweeps || self.kept.iter().any(|k| k.is(Is::Stopping))
    }

    /// From now on nobody can stop anything, so that no row is added to those that someone agreed to lose. False = a stop is on its way, and nothing changes.
    pub fn shut(&mut self, now: Instant) -> bool {
        self.shut = !self.settling(now);
        self.shut
    }

    /// The end of `shut`.
    pub fn reopen(&mut self) {
        self.shut = false;
    }

    fn may_stop(&self) -> Result<(), Fail> {
        if self.shut {
            return Err(Fail::new("updating", ""));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rerun::Up;
    use crate::scan::Proc;
    use crate::stop::Way;
    use chain::Pair;
    use std::collections::HashSet;
    use std::path::Path;
    use std::sync::atomic::Ordering::SeqCst;
    use tempfile::TempDir;

    /// Added to every pid, so that none of them is the pid of this test.
    const PID: u32 = 1 << 30;
    const SECRET: &str = "hunter2";

    type Procs<'a> = Vec<(Proc, &'a [u16])>;

    /// The screens, with programs that do not exist, in a project that does.
    struct World {
        s: State,
        from: Instant,
        dir: TempDir,
    }

    impl World {
        fn new() -> World {
            let dir = tempfile::Builder::new().prefix("heldby").tempdir().unwrap();
            std::fs::write(dir.path().join("package.json"), "").unwrap();
            World {
                s: State::new(dir.path().join("names.json")),
                from: Instant::now(),
                dir,
            }
        }

        fn root(&self) -> PathBuf {
            chain::real(&self.dir.path().to_string_lossy())
                .unwrap()
                .into()
        }

        fn proc(&self, pid: u32, parent: u32, cmd: &str) -> Proc {
            let cmd: Vec<&str> = cmd.split(' ').collect();
            Proc {
                pid: pid + PID,
                parent: Some(parent + PID),
                started: 100,
                name: cmd[0].into(),
                exe: Some(Path::new("/x/bin").join(cmd[0])),
                cmd: cmd.iter().map(Into::into).collect(),
                whole: true,
                cwd: Some(self.root()),
                env: vec![format!("SECRET={SECRET}").into()],
                mem: 1000,
                same_user: true,
                session: None,
                boxed: false,
                app: false,
                memo: Default::default(),
            }
        }

        /// node server.js as this pid.
        fn node(&self, pid: u32) -> Proc {
            self.proc(pid, 0, "node server.js")
        }

        fn at(&self, secs: f64) -> Instant {
            self.from + Duration::from_secs_f64(secs)
        }

        /// A look at the ports that began at this second. Gives the rows whose rest has to be closed.
        fn look(&mut self, secs: f64, procs: Procs) -> Vec<String> {
            self.s
                .read(scan(procs), self.at(secs), (secs * 1000.0) as u64);
            self.settle(secs)
        }

        fn settle(&mut self, secs: f64) -> Vec<String> {
            let (turn, scan, docker, names) = self.s.input().unwrap();
            let rows = owner::flat(&scan, &docker, &names, 0);
            self.s.settle(turn, rows, self.at(secs)).unwrap()
        }

        fn docker(&mut self, secs: f64, answer: Docker) {
            self.s.docker(answer, self.at(secs));
            self.settle(secs);
        }

        fn snapshot(&mut self, secs: f64) -> Snapshot {
            self.s.snapshot(self.at(secs)).unwrap()
        }

        fn rows(&mut self, secs: f64) -> Vec<Entry> {
            let rows = self.snapshot(secs).entries.into_iter();
            rows.flat_map(|e| if e.many.is_empty() { vec![e] } else { e.many })
                .collect()
        }

        /// What the screen shows at this second: port, state and code of each row.
        fn seen(&mut self, secs: f64) -> Vec<(u16, Is, &'static str)> {
            let code = |e: &Entry| e.fail.as_ref().map_or("", |f| f.code);
            let rows = self.rows(secs);
            rows.iter()
                .map(|e| (e.ports[0], e.state, code(e)))
                .collect()
        }

        fn row(&mut self, secs: f64, pid: u32) -> Entry {
            let mut rows = self.rows(secs).into_iter();
            rows.find(|e| e.id == id(pid)).expect("no row")
        }

        fn press(&mut self, secs: f64, id: &str) -> Result<Entry, Fail> {
            self.s.press(id, self.at(secs)).map(|(e, _)| e)
        }

        fn done(&mut self, secs: f64, id: &str, result: Result<(), Fail>) {
            self.s.done(id, result, self.at(secs));
        }

        /// Presses the row of this pid, and it is still what was shown.
        fn ready(&mut self, secs: f64, pid: u32, stopped: Stopped) {
            self.press(secs, &id(pid)).unwrap();
            self.s.ready(&id(pid), stopped);
        }

        fn stopped(&self, pid: u32, port: u16) -> Stopped {
            let way = Way {
                chain: vec![pid + PID],
                recipe: Some(Recipe {
                    cmd: vec!["node".into(), "server.js".into()],
                    exe: None,
                    cwd: self.root(),
                    env: vec![format!("SECRET={SECRET}").into()],
                    ports: vec![port],
                    app: false,
                    dev: true,
                    root: Some(self.root()),
                }),
                line: ("node server.js".into(), true),
                wait: vec![],
            };
            Stopped {
                ways: vec![way],
                before: Before {
                    ports: vec![port],
                    exe: None,
                    above: Above {
                        parent: Some((PID + 90, 100)),
                        name: "forever".into(),
                        stoppable: true,
                    },
                    holders: vec![(pid + PID, 100)],
                    asked: vec![],
                    over: vec![],
                },
                root: Some(self.root()),
                pids: vec![(pid + PID, 100)],
                beside: vec![],
                by: None,
                all: Default::default(),
            }
        }

        /// Stops the program that is there now, and the next look finds only these.
        fn stop(&mut self, secs: f64, pid: u32, port: u16, left: Procs) {
            self.ready(secs, pid, self.stopped(pid, port));
            self.done(secs, &id(pid), Ok(()));
            self.look(secs + 0.1, left);
        }

        /// One that is stopped at 3000, and then begins to start as pid 5.
        fn starting(&mut self) -> Set {
            self.look(0.0, vec![(self.node(1), &[3000])]);
            self.stop(1.0, 1, 3000, vec![]);
            self.s.open(&id(1), self.at(2.0)).ok().unwrap();
            let set = set(&[5]);
            let recipe = self.stopped(1, 3000).ways[0].recipe.clone().unwrap();
            self.s.seen(&id(1), &recipe, &set);
            set
        }

        fn answered(&mut self, secs: f64, set: Set, fail: Option<Fail>) {
            let up = Up::Still;
            let started = Started { up, set, fail };
            self.s.answered(&id(1), Some(started), self.at(secs));
        }
    }

    fn id(pid: u32) -> String {
        format!("{}:100", pid + PID)
    }

    fn set(pids: &[u32]) -> Set {
        Set {
            id: pids[0] + PID,
            ended: Default::default(),
            from: 0,
            all: pids.iter().map(|pid| (pid + PID, 100)).collect(),
            ask: None,
            force: vec![],
        }
    }

    fn scan(procs: Procs) -> Scan {
        let held = procs.iter().filter(|(_, on)| !on.is_empty());
        let ports: HashMap<u32, Vec<u16>> = held.map(|(p, on)| (p.pid, on.to_vec())).collect();
        let mut taken: BTreeSet<u16> = ports.values().flatten().copied().collect();
        taken.insert(22);
        chain::join(chain::raws(Scan {
            raws: vec![],
            taken,
            names: Default::default(),
            ports,
            procs: procs.into_iter().map(|(p, _)| (p.pid, p)).collect(),
            cut: HashSet::new(),
            mine: HashMap::new(),
            tree: Default::default(),
        }))
    }

    fn ask(code: &'static str, ask: Yes) -> Fail {
        Fail {
            ask,
            ..Fail::new(code, "")
        }
    }

    fn container(name: &str, port: u16) -> Container {
        Container {
            id: format!("id-of-{name}"),
            name: name.into(),
            image: "redis:8".into(),
            project: None,
            dir: None,
            cluster: None,
            cmd: vec![],
            ports: vec![port],
            started: 100,
            rm: false,
            signal: "SIGTERM".into(),
            host: "unix:///Users/x/.docker/run/docker.sock".into(),
        }
    }

    const SYSTEM: (u16, Is, &str) = (22, Is::Running, "");

    #[test]
    fn a_list_that_is_not_read_any_more_says_so() {
        let mut w = World::new();
        let why = |w: &mut World| w.snapshot(9.0).fail.map(|fail| fail.code);
        w.look(0.0, vec![(w.node(1), &[3000])]);
        w.s.unread(Fail::new("scan", "netstat"));
        assert_eq!(why(&mut w), None);
        w.s.unread(Fail::new("scan", "netstat"));
        assert_eq!(why(&mut w), Some("scan"));
        w.look(6.0, vec![(w.node(1), &[3000])]);
        assert_eq!(why(&mut w), None);
        w.s.unread(Fail::new("scan", "netstat"));
        assert_eq!(why(&mut w), None);
    }

    #[test]
    fn an_unused_window_rests_only_when_nothing_moves() {
        let mut w = World::new();
        fn calm(w: &World, secs: f64) -> bool {
            w.s.calm(w.at(secs)).is_some()
        }
        let two = |w: &World| vec![(w.node(1), &[3000][..]), (w.node(2), &[3001][..])];
        w.look(0.0, two(&w));
        // long enough to ask Docker once more, which is asked every 10 seconds
        assert!(!calm(&w, 12.0) && calm(&w, 14.0));
        assert!(calm(&w, 59.0) && !calm(&w, 61.0));
        w.look(61.0, two(&w));
        assert!(calm(&w, 61.1));
        // a new port, also one that nobody holds as far as anyone knows
        w.look(62.0, vec![(w.node(1), &[3000]), (w.node(2), &[3001, 3002])]);
        w.look(64.0, vec![(w.node(1), &[3000]), (w.node(2), &[3001, 3002])]);
        assert!(!calm(&w, 74.0) && calm(&w, 76.0));
        // a stop, whose helpers may end later than its port
        w.stop(80.0, 1, 3000, vec![(w.node(2), &[3001, 3002])]);
        w.look(82.0, vec![(w.node(2), &[3001, 3002])]);
        assert!(!calm(&w, 84.0) && !calm(&w, 92.0) && calm(&w, 94.0));
        // a stop that did not work, and a start that is on its way
        w.press(100.0, &id(2)).unwrap();
        assert!(!calm(&w, 120.0));
        w.done(120.0, &id(2), Err(ask("slow", Yes::Force)));
        assert!(!calm(&w, 132.0) && calm(&w, 134.0));
        w.s.open(&id(1), w.at(135.0)).ok().unwrap();
        assert!(!calm(&w, 139.0) && !calm(&w, 141.9));
    }

    #[test]
    fn how_old_a_row_may_be_when_it_is_pressed() {
        let mut w = World::new();
        assert!(w.s.aged(false, w.at(0.0)));
        w.look(0.0, vec![(w.node(1), &[3000])]);
        w.docker(0.0, Docker::Ready(vec![container("cache", 6379)]));
        assert!(!w.s.aged(true, w.at(2.9)) && w.s.aged(false, w.at(3.1)));
        // Docker is asked every 10 seconds in a window that is in use
        w.look(12.0, vec![(w.node(1), &[3000])]);
        assert!(!w.s.aged(true, w.at(12.5)));
        // the focus is back, and Docker has not answered yet
        w.look(50.0, vec![(w.node(1), &[3000])]);
        assert!(!w.s.aged(false, w.at(50.1)) && w.s.aged(true, w.at(50.1)));
    }

    #[test]
    fn a_row_that_is_another_one_after_a_new_look_is_not_stopped() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000]), (w.node(2), &[3001])]);
        let shown = w.s.entries();
        let same = |w: &World| [1, 2, 3].map(|pid| w.s.as_shown(&id(pid), &shown));
        w.look(60.0, vec![(w.node(1), &[3000]), (w.node(2), &[3001])]);
        assert_eq!(same(&w), [true, true, false]);
        // more memory is no other row, another port is
        let mut one = w.node(1);
        one.mem = 5000;
        w.look(61.0, vec![(one, &[3000]), (w.node(2), &[3001, 9229])]);
        assert_eq!(same(&w), [true, false, false]);
        // it went to a folder that is no project, so another chain belongs to it
        let mut one = w.node(1);
        one.cwd = Some("/".into());
        w.look(62.0, vec![(one, &[3000]), (w.node(2), &[3001])]);
        assert_eq!(same(&w), [false, true, false]);
    }

    #[test]
    fn a_project_can_have_another_name() {
        let mut w = World::new();
        let two = |w: &World| vec![(w.node(1), &[3000][..]), (w.node(2), &[3001][..])];
        w.look(0.0, two(&w));
        w.stop(1.0, 2, 3001, vec![(w.node(1), &[3000])]);
        let group = w.row(2.0, 1).group;
        let folder = w.root().file_name().unwrap().to_string_lossy().to_string();
        let named = |w: &mut World, name: &str| {
            w.settle(2.0);
            let rows = w.rows(2.0);
            let ours: Vec<_> = rows.iter().filter(|e| e.group == group).collect();
            assert_eq!(ours.len(), 2);
            assert!(ours.iter().all(|e| e.project == name), "{name}");
        };
        named(&mut w, &folder);
        w.s.rename(&group, Some("  My shop ".into())).unwrap();
        named(&mut w, "My shop");
        let file = w.dir.path().join("names.json");
        assert_eq!(State::new(file.clone()).names[&group], "My shop");
        w.s.rename(&group, Some("ก".repeat(61))).unwrap();
        named(&mut w, &"ก".repeat(60));
        for none in [None, Some("  ".into())] {
            w.s.rename(&group, Some("x".into())).unwrap();
            w.s.rename(&group, none).unwrap();
            named(&mut w, &folder);
            assert!(State::new(file.clone()).names.is_empty());
        }
        std::fs::write(&file, "{\"a\":").unwrap();
        assert!(State::new(file.clone()).names.is_empty());
        // a folder in its place cannot be written
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir_all(file.join("x")).unwrap();
        let fail = w.s.rename(&group, Some("x".into())).unwrap_err();
        assert_eq!(fail.code, "not_saved");
        named(&mut w, &folder);
    }

    #[test]
    fn names_that_nobody_can_read_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let (file, old) = (dir.path().join("names.json"), dir.path().join("names.old"));
        std::fs::write(&file, "{\"a\":").unwrap();
        let mut s = State::new(file.clone());
        let mut rename = |name: &str| s.rename("/shop", Some(name.into()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let allow = |mode| {
                let mode = std::fs::Permissions::from_mode(mode);
                std::fs::set_permissions(dir.path(), mode).unwrap();
            };
            allow(0o500);
            assert_eq!(rename("x").unwrap_err().code, "not_saved");
            allow(0o700);
            assert!(!old.exists());
        }
        for name in ["x", "y"] {
            rename(name).unwrap();
            assert_eq!(std::fs::read_to_string(&old).unwrap(), "{\"a\":");
        }
        assert_eq!(State::new(file.clone()).names["/shop"], "y");
        // the next ones do not take the place of the first
        for (n, text) in [(2, "{2"), (3, "{3")] {
            std::fs::write(&file, text).unwrap();
            let mut s = State::new(file.clone());
            s.rename("/shop", Some("z".into())).unwrap();
            let next = dir.path().join(format!("names.old{n}"));
            assert_eq!(std::fs::read_to_string(next).unwrap(), text);
        }
        assert_eq!(std::fs::read_to_string(&old).unwrap(), "{\"a\":");
        // without a folder nothing lands in the one that HeldBy runs in
        let fail = State::new("names.json".into()).rename("/shop", Some("x".into()));
        assert_eq!(fail.unwrap_err().code, "not_saved");
        assert!(!Path::new("names.json").exists());
    }

    #[test]
    fn a_start_that_took_another_port() {
        let mut w = World::new();
        let set = w.starting();
        w.answered(3.0, set, None);
        // what watches the files has a port of its own before the web is there
        let watch = w.proc(5, 0, "dotnet /x/dotnet-watch.dll run");
        w.look(4.0, vec![(watch.clone(), &[4001])]);
        assert_eq!(w.seen(4.0), [(3000, Is::Starting, ""), SYSTEM]);
        let web = w.proc(6, 5, "node server.js");
        w.look(5.0, vec![(watch, &[4001]), (web, &[3001])]);
        for n in 5..8 {
            // one row, as the web is what the other one runs
            let e = w.row(n as f64, 5);
            let fail = e.fail.unwrap();
            assert_eq!((fail.code, &*fail.detail), ("moved", "3000"));
            assert!(!w.rows(n as f64).iter().any(|e| e.ports[0] == 3000));
            let watch = w.proc(5, 0, "dotnet /x/dotnet-watch.dll run");
            let web = w.proc(6, 5, "node server.js");
            w.look(n as f64 + 0.5, vec![(watch, &[4001]), (web, &[3001])]);
        }
    }

    #[test]
    fn a_start_from_the_press_to_the_port() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        w.stop(1.0, 1, 3000, vec![]);
        assert_eq!(w.seen(1.5), [(3000, Is::Stopped, ""), SYSTEM]);
        assert!(w.s.open(&id(1), w.at(2.0)).is_ok());
        // at once, and only one time
        assert_eq!(w.seen(2.0), [(3000, Is::Starting, ""), SYSTEM]);
        let busy = |fail: Option<Fail>| assert_eq!(fail.unwrap().code, "busy");
        busy(w.s.open(&id(1), w.at(2.1)).err());
        busy(w.s.closing(&id(1), w.at(2.1)).err());
        busy(w.press(2.1, &id(1)).err());
        let recipe = w.stopped(1, 3000).ways[0].recipe.clone().unwrap();
        w.s.seen(&id(1), &recipe, &set(&[5]));
        busy(w.s.closing(&id(1), w.at(2.1)).err());
        // `start` has not come back, and what it opened is no row of its own
        let watch = || w.proc(5, 0, "dotnet /x/dotnet-watch.dll run");
        let (tool, child) = (watch(), w.proc(6, 5, "node server.js"));
        w.look(3.0, vec![(tool.clone(), &[4001]), (child.clone(), &[4002])]);
        assert_eq!(w.seen(3.0), [(3000, Is::Starting, ""), SYSTEM]);
        assert!(!w.rows(3.0)[0].cancel);
        w.answered(4.0, set(&[5]), None);
        // another program on its number does not hide it
        w.look(5.0, vec![(tool.clone(), &[]), (w.node(9), &[3000])]);
        let both = [(3000, Is::Running, ""), (3000, Is::Starting, "")];
        assert!(both.iter().all(|row| w.seen(5.0).contains(row)));
        assert!(w.rows(5.0).iter().any(|e| e.cancel));
        w.look(6.0, vec![(tool, &[]), (child, &[3000])]);
        assert_eq!(w.seen(6.0), [(3000, Is::Running, ""), SYSTEM]);
        assert_eq!(w.row(6.0, 6).fail, None);
    }

    #[test]
    fn a_start_that_ends() {
        // the rest of it has to be closed, by nobody else
        let mut w = World::new();
        let set = w.starting();
        set.ended.store(true, SeqCst);
        w.answered(3.0, set, None);
        assert_eq!(w.look(4.0, vec![]), [id(1)]);
        assert_eq!(w.seen(4.0), [(3000, Is::Stopping, ""), SYSTEM]);
        assert!(w.look(5.0, vec![]).is_empty());

        // it was cancelled, did not close, and closed later
        for (failed, fail) in [(false, ""), (true, "taken")] {
            let mut w = World::new();
            let mut set = w.starting();
            let why = failed.then(|| ask("taken", Yes::Force));
            w.answered(3.0, set.clone(), why);
            let running = vec![(w.node(5), &[][..])];
            assert!(w.look(4.0, running).is_empty());
            assert_eq!(w.seen(4.0)[0], (3000, Is::Starting, fail));
            // it stays as long as it is true
            assert_eq!(w.seen(90.0)[0], (3000, Is::Starting, fail));
            set.ask = Some(set.all.clone());
            if failed {
                w.answered(91.0, set.clone(), Some(ask("taken", Yes::Force)));
            } else {
                w.s.closing(&id(1), w.at(91.0)).ok().unwrap();
                set.ended.store(true, SeqCst);
                // nobody asks how far it is while it closes
                assert!(w.look(91.5, vec![]).is_empty());
                assert_eq!(w.seen(91.5)[0], (3000, Is::Stopping, ""));
                let slow = ask("slow", Yes::Force);
                w.s.left(&id(1), set.clone(), slow, false, w.at(92.0));
                assert_eq!(w.seen(92.0)[0], (3000, Is::Starting, "slow"));
                assert!(w.rows(92.0)[0].cancel);
            }
            set.ended.store(true, SeqCst);
            assert!(w.look(93.0, vec![]).is_empty());
            assert_eq!(w.seen(93.0)[0], (3000, Is::Stopped, fail));
            let row = &w.rows(93.0)[0];
            assert!(row.fail.as_ref().is_none_or(|f| f.ask == Yes::No));
            assert!(w.s.open(&id(1), w.at(94.0)).is_ok());
        }
    }

    #[test]
    fn a_helper_of_a_start_that_does_not_close() {
        let css = |w: &World| {
            let css = "node node_modules/.bin/tailwindcss --watch";
            vec![(w.proc(6, 5, css), &[][..])]
        };
        for (fail, failed) in [("exited", true), ("slow", false)] {
            let mut w = World::new();
            let mut set = w.starting();
            set.all.push((PID + 6, 100));
            set.ask = Some(set.all.clone());
            set.ended.store(true, SeqCst);
            w.answered(3.0, set.clone(), None);
            w.s.closing(&id(1), w.at(3.1)).ok().unwrap();
            w.s.left(&id(1), set, ask(fail, Yes::Force), failed, w.at(4.0));
            for n in 5..8 {
                assert!(w.look(n as f64, css(&w)).is_empty());
                assert_eq!(w.seen(n as f64)[0], (3000, Is::Starting, fail));
                let row = &w.rows(n as f64)[0];
                assert!(row.cancel && row.fail.as_ref().unwrap().ask == Yes::Force);
            }
            // the button goes away with its question, the row does not
            w.look(70.0, css(&w));
            assert_eq!(w.seen(70.0)[0].1, Is::Starting);
            w.look(71.0, vec![]);
            let left = if failed { fail } else { "" };
            assert_eq!(w.seen(71.0)[0], (3000, Is::Stopped, left));
        }
    }

    #[test]
    fn a_program_that_went_on_after_its_stop() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        w.stop(1.0, 1, 3000, vec![]);
        assert_eq!(w.seen(1.5), [(3000, Is::Stopped, ""), SYSTEM]);
        w.look(2.0, vec![(w.node(1), &[5000])]);
        assert_eq!(w.seen(2.0), [(5000, Is::Running, ""), SYSTEM]);
        assert!(w.press(3.0, &id(1)).is_ok());
    }

    #[test]
    fn an_app_that_the_system_opened() {
        let mut w = World::new();
        w.starting();
        // what `starting` opened was no app
        w.s.find(&id(1))
            .unwrap()
            .run
            .as_mut()
            .unwrap()
            .set
            .all
            .clear();
        let set = Set {
            id: 0,
            all: vec![],
            ..set(&[5])
        };
        w.answered(3.0, set, None);
        w.look(4.0, vec![]);
        assert_eq!(w.seen(4.0), [SYSTEM]);
    }

    #[test]
    fn a_stopped_row_waits_for_its_port() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        w.stop(1.0, 1, 3000, vec![]);
        let shown = [(3000, Is::Stopped, ""), SYSTEM];
        assert_eq!(w.seen(1.5), shown);
        let other = w.proc(2, 0, "node other.js");
        w.look(2.0, vec![(other, &[3000])]);
        assert_eq!(w.seen(2.0), [(3000, Is::Running, ""), SYSTEM]);
        assert_eq!(w.snapshot(2.0).restartable, 1);
        w.look(3.0, vec![]);
        assert_eq!(w.seen(3.0), shown);
        assert_eq!(w.s.line(&id(1)).unwrap().0, "node server.js");
        // the same program, opened by someone else
        w.look(4.0, vec![(w.node(3), &[3000])]);
        w.look(5.0, vec![]);
        assert_eq!(w.seen(5.0), [SYSTEM]);
        assert_eq!(w.snapshot(5.0).restartable, 0);
    }

    #[test]
    fn two_stopped_rows_of_one_number() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        w.stop(1.0, 1, 3000, vec![]);
        let other = w.proc(2, 0, "node other.js");
        w.look(2.0, vec![(other, &[3000])]);
        w.stop(3.0, 2, 3000, vec![]);
        assert_eq!(w.seen(4.0), [(3000, Is::Stopped, ""), SYSTEM]);
        assert_eq!(w.rows(4.0)[0].id, id(2));
        assert_eq!(w.snapshot(4.0).restartable, 2);
        // also while the newer one starts
        w.s.open(&id(2), w.at(5.0)).ok().unwrap();
        assert_eq!(w.seen(5.0), [(3000, Is::Starting, ""), SYSTEM]);
    }

    #[test]
    fn who_opened_it_again() {
        for stoppable in [true, false] {
            let mut w = World::new();
            w.look(0.0, vec![(w.node(1), &[3000])]);
            let mut stopped = w.stopped(1, 3000);
            stopped.before.above.stoppable = stoppable;
            let above = stopped.before.above.clone();
            w.ready(1.0, 1, stopped);
            w.done(1.0, &id(1), Ok(()));
            assert_eq!(w.s.watched(w.at(2.9)).unwrap().len(), 1);
            w.look(2.0, vec![(w.node(2), &[3000])]);
            assert!(w.s.came_back(&id(1), (PID + 2, 100), &above, w.at(2.0)));
            for n in 2..6 {
                assert_eq!(w.seen(n as f64), [(3000, Is::Running, "came_back"), SYSTEM]);
                let e = w.row(n as f64, 2);
                assert_eq!(e.fail.unwrap().detail, "forever");
                assert_eq!(e.keeper.as_deref(), stoppable.then_some("forever"));
                w.look(n as f64 + 0.5, vec![(w.node(2), &[3000])]);
            }
            let keeper = w.s.keeper(&id(2), w.at(7.0));
            if !stoppable {
                assert_eq!(keeper.err().unwrap().code, "locked");
                continue;
            }
            assert_eq!(keeper.unwrap().1, (PID + 2, 100));
            assert_eq!(w.seen(7.0)[0].1, Is::Stopping);
            w.done(8.0, &id(2), Ok(()));
            w.look(8.1, vec![]);
            // its switch still works
            assert_eq!(w.seen(8.1), [(3000, Is::Stopped, ""), SYSTEM]);
            assert!(w.s.open(&id(2), w.at(9.0)).is_ok());
        }
    }

    #[test]
    fn nobody_waits_for_a_memory_that_does_not_come() {
        let reading = |answer: Docker, told: bool| {
            let mut w = World::new();
            w.look(0.0, vec![(w.proc(4, 0, "node"), &[3000][..])]);
            assert!(w.snapshot(0.0).reading);
            w.docker(1.0, answer);
            if told {
                w.s.memory(HashMap::new()); // it did not say
            }
            w.snapshot(1.0).reading
        };
        for answer in [
            Docker::Missing,
            Docker::Off,
            Docker::Slow,
            Docker::Ready(vec![]),
        ] {
            assert!(!reading(answer, false));
        }
        let one = || Docker::Ready(vec![container("cache", 6379)]);
        assert!(reading(one(), false) && !reading(one(), true));
    }

    #[test]
    fn opened_again_by_hand_is_not_come_back() {
        let mut w = World::new();
        w.starting();
        assert!(w.s.watched(w.at(2.1)).is_none());
        w.look(2.2, vec![(w.node(2), &[3000])]);
        let above = w.stopped(1, 3000).before.above;
        assert!(!w.s.came_back(&id(1), (PID + 2, 100), &above, w.at(2.2)));
        assert_eq!(w.row(2.2, 2).fail, None);
    }

    #[test]
    fn a_job_that_keeps_the_port_of_its_server() {
        let mut w = World::new();
        let job = |w: &World, pid| w.proc(pid, 1, "python train.py");
        let server = w.proc(1, 0, "uvicorn main:app");
        w.look(0.0, vec![(server, &[3000])]);
        let before = w.row(0.0, 1);
        let mut stopped = w.stopped(1, 3000);
        stopped.pids.extend([(PID + 2, 100), (PID + 3, 100)]);
        w.ready(1.0, 1, stopped);
        // not a row beside the one that is stopping
        w.look(2.0, vec![(job(&w, 2), &[3000])]);
        assert_eq!(w.seen(2.0), [(3000, Is::Stopping, ""), SYSTEM]);
        w.done(3.0, &id(1), Err(ask("slow", Yes::Force)));
        assert_eq!(w.seen(3.0), [(3000, Is::Running, "slow"), SYSTEM]);
        for n in 4..8 {
            let stranger = w.proc(9, 0, "node other.js");
            let left = vec![
                (job(&w, 2), &[3000][..]),
                (job(&w, 3), &[3000]),
                (stranger, &[3000]),
            ];
            w.look(n as f64, left);
            let code = |w: &mut World, pid| w.row(n as f64, pid).fail.map(|f| f.code);
            assert_eq!(code(&mut w, 2), Some("slow"));
            assert_eq!(code(&mut w, 3), Some("slow"));
            assert_eq!(code(&mut w, 9), None);
            assert_eq!(w.rows(n as f64).len(), 4);
        }
        // forced: what is remembered stays that of the server
        for pid in [2, 3] {
            let e = w.press(8.0, &id(pid)).unwrap();
            assert_eq!(e.fail.unwrap().ask, Yes::Force);
            let mut own = w.stopped(pid, 3000);
            own.ways[0].line.0 = "python train.py".into();
            w.s.ready(&id(pid), own);
            w.done(9.0, &id(pid), Ok(()));
        }
        w.look(9.1, vec![]);
        assert_eq!(w.seen(9.1), [(3000, Is::Stopped, ""), SYSTEM]);
        let e = w.rows(9.1).remove(0);
        assert_eq!((&e.name, &e.cmd), (&before.name, &before.cmd));
        assert_eq!(w.s.line(&e.id).unwrap().0, "node server.js");
        assert_eq!(w.snapshot(9.1).restartable, 1);
        let (stopped, _) = w.s.open(&e.id, w.at(10.0)).ok().unwrap();
        assert_eq!(stopped.pids[0], (PID + 1, 100));
        w.s.refused(&e.id, Fail::new("exited", ""), w.at(10.5));
        // the user opened the server in a terminal
        let server = w.proc(7, 0, "uvicorn main:app");
        w.look(11.0, vec![(server, &[3000])]);
        w.look(12.0, vec![]);
        assert_eq!(w.seen(12.0), [SYSTEM]);
    }

    #[test]
    fn what_went_down_with_it() {
        let mut w = World::new();
        let pair = |helper: u32, name: &str| Pair {
            runner: (PID + 80, 100),
            helper: (PID + helper, 100),
            name: name.into(),
        };
        let two = |w: &World| vec![(w.node(1), &[3000][..]), (w.node(2), &[3001][..])];
        w.look(0.0, two(&w));
        for (pid, port) in [(1, 3000), (2, 3001)] {
            let mut stopped = w.stopped(pid, port);
            stopped.beside = vec![pair(81, "tsup")];
            stopped.by = Some((PID + 85, 100));
            stopped.all = ("npm run dev".into(), true, "/shop".into());
            w.ready(1.0, pid, stopped);
        }
        w.done(1.0, &id(1), Ok(()));
        w.done(1.0, &id(2), Ok(()));
        // not before it is known
        w.look(2.9, vec![]);
        assert!(w.rows(2.9).iter().all(|e| e.rest.is_none()));
        w.look(3.1, vec![]);
        let rows = w.rows(3.1);
        let rest = rows[0].rest.clone().unwrap();
        assert_eq!((rest.gone, rest.still), (vec!["tsup".to_string()], vec![]));
        assert_eq!((&*rest.line, &*rest.dir), ("npm run dev", "/shop"));
        assert!(rest.whole && rows[1].rest.is_none());
        // what opened all of it still runs: that command would open a second one
        let npm = |w: &World| (w.proc(85, 0, "npm run dev"), &[][..]);
        w.look(4.0, vec![npm(&w)]);
        assert_eq!(w.rows(4.0)[0].rest.as_ref().unwrap().line, "");
        // the helper still runs, with nothing left to help
        let runner = (w.proc(80, 0, "concurrently a b"), &[][..]);
        let helper = (w.proc(81, 80, "tsup --watch"), &[][..]);
        w.look(5.0, vec![runner, helper]);
        let rest = w.rows(5.0)[0].rest.clone().unwrap();
        assert_eq!(rest.still, ["concurrently", "tsup"]);
        w.s.open(&id(1), w.at(6.0)).ok().unwrap();
        assert!(w.rows(6.0)[0].rest.is_none());
    }

    #[test]
    fn the_way_that_opens_no_helper_twice() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        let mut stopped = w.stopped(1, 3000);
        let mut whole = stopped.ways[0].clone();
        whole.line.0 = "npm run dev".into();
        whole.wait = vec![(PID + 8, 100)];
        stopped.ways.insert(0, whole);
        w.ready(1.0, 1, stopped);
        w.done(1.0, &id(1), Ok(()));
        w.look(2.0, vec![(w.proc(8, 0, "tailwindcss --watch"), &[])]);
        assert_eq!(w.s.line(&id(1)).unwrap().0, "node server.js");
        w.look(3.0, vec![]);
        assert_eq!(w.s.line(&id(1)).unwrap().0, "npm run dev");
    }

    #[test]
    fn only_its_command_is_left() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        let mut stopped = w.stopped(1, 3000);
        stopped.ways[0].recipe = None;
        stopped.ways[0].line = ("npm run dev".into(), false);
        w.ready(1.0, 1, stopped);
        w.done(1.0, &id(1), Ok(()));
        w.look(2.0, vec![]);
        assert_eq!(w.rows(2.0)[0].again, Again::Copy);
        assert_eq!(w.snapshot(2.0).restartable, 0);
        assert_eq!(w.s.line(&id(1)), Some(("npm run dev".into(), false)));
    }

    #[test]
    fn docker_that_is_slow_or_silent() {
        let mut w = World::new();
        let desktop = |w: &World| vec![(w.proc(4, 0, "com.docker.backend"), &[6379][..])];
        w.look(0.0, desktop(&w));
        // it never told which container it is
        assert_eq!(w.snapshot(0.0).docker, "slow");
        assert_eq!(w.rows(0.0)[0].locked, Some("docker"));
        w.docker(1.0, Docker::Slow);
        assert_eq!(w.rows(1.0)[0].locked, Some("docker"));
        w.docker(2.0, Docker::Ready(vec![container("cache", 6379)]));
        let cache = |w: &mut World, at| {
            let mut rows = w.rows(at).into_iter();
            rows.find(|e| e.id == "docker:id-of-cache")
        };
        assert_eq!(w.snapshot(2.0).docker, "ready");
        assert_eq!(cache(&mut w, 2.0).unwrap().mem, None);
        // it tells that later, and until then it is not "not known"
        assert!(w.snapshot(2.0).reading);
        w.s.memory([("id-of-cache".to_string(), 7)].into());
        assert!(!w.snapshot(2.0).reading);
        assert_eq!(cache(&mut w, 2.0).unwrap().mem, Some(7));
        w.docker(3.0, Docker::Slow);
        assert_eq!(w.snapshot(3.0).docker, "slow");
        assert_eq!(cache(&mut w, 3.0).unwrap().mem, Some(7));
        // no new look at the ports, so no new time
        assert_eq!(w.snapshot(3.0).at, 0);
        // an answer that was asked for before that one
        w.docker(1.5, Docker::Off);
        assert_eq!(w.snapshot(3.0).docker, "slow");
        w.docker(4.0, Docker::Off);
        assert_eq!(
            (w.snapshot(4.0).docker, cache(&mut w, 4.0).is_none()),
            ("off", true)
        );
    }

    #[test]
    fn a_container_that_stopped_can_start() {
        let mut w = World::new();
        let desktop = |w: &World| vec![(w.proc(4, 0, "com.docker.backend"), &[6379][..])];
        w.look(0.0, desktop(&w));
        w.docker(0.5, Docker::Ready(vec![container("cache", 6379)]));
        let cache = "docker:id-of-cache";
        let (_, given) = w.s.press(cache, w.at(1.0)).ok().unwrap();
        assert_eq!(given.unwrap().name, "cache");
        let way = Way {
            recipe: None,
            ..w.stopped(4, 6379).ways[0].clone()
        };
        let ways = vec![way];
        w.s.ready(
            cache,
            Stopped {
                ways,
                ..w.stopped(4, 6379)
            },
        );
        w.done(2.0, cache, Ok(()));
        assert!(w.s.watched(w.at(2.1)).is_none());
        // Docker has not been asked again
        w.look(2.1, vec![]);
        let stopped = (6379, Is::Stopped, "");
        assert!(w.seen(2.1).contains(&stopped));
        w.docker(3.0, Docker::Ready(vec![]));
        assert!(w.seen(3.0).contains(&stopped));
        assert_eq!(w.snapshot(3.0).restartable, 1);
        let start = |w: &mut World, secs| {
            let (_, given) = w.s.open(cache, w.at(secs)).ok().unwrap();
            assert_eq!(given.unwrap().name, "cache");
            w.s.answered(cache, None, w.at(secs + 0.5));
            w.look(secs + 0.6, vec![]);
            assert!(w.seen(secs + 0.6).contains(&(6379, Is::Starting, "")));
        };
        // it ended at once
        start(&mut w, 4.0);
        w.docker(4.7, Docker::Ready(vec![]));
        assert!(w.seen(4.7).contains(&(6379, Is::Stopped, "exited")));
        start(&mut w, 5.0);
        w.s.docker(Docker::Ready(vec![container("cache", 6379)]), w.at(5.7));
        w.look(5.8, desktop(&w));
        assert!(w.seen(5.8).contains(&(6379, Is::Running, "")));
        assert_eq!(w.snapshot(5.8).restartable, 0);
    }

    #[test]
    fn no_environment_leaves() {
        let mut w = World::new();
        let two = vec![(w.node(1), &[3000][..]), (w.node(2), &[3001][..])];
        w.look(0.0, two);
        w.stop(1.0, 1, 3000, vec![(w.node(2), &[3001])]);
        let text = serde_json::to_string(&w.snapshot(4.0)).unwrap();
        assert!(text.contains("server.js") && !text.contains(SECRET));
        // every port that is in use, whoever has it
        assert!(text.contains(r#""taken":[22,3001]"#));
    }

    #[test]
    fn a_stop_is_pressed_once() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        w.press(1.0, &id(1)).unwrap();
        assert_eq!(w.seen(1.0), [(3000, Is::Stopping, ""), SYSTEM]);
        assert_eq!(w.press(1.1, &id(1)).err().unwrap().code, "busy");
        w.done(2.0, &id(1), Err(Fail::new("denied", "")));
        assert_eq!(w.seen(2.0), [(3000, Is::Running, "denied"), SYSTEM]);
        w.look(3.0, vec![(w.node(1), &[3000])]);
        assert_eq!(w.seen(3.0), [(3000, Is::Running, "denied"), SYSTEM]);
        assert_eq!(w.press(4.0, "1:1").err().unwrap().code, "changed");
        // nothing was stopped, so nothing is kept
        w.look(5.0, vec![]);
        assert_eq!(w.seen(5.0), [SYSTEM]);
    }

    #[test]
    fn nothing_is_stopped_while_an_update_is_installed() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000]), (w.node(2), &[3001])]);
        w.press(1.0, &id(1)).unwrap();
        // not before a stop is over, and until then the others can be stopped
        assert!(!w.s.shut(w.at(1.1)));
        w.press(1.2, &id(2)).unwrap();
        w.done(2.0, &id(1), Err(Fail::new("denied", "")));
        assert!(!w.s.shut(w.at(2.0)));
        w.done(2.0, &id(2), Err(Fail::new("denied", "")));
        assert!(w.s.shut(w.at(2.1)));
        assert_eq!(w.press(2.2, &id(1)).err().unwrap().code, "updating");
        w.s.reopen();
        assert!(w.press(2.3, &id(1)).is_ok());

        // what else ends with a stopped row
        let mut w = World::new();
        let set = w.starting();
        w.answered(3.0, set, None);
        assert!(w.s.shut(w.at(3.0 + SWEEP.as_secs_f64())));
        let at = w.at(9.0);
        assert_eq!(w.s.closing(&id(1), at).err().unwrap().code, "updating");
        assert_eq!(w.s.keeper(&id(1), at).err().unwrap().code, "updating");
        w.s.reopen();
        assert!(w.s.closing(&id(1), at).is_ok());
    }

    #[test]
    fn each_row_of_one_press_has_its_own_end() {
        let mut w = World::new();
        let two = |w: &World| vec![(w.node(1), &[3000][..]), (w.node(2), &[3001][..])];
        w.look(0.0, two(&w));
        w.ready(1.0, 1, w.stopped(1, 3000));
        w.ready(1.0, 2, w.stopped(2, 3001));
        w.done(2.0, &id(1), Ok(()));
        let one = [(3000, Is::Stopped, ""), (3001, Is::Stopping, ""), SYSTEM];
        assert_eq!(w.seen(2.0), one);
        w.done(3.0, &id(2), Err(ask("slow", Yes::Force)));
        assert_eq!(w.seen(3.0)[1], (3001, Is::Running, "slow"));
    }

    #[test]
    fn one_of_several_programs_of_an_app() {
        let mut w = World::new();
        let app = |w: &World, pid| {
            let cwd = Some("/".into());
            Proc {
                cwd,
                ..w.proc(pid, 0, "claude")
            }
        };
        let two = |w: &World| vec![(app(w, 1), &[4001][..]), (app(w, 2), &[4002][..])];
        w.look(0.0, two(&w));
        assert_eq!(w.snapshot(0.0).entries[0].many.len(), 2);
        w.ready(1.0, 1, w.stopped(1, 4001));
        assert_eq!(w.snapshot(1.0).entries[0].many[0].state, Is::Stopping);
        w.done(2.0, &id(1), Ok(()));
        w.look(2.1, vec![(app(&w, 2), &[4002])]);
        let rows = w.snapshot(2.1).entries;
        let states: Vec<_> = rows.iter().map(|e| (e.state, e.many.len())).collect();
        let want = [(Is::Stopped, 0), (Is::Running, 0), (Is::Running, 0)];
        assert_eq!(states, want);
    }

    #[test]
    fn a_stop_that_worked_later() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        w.ready(1.0, 1, w.stopped(1, 3000));
        w.done(2.0, &id(1), Err(ask("shared", Yes::Warned)));
        assert_eq!(w.seen(61.9)[0], (3000, Is::Running, "shared"));
        assert_eq!(w.s.agreed(&id(1), Yes::Warned, w.at(61.9)), Yes::Warned);
        assert_eq!(w.s.agreed(&id(1), Yes::Force, w.at(61.9)), Yes::No);
        // too old to say yes to
        assert_eq!(w.s.agreed(&id(1), Yes::Warned, w.at(62.0)), Yes::No);
        assert_eq!(w.seen(62.0)[0], (3000, Is::Running, ""));
        assert_eq!(w.press(62.0, &id(1)).unwrap().fail, None);
        w.done(62.5, &id(1), Err(Fail::new("denied", "")));
        w.look(63.0, vec![]);
        assert_eq!(w.seen(63.0), [(3000, Is::Stopped, ""), SYSTEM]);
        assert!(w.s.open(&id(1), w.at(64.0)).is_ok());
    }

    #[test]
    fn who_has_the_port_now() {
        let mut w = World::new();
        w.starting();
        w.look(3.0, vec![(w.proc(2, 0, "node other.js"), &[3000])]);
        let name = w.row(3.0, 2).name;
        assert_ne!(name, "node");
        let taken = Fail::new("taken", "node");
        let told = w.s.refused(&id(1), taken.clone(), w.at(3.1));
        assert_eq!(told.detail, name);
        // the reason is there to be read, and then the row hides
        assert!(w.seen(3.1).contains(&(3000, Is::Stopped, "taken")));
        assert!(!w.seen(64.0).iter().any(|row| row.1 == Is::Stopped));
        w.look(65.0, vec![]);
        w.s.open(&id(1), w.at(66.0)).ok().unwrap();
        assert_eq!(w.s.refused(&id(1), taken, w.at(66.1)).detail, "node");
    }

    #[test]
    fn when_to_look() {
        let mut w = World::new();
        w.look(0.0, vec![(w.node(1), &[3000])]);
        assert!(!w.s.due(false, w.at(1.0)));
        assert!(w.s.due(true, w.at(1.0)));
        w.stop(1.0, 1, 3000, vec![]);
        assert!(w.s.due(false, w.at(2.9)));
        assert!(!w.s.due(false, w.at(3.1)));
        // Docker, when a port of its programs changed, or after a while
        assert!(w.s.asks(w.at(4.0)));
        assert!(!w.s.asks(w.at(6.0)));
        w.look(7.0, vec![(w.proc(4, 0, "com.docker.backend"), &[6379])]);
        assert!(w.s.asks(w.at(7.0)));
        assert!(!w.s.asks(w.at(16.9)));
        assert!(w.s.asks(w.at(17.0)));
        // the helpers of a dev server get 3 seconds
        assert!(w.s.settling(w.at(4.0)));
        assert!(!w.s.settling(w.at(4.5)));
    }

    #[test]
    fn an_older_look_changes_nothing() {
        let mut w = World::new();
        w.look(2.0, vec![(w.node(1), &[3000])]);
        w.look(1.0, vec![]);
        assert_eq!((w.seen(2.0).len(), w.snapshot(2.0).at), (2, 2000));
        // no new time without its rows
        w.s.read(scan(vec![]), w.at(2.5), 2500);
        assert_eq!((w.seen(2.6).len(), w.snapshot(2.6).at), (2, 2000));
        // rows that were made from an older look
        let (turn, ..) = w.s.input().unwrap();
        w.look(3.0, vec![]);
        assert!(w.s.settle(turn, vec![], w.at(3.0)).is_none());
    }
}
