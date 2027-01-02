//! Reads the containers of the Docker on this computer, and stops or starts one of them.

use crate::chain;
use crate::scan::{run, Fail, Miss, Proc, Scan};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// No Debug: a command can have a password in it.
#[derive(Clone)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub project: Option<String>,
    pub dir: Option<PathBuf>,
    /// The Kubernetes cluster that it is a part of: what to warn of before a stop, and its name.
    pub cluster: Option<(&'static str, String)>,
    pub cmd: Vec<String>,
    /// On this computer, not in the container. Never empty.
    pub ports: Vec<u16>,
    /// 0 = unknown
    pub started: u64,
    /// Removes itself when it stops.
    pub rm: bool,
    pub signal: String,
    /// The Docker it was read from, with symlinks followed: /var/run/docker.sock can point to another one tomorrow.
    pub host: String,
}

#[derive(Clone)]
pub enum Docker {
    /// Not installed, or it speaks to another computer.
    Missing,
    Off,
    Slow,
    Ready(Vec<Container>),
}

/// Every container that is not stopped. Podman leaves out a paused one unless it is asked for.
#[rustfmt::skip]
const LIVE: &[&str] = &[
    "ps", "-q", "--no-trunc",
    "--filter", "status=running", "--filter", "status=paused", "--filter", "status=restarting",
];

/// For a stop or a start: a container can have its own, longer time to close.
pub const ACT: Duration = Duration::from_secs(60);
pub const LOOK: Duration = Duration::from_secs(10);

/// Which part of an endpoint belongs to the same Docker as which programs that hold its ports.
const ENGINES: &[(&[&str], &[&str])] = &[
    (&["/.docker/", "dockerDesktop"], &["com.docker.", "vpnkit"]),
    (&["/.orbstack/"], &["orbstack"]),
    (&["colima", "/.lima/", "/.rd/"], &["limactl", "ssh"]),
    (&["/.rd/"], &["host-switch"]),
    (&["podman"], &["gvproxy", "vfkit", "krunkit"]),
];

/// The labels with the name of a cluster, as kind, k3d and minikube write them. The last one does not work again when its container is only started.
const CLUSTERS: &[(&str, &str)] = &[
    ("io.x-k8s.kind.cluster", "cluster"),
    ("k3d.cluster", "cluster"),
    ("name.minikube.sigs.k8s.io", "minikube"),
];

/// The long options of `docker run` and `podman run` that take no value.
#[rustfmt::skip]
const SWITCHES: &[&str] = &[
    "detach", "disable-content-trust", "env-host", "help", "http-proxy", "init", "interactive",
    "no-healthcheck", "no-hostname", "no-hosts", "oom-kill-disable", "passwd", "privileged",
    "publish-all", "quiet", "read-only", "read-only-tmpfs", "replace", "rm", "rmi", "rootfs",
    "sig-proxy", "tls-verify", "tty", "use-api-socket",
];

pub fn list(limit: Duration) -> Docker {
    program().map_or(Docker::Missing, |docker| list_with(&docker, told(), limit))
}

/// How much each running container of this Docker uses, by its full id. Takes about 2 seconds.
pub fn memory(host: &str) -> HashMap<String, u64> {
    let text = program().and_then(|docker| {
        let format = "{{.ID}} {{.MemUsage}}";
        let args = ["stats", "--no-stream", "--no-trunc", "--format", format];
        ask(&docker, host, &args, LOOK).ok()
    });
    stats(&text.unwrap_or_default())
}

/// With `polite` it only asks, and false = still running after that time. Without it Docker forces it after a while.
pub fn stop(c: &Container, polite: Option<Duration>) -> Result<bool, Fail> {
    let Some(wait) = polite else {
        return end(c, &["stop", &c.id], ACT).map(|_| true);
    };
    // its own signal can be the one that forces, in any way that docker reads it
    let signal = c.signal.to_uppercase();
    if signal.trim_start_matches("SIG") == "KILL" || signal.parse() == Ok(9) {
        return Ok(false);
    }
    let until = Instant::now() + wait;
    end(c, &["kill", &format!("--signal={}", c.signal), &c.id], LOOK)?;
    while running(c)? {
        if Instant::now() >= until {
            return Ok(false);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Ok(true)
}

pub fn kill(c: &Container) -> Result<(), Fail> {
    end(c, &["kill", &c.id], ACT)
}

pub fn start(c: &Container) -> Result<(), Fail> {
    act(c, &["start", &c.id], ACT).map(|_| ())
}

/// Docker refuses to stop what has just ended, but then it is what was asked for.
fn end(c: &Container, args: &[&str], limit: Duration) -> Result<(), Fail> {
    match act(c, args, limit) {
        Err(fail) if !matches!(running(c), Ok(false)) => Err(fail),
        _ => Ok(()),
    }
}

// Not `inspect`, which fails for a container that removed itself like it does for a Docker that is off.
fn running(c: &Container) -> Result<bool, Fail> {
    let only = format!("id={}", c.id);
    act(c, &[LIVE, &["--filter", &only]].concat(), LOOK).map(|ids| !ids.trim().is_empty())
}

fn act(c: &Container, args: &[&str], limit: Duration) -> Result<String, Fail> {
    let fail = |detail: &str| Fail::new("docker_failed", detail.trim());
    // without a host docker would take its default, which can be another computer
    let docker = program().filter(|_| local(&c.host));
    let docker = docker.ok_or_else(|| fail("no docker"))?;
    ask(&docker, &c.host, args, limit).map_err(|miss| match miss {
        Miss::Late => fail("docker did not answer"),
        Miss::Failed(e) => fail(&e),
    })
}

/// The docker, docker compose or podman command that holds this container open, the top one: `docker compose up` is two processes.
// shortcut: a compose that got its file from COMPOSE_FILE is not found outside its folder, read `Proc.env` when someone needs it
pub fn opener(c: &Container, scan: &Scan) -> Option<u32> {
    let near = |p: &Proc| (p.started.abs_diff(c.started), p.pid);
    let all = scan.procs.values();
    // the best fit first, then the one that started with the container
    let found = all.filter_map(|p| Some((opened(c, p)?, near(p), p)));
    let mut top = found.min_by_key(|(fit, near, _)| (*fit, *near))?.2;
    let docker = |a: &&Proc| {
        let mut names = chain::names(a).iter();
        names.any(|n| chain::CLI.contains(&n.as_str()))
    };
    while let Some(up) = scan.parent(top).filter(docker) {
        top = up;
    }
    Some(top.pid)
}

/// How sure it is that a command opened a container, the best first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    /// By the name of the container or of its project
    Name,
    /// By its id, or by the folder of its project
    Exact,
    /// By its image, or in a folder below its project
    Near,
    /// By a compose file that nobody can find
    Guess,
}

fn opened(c: &Container, p: &Proc) -> Option<Fit> {
    let (docker, word) = chain::opens(p)?;
    let args = &chain::program(p).words;
    // after its word -p is a port
    let (before, after) = args.split_at(args.iter().position(|a| a == word)?);
    if docker.ends_with("-compose") || before.iter().any(|a| a == "compose") {
        return composed(c, p, before);
    }
    if word == "run" {
        let after = &after[1..];
        let image = image(after).unwrap_or(after.len());
        // what follows the image is for the program inside
        if let Some(name) = option(&after[..image], &["--name"]) {
            return (name == c.name).then_some(Fit::Name);
        }
        // The clock of the virtual machine can be a little behind. A container of compose has a folder: the image that compose built gives any other only the name of its project.
        let late = c.started != 0 && p.started > c.started + 5;
        let same = !c.image.is_empty() && after.get(image) == Some(&c.image);
        return (same && !late && c.dir.is_none()).then_some(Fit::Near);
    }
    let id = |a: &String| a.len() >= 12 && c.id.starts_with(a);
    match word {
        "start" if !c.name.is_empty() && args.contains(&c.name) => Some(Fit::Name),
        "start" => args.iter().any(id).then_some(Fit::Exact),
        _ => None,
    }
}

/// Where the image is in what follows `docker run`: the first word that is no option and no value of one.
fn image(args: &[String]) -> Option<usize> {
    let takes = |option: &str| match option.strip_prefix("--") {
        // nothing after a bare -- is an option
        Some("") => false,
        Some(name) => !name.contains('=') && !SWITCHES.contains(&name),
        // -itp 80:80, but not -it and not -p80:80
        None => option.trim_start_matches(|c| "-ditqP".contains(c)).len() == 1,
    };
    let mut value = false;
    args.iter().position(|arg| {
        let option = arg.starts_with('-');
        let found = !option && !value;
        value = option && takes(arg);
        found
    })
}

/// The same for a compose command with these options.
fn composed(c: &Container, p: &Proc, options: &[String]) -> Option<Fit> {
    let project = c.project.as_deref()?;
    if let Some(name) = option(options, &["-p", "--project-name"]) {
        return (name == project).then_some(Fit::Name);
    }
    let dir = c.dir.as_ref()?;
    let cwd = p.cwd.as_ref().map(|cwd| cwd.to_string_lossy());
    let cwd = cwd.unwrap_or_default();
    // without a folder it is the one of the first file, and - is no file
    let file = option(options, &["-f", "--file"]).filter(|f| *f != "-");
    let folder = option(options, &["--project-directory"]);
    let lost = |x: &str| x.contains("://") || cwd.is_empty() && !Path::new(x).has_root();
    if folder.or(file).is_some_and(lost) {
        return Some(Fit::Guess);
    }
    let at = match (folder, file) {
        (Some(folder), _) => chain::full(&cwd, folder),
        (None, Some(file)) => chain::full(&cwd, &format!("{file}/..")),
        (None, None) => cwd.into_owned(),
    };
    let same = chain::within(&dir.to_string_lossy(), Path::new(&at));
    let fit = if same { Fit::Exact } else { Fit::Near };
    chain::within(&at, dir).then_some(fit)
}

/// The value of the first of these options: `-p x`, `-px`, `--name x` or `--name=x`.
fn option<'a>(args: &'a [String], names: &[&str]) -> Option<&'a str> {
    args.iter().enumerate().find_map(|(i, arg)| {
        names.iter().find_map(|name| {
            let rest = arg.strip_prefix(name)?;
            match rest.strip_prefix('=') {
                None if rest.is_empty() => args.get(i + 1).map(String::as_str),
                None => (name.len() == 2).then_some(rest),
                value => value,
            }
        })
    })
}

/// Can the program that holds a port belong to the Docker of this endpoint? False only when both are known.
pub fn same_engine(endpoint: &str, holder: &str) -> bool {
    let holder = holder.to_lowercase();
    let sides = ENGINES.iter().map(|(ends, holders)| {
        (
            ends.iter().any(|e| endpoint.contains(e)),
            holders.iter().any(|h| holder.starts_with(h)),
        )
    });
    sides.clone().any(|(a, b)| a && b)
        || !sides.clone().any(|(a, _)| a)
        || !sides.clone().any(|(_, b)| b)
}

fn list_with(docker: &Path, told: Option<String>, limit: Duration) -> Docker {
    let until = Instant::now() + limit;
    let left = || until.saturating_duration_since(Instant::now());
    let host = match endpoint(docker, told, left()) {
        Ok(Some(host)) => host,
        Err(Miss::Late) => return Docker::Slow,
        Ok(None) | Err(Miss::Failed(_)) => return Docker::Missing,
    };
    // again when a container ended between the two questions
    for _ in 0..2 {
        let ids = match ask(docker, &host, LIVE, left()) {
            Ok(ids) => ids,
            Err(Miss::Late) => return Docker::Slow,
            Err(Miss::Failed(_)) => return Docker::Off,
        };
        let ids: Vec<&str> = ids.split_whitespace().collect();
        if ids.is_empty() {
            return Docker::Ready(vec![]);
        }
        let args = [&["inspect", "--type=container"], &ids[..]].concat();
        match ask(docker, &host, &args, left()) {
            Ok(text) => {
                let mut all = parse(&text);
                all.iter_mut().for_each(|c| c.host.clone_from(&host));
                return Docker::Ready(all);
            }
            Err(Miss::Late) => return Docker::Slow,
            Err(Miss::Failed(_)) => {}
        }
    }
    Docker::Slow
}

fn ask(docker: &Path, host: &str, args: &[&str], limit: Duration) -> Result<String, Miss> {
    run(docker, &[&["-H", host], args].concat(), limit)
}

fn told() -> Option<String> {
    std::env::var("DOCKER_HOST").ok().filter(|h| !h.is_empty())
}

/// Where the Docker of this computer listens. None = it is another computer.
fn endpoint(docker: &Path, told: Option<String>, limit: Duration) -> Result<Option<String>, Miss> {
    let host = match told {
        Some(host) => host,
        None => {
            let format = "{{.Endpoints.docker.Host}}";
            run(docker, &["context", "inspect", "--format", format], limit)?
        }
    };
    let host = host.trim();
    let real = host.strip_prefix("unix://").and_then(|path| {
        let path = Path::new(path).canonicalize().ok()?;
        Some(format!("unix://{}", path.to_str()?))
    });
    Ok(local(host).then(|| real.unwrap_or(host.into())))
}

fn local(endpoint: &str) -> bool {
    endpoint.starts_with("unix://") || endpoint.starts_with("npipe://")
}

/// An app that was opened from the Finder does not get the PATH of the shell.
fn program() -> Option<PathBuf> {
    let home = std::env::home_dir().unwrap_or_default();
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .chain([
            "/usr/local/bin".into(),
            "/opt/homebrew/bin".into(),
            home.join(".docker/bin"),
            home.join(".orbstack/bin"),
            r"C:\Program Files\Docker\Docker\resources\bin".into(),
        ])
        // a relative one would be looked up in the folder of HeldBy
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(format!("docker{}", std::env::consts::EXE_SUFFIX)))
        .find(|file| file.is_file())
}

/// The containers in the answer of `docker inspect` that have a port on this computer.
fn parse(inspect: &str) -> Vec<Container> {
    let all: Value = serde_json::from_str(inspect).unwrap_or_default();
    let all = all.as_array().into_iter().flatten();
    all.filter_map(container).collect()
}

fn container(v: &Value) -> Option<Container> {
    let text = |v: &Value| v.as_str().filter(|t| !t.is_empty()).map(String::from);
    let (config, label) = (&v["Config"], |key| text(&v["Config"]["Labels"][key]));
    // Docker keeps the ports of a paused container but does not name them here, only the ones that were asked for.
    // shortcut: a paused container whose ports Docker picked itself (`-p 80`) is not listed, read them from `docker ps` when someone needs it
    let paused = v["State"]["Paused"] == true;
    let asked = paused.then_some(&v["HostConfig"]["PortBindings"]);
    let ports: BTreeSet<u16> = [&v["NetworkSettings"]["Ports"]]
        .into_iter()
        .chain(asked)
        .filter_map(Value::as_object)
        .flatten()
        .filter(|(inside, _)| inside.ends_with("/tcp"))
        .flat_map(|(_, outside)| outside.as_array().into_iter().flatten())
        .filter_map(|bind| bind["HostPort"].as_str()?.parse().ok())
        .filter(|port| *port != 0)
        .collect();
    if ports.is_empty() {
        return None;
    }
    let args = v["Args"].as_array().into_iter().flatten();
    Some(Container {
        id: text(&v["Id"])?,
        name: text(&v["Name"])?.trim_start_matches('/').into(),
        image: text(&config["Image"]).unwrap_or_default(),
        project: label("com.docker.compose.project"),
        dir: label("com.docker.compose.project.working_dir").map(PathBuf::from),
        cluster: CLUSTERS
            .iter()
            .find_map(|(key, code)| Some((*code, label(key)?))),
        cmd: [&v["Path"]]
            .into_iter()
            .chain(args)
            .filter_map(|a| a.as_str().map(String::from))
            .collect(),
        ports: ports.into_iter().collect(),
        started: v["State"]["StartedAt"]
            .as_str()
            .and_then(seconds)
            .unwrap_or(0),
        rm: v["HostConfig"]["AutoRemove"] == true,
        signal: text(&config["StopSignal"]).unwrap_or("SIGTERM".into()),
        host: String::new(),
    })
}

/// `2026-12-31T06:15:00.123Z`, or with an offset such as `+07:00`, in seconds since 1970.
fn seconds(time: &str) -> Option<u64> {
    let n = |text: &str, from| text.get(from..from + 2)?.parse::<i64>().ok();
    let (year, month, day) = (n(time, 0)? * 100 + n(time, 2)?, n(time, 5)?, n(time, 8)?);
    // a year that starts in March has its leap day at the end
    let (y, m) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let days = y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + day - 719_469;
    let clock = |text, at| Some(n(text, at)? * 3600 + n(text, at + 3)? * 60);
    let zone = time.get(19..)?;
    let zone = zone.trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let ahead = match zone.chars().next()? {
        '+' => clock(zone, 1)?,
        '-' => -clock(zone, 1)?,
        _ => 0,
    };
    let all = days * 86_400 + clock(time, 11)? + n(time, 17)? - ahead;
    all.try_into().ok()
}

/// Lines such as `<id> 6.5MiB / 3.8GiB`.
fn stats(text: &str) -> HashMap<String, u64> {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let line = |line: &str| {
        let mut words = line.split_whitespace();
        let (id, used) = (words.next()?, words.next()?);
        let (number, unit) = used.split_at(used.find(|c: char| c.is_ascii_alphabetic())?);
        let power = UNITS.iter().position(|u| *u == unit)? as i32;
        let bytes = number.parse::<f64>().ok()? * 1024f64.powi(power);
        Some((id.into(), bytes as u64))
    };
    text.lines().filter_map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::started;
    use std::collections::HashSet;
    use std::process::Command;
    use tempfile::TempDir;

    const INSPECT: &str = include_str!("../tests/fixtures/inspect.json");

    fn container(name: &str, image: &str, dir: Option<&str>) -> Container {
        Container {
            id: format!("{:064x}", 0xabc),
            name: name.into(),
            image: image.into(),
            project: dir.map(|_| "shop".into()),
            dir: dir.map(PathBuf::from),
            cluster: None,
            cmd: vec![],
            ports: vec![6379],
            started: 100,
            rm: false,
            signal: "SIGTERM".into(),
            host: "unix:///x/docker.sock".into(),
        }
    }

    fn proc(pid: u32, parent: Option<u32>, started: u64, cmd: &str, cwd: &str) -> Proc {
        let cmd: Vec<&str> = cmd.split(' ').collect();
        Proc {
            pid,
            parent,
            started,
            name: cmd[0].into(),
            exe: Some(Path::new("/x/bin").join(cmd[0])),
            cmd: cmd.iter().map(|a| a.into()).collect(),
            whole: true,
            cwd: Some(cwd.into()),
            env: vec![],
            mem: 0,
            same_user: true,
            session: None,
            boxed: false,
            app: false,
            memo: Default::default(),
        }
    }

    fn scan(procs: Vec<Proc>) -> Scan {
        Scan {
            raws: vec![],
            procs: procs.into_iter().map(|p| (p.pid, p)).collect(),
            ports: HashMap::new(),
            taken: BTreeSet::new(),
            names: HashMap::new(),
            cut: HashSet::new(),
            mine: HashMap::new(),
            tree: Default::default(),
        }
    }

    /// Who opened `c`, when this command runs in this folder.
    fn opened(c: &Container, cmd: &str, cwd: &str) -> bool {
        opener(c, &scan(vec![proc(7, None, 99, cmd, cwd)])) == Some(7)
    }

    #[test]
    fn one_engine_or_two() {
        let desktop = "/Users/x/.docker/run/docker.sock";
        let colima = "/Users/x/.colima/default/docker.sock";
        for (endpoint, holder) in [
            (desktop, "com.docker.backend"),
            (colima, "ssh"),
            ("npipe:////./pipe/docker_engine", "host-switch.exe"),
            (
                "/Users/x/.local/share/containers/podman/machine/podman.sock",
                "gvproxy",
            ),
            ("/Users/x/.config/colima/default/docker.sock", "ssh"),
            ("/var/run/docker.sock", "docker-proxy"),
            ("/Users/x/.orbstack/run/docker.sock", "OrbStack Helper"),
            ("/Users/x/.rd/docker.sock", "host-switch"),
            ("/Users/x/.rd/docker.sock", "limactl"),
            (desktop, "docker-proxy"),
        ] {
            assert!(same_engine(endpoint, holder), "{endpoint} {holder}");
        }
        for (endpoint, holder) in [
            (desktop, "ssh"),
            (colima, "com.docker.backend"),
            (colima, "OrbStack Helper"),
            (
                "npipe:////./pipe/dockerDesktopLinuxEngine",
                "host-switch.exe",
            ),
            (desktop, "gvproxy"),
        ] {
            assert!(!same_engine(endpoint, holder), "{endpoint} {holder}");
        }
    }

    #[test]
    fn only_this_computer() {
        assert!(local("unix:///var/run/docker.sock"));
        assert!(local("npipe:////./pipe/docker_engine"));
        for far in ["ssh://x@example.com", "tcp://127.0.0.1:2375", ""] {
            assert!(!local(far));
        }
        // refused before any program runs: with an empty -H docker takes its default
        for host in ["", "ssh://x@example.com"] {
            let c = Container {
                host: host.into(),
                ..container("a", "b", None)
            };
            for done in [stop(&c, None).map(|_| ()), kill(&c), start(&c)] {
                assert_eq!(done.unwrap_err().code, "docker_failed");
            }
        }
    }

    #[test]
    fn a_polite_stop_never_forces() {
        // nobody listens there, so anything that is sent is an error
        for signal in ["SIGKILL", "KILL", "9", "sigkill", "Kill", "09"] {
            let c = Container {
                signal: signal.into(),
                host: "unix:///heldby-none/docker.sock".into(),
                ..container("a", "b", None)
            };
            assert_eq!(stop(&c, Some(Duration::ZERO)), Ok(false), "{signal}");
        }
    }

    #[test]
    fn a_paused_container_keeps_its_ports() {
        let mut all: Value = serde_json::from_str(INSPECT).unwrap();
        all[0]["NetworkSettings"]["Ports"] = serde_json::json!({});
        // such as one with --network host, where the wish for a port does nothing
        assert_eq!(parse(&all.to_string()).len(), 1);
        all[0]["State"]["Paused"] = true.into();
        assert_eq!(parse(&all.to_string())[0].ports, [6379]);
    }

    #[test]
    fn reads_what_docker_says() {
        let all = parse(INSPECT);
        let [db, web] = &all[..] else { panic!() };
        assert_eq!((&*db.name, &*db.image), ("shop-db-1", "redis:8-alpine"));
        assert!(db.id.len() == 64 && db.id.starts_with("0a1b2c3d4e5f"));
        assert_eq!(db.project.as_deref(), Some("shop"));
        assert_eq!(db.dir.as_deref(), Some(Path::new("/Users/x/shop")));
        assert_eq!(db.cmd, ["docker-entrypoint.sh", "redis-server"]);
        assert_eq!((&*db.ports, db.rm), (&[6379][..], false));
        assert_eq!(db.signal, "SIGTERM");
        assert_eq!(db.started, 1_798_697_700);
        assert!(web.project.is_none() && web.dir.is_none() && web.rm);
        // not 8053, which is udp
        assert_eq!(web.ports, [8080, 8443]);
        assert_eq!((&*web.signal, web.started), ("SIGINT", 1_798_698_030));
        // a container without a port on this computer
        let mut closed: Value = serde_json::from_str(INSPECT).unwrap();
        closed[0]["NetworkSettings"]["Ports"]["6379/tcp"] = Value::Null;
        closed[0]["Config"]["StopSignal"] = "".into();
        closed[1]["Config"]["StopSignal"] = "".into();
        let left = parse(&closed.to_string());
        assert_eq!((left.len(), &*left[0].signal), (1, "SIGTERM"));
    }

    #[test]
    fn knows_the_containers_of_a_cluster() {
        let mut all: Value = serde_json::from_str(INSPECT).unwrap();
        for (label, want) in [
            ("io.x-k8s.kind.cluster", Some(("cluster", "try".into()))),
            ("k3d.cluster", Some(("cluster", "try".into()))),
            (
                "name.minikube.sigs.k8s.io",
                Some(("minikube", "try".into())),
            ),
            ("app", None),
        ] {
            all[0]["Config"]["Labels"] = serde_json::json!({ label: "try" });
            assert_eq!(parse(&all.to_string())[0].cluster, want, "{label}");
        }
    }

    #[test]
    fn odd_answers_are_no_containers() {
        for text in ["", "{", "null", "{}", "[]", "[{}]", "[null, 5, \"x\", []]"] {
            assert!(parse(text).is_empty(), "{text}");
        }
        assert_eq!(parse(&INSPECT.replace('\n', "\r\n")).len(), 2);
        // every part of the answer missing or of another kind
        let all: Value = serde_json::from_str(INSPECT).unwrap();
        for key in all[0].as_object().unwrap().keys() {
            for odd in [Value::Null, 5.into(), "é".into(), vec!["x"].into()] {
                let mut one = all.clone();
                one[0][key] = odd;
                assert!(!parse(&one.to_string()).is_empty());
            }
        }
    }

    #[test]
    fn reads_a_time() {
        let all = [
            ("1970-01-01T00:00:00Z", Some(0)),
            ("2026-12-31T06:15:00.123456789Z", Some(1_798_697_700)),
            ("2026-12-31T13:15:00.5+07:00", Some(1_798_697_700)),
            ("2024-02-29T23:59:59Z", Some(1_709_251_199)),
            ("2024-03-01T00:00:00Z", Some(1_709_251_200)),
            ("0001-01-01T00:00:00Z", None),
            ("", None),
            ("2026-12-31", None),
            ("ปปปปปปปปปปปปปป", None),
        ];
        for (text, time) in all {
            assert_eq!(seconds(text), time, "{text}");
        }
    }

    #[test]
    fn reads_the_memory() {
        let text =
            "aa 6.5MiB / 3.8GiB\r\nbb 1GiB / 3.8GiB\ncc 512B / 0B\ndd -- / --\nee\n\nff 2KiB\n";
        let want = [
            ("aa", 6_815_744),
            ("bb", 1 << 30),
            ("cc", 512),
            ("ff", 2048),
        ];
        assert_eq!(stats(text), want.map(|(id, n)| (id.into(), n)).into());
    }

    #[test]
    fn finds_who_opened_it() {
        let redis = container("quick_fox", "redis:8", None);
        let sql = container("shop-sql", "postgres:17", None);
        let run = "docker run -p 6379:6379 redis:8";
        assert!(opened(&redis, run, "/x") && !opened(&sql, run, "/x"));
        assert!(opened(&sql, "docker start -a shop-sql", "/x"));
        assert!(opened(&sql, &format!("docker start -a {}", sql.id), "/x"));
        assert!(opened(&sql, "podman run --name=shop-sql other", "/x"));
        assert!(!opened(&redis, "docker run --name other redis:8", "/x"));
        // what follows the image is for the program inside
        for cmd in [
            "docker run redis:8 redis-server --name other",
            "docker run -it --rm redis:8 --name other",
            "docker run -dp 6379:6379 redis:8 --name other",
            "docker run -p6379:6379 --init redis:8 --name other",
            "docker run -- redis:8",
            "docker run --rm -- redis:8 --name other",
        ] {
            assert!(opened(&redis, cmd, "/x"), "{cmd}");
        }
        for cmd in [
            "docker run myapp --name quick_fox",
            "docker run -it --rm myapp --name quick_fox",
            "docker run --rm myapp redis:8",
            "docker run --hostname redis:8 myapp",
            "docker run --hostname redis:8 --name other redis:8",
        ] {
            assert!(!opened(&redis, cmd, "/x"), "{cmd}");
        }
        for ends in [
            "docker logs -f quick_fox",
            "docker exec -it quick_fox sh",
            "docker",
        ] {
            assert!(!opened(&redis, ends, "/x"), "{ends}");
        }
        // a container of compose was not opened by a run of the same image
        let db = container("shop-db-1", "redis:8", Some("/x/shop"));
        assert!(!opened(&db, "docker run -p 6380:6379 redis:8", "/x/shop"));
        // but one of an image that compose built has the label of its project
        let built = Container {
            project: Some("shop".into()),
            ..container("quick_fox", "shop-web", None)
        };
        assert!(opened(&built, "docker run -p 80:80 shop-web", "/x"));
        // the word is not its name here
        let db = Container {
            id: format!("db{:062x}", 1),
            ..container("db", "postgres:17", None)
        };
        for cmd in [
            "docker run --link db myapp",
            "docker run --network db myapp",
            "docker run --hostname db myapp",
            "docker run --name api myapp migrate db",
        ] {
            assert!(!opened(&db, cmd, "/x"), "{cmd}");
        }
        let other = Container {
            name: "other".into(),
            ..db.clone()
        };
        assert!(opened(&db, "docker start -a db", "/x"));
        assert!(!opened(&other, "docker start -a db", "/x"));
        for (len, found) in [(11, false), (12, true)] {
            let cmd = format!("docker start -a {}", &other.id[..len]);
            assert_eq!(opened(&other, &cmd, "/x"), found);
        }
        // broken answers leave these empty, and a command can have an empty argument
        assert!(!opened(&container("", "", None), "docker run  x", "/x"));
    }

    #[test]
    fn finds_the_compose_that_opened_it() {
        let db = container("shop-db-1", "redis:8", Some("/x/shop"));
        for cwd in ["/x/shop", "/x/shop/web"] {
            assert!(opened(&db, "docker compose up", cwd));
        }
        for cwd in ["/x", "/x/shop2"] {
            assert!(!opened(&db, "docker compose up", cwd));
        }
        for cmd in [
            "docker compose -f shop/compose.yml up",
            "docker compose -p shop up",
            "docker-compose --project-directory=shop up",
        ] {
            assert!(opened(&db, cmd, "/x"), "{cmd}");
        }
        for cmd in [
            "docker compose -p blog -f /y/blog/compose.yml up",
            "docker compose -p blog up",
            "docker compose -pblog up",
            "docker compose --project-name=blog up",
            "docker compose -f /y/blog/compose.yml up",
            "docker compose -f ../blog/compose.yml up",
            "docker compose --project-directory /y/blog -f compose.yml up",
        ] {
            assert!(!opened(&db, cmd, "/x/shop"), "{cmd}");
        }
        for cmd in [
            "docker compose -f - up",
            "docker compose -f ../shop/compose.yml -f /y/more.yml up",
            "docker compose up -d -p blog",
        ] {
            assert!(opened(&db, cmd, "/x/shop"), "{cmd}");
        }
        // nobody can say where these are
        let mut lost = proc(7, None, 99, "docker compose -f a.yml up", "/x");
        lost.cwd = None;
        assert_eq!(opener(&db, &scan(vec![lost])), Some(7));
        assert!(opened(&db, "docker compose -f oci://x/y up", "/x"));
        assert!(!opened(&db, "docker compose logs -f", "/x/shop"));
        assert!(!opened(&db, "docker run redis compose", "/x/shop"));
        let alone = container("quick_fox", "redis:8", None);
        assert!(!opened(&alone, "docker compose -f a.yml up", "/x/shop"));
    }

    #[test]
    fn climbs_to_the_first_docker() {
        let db = container("shop-db-1", "redis:8", Some("/x/shop"));
        let tree = |cmd: &str| {
            scan(vec![
                proc(1, None, 1, "zsh", "/x/shop"),
                proc(2, Some(1), 99, cmd, "/x/shop"),
                proc(3, Some(2), 99, "docker-compose compose up", "/x/shop"),
            ])
        };
        assert_eq!(opener(&db, &tree("docker compose up")), Some(2));
        assert_eq!(opener(&db, &tree("turbo dev")), Some(3));
    }

    #[test]
    fn a_run_is_older_than_its_container() {
        let c = container("quick_fox", "redis:8", None);
        let at = |started, cmd: &str| opener(&c, &scan(vec![proc(7, None, started, cmd, "/x")]));
        assert_eq!(at(99, "docker run redis:8"), Some(7));
        // the clock of the virtual machine can be a little behind
        assert_eq!(at(102, "docker run redis:8"), Some(7));
        assert_eq!(at(120, "docker run redis:8"), None);
        // a name says enough
        for cmd in ["docker run --name quick_fox x", "docker start -a quick_fox"] {
            assert_eq!(at(120, cmd), Some(7), "{cmd}");
        }
        let unknown = Container { started: 0, ..c };
        let run = scan(vec![proc(7, None, 120, "docker run redis:8", "/x")]);
        assert_eq!(opener(&unknown, &run), Some(7));
    }

    #[test]
    fn takes_the_best_of_several() {
        // two of one image: the one that started with the container
        let run = "docker run -P redis:8";
        let two = scan(vec![
            proc(5, None, 40, run, "/x"),
            proc(6, None, 99, run, "/x"),
        ]);
        let mut c = container("quick_fox", "redis:8", None);
        assert_eq!(opener(&c, &two), Some(6));
        c.started = 41;
        assert_eq!(opener(&c, &two), Some(5));
        // each one before the next, although that one started closer to the container
        let db = container("shop-db-1", "redis:8", Some("/x/shop"));
        let best = [
            ("docker compose -p shop up", "/x"),
            ("docker compose -f shop/compose.yml up", "/x"),
            ("docker compose up", "/x/shop/web"),
            ("docker compose -f oci://x/y up", "/x"),
            ("docker run -p 6380:6379 redis:8", "/x/shop"),
        ];
        for (at, two) in best.windows(2).enumerate() {
            let [(first, here), (second, there)] = two else {
                panic!()
            };
            let two = scan(vec![
                proc(5, None, 10, first, here),
                proc(6, None, 100, second, there),
            ]);
            assert_eq!(opener(&db, &two), Some(5), "{at}");
        }
        // the name is another one's id
        let named = container("0123456789ab", "redis:8", None);
        let id = format!("docker start -a {}", &named.id[..12]);
        let two = scan(vec![
            proc(5, None, 10, "docker start -a 0123456789ab", "/x"),
            proc(6, None, 100, &id, "/x"),
        ]);
        assert_eq!(opener(&named, &two), Some(5));
    }

    /// A docker that prints the file named after its command, `ps1` for the first `ps`. No file = it fails.
    struct Fake(TempDir);

    impl Fake {
        fn new(files: &[(&str, &str)]) -> Fake {
            const CODE: &str = r#"
use std::{env, fs, process, thread, time};
fn main() {
    let args: Vec<String> = env::args().collect();
    let dir = std::path::Path::new(&args[0]).parent().unwrap();
    let Some(word) = args.iter().find(|a| ["context", "ps", "inspect"].contains(&a.as_str())) else { return };
    let log = fs::read_to_string(dir.join("log")).unwrap_or_default() + word + " " + &args[1..].join(" ") + "\n";
    fs::write(dir.join("log"), &log).unwrap();
    let count = log.lines().filter(|l| l.starts_with(word)).count();
    let read = |name: String| fs::read_to_string(dir.join(name));
    match read(format!("{word}{count}")).or_else(|_| read(word.clone())) {
        Ok(text) if text == "hang" => {
            fs::write(dir.join("pid"), process::id().to_string()).unwrap();
            thread::sleep(time::Duration::from_secs(5));
        }
        Ok(text) => print!("{text}"),
        Err(_) => {
            eprintln!("failed");
            process::exit(1);
        }
    }
}"#;
            let fake = Fake(tempfile::tempdir().unwrap());
            let code = fake.0.path().join("fake.rs");
            std::fs::write(&code, CODE).unwrap();
            let built = Command::new("rustc")
                .args(["--edition", "2021", "-o"])
                .args([&fake.path(), &code])
                .output()
                .unwrap();
            assert!(built.status.success(), "{built:?}");
            // the first run of a new program can take long, because the system checks it
            assert!(Command::new(fake.path()).status().unwrap().success());
            for (name, text) in files {
                std::fs::write(fake.0.path().join(name), text).unwrap();
            }
            fake
        }

        fn path(&self) -> PathBuf {
            let name = format!("docker{}", std::env::consts::EXE_SUFFIX);
            self.0.path().join(name)
        }

        fn list(&self) -> Docker {
            list_with(&self.path(), None, Duration::from_secs(20))
        }

        fn read(&self, name: &str) -> String {
            std::fs::read_to_string(self.0.path().join(name)).unwrap_or_default()
        }

        /// The first word of each call.
        fn calls(&self) -> Vec<String> {
            let first = |l: &str| l.split(' ').next().unwrap().to_string();
            self.read("log").lines().map(first).collect()
        }
    }

    const HERE: (&str, &str) = ("context", "unix:///heldby-none/docker.sock\r\n");

    #[test]
    fn a_docker_that_hangs_is_slow_and_ended() {
        let limit = Duration::from_secs(1);
        for files in [&[("context", "hang")][..], &[HERE, ("ps", "hang")]] {
            let fake = Fake::new(files);
            let from = Instant::now();
            let docker = list_with(&fake.path(), None, limit);
            let took = from.elapsed();
            assert!(matches!(docker, Docker::Slow));
            assert!(took < limit + Duration::from_millis(200), "{took:?}");
            assert_eq!(started(fake.read("pid").parse().unwrap()), None);
        }
    }

    #[test]
    fn a_docker_without_containers_is_ready() {
        let fake = Fake::new(&[HERE, ("ps", "\r\n")]);
        assert!(matches!(fake.list(), Docker::Ready(all) if all.is_empty()));
        assert_eq!(fake.calls(), ["context", "ps"]);
    }

    #[test]
    fn a_docker_that_is_off_or_elsewhere() {
        assert!(matches!(Fake::new(&[HERE]).list(), Docker::Off));
        for context in ["ssh://x@example.com\n", ""] {
            let far = Fake::new(&[("context", context), ("ps", "aa")]);
            assert!(matches!(far.list(), Docker::Missing));
            assert_eq!(far.calls(), ["context"]);
        }
        let limit = Duration::from_secs(20);
        let fake = Fake::new(&[("ps", "")]);
        let far = list_with(&fake.path(), Some("tcp://x:2375".into()), limit);
        assert!(matches!(far, Docker::Missing) && fake.calls().is_empty());
        let near = list_with(&fake.path(), Some("unix:///x.sock".into()), limit);
        assert!(matches!(near, Docker::Ready(_)) && fake.calls() == ["ps"]);
        let none = list_with(Path::new("heldby-no-such-program"), None, limit);
        assert!(matches!(none, Docker::Missing));
    }

    #[test]
    fn asks_again_when_a_container_just_ended() {
        let fake = Fake::new(&[
            HERE,
            ("ps1", "aa\r\nbb\r\n"),
            ("ps", "aa\n"),
            ("inspect2", INSPECT),
        ]);
        let Docker::Ready(all) = fake.list() else {
            panic!("{:?}", fake.calls())
        };
        assert_eq!((all.len(), &*all[0].host), (2, HERE.1.trim()));
        assert_eq!(fake.calls(), ["context", "ps", "inspect", "ps", "inspect"]);
        assert!(fake.read("log").trim().ends_with(" aa"));
        // only once, and it is not off: ps still answers
        let fake = Fake::new(&[HERE, ("ps", "aa\n")]);
        assert!(matches!(fake.list(), Docker::Slow));
        assert_eq!(fake.calls().len(), 5);
    }

    #[cfg(unix)]
    #[test]
    fn keeps_the_real_place_of_the_socket() {
        let fake = Fake::new(&[("ps", "aa\n"), ("inspect", INSPECT), ("real.sock", "")]);
        let dir = fake.0.path().canonicalize().unwrap();
        std::os::unix::fs::symlink(dir.join("real.sock"), dir.join("link.sock")).unwrap();
        let context = format!("unix://{}/link.sock\n", dir.display());
        std::fs::write(dir.join("context"), context).unwrap();
        let Docker::Ready(all) = fake.list() else {
            panic!()
        };
        assert_eq!(all[0].host, format!("unix://{}/real.sock", dir.display()));
        assert!(fake.read("log").contains(&format!("-H {} ps", all[0].host)));
    }
}
