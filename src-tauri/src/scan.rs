use crate::chain::{self, LANGS, SHELLS};
use crate::rerun;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

// No Debug and no Serialize: env must not reach a log or the screen.
#[derive(Clone)]
pub struct Proc {
    pub pid: u32,
    pub parent: Option<u32>,
    pub started: u64,
    pub name: String,
    pub exe: Option<PathBuf>,
    /// Never empty.
    pub cmd: Vec<OsString>,
    /// False when the process wrote a title over its command: `cmd` is then only its first part and `env` is empty.
    pub whole: bool,
    pub cwd: Option<PathBuf>,
    pub env: Vec<OsString>,
    pub mem: u64,
    pub same_user: bool,
    pub session: Option<u32>,
    pub boxed: bool,
    pub app: bool,
    /// What `chain` found out from the fields above, so they must not change afterwards. A clone starts empty.
    pub memo: chain::Memo,
}

/// One row: a parent and its children that hold the same port, the top one in `proc` and first in `pids`.
pub struct Raw {
    pub proc: Proc,
    pub pids: Vec<u32>,
    pub ports: Vec<u16>,
}

pub struct Scan {
    pub raws: Vec<Raw>,
    pub procs: HashMap<u32, Proc>,
    /// What each pid holds itself.
    pub ports: HashMap<u32, Vec<u16>>,
    /// Every port with a listener, also when nobody knows whose it is.
    pub taken: BTreeSet<u16>,
    /// What the system calls the holder of a port, also of one that is not ours. Only a Mac tells.
    pub names: HashMap<u16, String>,
    /// Runners whose row HeldBy stopped.
    pub cut: HashSet<u32>,
    /// What HeldBy started again, and whether it was a dev server.
    pub mine: HashMap<u32, bool>,
    pub tree: Tree,
}

/// Who started whom, worked out at the first question, so `procs` and `ports` must not change afterwards: a changed list of processes needs a new `Scan`.
#[derive(Default)]
pub struct Tree(OnceLock<Links>);

struct Links {
    up: HashMap<u32, u32>,
    kids: HashMap<u32, Vec<u32>>,
    /// Every process, each one followed by all that is under it.
    order: Vec<u32>,
    /// Where a process and all that is under it start and end in `order`.
    span: HashMap<u32, (usize, usize)>,
    /// Where in `order` the ones with a port are.
    holders: Vec<usize>,
    /// How many processes and holders there were.
    counts: (usize, usize),
}

impl Links {
    fn of(procs: &HashMap<u32, Proc>, ports: &HashMap<u32, Vec<u16>>) -> Links {
        // Windows gives the pid of a dead parent to a new process, even to a child of `p` in the same second.
        let older = |m: &&Proc, p: &Proc| {
            // 0 = Windows did not let us open it, so its age is unknown
            m.started <= p.started && (!cfg!(windows) || m.started != 0)
        };
        let mut up: HashMap<u32, u32> = procs
            .values()
            .filter_map(|p| {
                let parent = procs.get(&p.parent?).filter(|m| older(m, p))?;
                Some((p.pid, parent.pid))
            })
            .collect();
        // Processes of one second that are each other's parent: nobody knows who came first, so none of them has one.
        let mut seen = HashSet::new();
        for pid in procs.keys() {
            let (mut path, mut at) = (vec![], *pid);
            while seen.insert(at) {
                path.push(at);
                match up.get(&at) {
                    Some(parent) => at = *parent,
                    None => break,
                }
            }
            for pid in path.iter().skip_while(|pid| **pid != at) {
                up.remove(pid);
            }
        }
        let mut kids: HashMap<u32, Vec<u32>> = HashMap::new();
        for (kid, parent) in &up {
            kids.entry(*parent).or_default().push(*kid);
        }
        kids.values_mut().for_each(|k| k.sort_unstable());
        let mut todo: Vec<u32> = procs
            .keys()
            .filter(|p| !up.contains_key(p))
            .copied()
            .collect();
        let mut order = Vec::with_capacity(procs.len());
        while let Some(pid) = todo.pop() {
            order.push(pid);
            todo.extend(kids.get(&pid).into_iter().flatten().rev());
        }
        let mut span: HashMap<u32, (usize, usize)> = HashMap::new();
        for (at, pid) in order.iter().enumerate().rev() {
            let last = kids.get(pid).and_then(|k| k.last());
            span.insert(*pid, (at, last.map_or(at + 1, |k| span[k].1)));
        }
        let held = |pid: &u32| ports.get(pid).is_some_and(|ports| !ports.is_empty());
        let holders = (0..order.len()).filter(|at| held(&order[*at])).collect();
        Links {
            up,
            kids,
            order,
            span,
            holders,
            counts: (procs.len(), ports.len()),
        }
    }
}

impl Scan {
    fn links(&self) -> &Links {
        let links = self
            .tree
            .0
            .get_or_init(|| Links::of(&self.procs, &self.ports));
        debug_assert_eq!(links.counts, (self.procs.len(), self.ports.len()));
        links
    }

    pub fn parent(&self, p: &Proc) -> Option<&Proc> {
        self.procs.get(self.links().up.get(&p.pid)?)
    }

    pub fn kids(&self, pid: u32) -> &[u32] {
        self.links().kids.get(&pid).map_or(&[], |kids| kids)
    }

    /// The process itself and everything below it, each one before its children.
    pub fn under(&self, pid: u32) -> &[u32] {
        let links = self.links();
        links
            .span
            .get(&pid)
            .map_or(&[], |(from, to)| &links.order[*from..*to])
    }

    /// The ones in `under(pid)` that hold a port.
    pub fn holders(&self, pid: u32) -> impl Iterator<Item = u32> + '_ {
        let links = self.links();
        let (from, to) = links.span.get(&pid).copied().unwrap_or_default();
        let first = links.holders.partition_point(|at| *at < from);
        let all = links.holders[first..]
            .iter()
            .take_while(move |at| **at < to);
        all.map(|at| links.order[*at])
    }

    /// Is `pid` in `under(top)`?
    pub fn is_under(&self, pid: u32, top: u32) -> bool {
        let span = &self.links().span;
        let (Some((at, _)), Some((from, to))) = (span.get(&pid), span.get(&top)) else {
            return false;
        };
        from <= at && at < to
    }
}

#[derive(Debug)]
pub enum Miss {
    Late,
    Failed(String),
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Fail {
    pub code: &'static str,
    pub detail: String,
    /// Other ports that would stop too.
    pub ports: Vec<u16>,
    /// Commands without a port that would stop too.
    pub also: Vec<String>,
    /// Send this back to go on. `No` = there is no going on.
    pub ask: Yes,
    /// Other warnings of the same row.
    pub more: Vec<Fail>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, PartialOrd)]
#[serde(rename_all = "lowercase")]
pub enum Yes {
    No,
    Warned,
    Force,
}

impl Fail {
    pub fn new(code: &'static str, detail: impl ToString) -> Fail {
        Fail {
            code,
            detail: detail.to_string(),
            ports: vec![],
            also: vec![],
            ask: Yes::No,
            more: vec![],
        }
    }
}

fn unread(detail: impl ToString) -> Fail {
    Fail::new("scan", detail)
}

pub fn scan() -> Result<Scan, Fail> {
    let held = held()?;
    let (mut taken, names) = table()?;
    let procs = procs()?;
    let mut ports: HashMap<u32, Vec<u16>> = HashMap::new();
    for (pid, port) in held {
        taken.insert(port);
        if procs.contains_key(&pid) {
            ports.entry(pid).or_default().push(port);
        }
    }
    let all = procs.values();
    let cut = all.clone().filter(|p| rerun::is_cut(p.pid, p.started));
    let mine = all.filter_map(|p| Some((p.pid, rerun::mine(p.pid, p.started)?.dev)));
    let scan = Scan {
        raws: vec![],
        cut: cut.map(|p| p.pid).collect(),
        mine: mine.collect(),
        procs,
        ports,
        taken,
        names,
        tree: Tree::default(),
    };
    Ok(chain::join(chain::raws(scan)))
}

/// Are the ports still those of this look, each with the same program? Much quicker than another look.
/// all = also those that nobody knows the holder of, which takes as long again.
pub fn same_ports(last: &Scan, all: bool) -> bool {
    let Ok(held) = held() else { return false };
    let before = last.ports.iter();
    let before = before.flat_map(|(pid, ports)| ports.iter().map(|port| (*pid, *port)));
    if held != before.collect() {
        return false;
    }
    !all || taken().is_ok_and(|mut taken| {
        taken.extend(held.iter().map(|(_, port)| port));
        taken == last.taken
    })
}

pub fn listening(pid: u32) -> Result<Vec<u16>, Fail> {
    Ok(held()?
        .into_iter()
        .filter(|(p, _)| *p == pid)
        .map(|(_, port)| port)
        .collect())
}

pub fn holder(port: u16) -> Vec<u32> {
    held()
        .unwrap_or_default()
        .into_iter()
        .filter(|(_, p)| *p == port)
        .map(|(pid, _)| pid)
        .collect()
}

/// Each pid with each port it listens on.
#[cfg(not(target_os = "linux"))]
pub(crate) fn held() -> Result<BTreeSet<(u32, u16)>, Fail> {
    Ok(listeners::get_all()
        .map_err(unread)?
        .into_iter()
        .filter(|l| {
            l.protocol == listeners::Protocol::TCP && l.state == listeners::SocketState::Listen
        })
        .map(|l| (l.process.pid, l.socket.port()))
        .collect())
}

/// Each pid with each port it listens on. `listeners` names only one pid for a socket that several share.
#[cfg(target_os = "linux")]
pub(crate) fn held() -> Result<BTreeSet<(u32, u16)>, Fail> {
    let table = proc_net_text()?;
    let sockets: HashMap<String, u16> = proc_net_rows(&table)
        .map(|(port, inode)| (format!("socket:[{inode}]"), port))
        .collect();
    let mut held = BTreeSet::new();
    for dir in std::fs::read_dir("/proc").map_err(unread)?.flatten() {
        let Some(pid) = dir.file_name().to_str().and_then(|n| n.parse().ok()) else {
            continue;
        };
        let Ok(files) = std::fs::read_dir(dir.path().join("fd")) else {
            continue;
        };
        for file in files.flatten() {
            if let Some(port) = std::fs::read_link(file.path())
                .ok()
                .and_then(|to| sockets.get(to.to_str()?))
            {
                held.insert((pid, *port));
            }
        }
    }
    Ok(held)
}

pub fn taken() -> Result<BTreeSet<u16>, Fail> {
    Ok(table()?.0)
}

/// Every port with a listener, and what the system calls the holders it tells about.
fn table() -> Result<(BTreeSet<u16>, HashMap<u16, String>), Fail> {
    #[cfg(target_os = "macos")]
    return netstat("/usr/sbin/netstat", &["-anv", "-p", "tcp"])
        .map(|text| (netstat_mac(&text), names_mac(&text)));
    #[cfg(windows)]
    return netstat("netstat", &["-ano"]).map(|text| (netstat_win(&text), HashMap::new()));
    #[cfg(target_os = "linux")]
    return proc_net_text().map(|text| (proc_net(&text), HashMap::new()));
}

#[cfg(not(target_os = "linux"))]
fn netstat(program: &str, args: &[&str]) -> Result<String, Fail> {
    run(Path::new(program), args, Duration::from_secs(5)).map_err(|miss| {
        unread(match miss {
            Miss::Late => "netstat did not answer".to_string(),
            Miss::Failed(e) => e,
        })
    })
}

#[cfg(any(test, target_os = "macos"))]
fn netstat_mac(text: &str) -> BTreeSet<u16> {
    let rows = text
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>());
    rows.filter(|r| r.len() > 5 && r[0].starts_with("tcp") && r[5] == "LISTEN")
        .filter_map(|r| r[3].rsplit('.').next()?.parse().ok())
        .collect()
}

/// The names in the column `process:pid`. A Mac before macOS 15 has only a pid there, and then nobody has a name.
#[cfg(any(test, target_os = "macos"))]
fn names_mac(text: &str) -> HashMap<u16, String> {
    // launchd waits at the ports of these for the system. The names are those of the switches in System Settings.
    let service = |port: u16| match port {
        22 => "Remote Login (ssh)",
        445 | 548 => "File Sharing",
        3283 => "Remote Management",
        5900 => "Screen Sharing",
        _ => "launchd",
    };
    let pid = |word: &&str| {
        let pid = word.rsplit_once(':').map_or("", |(_, pid)| pid);
        !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit())
    };
    let named = |line: &str| {
        let row: Vec<&str> = line.split_whitespace().collect();
        if !row.first()?.starts_with("tcp") || *row.get(5)? != "LISTEN" {
            return None;
        }
        let port = row[3].rsplit('.').next()?.parse().ok()?;
        // after four numbers, and a name can have spaces
        let words = row.get(10..)?;
        let name = words[..=words.iter().position(pid)?].join(" ");
        let name = name.rsplit_once(':')?.0;
        let name = if name == "launchd" {
            service(port)
        } else {
            name
        };
        Some((port, name.to_string()))
    };
    text.lines().filter_map(named).collect()
}

// By the port 0 on the far side, because Windows translates the word LISTENING.
#[cfg(any(test, windows))]
fn netstat_win(text: &str) -> BTreeSet<u16> {
    let rows = text
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>());
    rows.filter(|r| r.len() > 3 && r[0] == "TCP" && r[2].ends_with(":0"))
        .filter_map(|r| r[1].rsplit(':').next()?.parse().ok())
        .collect()
}

#[cfg(target_os = "linux")]
fn proc_net_text() -> Result<String, Fail> {
    let four = std::fs::read_to_string("/proc/net/tcp").map_err(unread)?;
    match std::fs::read_to_string("/proc/net/tcp6") {
        Ok(six) => Ok(four + &six),
        // IPv6 is turned off
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(four),
        Err(e) => Err(unread(e)),
    }
}

/// The port and inode of each listening socket.
#[cfg(any(test, target_os = "linux"))]
fn proc_net_rows(text: &str) -> impl Iterator<Item = (u16, &str)> {
    text.lines().filter_map(|l| {
        let row: Vec<&str> = l.split_whitespace().collect();
        let port = u16::from_str_radix(row.get(1)?.rsplit(':').next()?, 16).ok()?;
        (row.get(3) == Some(&"0A")).then_some((port, *row.get(9)?))
    })
}

#[cfg(any(test, target_os = "linux"))]
fn proc_net(text: &str) -> BTreeSet<u16> {
    proc_net_rows(text).map(|(port, _)| port).collect()
}

fn with_system<T>(read: impl FnOnce(&mut System) -> T) -> Result<T, Fail> {
    // On Windows sysinfo knows a process by its pid only, so a kept one would lend its name and start time to the next owner of the pid.
    #[cfg(windows)]
    return Ok(read(&mut System::new().map_err(unread)?));
    #[cfg(unix)]
    {
        static KEPT: OnceLock<Mutex<System>> = OnceLock::new();
        if KEPT.get().is_none() {
            let _ = KEPT.set(Mutex::new(System::new().map_err(unread)?));
        }
        Ok(read(
            &mut KEPT
                .get()
                .unwrap()
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        ))
    }
}

pub fn alive(pid: u32, start: u64) -> bool {
    // not being able to look is no proof that it stopped
    look(pid).is_none_or(|found| found == Some(start))
}

/// When it started. None = it is not running, or nobody can say: no reason to send it a signal.
pub fn started(pid: u32) -> Option<u64> {
    look(pid).flatten()
}

/// Some(None) = it is not running, None = the list could not be read.
fn look(pid: u32) -> Option<Option<u64>> {
    let (pid, me) = (Pid::from_u32(pid), Pid::from_u32(std::process::id()));
    with_system(|sys| {
        sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid, me]),
            true,
            ProcessRefreshKind::nothing().without_tasks(),
        );
        // without ourselves the list was not read
        sys.process(me)?;
        let found = sys.process(pid).filter(|p| !ended(p));
        Some(found.map(Process::start_time))
    })
    .ok()?
}

/// It finished, but the system still lists it.
fn ended(p: &Process) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, WAIT_TIMEOUT};
        use windows::Win32::System::Threading::{
            OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
        };
        return match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, p.pid().as_u32()) } {
            Ok(handle) => unsafe {
                let ended = WaitForSingleObject(handle, 0) != WAIT_TIMEOUT;
                let _ = CloseHandle(handle);
                ended
            },
            // refused = it is there, but belongs to an administrator
            Err(e) => e.code() != ERROR_ACCESS_DENIED.to_hresult(),
        };
    }
    #[cfg(unix)]
    return p.status() == sysinfo::ProcessStatus::Zombie;
}

fn procs() -> Result<HashMap<u32, Proc>, Fail> {
    let is_app = app_check();
    let kind = ProcessRefreshKind::nothing()
        .without_tasks()
        .with_memory()
        .with_user(UpdateKind::OnlyIfNotSet)
        .with_cwd(UpdateKind::Always)
        .with_exe(UpdateKind::Always);
    #[cfg(windows)]
    let kind = kind
        .with_cmd(UpdateKind::Always)
        .with_environ(UpdateKind::OnlyIfNotSet);
    let procs: HashMap<u32, Proc> = with_system(|sys| {
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        let me = sys
            .process(Pid::from_u32(std::process::id()))
            .and_then(|p| p.user_id());
        sys.processes()
            .values()
            .filter(|p| !ended(p))
            .map(|p| {
                (
                    p.pid().as_u32(),
                    proc(p, me.is_some() && p.user_id() == me, &is_app),
                )
            })
            .collect()
    })?;
    if procs.is_empty() {
        return Err(unread("no processes"));
    }
    Ok(procs)
}

fn proc(p: &Process, same_user: bool, is_app: &impl Fn(u32, &Path) -> bool) -> Proc {
    let pid = p.pid().as_u32();
    let exe = exe(p);
    // sysinfo keeps the old name after an exec
    let name = exe
        .as_deref()
        .and_then(Path::file_name)
        .unwrap_or(p.name())
        .to_os_string();
    let (argv, env) = arguments(p);
    let argv = if argv.first().is_none_or(|a| a.is_empty()) && exe.is_none() {
        vec![name.clone()]
    } else {
        argv
    };
    let (cmd, whole) = clean(argv, exe.as_deref().unwrap_or(Path::new("")));
    let kind = stem(&name.to_string_lossy());
    Proc {
        pid,
        parent: p.parent().map(Pid::as_u32),
        started: p.start_time(),
        app: !LANGS.contains(&&*kind)
            && !SHELLS.contains(&&*kind)
            && is_app(pid, exe.as_deref().unwrap_or(Path::new(&name))),
        name: name.to_string_lossy().into_owned(),
        exe,
        cmd,
        whole,
        cwd: cwd(p),
        env: if whole { env } else { vec![] },
        mem: p.memory(),
        same_user,
        session: if cfg!(unix) {
            p.session_id().map(Pid::as_u32)
        } else {
            None
        },
        boxed: cfg!(target_os = "linux")
            && std::fs::read_to_string(format!("/proc/{pid}/cgroup")).is_ok_and(|c| boxed(&c)),
        memo: Default::default(),
    }
}

/// Runs in a container of docker or podman.
fn boxed(cgroup: &str) -> bool {
    cgroup.contains("/docker") || cgroup.contains("libpod")
}

fn exe(p: &Process) -> Option<PathBuf> {
    // sysinfo has the path as it was typed, such as ./server
    #[cfg(target_os = "macos")]
    {
        use std::os::unix::ffi::OsStringExt;
        let mut path = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        let len = unsafe {
            libc::proc_pidpath(
                p.pid().as_u32() as i32,
                path.as_mut_ptr().cast(),
                path.len() as u32,
            )
        };
        if len > 0 {
            path.truncate(len as usize);
            return Some(OsString::from_vec(path).into());
        }
    }
    // sysinfo gives an empty path on Windows when it may not look
    p.exe()
        .filter(|e| !e.as_os_str().is_empty())
        .map(Path::to_path_buf)
}

fn cwd(p: &Process) -> Option<PathBuf> {
    let cwd = p.cwd()?;
    // Linux adds this to the path of a folder that is gone
    #[cfg(target_os = "linux")]
    if let Some(real) = cwd
        .to_str()
        .and_then(|c| c.strip_suffix(" (deleted)"))
        .filter(|_| !cwd.exists())
    {
        return Some(real.into());
    }
    Some(cwd.to_path_buf())
}

/// The command and the environment. sysinfo skips empty arguments, and on a Mac it then takes the environment for arguments.
#[cfg(target_os = "macos")]
fn arguments(p: &Process) -> (Vec<OsString>, Vec<OsString>) {
    let mut buf = vec![0u8; 1 << 20]; // kern.argmax, the most a command can be
    let mut len = buf.len();
    let mut mib = [
        libc::CTL_KERN,
        libc::KERN_PROCARGS2,
        p.pid().as_u32() as i32,
    ];
    let failed = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            3,
            buf.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    } != 0;
    if failed {
        return Default::default();
    }
    procargs(&buf[..len])
}

/// argc, the path that was run, padding, then argc arguments, then the environment.
#[cfg(any(target_os = "macos", all(test, unix)))]
fn procargs(buf: &[u8]) -> (Vec<OsString>, Vec<OsString>) {
    use std::os::unix::ffi::OsStringExt;
    let Some((argc, rest)) = buf.split_first_chunk() else {
        return Default::default();
    };
    let path = rest.iter().position(|b| *b == 0).unwrap_or(rest.len());
    // Only the padding up to 8 bytes: more zeros are empty arguments, and skipping them would count the environment as arguments.
    let start = ((path + 8) / 8 * 8).min(rest.len());
    let mut parts = rest[start..]
        .split(|b| *b == 0)
        .map(|part| OsString::from_vec(part.to_vec()));
    let argc = i32::from_ne_bytes(*argc).max(0) as usize;
    let argv = parts.by_ref().take(argc).collect();
    (argv, parts.take_while(|part| !part.is_empty()).collect())
}

#[cfg(target_os = "linux")]
fn arguments(p: &Process) -> (Vec<OsString>, Vec<OsString>) {
    use std::os::unix::ffi::OsStringExt;
    let read = |file: &str| {
        let mut text = std::fs::read(format!("/proc/{}/{file}", p.pid())).unwrap_or_default();
        if text.last() == Some(&0) {
            text.pop();
        } else if text.is_empty() {
            return vec![];
        }
        text.split(|b| *b == 0)
            .map(|part| OsString::from_vec(part.to_vec()))
            .collect()
    };
    (read("cmdline"), read("environ"))
}

#[cfg(windows)]
fn arguments(p: &Process) -> (Vec<OsString>, Vec<OsString>) {
    (p.cmd().to_vec(), p.environ().to_vec())
}

/// The command and whether it is still the one that was run. A process may write a title over it, and then the environment can follow.
fn clean(mut argv: Vec<OsString>, exe: &Path) -> (Vec<OsString>, bool) {
    let Some(first) = argv
        .first()
        .filter(|a| !a.is_empty())
        .map(|a| a.to_string_lossy().into_owned())
    else {
        return (
            vec![exe.file_name().unwrap_or(exe.as_os_str()).into()],
            false,
        );
    };
    let path = Path::new(&first);
    let path = path.strip_prefix(".").unwrap_or(path);
    let (ran, real) = (stem(&first), stem(&exe.to_string_lossy()));
    // such as `nginx: master process /usr/sbin/nginx`
    let title = first
        .rfind(['/', '\\'])
        .is_some_and(|end| first[..end].contains(' '));
    // such as the title `node`, which leaves zeros where the arguments were
    let blanked = argv.len() > 1 && argv[1..].iter().all(|a| a.is_empty());
    let same_name = !title
        && !ran.is_empty()
        && (ran == real || SHELLS.contains(&&*ran) && SHELLS.contains(&&*real));
    let same_file =
        !path.as_os_str().is_empty() && exe.ends_with(path) || path.is_absolute() && path.is_file();
    let whole = !blanked && (same_name || same_file);
    if !whole {
        argv.truncate(1);
    }
    (argv, whole)
}

/// `-zsh`, `Node.EXE` and `/usr/bin/python3.12` are zsh, node and python.
fn stem(path: &str) -> String {
    let name = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let name = name.trim_start_matches('-').trim_end_matches(".exe");
    let short = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    if short.is_empty() { name } else { short }.to_string()
}

#[cfg(target_os = "macos")]
fn app_check() -> impl Fn(u32, &Path) -> bool {
    |_, exe| exe.to_string_lossy().contains(".app/Contents/")
}

/// Programs that a .desktop file opens, by name or by the folder they live in.
#[cfg(target_os = "linux")]
fn app_check() -> impl Fn(u32, &Path) -> bool {
    let bins = folders("PATH", "/usr/bin:/bin");
    let (mut names, mut near) = (HashSet::new(), HashSet::new());
    for text in desktops(&data()) {
        let Some(program) = launches(&text) else {
            continue;
        };
        names.insert(stem(program));
        // a start script often sits next to the real program: google-chrome and chrome
        near.extend(beside(program, &bins));
    }
    move |_, exe| {
        names.contains(&stem(&exe.to_string_lossy()))
            || exe.parent().is_some_and(|f| near.contains(f))
    }
}

/// The folders in this variable.
#[cfg(target_os = "linux")]
pub(crate) fn folders(key: &str, or: &str) -> Vec<PathBuf> {
    let set = std::env::var_os(key).filter(|v| !v.is_empty());
    std::env::split_paths(&set.unwrap_or(or.into())).collect()
}

/// Where the desktop has its .desktop files and icons, those of the user first.
#[cfg(target_os = "linux")]
pub(crate) fn data() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    [
        folders("XDG_DATA_HOME", &format!("{home}/.local/share")),
        folders("XDG_DATA_DIRS", "/usr/local/share:/usr/share"),
    ]
    .concat()
}

/// What is in each .desktop file.
#[cfg(target_os = "linux")]
pub(crate) fn desktops(data: &[PathBuf]) -> impl Iterator<Item = String> + '_ {
    let files = data.iter().map(|data| data.join("applications").read_dir());
    let files = files.flatten().flatten().flatten().map(|file| file.path());
    let files = files.filter(|file| file.extension().is_some_and(|e| e == "desktop"));
    files.filter_map(|file| std::fs::read_to_string(file).ok())
}

/// The folder where this program really is, when only its own programs are in it.
#[cfg(target_os = "linux")]
pub(crate) fn beside(program: &str, bins: &[PathBuf]) -> Option<PathBuf> {
    let mut real = bins.iter().map(|bin| bin.join(program).canonicalize());
    let folder = real.find_map(Result::ok)?.parent()?.to_path_buf();
    Some(folder).filter(|f| !f.ends_with("bin") && !f.ends_with("games"))
}

/// The program that a .desktop file runs in a window of its own.
#[cfg(any(test, target_os = "linux"))]
pub(crate) fn launches(text: &str) -> Option<&str> {
    let main = text.split("\n[").next()?;
    if main.lines().any(|l| l == "Terminal=true") {
        return None;
    }
    let exec = main.lines().find_map(|l| l.strip_prefix("Exec="))?;
    match exec.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next(),
        None => exec
            .split_whitespace()
            .find(|word| *word != "env" && !word.contains('=')),
    }
}

#[cfg(windows)]
fn app_check() -> impl Fn(u32, &Path) -> bool {
    use windows::core::BOOL;
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowThreadProcessId, IsWindowVisible,
    };
    unsafe extern "system" fn see(window: HWND, pids: LPARAM) -> BOOL {
        let mut class = [0u16; 64];
        let len = GetClassNameW(window, &mut class) as usize;
        // a console window says it belongs to the program that runs in it
        if IsWindowVisible(window).as_bool()
            && String::from_utf16_lossy(&class[..len]) != "ConsoleWindowClass"
        {
            let mut pid = 0;
            GetWindowThreadProcessId(window, Some(&mut pid));
            (*(pids.0 as *mut HashSet<u32>)).insert(pid);
        }
        true.into()
    }
    let mut pids: HashSet<u32> = HashSet::new();
    let _ = unsafe { EnumWindows(Some(see), LPARAM(&mut pids as *mut _ as isize)) };
    move |pid, _| pids.contains(&pid)
}

/// The only way HeldBy runs another program.
pub fn run(program: &Path, args: &[&str], limit: Duration) -> Result<String, Miss> {
    let end = Instant::now() + limit;
    let left = || end.saturating_duration_since(Instant::now());
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // CREATE_NO_WINDOW
    let mut child = {
        // On a Mac a program that is opened in the same moment would also get this pipe, and keep it open until it ends itself.
        static ONE: Mutex<()> = Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        command.spawn().map_err(|e| Miss::Failed(e.to_string()))?
    };
    let out = read_all(child.stdout.take().unwrap());
    let err = read_all(child.stderr.take().unwrap());
    // Not a join: a program that ended but whose child keeps the pipe open is reported as Late.
    if let (Ok(out), Ok(err)) = (out.recv_timeout(left()), err.recv_timeout(left())) {
        while !left().is_zero() {
            match child.try_wait() {
                Ok(Some(status)) => {
                    return if status.success() {
                        Ok(out)
                    } else {
                        Err(Miss::Failed(err))
                    }
                }
                _ => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(Miss::Late)
}

fn read_all(mut pipe: impl Read + Send + 'static) -> mpsc::Receiver<String> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = vec![];
        let _ = pipe.read_to_end(&mut bytes);
        let _ = send.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    receive
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cleaned(argv: &[&str], exe: &str) -> (Vec<String>, bool) {
        let (cmd, whole) = clean(argv.iter().map(OsString::from).collect(), Path::new(exe));
        (
            cmd.into_iter().map(|a| a.into_string().unwrap()).collect(),
            whole,
        )
    }

    #[test]
    fn a_port_without_a_known_holder_is_only_looked_for_when_all_are() {
        // other programs open and close ports too
        let seen = (0..50).any(|_| {
            let mut last = scan().unwrap();
            last.taken.insert(1);
            same_ports(&last, false) && !same_ports(&last, true)
        });
        assert!(seen);
    }

    #[test]
    fn netstat_on_a_mac() {
        let text = "Active Internet connections (including servers)
Proto Recv-Q Send-Q  Local Address          Foreign Address        (state)      rxbytes      txbytes
tcp4       0      0  *.22                   *.*                    LISTEN             0            0
tcp6       0      0  ::1.7000               *.*                    LISTEN             0            0
tcp4       0      0  192.0.2.5.50123        192.0.2.9.443          ESTABLISHED     9000          800
";
        assert_eq!(netstat_mac(text), BTreeSet::from([22, 7000]));
    }

    #[test]
    fn a_mac_names_the_holders_of_others() {
        let text = "
Proto Recv-Q Send-Q  Local Address  Foreign Address  (state)  rxbytes  txbytes  rhiwat  shiwat  process:pid  state  options
tcp4       0      0  127.0.0.1.4767  *.*  LISTEN  0  0  65536  65536  NetAgent:3582  00080 00000006
tcp4       0      0  *.22            *.*  LISTEN  0  0  131072  131072  launchd:1  00180 00000006
tcp4       0      0  *.111           *.*  LISTEN  0  0  131072  131072  launchd:1  00180 00000006
tcp6       0      0  ::1.7000        *.*  LISTEN  0  0  131072  131072  Some App:H:77  00180 00000006
tcp4       0      0  *.8021          *.*  LISTEN  0  0  131072  131072  412  0  00180 00000006
tcp4       0      0  192.0.2.5.50123  192.0.2.9.443  ESTABLISHED  9000  800  1  1  Mail:9  00080 00000006
";
        let names = names_mac(text);
        assert_eq!(names[&4767], "NetAgent");
        assert_eq!(names[&22], "Remote Login (ssh)");
        assert_eq!(names[&111], "launchd");
        assert_eq!(names[&7000], "Some App:H");
        assert_eq!(names.len(), 4);
    }

    #[test]
    fn netstat_on_windows_in_any_language() {
        let text = "
Aktive Verbindungen

  Proto  Lokale Adresse         Remoteadresse          Status           PID
  TCP    0.0.0.0:135            0.0.0.0:0              ABHÖREN         1148
  TCP    [::]:3000              [::]:0                 ABHÖREN         4711
  TCP    192.0.2.5:50123        192.0.2.9:443          HERGESTELLT     5000
  UDP    0.0.0.0:5353           *:*                                    2000
";
        assert_eq!(netstat_win(text), BTreeSet::from([135, 3000]));
    }

    #[test]
    fn proc_net_table() {
        let text = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 00000000:1538 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 4242 1 0000000000000000 100 0 0 10 0
   1: 0100007F:C350 0100007F:1538 01 00000000:00000000 00:00000000 00000000  1000        0 4243 1 0000000000000000 20 4 30 10 -1
   2: 00000000000000000000000001000000:0BB8 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 4244 1 0000000000000000 100 0 0 10 0
";
        assert_eq!(proc_net(text), BTreeSet::from([5432, 3000]));
    }

    #[test]
    fn a_command_that_was_written_over_is_cut() {
        assert_eq!(
            cleaned(&["npm run dev", "HOME=/x"], "/x/bin/node"),
            (vec!["npm run dev".into()], false)
        );
        assert_eq!(
            cleaned(&[], "/sbin/launchd"),
            (vec!["launchd".into()], false)
        );
        assert_eq!(
            cleaned(&["", "HOME=/x"], "/x/bin/node"),
            (vec!["node".into()], false)
        );
        let title = "nginx: master process /usr/sbin/nginx";
        assert_eq!(
            cleaned(&[title, "HOME=/x"], "/usr/sbin/nginx"),
            (vec![title.into()], false)
        );
        // blanked to one word, the rest of the command is lost
        let blanked = (vec!["node".into()], false);
        assert_eq!(cleaned(&["node", "", ""], "/x/bin/node"), blanked);
        assert!(cleaned(&["node", "", "x"], "/x/bin/node").1);
        assert!(cleaned(&["node"], "/x/bin/node").1);
        assert!(!cleaned(&[".", "x"], "/x/bin/node").1);
        assert!(!cleaned(&["./", "x"], "/x/bin/node").1);
        // nothing is known about the file, so nothing proves the command
        assert_eq!(cleaned(&["node", "x"], ""), (vec!["node".into()], false));
    }

    #[cfg(unix)]
    #[test]
    fn a_blanked_command_lets_no_env_in() {
        let read = |argc: i32, rest: &[u8]| {
            let (argv, env) = procargs(&[&argc.to_ne_bytes(), rest].concat());
            let text = |v: Vec<OsString>| -> Vec<String> {
                v.into_iter().map(|a| a.into_string().unwrap()).collect()
            };
            (text(argv), text(env))
        };
        let is = |argv: &[&str], env: &[&str]| {
            let text = |v: &[&str]| v.iter().map(|a| a.to_string()).collect::<Vec<_>>();
            (text(argv), text(env))
        };
        // the path is padded to 8 bytes with at least one zero
        let path = b"/x/node\0";
        let longer = b"/xy/node\0\0\0\0\0\0\0\0";
        for path in [&path[..], &longer[..]] {
            let with = |args: &[u8]| read(3, &[path, args].concat());
            assert_eq!(
                with(b"node\0a\0\0A=1\0B=2\0\0C=3\0"),
                is(&["node", "a", ""], &["A=1", "B=2"])
            );
            assert_eq!(
                with(b"\0/x/a.js\0b\0A=1\0"),
                is(&["", "/x/a.js", "b"], &["A=1"])
            );
            assert_eq!(with(b"\0\0\0A=1\0"), is(&["", "", ""], &["A=1"]));
        }
        assert_eq!(read(3, b""), is(&[""], &[]));
        assert_eq!(read(3, b"/x/no"), is(&[""], &[]));
        assert_eq!(read(3, b"/xy/node\0"), is(&[""], &[]));
        assert_eq!(read(3, b"/x/node\0node\0a"), is(&["node", "a"], &[]));
        assert_eq!(read(-1, b"/x/node\0"), is(&[], &[]));
        assert_eq!(procargs(&[1, 0]), Default::default());
    }

    /// `brew upgrade` deletes the old file while servers go on running, and then `proc_pidpath` knows no path. sysinfo has the one that was run, from the process itself.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_program_whose_file_is_gone_keeps_its_command() {
        use std::io::{BufRead, BufReader};
        let dir = tempfile::tempdir().unwrap();
        let node = |args: &[&str]| Command::new("node").args(args).output().unwrap().stdout;
        let real = String::from_utf8(node(&["-p", "process.execPath"])).unwrap();
        let file = dir.path().join("node");
        std::fs::copy(real.trim(), &file).unwrap();
        let script = "console.log('up'); setInterval(() => {}, 1000)";
        let mut command = Command::new(&file);
        let command = command.args(["-e", script]).env("HELDBY_T", "x");
        let mut child = command.stdout(Stdio::piped()).spawn().unwrap();
        let mut line = String::new();
        let out = BufReader::new(child.stdout.take().unwrap()).read_line(&mut line);
        std::fs::remove_file(&file).unwrap();
        // not that of `with_system`, which another test may have used while the file was there
        let mut system = System::new().unwrap();
        let pid = Pid::from_u32(child.id());
        // no arguments and no environment, as `procs` asks on a Mac
        let kind = ProcessRefreshKind::nothing().with_exe(UpdateKind::Always);
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, kind);
        let p = system.process(pid).map(|p| proc(p, true, &|_, _| false));
        let _ = (child.kill(), child.wait());
        assert!(out.is_ok() && line == "up\n");
        let p = p.unwrap();
        assert_eq!(p.exe.as_ref(), Some(&file));
        assert!(p.whole && p.cmd[1..] == ["-e", script]);
        assert!(p.env.iter().any(|e| e == "HELDBY_T=x"));
    }

    #[test]
    fn a_whole_command_is_kept() {
        for (argv, exe) in [
            (&["python3", "-m", "http.server"][..], "/usr/bin/python3.12"),
            (&["node", "serve.mjs"], "C:\\x\\Node.EXE"),
            (&["-zsh"], "/bin/zsh"),
            (&["sh", "-c", "next dev"], "/bin/dash"),
            (&["./my app/server", "x"], "/srv/my app/server"),
            (&["2.1.358"], "/x/versions/2.1.358"),
        ] {
            assert_eq!(
                cleaned(argv, exe),
                (argv.iter().map(|a| a.to_string()).collect(), true)
            );
        }
        let real = std::env::current_exe().unwrap();
        assert!(cleaned(&[real.to_str().unwrap(), "x"], "/other/name").1);
    }

    #[test]
    fn containers_by_cgroup() {
        assert!(boxed("0::/system.slice/docker-0123abcd.scope\n"));
        assert!(boxed("12:pids:/docker/0123abcd\n"));
        assert!(boxed(
            "0::/user.slice/user-1000.slice/libpod-0123abcd.scope\n"
        ));
        assert!(!boxed("0::/user.slice/user-1000.slice/session-2.scope\n"));
    }

    #[test]
    fn desktop_files() {
        assert_eq!(
            launches(
                "[Desktop Entry]\nExec=/opt/editor/editor %F\n[Desktop Action new]\nExec=other\n"
            ),
            Some("/opt/editor/editor")
        );
        assert_eq!(
            launches("[Desktop Entry]\nExec=\"/opt/my app/run\" %U\n"),
            Some("/opt/my app/run")
        );
        assert_eq!(
            launches("[Desktop Entry]\nExec=env A=1 /snap/bin/browser %u\n"),
            Some("/snap/bin/browser")
        );
        assert_eq!(
            launches("[Desktop Entry]\nExec=monitor\nTerminal=true\n"),
            None
        );
    }

    #[test]
    fn run_reads_while_it_waits() {
        let node = |code: &str, limit| {
            run(
                Path::new("node"),
                &["-e", code],
                Duration::from_millis(limit),
            )
        };
        assert_eq!(
            node("process.stdout.write('x'.repeat(200000))", 5000)
                .unwrap()
                .len(),
            200_000
        );
        assert_eq!(
            node(
                "process.stderr.write('x'.repeat(200000)); process.stdout.write('ok')",
                5000
            )
            .unwrap(),
            "ok"
        );
        assert!(
            matches!(node("console.error('no such thing'); process.exit(3)", 5000), Err(Miss::Failed(e)) if e.contains("no such thing"))
        );
        let start = Instant::now();
        assert!(matches!(
            node("setInterval(() => {}, 1000)", 300),
            Err(Miss::Late)
        ));
        assert!(start.elapsed() < Duration::from_secs(3));
        assert!(matches!(
            run(
                Path::new("heldby-no-such-program"),
                &[],
                Duration::from_secs(1)
            ),
            Err(Miss::Failed(_))
        ));
    }

    #[test]
    fn a_parent_is_older_than_its_child() {
        let proc = |pid, parent, started| Proc {
            pid,
            parent,
            started,
            name: "x".into(),
            exe: None,
            cmd: vec!["x".into()],
            whole: false,
            cwd: None,
            env: vec![],
            mem: 0,
            same_user: true,
            session: None,
            boxed: false,
            app: false,
            memo: Default::default(),
        };
        let scan = |procs: Vec<Proc>| Scan {
            raws: vec![],
            procs: procs.into_iter().map(|p| (p.pid, p)).collect(),
            ports: HashMap::new(),
            taken: BTreeSet::new(),
            names: HashMap::new(),
            cut: HashSet::new(),
            mine: HashMap::new(),
            tree: Tree::default(),
        };
        let s = scan(vec![
            proc(1, None, 5),
            proc(3, Some(1), 5),
            proc(2, Some(1), 9),
            proc(4, Some(1), 4),
            proc(5, Some(77), 9),
        ]);
        assert_eq!(s.kids(1), [2, 3]);
        assert_eq!(s.parent(&s.procs[&2]).map(|p| p.pid), Some(1));
        assert!(s.parent(&s.procs[&4]).is_none());
        assert!(s.parent(&s.procs[&5]).is_none());
        // on Windows 0 means it could not be opened
        let s = scan(vec![proc(1, None, 0), proc(2, Some(1), 5)]);
        assert_eq!(s.parent(&s.procs[&2]).is_none(), cfg!(windows));
        // Windows gave the pid of a dead parent to its grandchild within one second
        let s = scan(vec![proc(1, Some(2), 5), proc(2, Some(1), 5)]);
        assert!(s.parent(&s.procs[&1]).is_none() && s.parent(&s.procs[&2]).is_none());
    }
}
