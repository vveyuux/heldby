//! The rows of the screens: whose each port is, its project and icon, and what may be done with it.

use crate::chain::{self, DATABASES, LANGS, MEMORY};
use crate::docker::{same_engine, Container, Docker};
use crate::icons::{self, Face, Hit};
use crate::rerun::{self, Recipe, COPY_ONLY};
use crate::scan::{Fail, Proc, Raw, Scan};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

// No Debug: a command can have a password in it.
#[derive(Serialize, Clone)]
pub struct Entry {
    /// `docker:<id>`, `<pid>:<started>`, `port:<port>` when nobody knows whose it is, or `group:<name>`.
    pub id: String,
    pub ports: Vec<u16>,
    /// Can be empty when nobody knows whose it is.
    pub name: String,
    /// The path of the project, `compose:<project>` or `apps`. It never changes, `project` is the name to show.
    pub group: String,
    pub project: String,
    pub kind: Kind,
    pub face: Face,
    pub cmd: String,
    pub dir: String,
    /// 0 = unknown
    pub started: u64,
    pub mem: Option<u64>,
    pub old: bool,
    /// Only this kind is ever forced without asking.
    pub dev: bool,
    pub db: bool,
    /// Why it cannot be stopped.
    pub locked: Option<&'static str>,
    pub state: State,
    pub again: Again,
    pub fail: Option<Fail>,
    pub keeper: Option<String>,
    pub rest: Option<Rest>,
    pub cancel: bool,
    /// The rows of one app that are shown as this one.
    pub many: Vec<Entry>,
}

/// What a stopped row took with it or left behind, and the command that opens all of it in `dir`.
#[derive(Serialize, Clone)]
pub struct Rest {
    pub gone: Vec<String>,
    pub still: Vec<String>,
    pub line: String,
    pub whole: bool,
    pub dir: String,
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Project,
    App,
    System,
    Unknown,
}

/// What brings a row back: its switch, its command to copy, or nothing.
#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
pub enum Again {
    Switch,
    Copy,
    No,
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
pub enum State {
    Running,
    Starting,
    Stopping,
    Stopped,
}

/// In the name of the image of a database. One too many is only never forced.
#[rustfmt::skip]
pub const DB_IMAGES: &[&str] = &[
    "postgres", "mysql", "mariadb", "mongo", "redis", "valkey", "mssql", "etcd", "cockroach",
    "clickhouse", "influx", "couchdb", "neo4j", "cassandra", "elasticsearch", "opensearch",
    "kafka", "postgis", "timescale", "pgvector", "chroma", "qdrant", "weaviate", "milvus",
    "meilisearch", "typesense", "surreal", "arango", "questdb", "oracle", "db2", "couchbase",
    "dynamodb", "scylla", "keydb", "dragonfly", "tidb", "tikv", "yugabyte", "firebird",
    "rethinkdb", "rabbitmq", "minio", "redpanda", "pulsar", "activemq", "azure-sql", "azurite",
    "consul", "convex", "dolt", "ferretdb", "immudb", "kvrocks", "localstack", "mosquitto", "nats",
    "orientdb", "ravendb", "rqlite", "rustfs", "seaweedfs", "solr", "temporal", "tigerbeetle",
    "vault", "victoria", "zookeeper",
];

/// The rows, in the order of the screens: projects by name, then apps, then what only a search finds.
pub fn entries(
    scan: &Scan,
    docker: &Docker,
    names: &BTreeMap<String, String>,
    now: u64,
) -> Vec<Entry> {
    arranged(flat(scan, docker, names, now))
}

/// The same without order, and each program by itself.
pub fn flat(
    scan: &Scan,
    docker: &Docker,
    names: &BTreeMap<String, String>,
    now: u64,
) -> Vec<Entry> {
    rows(roots(), scan, docker, names, now)
}

/// In the order of the screens, and the running programs of one app as one row.
pub fn arranged(rows: Vec<Entry>) -> Vec<Entry> {
    sorted(folded(sorted(rows)))
}

/// The folder of the project that a program in `cwd` belongs to. dotnet = see `dotnet()`.
pub fn root(cwd: &Path, dotnet: bool) -> Option<PathBuf> {
    roots().place(cwd, dotnet).map(|place| place.root)
}

/// Does .NET run this? Only then a folder may be read, because a Mac asks the user for it.
pub fn dotnet(p: &Proc, scan: &Scan) -> bool {
    let mut up = std::iter::successors(Some(p), |p| scan.parent(p));
    up.any(|p| chain::kind(p) == "dotnet")
}

#[derive(Clone)]
struct Place {
    root: PathBuf,
    /// Of the part of the project: the nearest folder that says what is in it.
    name: String,
}

/// Which folders are projects, as long as something runs in them.
struct Roots {
    homes: Vec<PathBuf>,
    kept: Mutex<Kept>,
}

#[derive(Default)]
struct Kept {
    /// By `cwd` and `dotnet`. None is only kept for .NET, whose folders are read: any other can become a project at any time.
    places: HashMap<(PathBuf, bool), Option<Place>>,
    /// What held a port the last time.
    seen: HashSet<(u32, u64)>,
}

fn roots() -> &'static Roots {
    static ROOTS: OnceLock<Roots> = OnceLock::new();
    ROOTS.get_or_init(|| {
        let home = std::env::home_dir().unwrap_or_default();
        let real = chain::real(&home.to_string_lossy()).map(PathBuf::from);
        Roots::new([Some(home), real].into_iter().flatten().collect())
    })
}

impl Roots {
    fn new(homes: Vec<PathBuf>) -> Roots {
        Roots {
            homes,
            kept: Mutex::default(),
        }
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn place(&self, cwd: &Path, dotnet: bool) -> Option<Place> {
        let key = (cwd.to_path_buf(), dotnet);
        if let Some(place) = self.kept().places.get(&key) {
            return place.clone();
        }
        let place = self.look(cwd, dotnet);
        if place.is_some() || dotnet {
            self.kept().places.insert(key, place.clone());
        }
        place
    }

    /// Of a container. What a .NET program found in this folder counts too, but the folder is not read for it.
    fn compose(&self, dir: &Path) -> Option<Place> {
        let known = self.kept().places.get(&(dir.to_path_buf(), true)).cloned();
        known.flatten().or_else(|| self.place(dir, false))
    }

    /// Forgets the folders that nothing runs in, and that one was no project when something new runs there.
    fn forget(&self, raws: &[Raw], containers: &[Container]) {
        let id = |raw: &Raw| (raw.proc.pid, raw.proc.started);
        let kept = &mut *self.kept();
        let before = std::mem::replace(&mut kept.seen, raws.iter().map(id).collect());
        let new = raws.iter().filter(|raw| !before.contains(&id(raw)));
        let new: HashSet<&Path> = new.filter_map(|raw| raw.proc.cwd.as_deref()).collect();
        let here = raws.iter().filter_map(|raw| raw.proc.cwd.as_deref());
        let here: HashSet<&Path> = here
            .chain(containers.iter().filter_map(|c| c.dir.as_deref()))
            .collect();
        kept.places.retain(|(cwd, _), place| {
            here.contains(&**cwd) && (place.is_some() || !new.contains(&**cwd))
        });
    }

    fn look(&self, cwd: &Path, dotnet: bool) -> Option<Place> {
        const SHARED: &[&str] = &["/opt/homebrew", "/usr/local", "/home/linuxbrew"];
        #[rustfmt::skip]
        const SIGNS: &[&str] = &[
            "package.json", "go.mod", "pyproject.toml", "requirements.txt", "Cargo.toml",
            "composer.json", "Gemfile", "pom.xml", "build.gradle", "build.gradle.kts", "deno.json",
        ];
        let text = cwd.to_string_lossy();
        let shared = SHARED.iter().any(|x| chain::after_root(&text, x).is_some());
        // a path without a root would be looked up in the folder of HeldBy
        if shared || !cwd.has_root() {
            return None;
        }
        // Windows puts a \ at the end
        let cwd: PathBuf = cwd.components().collect();
        // also what the home folder is in
        let home = |folder: &Path| {
            let mut homes = self.homes.iter().map(|home| home.to_string_lossy());
            homes.any(|home| chain::after_root(&home, &folder.to_string_lossy()).is_some())
        };
        let folders = || {
            let up = cwd.ancestors();
            up.take_while(|folder| folder.parent().is_some() && !home(folder))
        };
        let project = |file: std::fs::DirEntry| {
            let file = file.path();
            file.extension()
                .is_some_and(|e| e == "csproj" || e == "sln")
        };
        let git = folders().find(|folder| folder.join(".git").exists());
        let mut inside =
            folders().take_while(|folder| git.is_none_or(|git| folder.starts_with(git)));
        let near = inside.find(|folder| {
            SIGNS.iter().any(|sign| folder.join(sign).exists())
                || dotnet
                    && match folder.read_dir() {
                        Ok(files) => files.flatten().any(project),
                        // the user said no: the folder it runs in is the best guess
                        Err(e) => e.kind() == ErrorKind::PermissionDenied && *folder == cwd,
                    }
        });
        let root = git.or(near)?;
        let real = chain::real(&root.to_string_lossy());
        Some(Place {
            root: real.map_or(root.into(), PathBuf::from),
            name: last(near.unwrap_or(root)),
        })
    }
}

fn last(folder: &Path) -> String {
    let name = folder.file_name().unwrap_or_default();
    name.to_string_lossy().into()
}

fn rows(
    roots: &Roots,
    scan: &Scan,
    docker: &Docker,
    names: &BTreeMap<String, String>,
    now: u64,
) -> Vec<Entry> {
    let containers: &[Container] = match docker {
        Docker::Ready(all) => all,
        _ => &[],
    };
    roots.forget(&scan.raws, containers);
    let raws = scan.raws.iter().map(|raw| {
        let place = raw.proc.cwd.as_ref();
        let place = place.and_then(|cwd| roots.place(cwd, dotnet(&raw.proc, scan)));
        let by = relay(&raw.proc, scan, place.as_ref().map(|p| &*p.root));
        (raw, place, by)
    });
    let raws: Vec<(&Raw, Option<Place>, Option<&str>)> = raws.collect();
    let same = |c: &Container, raw: &Raw| same_engine(&c.host, &raw.proc.name);
    // Another program can hold the number of a container that Docker could not give it.
    let reached = |c: &Container, port: u16| {
        let mut held = raws.iter().filter(|(raw, ..)| raw.ports.contains(&port));
        let mut by = held.clone();
        by.any(|(raw, _, by)| by.is_some() && same(c, raw))
            // docker-proxy belongs to root, so on Linux nobody can say who holds it
            // shortcut: a program of the user on the same number hides the container, compare the addresses when that happens to someone
            || cfg!(target_os = "linux") && held.next().is_none() && scan.taken.contains(&port)
    };
    let containers = containers.iter().map(|c| {
        let ports = c.ports.iter().copied().filter(|port| reached(c, *port));
        (c, ports.collect::<Vec<u16>>())
    });
    let containers: Vec<_> = containers.filter(|(_, on)| !on.is_empty()).collect();

    let mut rows: Vec<Entry> = containers
        .iter()
        .map(|(c, ports)| contained(c, ports.clone(), roots, names))
        .collect();
    for (raw, place, by) in &raws {
        let shown = |port: &u16| {
            let mut all = containers.iter();
            by.is_some() && all.any(|(c, ports)| ports.contains(port) && same(c, raw))
        };
        let ports: Vec<u16> = raw.ports.iter().copied().filter(|p| !shown(p)).collect();
        if !ports.is_empty() {
            rows.push(running(raw, ports, place.as_ref(), *by, scan, names, now));
        }
    }
    let known: BTreeSet<u16> = rows.iter().flat_map(|e| e.ports.clone()).collect();
    let hidden = scan.taken.difference(&known);
    rows.extend(hidden.map(|port| {
        let name = scan.names.get(port).cloned().unwrap_or_default();
        nobody(format!("port:{port}"), vec![*port], name)
    }));

    rows
}

/// It passes on the ports of something else, so it is never stopped: "docker" or "wsl".
pub(crate) fn relay(p: &Proc, scan: &Scan, root: Option<&Path>) -> Option<&'static str> {
    if p.boxed || chain::forwarder(p, scan, root) {
        return Some("docker");
    }
    let mut names = chain::names(p).iter();
    names.any(|n| n == "wslrelay").then_some("wsl")
}

/// A program that came with the system. What the user runs with it is not.
fn system(p: &Proc, root: Option<&Path>) -> bool {
    let kind = chain::kind(p);
    if LANGS.contains(&kind) || kind == "ssh" || chain::tool(p, root) {
        return false;
    }
    let windows = std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into());
    let mut folders = vec!["/System", "/usr/libexec", "/usr/lib/systemd", &windows];
    if cfg!(target_os = "macos") {
        folders.push("/usr/sbin");
    }
    let exe = p.exe.as_ref().map_or("".into(), |e| e.to_string_lossy());
    folders.iter().any(|x| chain::after_root(&exe, x).is_some())
}

/// The row of a port that nobody knows, and what the others start from.
fn nobody(id: String, ports: Vec<u16>, name: String) -> Entry {
    Entry {
        id,
        ports,
        group: "apps".into(),
        project: "apps".into(),
        kind: Kind::Unknown,
        face: letter(&name),
        name,
        cmd: String::new(),
        dir: String::new(),
        started: 0,
        mem: None,
        old: false,
        dev: false,
        db: false,
        locked: Some("other_user"),
        state: State::Running,
        again: Again::No,
        fail: None,
        keeper: None,
        rest: None,
        cancel: false,
        many: vec![],
    }
}

fn letter(name: &str) -> Face {
    let first = name.chars().flat_map(char::to_uppercase).next();
    Face::Letter(first.unwrap_or('?'))
}

fn set(slug: Option<String>, name: &str) -> Face {
    slug.map_or_else(|| letter(name), Face::Set)
}

fn contained(
    c: &Container,
    ports: Vec<u16>,
    roots: &Roots,
    names: &BTreeMap<String, String>,
) -> Entry {
    let image = c.image.to_lowercase();
    let row = nobody(format!("docker:{}", c.id), ports, c.name.clone());
    let mut row = Entry {
        kind: Kind::App,
        face: match c.cluster {
            Some(_) => Face::Set("kubernetes".into()),
            None => set(icons::image(&image), &c.name),
        },
        cmd: c.image.clone(),
        started: c.started,
        db: DB_IMAGES.iter().any(|name| image.contains(name)) || {
            let mut words = c.cmd.iter().flat_map(|a| a.split(['/', ' ']));
            words.any(|word| DATABASES.contains(&word))
        },
        locked: None,
        again: if c.rm { Again::No } else { Again::Switch },
        ..row
    };
    let memory = image.split(['/', ':', '-']).any(|w| MEMORY.contains(&w));
    if let (Some(project), false) = (&c.project, memory) {
        let dir = c.dir.as_deref();
        row.kind = Kind::Project;
        row.dir = dir.map_or("".into(), |dir| dir.to_string_lossy().into());
        row.group = match dir.and_then(|dir| roots.compose(dir)) {
            Some(place) => place.root.to_string_lossy().into(),
            None => format!("compose:{project}"),
        };
        named(&mut row, names);
    }
    row
}

/// A project has the name of its folder, or the one that the user gave it.
pub(crate) fn named(row: &mut Entry, names: &BTreeMap<String, String>) {
    let compose = row.group.strip_prefix("compose:").map(String::from);
    let own = || compose.unwrap_or_else(|| last(Path::new(&row.group)));
    row.project = names.get(&row.group).cloned().unwrap_or_else(own);
}

/// What the row is, why it cannot be stopped, and whether it is a dev server. by = see `relay()`, stops = see `chain::signals()`
pub(crate) fn verdict(
    raw: &Raw,
    by: Option<&'static str>,
    stops: &[(u32, u64)],
    scan: &Scan,
    root: Option<&Path>,
) -> (Kind, Option<&'static str>, bool) {
    let p = &raw.proc;
    let (project, dev) = chain::judge(p.pid, &raw.pids, scan, root);
    let (kind, locked) = match by {
        Some(by) => (Kind::App, Some(by)),
        // it holds the ports of others, such as IIS Express
        None if p.pid == 4 && p.name == "System" => (Kind::System, Some("windows")),
        None if system(p, root) => {
            let control = chain::names(p)[0] == "controlcenter";
            let airplay = control && raw.ports.iter().any(|port| [5000, 7000].contains(port));
            let why = if airplay { "airplay" } else { "system" };
            (Kind::System, Some(why))
        }
        // of another user, or HeldBy itself
        None if stops.is_empty() => (Kind::Unknown, Some("other_user")),
        None if project => (Kind::Project, None),
        None => (Kind::App, None),
    };
    (kind, locked, dev && locked.is_none())
}

fn running(
    raw: &Raw,
    ports: Vec<u16>,
    place: Option<&Place>,
    by: Option<&'static str>,
    scan: &Scan,
    names: &BTreeMap<String, String>,
    now: u64,
) -> Entry {
    let p = &raw.proc;
    let root = place.map(|place| &*place.root);
    let stops = chain::signals(raw, scan, root);
    let (kind, locked, dev) = verdict(raw, by, &stops, scan, root);
    let chain = chain::chain(p.pid, &raw.pids, scan, root);
    let procs = || chain.iter().filter_map(|pid| scan.procs.get(pid));
    let hits: Vec<Hit> = procs().map(|p| icons::command(p, root)).collect();
    let (name, face) = match (by, place) {
        (Some("wsl"), _) => ("WSL".into(), letter("WSL")),
        (Some(_), _) => ("Docker".into(), Face::Set("docker".into())),
        _ if chain::forward(p).is_some() => (
            chain::forward(p).unwrap_or_default(),
            Face::Set("kubernetes".into()),
        ),
        (None, Some(place)) if kind == Kind::Project => {
            (place.name.clone(), face(&hits, p, &place.name))
        }
        _ => {
            let name = called(p, root);
            let face = face(&hits, p, &name);
            (name, face)
        }
    };
    let copy = || {
        let mut names = procs().flat_map(chain::names);
        names.any(|n| COPY_ONLY.contains(&&**n))
            || Recipe::of(&chain, scan, &ports, dev, root).is_none()
    };
    let again = match locked {
        Some(_) => Again::No,
        None if copy() => Again::Copy,
        None => Again::Switch,
    };
    let goes = stops.iter().map(|(pid, _)| pid).chain(&raw.pids);
    let goes: BTreeSet<&u32> = goes.collect();
    let mem = goes.iter().filter_map(|pid| Some(scan.procs.get(pid)?.mem));
    let mut row = Entry {
        kind,
        face,
        // the top one alone: under npm run dev the next one is only the shell that it opened
        cmd: rerun::text(chain[0], scan),
        dir: p
            .cwd
            .as_ref()
            .map_or("".into(), |cwd| cwd.to_string_lossy().into()),
        started: p.started,
        mem: Some(mem.sum()),
        old: dev && again == Again::Switch && p.started != 0 && now > p.started + 86_400,
        dev,
        db: chain::database(p),
        locked,
        again,
        ..nobody(format!("{}:{}", p.pid, p.started), ports, name)
    };
    if let (Kind::Project, Some(root)) = (kind, root) {
        row.group = root.to_string_lossy().into();
        named(&mut row, names);
    }
    row
}

/// From the one that says most to the one that says least.
fn face(hits: &[Hit], p: &Proc, name: &str) -> Face {
    let first = |of: fn(&Hit) -> &Option<String>| hits.iter().find_map(|hit| of(hit).clone());
    match first(|hit| &hit.framework).or_else(|| first(|hit| &hit.tool)) {
        Some(slug) => Face::Set(slug),
        None if p.app => Face::App,
        None => set(first(|hit| &hit.runtime), name),
    }
}

/// The name of a program that is of no project.
fn called(p: &Proc, root: Option<&Path>) -> String {
    let name = &chain::names(p)[0];
    // claude is Claude Code, but adb is not Android
    let plain = |x: &str| x.to_lowercase().replace(|c: char| !c.is_alphanumeric(), "");
    let title = icons::tool_name(p, root).filter(|title| {
        let (title, name) = (plain(title), plain(name));
        title.starts_with(&name) || name.starts_with(&title)
    });
    if let Some(title) = title {
        return title;
    }
    if !p.app {
        return name.clone();
    }
    // the outer one: a helper is an app inside of the app
    let folders = p.exe.iter().flat_map(|exe| exe.ancestors());
    let app = folders.filter(|folder| folder.extension().is_some_and(|e| e == "app"));
    let app = app.last().and_then(Path::file_stem);
    let file = || p.name.strip_suffix(".exe").unwrap_or(&p.name).into();
    app.map_or_else(file, |app| app.to_string_lossy().into())
}

/// The programs of one app as one row, which has no switch. What cannot be stopped keeps its own row, with its reason.
fn folded(rows: Vec<Entry>) -> Vec<Entry> {
    let on = |e: &Entry| [State::Running, State::Stopping].contains(&e.state);
    let app = |e: &Entry| e.kind == Kind::App && e.locked.is_none() && on(e);
    let (apps, mut rows): (Vec<Entry>, Vec<Entry>) = rows
        .into_iter()
        .partition(|e| app(e) && !e.id.starts_with("docker:"));
    let mut same: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
    for app in apps {
        same.entry(app.name.clone()).or_default().push(app);
    }
    for (name, mut many) in same {
        if many.len() == 1 {
            rows.append(&mut many);
            continue;
        }
        let ports: BTreeSet<u16> = many.iter().flat_map(|e| e.ports.clone()).collect();
        rows.push(Entry {
            kind: Kind::App,
            face: many[0].face.clone(),
            cmd: many[0].cmd.clone(),
            started: many.iter().map(|e| e.started).min().unwrap_or(0),
            mem: many.iter().map(|e| e.mem).sum(),
            locked: Some("group"),
            many,
            ..nobody(format!("group:{name}"), ports.into_iter().collect(), name)
        });
    }
    rows
}

/// By nothing that changes while a program runs, so no row moves under the mouse.
fn sorted(mut rows: Vec<Entry>) -> Vec<Entry> {
    rows.sort_by_cached_key(|e| {
        let last = match e.kind {
            Kind::Project => 0,
            Kind::App => 1,
            Kind::System | Kind::Unknown => 2,
        };
        let project = e.project.to_lowercase();
        (last, project, e.group.clone(), e.ports[0], e.id.clone())
    });
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    /// Added to every pid, so that none of them is the pid of this test.
    const UP: u32 = 1 << 30;
    const NOW: u64 = 1_800_000_000;
    const DAY: u64 = 86_400;
    const NODE: &str = "/usr/bin/node";
    const DESKTOP: &str = "unix:///Users/x/.docker/run/docker.sock";

    /// As the screens get them.
    fn rows(
        roots: &Roots,
        scan: &Scan,
        docker: &Docker,
        names: &BTreeMap<String, String>,
        now: u64,
    ) -> Vec<Entry> {
        arranged(super::rows(roots, scan, docker, names, now))
    }

    /// A home folder on this disk.
    struct World {
        _keep: TempDir,
        home: PathBuf,
        roots: Roots,
    }

    impl World {
        /// With these files in it, or folders when they end with /.
        fn new(files: &[&str]) -> World {
            let keep = tempfile::Builder::new().prefix("heldby").tempdir().unwrap();
            let home = chain::real(&keep.path().to_string_lossy()).unwrap();
            let world = World {
                _keep: keep,
                roots: Roots::new(vec![PathBuf::from(&home)]),
                home: home.into(),
            };
            for file in files {
                let path = world.at(file);
                if file.ends_with('/') {
                    std::fs::create_dir_all(path).unwrap();
                } else {
                    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                    std::fs::write(path, "").unwrap();
                }
            }
            world
        }

        /// A repo at ~/shop.
        fn shop() -> World {
            World::new(&["shop/.git/"])
        }

        fn at(&self, path: &str) -> PathBuf {
            let parts = path.split('/').filter(|p| !p.is_empty());
            parts.fold(self.home.clone(), |at, part| at.join(part))
        }

        fn text(&self, path: &str) -> String {
            self.at(path).to_string_lossy().into()
        }

        /// ~ in the command is the home folder.
        fn proc(&self, pid: u32, parent: u32, cmd: &str, cwd: &str) -> Proc {
            let home = self.home.to_string_lossy();
            let cmd: Vec<String> = cmd.split(' ').map(|a| a.replace('~', &home)).collect();
            let exe = match &*cmd[0] {
                lang if LANGS.contains(&lang) => format!("/usr/bin/{lang}"),
                name => name.into(),
            };
            Proc {
                pid: pid + UP,
                parent: Some(parent + UP),
                started: NOW - 60,
                name: exe.rsplit(['/', '\\']).next().unwrap().into(),
                exe: Some(exe.into()),
                cmd: cmd.iter().map(Into::into).collect(),
                whole: true,
                cwd: Some(self.at(cwd)),
                env: vec!["SECRET=hunter2".into()],
                mem: 1000,
                same_user: true,
                session: None,
                boxed: false,
                app: false,
                memo: Default::default(),
            }
        }

        /// A program of node that wrote this over its command.
        fn title(&self, pid: u32, parent: u32, title: &str, cwd: &str) -> Proc {
            Proc {
                name: "node".into(),
                exe: Some(NODE.into()),
                cmd: vec![title.into()],
                whole: false,
                env: vec![],
                ..self.proc(pid, parent, "node", cwd)
            }
        }

        fn all(&self, procs: Vec<(Proc, &[u16])>) -> Vec<Entry> {
            self.with(procs, &Docker::Missing)
        }

        fn with(&self, procs: Vec<(Proc, &[u16])>, docker: &Docker) -> Vec<Entry> {
            rows(&self.roots, &scan(procs), docker, &BTreeMap::new(), NOW)
        }

        /// The only row of these.
        fn one(&self, procs: Vec<(Proc, &[u16])>) -> Entry {
            let mut rows = self.all(procs);
            assert_eq!(rows.len(), 1);
            rows.remove(0)
        }
    }

    fn scan(procs: Vec<(Proc, &[u16])>) -> Scan {
        let held = procs.iter().filter(|(_, ports)| !ports.is_empty());
        let ports: HashMap<u32, Vec<u16>> = held.map(|(p, on)| (p.pid, on.to_vec())).collect();
        chain::join(chain::raws(Scan {
            raws: vec![],
            taken: ports.values().flatten().copied().collect(),
            names: HashMap::new(),
            ports,
            procs: procs.into_iter().map(|(p, _)| (p.pid, p)).collect(),
            cut: HashSet::new(),
            mine: HashMap::new(),
            tree: Default::default(),
        }))
    }

    fn container(name: &str, image: &str, ports: &[u16]) -> Container {
        Container {
            id: format!("id-of-{name}"),
            name: name.into(),
            image: image.into(),
            project: None,
            dir: None,
            cluster: None,
            cmd: vec!["/entry.sh".into()],
            ports: ports.to_vec(),
            started: NOW - 3 * DAY,
            rm: false,
            signal: "SIGTERM".into(),
            host: DESKTOP.into(),
        }
    }

    fn compose(name: &str, image: &str, ports: &[u16], dir: PathBuf) -> Container {
        Container {
            project: Some("shop".into()),
            dir: Some(dir),
            ..container(name, image, ports)
        }
    }

    /// The program of Docker Desktop that holds the ports of its containers.
    fn backend(w: &World) -> Proc {
        let exe = "/Applications/Docker.app/Contents/MacOS/com.docker.backend";
        let mut p = w.proc(90, 0, exe, "");
        (p.cwd, p.app) = (Some("/".into()), true);
        p
    }

    fn look(rows: &[Entry]) -> Vec<(&str, &[u16], Option<&str>)> {
        rows.iter()
            .map(|e| (&*e.name, &*e.ports, e.locked))
            .collect()
    }

    #[test]
    fn a_port_of_docker_is_of_its_container() {
        let w = World::new(&[]);
        let held = || vec![(backend(&w), &[5434, 8025][..])];
        let ready = Docker::Ready(vec![container("shop-db", "postgres:17", &[5434])]);
        let rows = w.with(held(), &ready);
        assert_eq!(
            look(&rows),
            [
                ("shop-db", &[5434][..], None),
                ("Docker", &[8025], Some("docker")),
            ]
        );
        assert_eq!(rows[0].id, "docker:id-of-shop-db");
        assert_eq!(rows[0].cmd, "postgres:17");
        assert_eq!(rows[0].face, Face::Set("postgresql".into()));
        assert_eq!((rows[0].started, rows[0].mem), (NOW - 3 * DAY, None));
        assert!(!rows[0].old && !rows[0].dev);
        assert_eq!(rows[1].again, Again::No);
        for docker in [Docker::Missing, Docker::Off, Docker::Slow] {
            let rows = w.with(held(), &docker);
            assert_eq!(look(&rows), [("Docker", &[5434, 8025][..], Some("docker"))]);
        }
    }

    #[test]
    fn a_container_only_gets_the_ports_of_its_docker() {
        let w = World::shop();
        let ready = Docker::Ready(vec![container("web", "nginx:1", &[5432, 8080])]);
        // held by nobody known: docker-proxy belongs to root on Linux
        let mut hidden = scan(vec![]);
        hidden.taken = [5432].into();
        let rows = rows(&w.roots, &hidden, &ready, &BTreeMap::new(), NOW);
        if cfg!(target_os = "linux") {
            assert_eq!(look(&rows), [("web", &[5432][..], None)]);
        } else {
            assert_eq!(look(&rows), [("", &[5432][..], Some("other_user"))]);
            assert_eq!(rows[0].kind, Kind::Unknown);
        }
        // a program of the user
        let rows = w.with(
            vec![(w.proc(1, 0, "node server.js", "shop"), &[5432])],
            &ready,
        );
        assert_eq!(look(&rows), [("shop", &[5432][..], None)]);
        // the other one of two Dockers
        let colima = Container {
            host: "unix:///Users/x/.colima/default/docker.sock".into(),
            ..container("web", "nginx:1", &[5432])
        };
        let rows = w.with(vec![(backend(&w), &[5432])], &Docker::Ready(vec![colima]));
        assert_eq!(look(&rows), [("Docker", &[5432][..], Some("docker"))]);
        // both on one number: only the port of the first Docker is explained
        let lima = "/opt/homebrew/bin/limactl hostagent";
        let both = vec![
            (backend(&w), &[5432][..]),
            (w.proc(1, 0, lima, ""), &[5432]),
        ];
        let rows = w.with(both, &ready);
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|e| e.locked == Some("docker")));
        // a container without a network of its own
        let mut inside = w.proc(1, 0, "/usr/sbin/nginx", "");
        inside.boxed = true;
        let row = w.one(vec![(inside, &[80])]);
        assert_eq!(row.locked, Some("docker"));
    }

    /// Their owners forbid the logos, not the names.
    #[test]
    fn a_program_without_an_icon_keeps_its_proper_name() {
        let w = World::new(&[]);
        for (cmd, name) in [("codex", "Codex"), ("/usr/sbin/mysqld", "MySQL")] {
            let row = w.one(vec![(w.proc(1, 0, cmd, ""), &[3000])]);
            assert_eq!(row.name, name, "{cmd}");
        }
    }

    #[test]
    fn a_forward_has_the_name_of_where_it_leads() {
        let w = World::new(&[]);
        let row = |cmd: &str| w.one(vec![(w.proc(1, 0, cmd, ""), &[8080])]);
        for cmd in [
            "kubectl port-forward svc/api 8080:80",
            "kubectl port-forward -n shop --context=dev svc/api 8080:80",
            "/usr/local/bin/kubectl -n shop port-forward --address 0.0.0.0 svc/api :80",
            "kubectl port-forward -nshop --insecure-skip-tls-verify svc/api 8080:80",
            "oc port-forward svc/api 80",
        ] {
            let row = row(cmd);
            assert_eq!(row.name, "svc/api", "{cmd}");
            assert_eq!(row.face, Face::Set("kubernetes".into()));
        }
        for cmd in [
            "kubectl proxy",
            "kubectl port-forward",
            "ssh port-forward svc/api",
        ] {
            assert_ne!(row(cmd).name, "svc/api", "{cmd}");
        }
    }

    #[test]
    fn knows_a_container_that_is_a_database() {
        let w = World::new(&[]);
        let row = |c: Container| {
            let port = c.ports.clone();
            w.with(vec![(backend(&w), &port)], &Docker::Ready(vec![c]))
                .remove(0)
        };
        for image in [
            "mongo:7",
            "redis:8",
            "valkey/valkey:8",
            "mcr.microsoft.com/mssql/server:2022-latest",
            "pgvector/pgvector:pg17",
            "bitnami/postgresql:17",
            "timescale/timescaledb:latest-pg17",
            "mysql:8",
            "hashicorp/vault:1.21",
            "dolthub/dolt-sql-server:2",
            "mcr.microsoft.com/azure-sql-edge:latest",
        ] {
            assert!(row(container("x", image, &[1000])).db, "{image}");
        }
        assert!(!row(container("x", "nginx:1", &[1000])).db);
        // only its command says so
        for cmd in [
            &["docker-entrypoint.sh", "mysqld"][..],
            &["/usr/sbin/mysqld"],
            &["sh", "-c", "migrate && redis-server --port 1000"],
        ] {
            let mut own = container("x", "shop-data", &[1000]);
            own.cmd = cmd.iter().map(|a| a.to_string()).collect();
            assert!(row(own).db, "{cmd:?}");
        }
        let mut gone = container("x", "nginx:1", &[1000]);
        assert_eq!(row(gone.clone()).again, Again::Switch);
        gone.rm = true;
        assert_eq!(row(gone).again, Again::No);
    }

    #[test]
    fn what_is_not_ours_is_locked() {
        let w = World::shop();
        let mut hidden = scan(vec![]);
        hidden.taken = [22].into();
        let row = &rows(&w.roots, &hidden, &Docker::Missing, &BTreeMap::new(), NOW)[0];
        assert_eq!((&*row.id, row.kind), ("port:22", Kind::Unknown));
        assert_eq!((row.locked, row.again), (Some("other_user"), Again::No));
        assert_eq!(row.name, "");
        hidden.names = [(22, "Remote Login (ssh)".to_string())].into();
        let row = &rows(&w.roots, &hidden, &Docker::Missing, &BTreeMap::new(), NOW)[0];
        assert_eq!((&*row.id, &*row.name), ("port:22", "Remote Login (ssh)"));
        assert_eq!(row.locked, Some("other_user"));
        // Windows shows the programs of others, and one of them can be HeldBy
        let mut other = w.proc(1, 0, "node server.js", "shop");
        (other.same_user, other.started) = (false, NOW - 3 * DAY);
        let mut me = w.proc(1, 0, "node server.js", "shop");
        me.pid = std::process::id();
        for p in [other, me] {
            let row = w.one(vec![(p, &[3000])]);
            assert_eq!((row.kind, &*row.group), (Kind::Unknown, "apps"));
            assert_eq!((row.locked, row.again), (Some("other_user"), Again::No));
            assert!(!row.dev && !row.old);
        }
        // without its file nobody can say that this one is of the system
        let mut service = w.proc(1, 0, "svchost.exe", "");
        (service.same_user, service.started) = (false, 0);
        (service.exe, service.cwd) = (None, None);
        let row = w.one(vec![(service, &[135])]);
        assert_eq!((row.locked, row.kind), (Some("other_user"), Kind::Unknown));
        assert_eq!(row.name, "svchost");
        let mut windows = w.proc(1, 0, "System", "");
        (windows.pid, windows.same_user) = (4, false);
        (windows.exe, windows.cwd) = (None, None);
        let row = w.one(vec![(windows, &[8080])]);
        assert_eq!((row.locked, row.kind), (Some("windows"), Kind::System));
    }

    #[test]
    fn many_of_one_app_are_one_row() {
        let w = World::shop();
        let claude = |n: u32| Proc {
            exe: Some("/x/claude/versions/2.1.358".into()),
            mem: 10,
            started: NOW - 100 + n as u64,
            ..w.proc(n, 0, "claude", "shop")
        };
        let row = w.one(vec![(claude(1), &[5001])]);
        assert_eq!((row.kind, &*row.group), (Kind::App, "apps"));
        assert_eq!((&*row.name, row.locked), ("Claude Code", None));
        assert_eq!(row.face, Face::Set("claudecode".into()));
        let ports: Vec<[u16; 1]> = (0..19).map(|n| [5000 + n]).collect();
        let mut held: Vec<_> = (1..=18)
            .map(|n| (claude(n), &ports[n as usize][..]))
            .collect();
        let row = w.one(held.clone());
        assert_eq!((&*row.id, row.many.len()), ("group:Claude Code", 18));
        assert_eq!((row.locked, row.again), (Some("group"), Again::No));
        assert_eq!(row.ports, (5001..=5018).collect::<Vec<u16>>());
        assert_eq!((row.mem, row.started), (Some(180), NOW - 99));
        let inside = |e: &Entry| (e.ports[0], e.locked, e.many.len());
        assert_eq!(inside(&row.many[0]), (5001, None, 0));
        // one that cannot be stopped keeps its own row and its reason, and so does a container
        held[0].0.same_user = false;
        held.push((backend(&w), &[6000]));
        let c = container("Claude Code", "shop-ai", &[6000]);
        let rows = w.with(held, &Docker::Ready(vec![c]));
        let many: Vec<usize> = rows.iter().map(|e| e.many.len()).collect();
        assert_eq!(many, [17, 0, 0]);
    }

    #[test]
    fn a_repo_and_its_compose_are_one_project() {
        let w = World::new(&["shop/.git/", "shop/infra/", "bare/"]);
        let of = |c: Container| {
            let held = vec![
                (backend(&w), &[6379][..]),
                (w.proc(1, 0, "node server.js", "shop/web"), &[3000]),
            ];
            let rows = w.with(held, &Docker::Ready(vec![c]));
            let at = |port| {
                let row = rows.iter().find(|e| e.ports == [port]).unwrap();
                (row.kind, row.group.clone(), row.project.clone())
            };
            (at(3000), at(6379))
        };
        let shop = (Kind::Project, w.text("shop"), "shop".to_string());
        let apps = (Kind::App, "apps".to_string(), "apps".to_string());
        let db = |dir| compose("shop-db", "redis:8", &[6379], dir);
        assert_eq!(of(db(w.at("shop/infra"))), (shop.clone(), shop.clone()));
        // not in a repo
        let alone = (
            Kind::Project,
            "compose:shop".to_string(),
            "shop".to_string(),
        );
        for dir in [w.at("bare"), w.home.clone(), "/gone/x".into()] {
            assert_eq!(of(db(dir)).1, alone);
        }
        // Supabase names a project without a folder
        let mut run = db(w.at("shop"));
        run.dir = None;
        assert_eq!(of(run.clone()).1, alone);
        run.project = None;
        assert_eq!(of(run).1, apps);
        // keeps its work in memory
        for image in ["jupyter/base-notebook", "rayproject/ray:2"] {
            let c = compose("lab", image, &[6379], w.at("shop"));
            assert_eq!(of(c).1, apps, "{image}");
        }
    }

    #[test]
    fn a_solution_and_its_compose_are_one_project() {
        let w = World::new(&["shop/Shop.sln"]);
        let db = || compose("shop-db", "redis:8", &[6379], w.at("shop"));
        let groups = |held| {
            let rows = w.with(held, &Docker::Ready(vec![db()]));
            rows.into_iter().map(|e| e.group).collect::<Vec<_>>()
        };
        // no folder is read for a container
        assert_eq!(groups(vec![(backend(&w), &[6379])]), ["compose:shop"]);
        let mut held = vec![
            (backend(&w), &[6379][..]),
            (w.proc(1, 0, "dotnet run", "shop"), &[5000]),
        ];
        assert_eq!(groups(held.clone()), [w.text("shop"), w.text("shop")]);
        held.reverse();
        assert_eq!(groups(held), [w.text("shop"), w.text("shop")]);
    }

    #[test]
    fn a_folder_can_become_a_project() {
        let w = World::new(&["new/", "late/", "api/"]);
        // an agent stays there all day
        let mut held = vec![(w.proc(1, 0, "claude", "new"), &[5001][..])];
        assert_eq!(w.one(held.clone()).kind, Kind::App);
        std::fs::write(w.at("new/package.json"), "").unwrap();
        std::fs::create_dir(w.at("new/.git")).unwrap();
        held.push((w.proc(2, 0, "node server.js", "new"), &[3000]));
        let rows = w.all(held);
        assert_eq!((rows[0].kind, &*rows[0].name), (Kind::Project, "new"));
        assert!(rows[0].dev);
        assert_eq!(rows[0].group, w.text("new"));
        // nor does it take a new program
        let late = || vec![(w.proc(5, 0, "node server.js", "late"), &[3000][..])];
        assert_eq!(w.one(late()).kind, Kind::App);
        std::fs::write(w.at("late/package.json"), "").unwrap();
        assert_eq!(w.one(late()).kind, Kind::Project);
        // but a folder of .NET is only read again for something new
        let mut held = vec![(w.proc(3, 0, "dotnet run", "api"), &[5000][..])];
        assert_eq!(w.one(held.clone()).kind, Kind::App);
        std::fs::write(w.at("api/Api.csproj"), "").unwrap();
        assert_eq!(w.one(held.clone()).kind, Kind::App);
        held.push((w.proc(4, 0, "dotnet run", "api"), &[5002]));
        for row in w.all(held) {
            assert_eq!((row.kind, &*row.name), (Kind::Project, "api"));
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_is_the_same_project() {
        let w = World::shop();
        std::os::unix::fs::symlink(w.at("shop"), w.at("link")).unwrap();
        let place = w.roots.place(&w.at("link"), false).unwrap();
        assert_eq!(place.root, w.at("shop"));
    }

    #[test]
    fn a_project_can_have_another_name() {
        let w = World::new(&["my-app/.git/", "my-app-v2/.git/"]);
        let held = || {
            vec![
                (w.proc(1, 0, "node server.js", "my-app"), &[3001][..]),
                (w.proc(2, 0, "node server.js", "my-app-v2"), &[3000]),
                (backend(&w), &[6379]),
            ]
        };
        let c = compose("db", "redis:8", &[6379], w.at("bare"));
        let rows = |names: &[(String, &str)]| {
            let names = names.iter().map(|(k, v)| (k.clone(), v.to_string()));
            let docker = Docker::Ready(vec![c.clone()]);
            rows(&w.roots, &scan(held()), &docker, &names.collect(), NOW)
                .into_iter()
                .map(|e| (e.project, e.group, e.name))
                .collect::<Vec<_>>()
        };
        let (one, two) = (w.text("my-app"), w.text("my-app-v2"));
        let row = |project: &str, group: &str, name: &str| {
            (project.to_string(), group.to_string(), name.to_string())
        };
        let own = rows(&[(two.clone(), "Shop"), ("compose:shop".into(), "Data")]);
        assert_eq!(own[0], row("Data", "compose:shop", "db"));
        assert_eq!(own[1], row("my-app", &one, "my-app"));
        assert_eq!(own[2], row("Shop", &two, "my-app-v2"));
        // the same name twice is still two projects
        let same = rows(&[(one.clone(), "Shop"), (two.clone(), "Shop")]);
        assert_eq!(same[0], row("Shop", &one, "my-app"));
        assert_eq!(same[1], row("Shop", &two, "my-app-v2"));
    }

    #[test]
    fn a_part_of_a_repo_has_the_name_of_its_folder() {
        let w = World::new(&[
            "shop/.git/",
            "shop/package.json",
            "shop/apps/web/package.json",
            "shop/apps/web/src/",
            "shop/api/go.mod",
            "shop/docs/",
            "tools/package.json",
            "tools/sub/.git/",
            "lone/package.json",
            "lone/src/",
        ]);
        for (cwd, project, name) in [
            ("shop/apps/web", "shop", "web"),
            ("shop/apps/web/src", "shop", "web"),
            ("shop/api", "shop", "api"),
            ("shop/docs", "shop", "shop"),
            // a repo ends at its own folder
            ("tools/sub", "tools/sub", "sub"),
            ("lone/src", "lone", "lone"),
        ] {
            let row = w.one(vec![(w.proc(1, 0, "node server.js", cwd), &[3000])]);
            assert_eq!((row.group, &*row.name), (w.text(project), name), "{cwd}");
            let last = project.rsplit('/').next().unwrap();
            assert_eq!(row.project, last, "{cwd}");
            assert_eq!(row.dir, w.text(cwd));
        }
    }

    #[test]
    fn says_the_same_as_the_rules() {
        let w = World::new(&["shop/.git/", "shop/app/main.py"]);
        let p = |cmd: &str| w.proc(1, 0, cmd, "shop");
        let under =
            |parent: Proc, cmd: &str| vec![(w.proc(2, 1, cmd, "shop"), &[3000][..]), (parent, &[])];
        let alone = |cmd: &str| vec![(p(cmd), &[3000][..])];
        let agent = "node /opt/homebrew/bin/some-agent serve";
        let app = |name: &'static str| (Kind::App, false, name);
        let (job, dev) = (
            (Kind::Project, false, "shop"),
            (Kind::Project, true, "shop"),
        );
        for (held, want) in [
            (alone("/usr/bin/ssh -L 1:2:3 h"), app("ssh")),
            (
                alone("/opt/homebrew/bin/kubectl proxy"),
                app("kubectl"),
            ),
            (alone(agent), app("some-agent")),
            (alone("python -m some_agent"), app("some_agent")),
            (under(p("npx some-agent serve"), agent), app("some-agent")),
            (
                under(w.title(1, 0, "npm exec some-agent serve", "shop"), agent),
                app("some-agent"),
            ),
            (vec![(w.title(1, 0, "my-api", "shop"), &[3000])], job),
            (alone("node node_modules/.bin/x"), job),
            (alone("java -cp build/classes:/x/lib.jar Main"), job),
            (alone("python -m app.main"), job),
            (alone("~/shop/target/debug/arc"), job),
            (under(p("go run ."), "/tmp/go-build1/b001/exe/main"), job),
            (alone("node serve.mjs"), dev),
            (alone("node server.js"), dev),
            (
                alone("python -m ipykernel_launcher"),
                app("ipykernel_launcher"),
            ),
            (
                under(p("torchrun train.py"), "python train.py"),
                app("train"),
            ),
        ] {
            let s = scan(held.clone());
            let holder = &s.raws[0].proc;
            let cmd = holder.cmd.join(std::ffi::OsStr::new(" "));
            let root = w.at("shop");
            let judged = chain::judge(holder.pid, &s.raws[0].pids, &s, Some(&root));
            let row = w.one(held);
            assert_eq!((row.kind, row.dev, &*row.name), want, "{cmd:?}");
            assert_eq!((row.kind == Kind::Project, row.dev), judged, "{cmd:?}");
            assert!(!row.old && row.locked.is_none(), "{cmd:?}");
        }
    }

    #[test]
    fn only_a_forgotten_dev_server_is_old() {
        let w = World::shop();
        let aged = |mut held: Vec<(Proc, &'static [u16])>, age: u64| {
            for (p, _) in &mut held {
                p.started = NOW - age;
            }
            w.one(held)
        };
        let p = |pid, parent, cmd| w.proc(pid, parent, cmd, "shop");
        let server = || vec![(p(1, 0, "node server.js"), &[3000][..])];
        assert!(aged(server(), DAY + 1).old);
        assert!(!aged(server(), DAY - 1).old);
        // it could not be opened again
        let mut lost = server();
        lost[0].0.env = vec![];
        let row = aged(lost, 3 * DAY);
        assert_eq!((row.dev, row.again, row.old), (true, Again::Copy, false));
        // nobody knows since when
        let row = aged(server(), NOW);
        assert!(row.dev && !row.old);
        for held in [
            vec![(p(1, 0, "python train.py"), &[3000][..])],
            vec![
                (w.title(1, 0, "npm run scrape", "shop"), &[]),
                (p(2, 1, "node scrape.mjs"), &[3000]),
            ],
            vec![
                (p(1, 0, "cargo run"), &[]),
                (p(2, 1, "~/shop/target/debug/shop"), &[3000]),
            ],
        ] {
            let row = aged(held, 3 * DAY);
            assert_eq!((row.kind, row.again), (Kind::Project, Again::Switch));
            assert!(!row.dev && !row.old, "{}", row.cmd);
        }
        let chroma = "python ~/shop/.venv/bin/chroma run";
        let row = aged(vec![(p(1, 0, chroma), &[8000])], 3 * DAY);
        assert_eq!((row.kind, row.db), (Kind::Project, true));
        assert!(!row.dev && !row.old);
    }

    /// The PATH can have a folder on a network that does not answer, and a look has to come back.
    #[test]
    fn a_look_searches_no_path() {
        let searched = || rerun::SEARCHED.with(|n| n.replace(0));
        let w = World::shop();
        let mut node = w.proc(1, 0, "node server.js", "shop");
        let file = "/Program Files/nodejs/node";
        (node.cmd[0], node.exe) = (file.into(), Some(file.into()));
        node.env = vec!["PATH=/Program Files/nodejs".into()];
        let held = || vec![(node.clone(), &[3000][..])];
        searched();
        let row = w.one(held());
        assert_eq!(
            (searched(), row.cmd.contains(file)),
            (0, true),
            "{}",
            row.cmd
        );
        // only the command to copy does, and only on Windows
        let _ = rerun::line(&[node.pid], &scan(held()));
        assert_eq!(searched(), cfg!(windows) as u32);
    }

    #[test]
    fn a_database_of_homebrew_is_an_app() {
        let w = World::new(&[]);
        let mut redis = w.proc(1, 0, "/opt/homebrew/bin/redis-server", "");
        (redis.cwd, redis.started) = (Some("/opt/homebrew/var".into()), NOW - 3 * DAY);
        let row = w.one(vec![(redis, &[6379])]);
        assert_eq!((row.kind, row.locked), (Kind::App, None));
        assert!(row.db && !row.old);
        assert_eq!(row.name, "Redis");
        // whatever is there: Homebrew itself is a repo
        for folder in [
            "/opt/homebrew",
            "/usr/local/x",
            "/home/linuxbrew/.linuxbrew",
        ] {
            assert!(root(Path::new(folder), false).is_none());
        }
    }

    #[test]
    fn a_part_of_the_system_is_locked() {
        let w = World::shop();
        let of = |exe: &str, cwd| {
            let row = w.one(vec![(w.proc(1, 0, exe, cwd), &[49152])]);
            (row.kind, row.locked)
        };
        let system = (Kind::System, Some("system"));
        for exe in [
            "/System/Library/CoreServices/x",
            "/usr/libexec/rapportd",
            r"C:\Windows\System32\svchost.exe",
            r"c:\windows\system32\svchost.exe",
            "/usr/lib/systemd/systemd-resolved",
        ] {
            assert_eq!(of(exe, ""), system, "{exe}");
            assert_eq!(of(exe, "shop"), system, "{exe}");
        }
        // a known tool is a tool, wherever it is
        assert_eq!(of("/usr/libexec/postgres", ""), (Kind::App, None));
        // on Linux the user opened this one, or it would be of another user
        let app = (Kind::App, None);
        let mac = cfg!(target_os = "macos");
        assert_eq!(
            of("/usr/sbin/mosquitto", ""),
            if mac { system } else { app }
        );
        assert_eq!(of(r"C:\WindowsApps\x.exe", ""), app);
        assert_eq!(of(r"C:\Windows\System32\OpenSSH\ssh.exe", ""), app);
        for python in ["/usr/bin/python3", "/System/x/python3"] {
            let row = w.one(vec![(
                w.proc(1, 0, &format!("{python} main.py"), "shop"),
                &[8000],
            )]);
            assert_eq!((row.kind, row.locked), (Kind::Project, None));
        }
    }

    #[test]
    fn some_ports_have_a_reason_of_their_own() {
        let w = World::new(&[]);
        let exe = "/System/Library/CoreServices/ControlCenter.app/Contents/MacOS/ControlCenter";
        let mut control = w.proc(1, 0, exe, "");
        control.app = true;
        let row = w.one(vec![(control.clone(), &[5000, 7000])]);
        assert_eq!((row.kind, row.locked), (Kind::System, Some("airplay")));
        assert_eq!((&*row.name, row.face), ("ControlCenter", Face::App));
        let other = w.proc(1, 0, "/usr/libexec/other", "");
        for (p, port) in [(control, &[5001][..]), (other, &[5000])] {
            assert_eq!(w.one(vec![(p, port)]).locked, Some("system"));
        }

        let wsl = || w.proc(2, 0, r"C:\Windows\System32\wslrelay.exe", "");
        let row = w.one(vec![(wsl(), &[8080])]);
        assert_eq!((&*row.name, row.locked), ("WSL", Some("wsl")));
        assert_eq!(row.face, Face::Letter('W'));
        assert_eq!((row.kind, &*row.group), (Kind::App, "apps"));
        // both of them pass on the port of one container
        let c = container("web", "nginx:1", &[8080]);
        let held = vec![(backend(&w), &[8080][..]), (wsl(), &[8080])];
        let rows = w.with(held, &Docker::Ready(vec![c]));
        assert_eq!(look(&rows), [("web", &[8080][..], None)]);
    }

    #[test]
    fn an_app_is_not_of_the_folder_it_was_opened_in() {
        let w = World::shop();
        let app = |exe: &str| {
            let mut p = w.proc(1, 0, "x", "shop");
            p.name = exe.rsplit('/').next().unwrap().into();
            (p.cmd, p.exe) = (vec![exe.into()], Some(exe.into()));
            p.app = true;
            w.one(vec![(p, &[9222])])
        };
        let row = app("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
        assert_eq!((row.kind, &*row.group), (Kind::App, "apps"));
        assert_eq!((&*row.name, row.face), ("Google Chrome", Face::App));
        // the app, not the part of it that listens
        let row = app("/Applications/My Editor.app/Contents/Frameworks/My Editor Helper (Plugin).app/Contents/MacOS/My Editor Helper (Plugin)");
        assert_eq!(row.name, "My Editor");
        let own = w.text("shop/node_modules/electron/dist/Electron.app/Contents/MacOS/Electron");
        let row = app(&own);
        assert_eq!((row.kind, row.group), (Kind::Project, w.text("shop")));
    }

    #[test]
    fn the_icon_is_that_of_the_framework() {
        let w = World::shop();
        let next = w.one(vec![
            (w.title(1, 0, "npm run dev", "shop"), &[]),
            (
                w.proc(2, 1, "node ~/shop/node_modules/.bin/next dev", "shop"),
                &[],
            ),
            (w.title(3, 2, "next-server (v16.0.1)", "shop"), &[3000]),
        ]);
        assert_eq!(next.face, Face::Set("nextdotjs".into()));
        // its parent is the only one that says it
        let vite = w.one(vec![
            (
                w.proc(1, 0, "node ~/shop/node_modules/.bin/nodemon x", "shop"),
                &[],
            ),
            (w.proc(2, 1, "node index.js", "shop"), &[3000]),
        ]);
        assert_eq!(vite.face, Face::Set("nodemon".into()));
        let plain = |cmd| w.one(vec![(w.proc(1, 0, cmd, "shop"), &[3000])]).face;
        assert_eq!(plain("node index.js"), Face::Set("nodedotjs".into()));
        assert_eq!(plain("/x/some-agent"), Face::Letter('S'));
    }

    #[test]
    fn nothing_of_the_environment_is_shown() {
        let w = World::shop();
        let row = w.one(vec![
            (w.title(1, 0, "npm run dev", "shop"), &[]),
            (w.proc(2, 1, "node server.js", "shop"), &[3000]),
        ]);
        assert_eq!(row.cmd, "npm run dev");
        assert_eq!((&*row.name, row.again), ("shop", Again::Switch));
        // the names and values of src/api.ts
        let json = serde_json::to_value(&row).unwrap();
        assert!(!json.to_string().contains("hunter2"));
        let mut keys: Vec<&str> = json.as_object().unwrap().keys().map(|k| &**k).collect();
        keys.sort_unstable();
        let want = "again cancel cmd db dev dir face fail group id keeper kind locked many mem name old ports project rest started state";
        assert_eq!(keys.join(" "), want);
        for (key, want) in [
            ("again", "Switch"),
            ("kind", "Project"),
            ("state", "Running"),
        ] {
            assert_eq!(json[key], want);
        }
        assert_eq!(json["id"], format!("{}:{}", UP + 2, NOW - 60));
        assert_eq!(json["face"]["kind"], "Set");
    }

    #[test]
    fn counts_the_memory_that_comes_back() {
        let w = World::shop();
        let held = |cmd: &str| {
            let mut held = vec![
                (w.title(1, 0, "npm run dev", "shop"), &[][..]),
                (w.proc(2, 1, cmd, "shop"), &[3000]),
                (w.proc(3, 2, cmd, "shop"), &[3000]),
                (
                    w.proc(4, 2, "node ~/shop/node_modules/.bin/esbuild", "shop"),
                    &[],
                ),
                (w.proc(5, 2, "/usr/bin/mongod", "shop"), &[27017]),
            ];
            for (n, (p, _)) in held.iter_mut().enumerate() {
                p.mem = 10u64.pow(n as u32);
            }
            held
        };
        let mem = |cmd| {
            let rows = w.all(held(cmd));
            rows.iter().find(|e| e.ports == [3000]).unwrap().mem
        };
        assert_eq!(mem("node server.js"), Some(1111));
        // only asked itself, but all that holds the port has to go
        assert_eq!(mem("/x/some-agent"), Some(110));
    }

    #[test]
    fn a_project_of_dotnet_is_known_by_its_file() {
        let w = World::new(&["shop/src/Shop.Api/Shop.Api.csproj", "shop/Shop.sln"]);
        let held = |cwd| {
            vec![
                (w.proc(1, 0, "dotnet run", cwd), &[][..]),
                (
                    w.proc(2, 1, "~/shop/src/Shop.Api/bin/Debug/net8.0/Shop.Api", cwd),
                    &[5000],
                ),
            ]
        };
        let row = w.one(held("shop/src/Shop.Api"));
        assert_eq!((row.kind, &*row.name), (Kind::Project, "Shop.Api"));
        // no other folder is ever read
        let row = w.one(vec![(w.proc(1, 0, "node server.js", "shop"), &[5000])]);
        assert_eq!(row.kind, Kind::App);
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_may_not_be_read_is_the_project() {
        use std::os::unix::fs::PermissionsExt;
        let w = World::new(&["code/shop/x"]);
        let may = |mode| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(w.at("code/shop"), mode).unwrap();
        };
        may(0o000);
        let row = w.one(vec![(w.proc(1, 0, "dotnet run", "code/shop"), &[5000])]);
        may(0o755);
        assert_eq!((row.kind, &*row.name), (Kind::Project, "shop"));
        assert_eq!(row.group, w.text("code/shop"));
    }

    #[test]
    fn the_rows_keep_their_order() {
        let w = World::new(&["a/.git/", "b/.git/", "c/.git/"]);
        let held = |mem: u64| {
            let mut held = vec![
                (w.proc(1, 0, "node server.js", "a"), &[3009][..]),
                (w.proc(2, 0, "node server.js", "b"), &[3002]),
                (w.proc(3, 0, "node server.js", "b"), &[3001, 9000]),
                (w.proc(4, 0, "node server.js", "c"), &[3000]),
                (w.proc(5, 0, "/x/some-agent", ""), &[80]),
                (w.proc(6, 0, "/x/another", ""), &[81]),
                (w.proc(7, 0, "/usr/libexec/rapportd", ""), &[10]),
            ];
            for (n, (p, _)) in held.iter_mut().enumerate() {
                p.mem = (mem * n as u64) % 7;
            }
            held
        };
        let names = [(w.text("c"), "Alpha".into()), (w.text("b"), "alpha".into())];
        let order = |held| {
            let mut scan = scan(held);
            scan.taken.insert(11);
            let rows = rows(
                &w.roots,
                &scan,
                &Docker::Missing,
                &names.clone().into(),
                NOW,
            );
            rows.iter().map(|e| e.ports[0]).collect::<Vec<_>>()
        };
        let want = [3009, 3001, 3002, 3000, 80, 81, 10, 11];
        assert_eq!(order(held(1)), want);
        let mut turned = held(5);
        turned.reverse();
        assert_eq!(order(turned), want);
    }

    #[test]
    fn a_home_folder_is_no_project() {
        let w = World::new(&["package.json", ".git/", "scratch/"]);
        for cwd in ["scratch", ""] {
            let row = w.one(vec![(w.proc(1, 0, "node server.js", cwd), &[3000])]);
            assert_eq!((row.kind, &*row.group), (Kind::App, "apps"));
            assert_eq!((&*row.name, &*row.project), ("server", "apps"));
        }
        // nor is one above it, or a whole disk
        for folder in [
            w.home.parent().unwrap(),
            Path::new("/"),
            Path::new(r"C:\"),
            Path::new("x"),
        ] {
            assert!(w.roots.place(folder, false).is_none());
        }
        // nobody knows where it runs
        let mut lost = w.proc(1, 0, "node server.js", "");
        lost.cwd = None;
        let row = w.one(vec![(lost, &[3000])]);
        assert_eq!((row.kind, &*row.dir), (Kind::App, ""));
    }

    #[test]
    fn a_folder_can_have_any_name_or_be_gone() {
        let w = World::new(&["งาน ของฉัน/shop/package.json"]);
        let of = |cwd| {
            let row = w.one(vec![(w.proc(1, 0, "node server.js", cwd), &[3000])]);
            (row.kind, row.name)
        };
        let shop = "งาน ของฉัน/shop";
        assert_eq!(of(shop), (Kind::Project, "shop".into()));
        // deleted while it runs: still that project
        std::fs::remove_dir_all(w.at(shop)).unwrap();
        assert_eq!(of(shop), (Kind::Project, "shop".into()));
        // looked at again when something new runs there
        for cwd in ["gone/x", shop] {
            assert_eq!(of(cwd), (Kind::App, "server".into()));
        }
    }
}
