//! Remembers the command of a program that is stopped, and starts it again.

use crate::chain::{self, BACKS, FRONTS};
use crate::scan::{self, scan, Fail, Miss, Proc, Scan, Yes};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::io::{ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

type Id = (u32, u64);

/// Between two looks at the processes.
const TICK: Duration = Duration::from_millis(100);

/// What it takes to run a program again. No Debug: env must not reach a log or the screen.
#[derive(Clone)]
pub struct Recipe {
    pub cmd: Vec<OsString>,
    pub exe: Option<PathBuf>,
    pub cwd: PathBuf,
    pub env: Vec<OsString>,
    /// Every port the row had, first the one it must get back.
    pub ports: Vec<u16>,
    /// An app with a window that is not part of the project.
    pub app: bool,
    /// It was a dev server when it was stopped.
    pub dev: bool,
    pub root: Option<PathBuf>,
}

static MINE: Mutex<BTreeMap<Id, Recipe>> = Mutex::new(BTreeMap::new());
static CUT: Mutex<BTreeSet<Id>> = Mutex::new(BTreeSet::new());

fn kept<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Names of what did not come back when it was tried: they only get the command to copy.
pub const COPY_ONLY: &[&str] = &[];

#[derive(Debug)]
pub enum Up {
    Ready,
    /// It listens on a port that the row did not have.
    Moved(u16),
    Still,
}

/// Everything that one `start` opened.
#[derive(Clone)]
pub struct Set {
    /// The command itself. 0 = an app that the system opened, nothing of it is in `all`.
    pub id: u32,
    pub ended: Arc<AtomicBool>,
    /// How long the log was before.
    pub from: u64,
    /// Every process ever seen in it.
    pub all: Vec<Id>,
    /// Who is asked to close, decided by the first `close`.
    pub ask: Option<Vec<Id>>,
    /// Of those, who may be forced when it was a dev server.
    pub force: Vec<Id>,
}

pub struct Started {
    pub up: Up,
    pub set: Set,
    /// It did not work, and what was opened does not close either.
    pub fail: Option<Fail>,
}

impl Recipe {
    /// chain = the part of a chain to bring back, its top first.
    pub fn of(
        chain: &[u32],
        scan: &Scan,
        ports: &[u16],
        dev: bool,
        root: Option<&Path>,
    ) -> Option<Recipe> {
        let chain: Vec<&Proc> = chain.iter().filter_map(|i| scan.procs.get(i)).collect();
        let ports = ports.to_vec();
        if let Some(old) = chain.first().and_then(|p| mine(p.pid, p.started)) {
            return Some(Recipe { ports, ..old });
        }
        let top = chain.iter().position(|p| p.whole && p.cwd.is_some())?;
        let p = chain[top];
        Some(Recipe {
            cmd: p.cmd.clone(),
            exe: p.exe.clone(),
            cwd: p.cwd.clone()?,
            // a Mac hides the one of its own programs, such as sh, but what they start has the same
            env: chain[top..].iter().find(|p| !p.env.is_empty())?.env.clone(),
            ports,
            app: p.app && chain::place(p, root) != Some(true) && has_window(p.pid),
            dev,
            root: root.map(Path::to_path_buf),
        })
    }
}

/// Not a program that is only packed in an app, such as the postgres of Postgres.app.
#[cfg(target_os = "macos")]
fn has_window(pid: u32) -> bool {
    use objc2_app_kit::NSRunningApplication;
    NSRunningApplication::runningApplicationWithProcessIdentifier(pid as i32).is_some()
}

#[cfg(not(target_os = "macos"))]
fn has_window(_pid: u32) -> bool {
    true
}

/// The recipe of a command that `start` opened.
pub fn mine(pid: u32, started: u64) -> Option<Recipe> {
    kept(&MINE).get(&(pid, started)).cloned()
}

/// Remembers the runners of `chain::cuts` when their row is stopped.
pub fn cut(runners: &[Id]) {
    kept(&CUT).extend(runners);
}

pub fn is_cut(pid: u32, started: u64) -> bool {
    kept(&CUT).contains(&(pid, started))
}

/// The command to copy, and whether it surely works as it is.
pub fn line(chain: &[u32], scan: &Scan) -> (String, bool) {
    written(chain, scan, typed)
}

/// The command to read. It looks at no file: every look at the ports makes one for each row, and a folder of a PATH can be on a network that does not answer.
pub fn text(pid: u32, scan: &Scan) -> String {
    written(&[pid], scan, |cmd, _| (spelled(cmd).join(" "), true)).0
}

fn written(
    chain: &[u32],
    scan: &Scan,
    typed: impl Fn(&[OsString], &[OsString]) -> (String, bool),
) -> (String, bool) {
    let chain: Vec<&Proc> = chain.iter().filter_map(|i| scan.procs.get(i)).collect();
    let Some(top) = chain.first() else {
        return Default::default();
    };
    let old = mine(top.pid, top.started);
    let whole = chain.iter().find(|p| p.whole).map(|p| (&p.cmd, &p.env));
    match old.as_ref().map(|r| (&r.cmd, &r.env)).or(whole) {
        Some((cmd, env)) => {
            let (line, same) = typed(cmd, env);
            (line, same && cmd.iter().all(|a| a.to_str().is_some()))
        }
        // a title, it has spaces of its own
        None => (
            top.cmd.join(OsStr::new(" ")).to_string_lossy().into(),
            false,
        ),
    }
}

/// Each word with the quotes it needs.
#[cfg(unix)]
fn spelled(cmd: &[OsString]) -> Vec<String> {
    cmd.iter().map(|a| quoted(&a.to_string_lossy())).collect()
}

#[cfg(windows)]
use spelled_win as spelled;

#[cfg(any(windows, test))]
fn spelled_win(cmd: &[OsString]) -> Vec<String> {
    cmd.iter()
        .map(|a| quoted_win(&a.to_string_lossy()))
        .collect()
}

/// A command as someone types it, and whether it means the same in every shell of this system.
#[cfg(unix)]
fn typed(cmd: &[OsString], _env: &[OsString]) -> (String, bool) {
    (spelled(cmd).join(" "), true)
}

#[cfg(windows)]
fn typed(cmd: &[OsString], env: &[OsString]) -> (String, bool) {
    let own = std::env::var_os("PATH").unwrap_or_default();
    typed_win(
        cmd,
        env,
        &[[OsStr::new("PATH"), &own].join(OsStr::new("="))],
    )
}

#[cfg(unix)]
pub(crate) fn quoted(word: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "-_./:=+@,%".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        return word.into();
    }
    format!("'{}'", word.replace('\'', r"'\''"))
}

/// For cmd.exe and for PowerShell, which takes a line that begins with quotes for a text and not for a command.
// shortcut: a program that no PATH finds still begins with quotes when its folder has a space, and then only cmd.exe runs it; use its short name (PROGRA~1) when someone needs that
#[cfg(any(windows, test))]
fn typed_win(cmd: &[OsString], env: &[OsString], own: &[OsString]) -> (String, bool) {
    let mut words = spelled_win(cmd);
    if let Some(file) = cmd.first().filter(|_| words[0].starts_with('"')) {
        // `own` is what a new terminal has: another PATH, such as that of a venv, can find another program there
        let find = |env| name_in_path(Path::new(file), env);
        if let Some(name) = find(env).filter(|name| find(own).as_ref() == Some(name)) {
            words[0] = name;
        }
    }
    let begins = words.first().is_none_or(|word| !word.starts_with('"'));
    let mut rest = cmd.iter().skip(1).map(|a| a.to_string_lossy());
    let same = begins && rest.all(|word| same_in_both(&word));
    (words.join(" "), same)
}

#[cfg(test)]
thread_local! {
    /// How often a PATH was searched for a name, for a test.
    pub static SEARCHED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Its name alone, when that finds this very file.
#[cfg(any(windows, test))]
fn name_in_path(file: &Path, env: &[OsString]) -> Option<String> {
    #[cfg(test)]
    SEARCHED.with(|n| n.set(n.get() + 1));
    let name = Path::new(file.file_name()?);
    let found = in_path(env, |dir| {
        Some(dir.join(name)).filter(|path| path.is_file())
    })?;
    let real = |path: &Path| path.canonicalize().ok();
    let same = real(&found)? == real(file)?;
    name.to_str()
        .filter(|name| same && plain_win(name))
        .map(str::to_string)
}

/// Needs no quotes. PowerShell cuts `-Dspring.profiles.active=dev` in two at the first dot.
#[cfg(any(windows, test))]
fn plain_win(word: &str) -> bool {
    let plain = |c: char| c.is_alphanumeric() || r"-_./\:=+".contains(c);
    !word.is_empty() && word.chars().all(plain) && !(word.starts_with('-') && word.contains('.'))
}

/// Quotes keep a space, & | ; < > ( ) and more as they are in both shells. For the rest each has its own way, and so has every version of PowerShell.
#[cfg(any(windows, test))]
fn same_in_both(word: &str) -> bool {
    let mut pairs = word.chars().zip(word.chars().skip(1));
    let var = |c: char| c.is_alphanumeric() || "_{($:?^".contains(c);
    plain_win(word)
        || !(word.is_empty()
            || word.ends_with('\\')
            || word.contains(|c: char| "\"`\u{201c}\u{201d}\u{201e}".contains(c) || c.is_control())
            || word.matches('%').count() > 1
            || pairs.any(|(a, b)| a == '$' && var(b)))
}

#[cfg(any(windows, test))]
fn quoted_win(word: &str) -> String {
    if plain_win(word) {
        return word.into();
    }
    // a program reads \ before a quote as an escape, and only there
    let mut out = String::from('"');
    let mut slashes = 0;
    for c in word.chars() {
        if c == '"' {
            out += &r"\".repeat(slashes + 1);
        }
        slashes = if c == '\\' { slashes + 1 } else { 0 };
        out.push(c);
    }
    out + &r"\".repeat(slashes) + "\""
}

/// Opens the command again and waits until it holds its first port. `seen` is told at once, and after every look, what belongs to it.
pub fn start(r: &Recipe, log: &Path, wait: Duration, seen: &dyn Fn(&Set)) -> Result<Started, Fail> {
    if !r.cwd.is_dir() {
        return Err(Fail::new("gone_folder", r.cwd.to_string_lossy()));
    }
    let port = r.ports.first().copied().unwrap_or_default();
    let holder = |scan: &Scan| {
        let mut held = scan.ports.iter().filter(|(_, ports)| ports.contains(&port));
        held.find_map(|(pid, _)| Some(chain::names(scan.procs.get(pid)?)[0].clone()))
    };
    let before = scan()?;
    if before.taken.contains(&port) {
        return Err(Fail::new("taken", holder(&before).unwrap_or_default()));
    }
    let mut set = open(r, log)?;
    seen(&set);
    let end = Instant::now() + wait;
    let (mut up, mut hidden) = (Up::Still, false);
    let fail = loop {
        // one look that fails says nothing about the program
        if let Ok(scan) = scan() {
            let step = now(&mut set, r, &scan);
            seen(&set);
            up = match step {
                None => break Fail::new("exited", first_error(log, set.from)),
                Some(Up::Ready) => {
                    return Ok(Started {
                        up: Up::Ready,
                        set,
                        fail: None,
                    })
                }
                Some(up) => up,
            };
            let taken = scan.taken.contains(&port);
            match holder(&scan) {
                Some(name) => break Fail::new("taken", name),
                // Nobody knows whose it is. Once can also be this program, when it began to listen in the middle of a look.
                None if taken && hidden => break Fail::new("taken", ""),
                None => hidden = taken,
            }
        }
        if Instant::now() >= end {
            return Ok(Started {
                up,
                set,
                fail: None,
            });
        }
        std::thread::sleep(TICK);
    };
    match close(&mut set, r, Yes::No) {
        Ok(()) => Err(fail),
        Err(_) => Ok(Started {
            up: Up::Still,
            set,
            fail: Some(Fail {
                ask: Yes::Force,
                ..fail
            }),
        }),
    }
}

/// The names and values of its environment.
fn vars(env: &[OsString]) -> impl Iterator<Item = (&OsStr, &OsStr)> {
    env.iter().filter_map(|var| {
        let bytes = var.as_encoded_bytes();
        // Windows has names that begin with a =
        let at = 1 + bytes.get(1..)?.iter().position(|b| *b == b'=')?;
        // SAFETY: both are cut from an OsStr, next to a character of ASCII
        let part = |part| unsafe { OsStr::from_encoded_bytes_unchecked(part) };
        Some((part(&bytes[..at]), part(&bytes[at + 1..])))
    })
}

/// The first that `file` finds in the folders of the PATH in this environment.
fn in_path(env: &[OsString], file: impl Fn(&Path) -> Option<PathBuf>) -> Option<PathBuf> {
    let (_, dirs) =
        vars(env).find(|(k, _)| *k == "PATH" || cfg!(windows) && k.eq_ignore_ascii_case("PATH"))?;
    std::env::split_paths(dirs).find_map(|dir| file(&dir))
}

/// The file that the command means: found with its own PATH, because the one that ran may be gone after an update.
fn program(r: &Recipe) -> Option<PathBuf> {
    let name = Path::new(r.cmd.first()?);
    let file = |folder: &Path| {
        let mut path = r.cwd.join(folder).join(name).into_os_string();
        if cfg!(windows) && !path.to_string_lossy().to_lowercase().ends_with(".exe") {
            path.push(".exe");
        }
        Some(PathBuf::from(path)).filter(|path| runs(path))
    };
    let found = if name.components().count() > 1 {
        file(Path::new(""))
    } else {
        in_path(&r.env, file)
    };
    found.or_else(|| r.exe.clone().filter(|exe| runs(exe)))
}

fn runs(file: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(windows)]
    file.is_file()
}

/// The .app folder, when the system has to open it.
fn bundle(r: &Recipe) -> Option<&Path> {
    let mut folders = r
        .exe
        .as_ref()
        .filter(|_| cfg!(target_os = "macos") && r.app)?
        .ancestors();
    folders.find(|f| f.extension().is_some_and(|e| e == "app"))
}

fn open(r: &Recipe, log: &Path) -> Result<Set, Fail> {
    let name = || {
        r.cmd
            .first()
            .map_or("".into(), |name| name.to_string_lossy())
    };
    let missing = || Fail::new("no_program", name());
    let failed = |e: std::io::Error| match e.kind() {
        ErrorKind::NotFound => missing(),
        _ => Fail::new("no_start", e),
    };
    let mut set = Set {
        id: 0,
        ended: Arc::default(),
        from: 0,
        all: vec![],
        ask: None,
        force: vec![],
    };
    if let Some(app) = bundle(r) {
        if !app.is_dir() {
            return Err(missing());
        }
        let given: Vec<_> = r.cmd[1..].iter().map(|a| a.to_string_lossy()).collect();
        let app = app.to_string_lossy();
        let mut args = vec!["-a", &app, "--args"];
        args.extend(given.iter().map(|a| &**a));
        scan::run(Path::new("/usr/bin/open"), &args, Duration::from_secs(10)).map_err(|miss| {
            match miss {
                Miss::Late => Fail::new("no_start", "open did not answer"),
                Miss::Failed(e) => Fail::new("no_start", e.trim()),
            }
        })?;
        return Ok(set);
    }
    let file = program(r).ok_or_else(missing)?;
    let mut options = OpenOptions::new();
    options.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    // without a log it can still run
    let log = options.open(log).ok();
    // one from before keeps the mode it had
    #[cfg(unix)]
    if let Some(log) = &log {
        let _ = log.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600));
    }
    set.from = log
        .as_ref()
        .and_then(|log| log.metadata().ok())
        .map_or(0, |m| m.len());
    let to_log = || {
        let log = log.as_ref().and_then(|log| log.try_clone().ok());
        log.map_or_else(Stdio::null, Stdio::from)
    };
    // The program keeps the other end of its own stdin, so that stdin never ends, not even after HeldBy: Tailwind and esbuild stop watching when it does.
    let (stdin, keep) = std::io::pipe().map_err(failed)?;
    let mut command = Command::new(file);
    command
        .args(&r.cmd[1..])
        .current_dir(&r.cwd)
        .env_clear()
        .envs(vars(&r.env))
        .stdin(stdin)
        .stdout(to_log())
        .stderr(to_log());
    #[cfg(unix)]
    {
        use std::os::{fd::AsRawFd, unix::process::CommandExt};
        let keep = keep.as_raw_fd();
        command.arg0(&r.cmd[0]);
        // SAFETY: only system calls that are allowed between fork and exec
        unsafe {
            command.pre_exec(move || {
                // A Mac marks a new pipe or socket as not for children in a second call. One that another thread opened just now would stay open in the program: 7 ms for the highest limit there is.
                #[cfg(target_os = "macos")]
                for fd in 3..libc::getdtablesize() {
                    libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC);
                }
                if libc::setsid() < 0 || libc::fcntl(keep, libc::F_SETFD, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::{io::AsRawHandle, process::CommandExt};
        use windows::Win32::Foundation::{SetHandleInformation, HANDLE, HANDLE_FLAG_INHERIT};
        let keep = HANDLE(keep.as_raw_handle());
        unsafe { SetHandleInformation(keep, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }
            .map_err(|e| failed(e.into()))?;
        // shortcut: quotes inside of a `cmd /c` line are lost, because Windows gives it to us in pieces; read the raw line when someone starts such a file
        command.creation_flags(0x0800_0000 | 0x0000_0200); // CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP
    }
    let mut child = command.spawn().map_err(failed)?;
    drop(keep);
    set.id = child.id();
    // before the thread that waits, so that this pid cannot belong to someone else yet
    if let Some(started) = scan::started(set.id) {
        set.all.push((set.id, started));
        // shortcut: stays until HeldBy quits, a few KB for each start; drop the ones that ended when that is too much
        kept(&MINE).insert((set.id, started), r.clone());
    }
    let ended = set.ended.clone();
    std::thread::spawn(move || {
        let _ = child.wait();
        ended.store(true, Ordering::SeqCst);
    });
    Ok(set)
}

/// The first line in the log after `from` that looks like an error, or else the first line.
pub fn first_error(log: &Path, from: u64) -> String {
    let read = || {
        let mut file = std::fs::File::open(log).ok()?;
        // shorter than that: it was emptied, because it was too long
        let from = if from > file.metadata().ok()?.len() {
            0
        } else {
            from
        };
        file.seek(SeekFrom::Start(from)).ok()?;
        let mut bytes = vec![];
        file.take(1 << 20).read_to_end(&mut bytes).ok()?;
        Some(plain(&String::from_utf8_lossy(&bytes)))
    };
    let text = read().unwrap_or_default();
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let bad = |line: &&str| {
        let line = line.to_lowercase();
        let signs = [
            "error:",
            "error[",
            "error [",
            "error in ",
            "exception:",
            "exception.",
            "fatal",
            "panic",
            "cannot ",
            "not found",
            "no such file",
            "permission denied",
        ];
        signs.iter().any(|sign| line.contains(sign))
    };
    let first = lines.clone().find(bad);
    // npm says what it runs in lines with a >
    let line = first.or_else(|| lines.find(|l| !l.starts_with("> ")));
    line.unwrap_or_default().chars().take(300).collect()
}

/// Without the codes for colors and titles of a terminal.
fn plain(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some((before, code)) = rest.split_once('\x1b') {
        out += before;
        let end = match code.strip_prefix('[') {
            Some(code) => code.find(|c| ('@'..='~').contains(&c)).map(|at| at + 1),
            None => code.find('\x07').filter(|_| code.starts_with(']')),
        };
        rest = end.map_or(code, |end| &code[end + 1..]);
    }
    out + rest
}

/// Adds what the processes of this start opened since the last look.
pub fn grow(set: &mut Set, scan: &Scan) {
    if set.id == 0 {
        return;
    }
    let known = |p: &Proc| set.all.contains(&(p.pid, p.started));
    // after the command ended, its pid and so the number of its session can belong to someone else
    let ended = set.ended.load(Ordering::SeqCst);
    let reused = ended && scan.procs.get(&set.id).is_some_and(|p| !known(p));
    // a command that fails at once leaves its helpers without a parent, only the session still tells whose they are
    let here = |p: &Proc| p.pid == set.id || p.session == Some(set.id);
    let procs = scan.procs.values();
    let mut todo: Vec<u32> = procs
        .filter(|p| known(p) || !reused && here(p))
        .map(|p| p.pid)
        .collect();
    let (mut seen, mut new) = (HashSet::new(), vec![]);
    while let Some(pid) = todo.pop() {
        if seen.insert(pid) {
            let p = &scan.procs[&pid];
            new.extend((!known(p)).then_some(p));
            todo.extend(scan.kids(pid));
        }
    }
    set.all.extend(new.iter().map(|p| (p.pid, p.started)));
    let Some(ask) = &mut set.ask else { return };
    let root = set.all.first().and_then(|(pid, at)| mine(*pid, *at)?.root);
    // a tool that is left alone keeps all that it opens
    let spared = |p: &Proc| {
        let above = std::iter::successors(Some(p), |p| scan.parent(p));
        let mut above = above.take_while(|p| set.all.contains(&(p.pid, p.started)));
        above.any(|p| chain::barrier(p, root.as_deref()))
    };
    new.retain(|p| !spared(p));
    ask.extend(new.iter().map(|p| (p.pid, p.started)));
}

/// Those of `ids` that still run.
fn alive<'a>(ids: &[Id], scan: &'a Scan) -> Vec<&'a Proc> {
    let same = |(pid, at): &Id| scan.procs.get(pid).filter(|p| p.started == *at);
    ids.iter().filter_map(same).collect()
}

/// The ones that nothing else in the set opened, or that outlived it.
fn tops(set: &Set, scan: &Scan) -> Vec<u32> {
    let live = alive(&set.all, scan);
    let inner = |p: &&&Proc| {
        let parent = scan.parent(p).map(|a| a.pid);
        !live.iter().any(|a| Some(a.pid) == parent)
    };
    live.iter().filter(inner).map(|p| p.pid).collect()
}

/// How far a start is. None = it ended, and only helpers are left.
pub fn now(set: &mut Set, r: &Recipe, scan: &Scan) -> Option<Up> {
    let root = r.root.as_deref();
    let holds = |p: &Proc| scan.ports.get(&p.pid).map_or(&[][..], |ports| ports);
    let first = |p: &Proc| r.ports.first().is_some_and(|port| holds(p).contains(port));
    if let Some(app) = bundle(r) {
        let inside = |p: &Proc| p.exe.as_ref().is_some_and(|exe| exe.starts_with(app));
        let ready = scan.procs.values().any(|p| first(p) && inside(p));
        return Some(if ready { Up::Ready } else { Up::Still });
    }
    grow(set, scan);
    let live = alive(&set.all, scan);
    if live.iter().any(|p| first(p)) {
        return Some(Up::Ready);
    }
    let rest = |p: &&Proc| {
        // still there when this was read, so what it did last is not in here
        p.pid != set.id
            && (chain::helper(p.pid, scan, root)
                || chain::extra(p)
                || r.dev && chain::barrier(p, root))
    };
    if set.ended.load(Ordering::SeqCst) && live.iter().all(rest) {
        return None;
    }
    let main: Vec<u32> = tops(set, scan)
        .into_iter()
        .filter_map(|top| chain::target(top, scan, root).pop())
        .collect();
    // open before the web is, or a database of the server: not what the row was
    let behind = |p: &Proc| {
        let mut names = chain::known(p, root).into_iter();
        names.any(|n| FRONTS.contains(&n) || n != "next-server" && BACKS.iter().any(|b| b.0 == n))
            || chain::barrier(p, root) && !main.contains(&p.pid)
    };
    let ports = live.iter().filter(|p| !behind(p)).flat_map(|p| holds(p));
    let other = ports.filter(|port| !r.ports.contains(port)).min();
    Some(other.map_or(Up::Still, |port| Up::Moved(*port)))
}

/// Closes what `start` opened and what holds no port yet. The first call decides who is asked and who may be forced: once the server is gone, a job that it had opened would look like the command itself.
pub fn close(set: &mut Set, r: &Recipe, yes: Yes) -> Result<(), Fail> {
    let first = scan()?;
    grow(set, &first);
    if set.ask.is_none() {
        let root = r.root.as_deref();
        let who = tops(set, &first).into_iter();
        let who = who.map(|top| chain::unopened(top, &first, root, top == set.id));
        let (ask, force): (Vec<_>, Vec<_>) = who.unzip();
        (set.ask, set.force) = (Some(ask.concat()), force.concat());
    }
    let ask = |set: &Set| set.ask.clone().unwrap_or_default();
    let secs = Duration::from_secs;
    if yes == Yes::Force {
        signal(set, ask, true, secs(3))?;
    } else {
        // Windows cannot ask
        if cfg!(unix) {
            signal(set, ask, false, secs(if r.dev { 3 } else { 10 }))?;
        }
        if r.dev {
            signal(set, |set| set.force.clone(), true, secs(1))?;
        }
    }
    let last = scan()?;
    grow(set, &last);
    if alive(&ask(set), &last).is_empty() {
        return Ok(());
    }
    Err(Fail {
        ask: Yes::Force,
        ..Fail::new(if cfg!(windows) { "force" } else { "slow" }, "")
    })
}

/// Sends each of them one signal, also the ones that come later, and waits until they are gone.
fn signal(
    set: &mut Set,
    who: impl Fn(&Set) -> Vec<Id>,
    kill: bool,
    wait: Duration,
) -> Result<(), Fail> {
    let end = Instant::now() + wait;
    let mut sent = HashSet::new();
    loop {
        let scan = scan()?;
        grow(set, &scan);
        let left = alive(&who(set), &scan);
        for p in &left {
            if sent.insert((p.pid, p.started)) {
                // who is left says enough
                let _ = send(p, kill);
            }
        }
        if left.is_empty() || Instant::now() >= end {
            return Ok(());
        }
        std::thread::sleep(TICK);
    }
}

/// Asks it to close, or forces it, when it is still the same process. The error is the code of a `Fail`.
#[cfg(unix)]
pub(crate) fn send(p: &Proc, kill: bool) -> Result<(), &'static str> {
    let signal = if kill {
        libc::SIGKILL
    } else if chain::names(p).iter().any(|n| n == "postgres") {
        libc::SIGINT // SIGTERM waits until every client is gone
    } else {
        libc::SIGTERM
    };
    if same(p) && unsafe { libc::kill(p.pid as i32, signal) } != 0 {
        let why = std::io::Error::last_os_error();
        // any other error: it ended in this moment
        if why.raw_os_error() == Some(libc::EPERM) {
            return Err("denied");
        }
    }
    Ok(())
}

/// Windows can only ask a program with a window: `force` = this one has none.
#[cfg(windows)]
pub(crate) fn send(p: &Proc, kill: bool) -> Result<(), &'static str> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, TerminateProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
    };
    let (right, no) = if kill {
        (PROCESS_TERMINATE, "denied")
    } else {
        (PROCESS_QUERY_LIMITED_INFORMATION, "force")
    };
    let Ok(handle) = (unsafe { OpenProcess(right, false, p.pid) }) else {
        return if same(p) { Err("denied") } else { Ok(()) };
    };
    // nobody else gets the pid while the handle is open
    let sent = !same(p)
        || if kill {
            unsafe { TerminateProcess(handle, 1) }.is_ok()
        } else {
            let args = ["/PID", &p.pid.to_string()];
            scan::run(Path::new("taskkill"), &args, Duration::from_secs(5)).is_ok()
        };
    let _ = unsafe { CloseHandle(handle) };
    sent.then_some(()).ok_or(no)
}

/// 0 = nobody could say when it started, so nobody can say that it is the same one.
fn same(p: &Proc) -> bool {
    p.started != 0 && scan::started(p.pid) == Some(p.started)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const NPM: u32 = 1 << 30;
    const SH: u32 = NPM + 1;
    const NODE: u32 = NPM + 2;

    fn proc(pid: u32, parent: u32, cmd: &[&str]) -> Proc {
        Proc {
            pid,
            parent: Some(parent),
            started: 1,
            name: String::new(),
            exe: None,
            cmd: cmd.iter().map(OsString::from).collect(),
            whole: true,
            cwd: Some("/r".into()),
            env: vec![],
            mem: 0,
            same_user: true,
            session: None,
            boxed: false,
            app: false,
            memo: Default::default(),
        }
    }

    fn tree(procs: Vec<Proc>, ports: &[(u32, &[u16])]) -> Scan {
        let ports = ports.iter().map(|(pid, ports)| (*pid, ports.to_vec()));
        Scan {
            raws: vec![],
            procs: procs.into_iter().map(|p| (p.pid, p)).collect(),
            ports: ports.collect(),
            taken: BTreeSet::new(),
            names: HashMap::new(),
            cut: HashSet::new(),
            mine: HashMap::new(),
            tree: Default::default(),
        }
    }

    /// npm with a title over its command, the shell it opened (its env is hidden on a Mac) and the server.
    fn npm() -> Scan {
        let mut npm = proc(NPM, 1, &["npm run dev"]);
        npm.whole = false;
        let mut sh = proc(SH, NPM, &["sh", "-c", "next dev"]);
        (sh.exe, sh.cwd) = (Some("/bin/sh".into()), Some("/r/web".into()));
        let mut node = proc(NODE, SH, &["node", "next", "dev"]);
        (node.exe, node.env) = (Some("/x/node".into()), vec!["A=1".into()]);
        tree(vec![npm, sh, node], &[(NODE, &[3000, 9229])])
    }

    fn recipe(cmd: &[&str], ports: &[u16], dev: bool) -> Recipe {
        Recipe {
            cmd: cmd.iter().map(OsString::from).collect(),
            exe: None,
            cwd: "/r".into(),
            env: vec![],
            ports: ports.to_vec(),
            app: false,
            dev,
            root: Some("/r".into()),
        }
    }

    fn set(id: u32, ended: bool) -> Set {
        Set {
            id,
            ended: Arc::new(ended.into()),
            from: 0,
            all: vec![(id, 1)],
            ask: None,
            force: vec![],
        }
    }

    #[test]
    fn the_command_to_run_again() {
        let (s, root) = (npm(), Some(Path::new("/r")));
        let of = |chain: &[u32], s: &Scan| Recipe::of(chain, s, &[3000, 9229], true, root);
        let node = of(&[NPM, NODE], &s).unwrap();
        assert!(node.cmd == s.procs[&NODE].cmd && node.exe == Some("/x/node".into()));
        assert!(node.ports == [3000, 9229] && node.dev && !node.app);
        let sh = of(&[NPM, SH, NODE], &s).unwrap();
        assert!(sh.cmd == ["sh", "-c", "next dev"] && sh.exe == Some("/bin/sh".into()));
        assert!(sh.cwd == Path::new("/r/web") && sh.env == ["A=1"]);
        assert!(sh.root.as_deref() == root);
        // nothing is whole, or without its environment it would be another program
        assert!(of(&[NPM], &s).is_none() && of(&[SH], &s).is_none());
        assert!(of(&[], &s).is_none());
        let mut lost = s.procs[&NODE].clone();
        lost.cwd = None;
        assert!(of(&[NODE], &tree(vec![lost], &[])).is_none());
        // the environment of a parent is not the one that the program had
        let mut sh = s.procs[&SH].clone();
        (sh.whole, sh.env) = (false, vec!["A=2".into()]);
        let mut node = s.procs[&NODE].clone();
        node.env = vec![];
        assert!(of(&[SH, NODE], &tree(vec![sh, node], &[])).is_none());
    }

    #[test]
    fn what_was_started_here_keeps_its_recipe() {
        // the pid of nobody else in these tests
        let id = (NPM + 50, 7);
        assert!(mine(id.0, id.1).is_none() && !is_cut(id.0, id.1));
        cut(&[id]);
        assert!(is_cut(id.0, id.1) && !is_cut(id.0, 8));
        kept(&MINE).insert(id, recipe(&["sh", "-c", "a & b"], &[3000], true));
        assert!(mine(id.0, 8).is_none());
        let mut web = proc(id.0, 1, &["a title"]);
        (web.started, web.whole) = (id.1, false);
        let s = tree(vec![web], &[]);
        let again = Recipe::of(&[id.0], &s, &[4000], false, None).unwrap();
        assert!(again.cmd == ["sh", "-c", "a & b"] && again.ports == [4000] && again.dev);
        assert!(line(&[id.0], &s).1);
    }

    #[test]
    fn an_app_outside_the_project() {
        let mut app = proc(NODE, 1, &["/Applications/Shop.app/Contents/MacOS/Shop"]);
        (app.app, app.env) = (true, vec!["A=1".into()]);
        let s = tree(vec![app], &[]);
        let of = |root: &str| Recipe::of(&[NODE], &s, &[3000], false, Some(Path::new(root)));
        // on a Mac the system does not know this pid as an app: such as postgres inside of Postgres.app
        assert_eq!(of("/r").unwrap().app, cfg!(not(target_os = "macos")));
        assert!(!of("/Applications").unwrap().app);
    }

    #[test]
    fn the_line_to_copy() {
        let mut s = npm();
        assert_eq!(line(&[NPM], &s), ("npm run dev".into(), false));
        let q = if cfg!(windows) { '"' } else { '\'' };
        assert_eq!(line(&[SH], &s), (format!("sh -c {q}next dev{q}"), true));
        assert_eq!(line(&[NPM, NODE], &s), ("node next dev".into(), true));
        let odd = ["a'b", "", "x=1", "$HOME", "C:\\my \"x\"\\"];
        s = tree(vec![proc(NODE, 1, &odd)], &[]);
        let want = if cfg!(windows) {
            r#""a'b" "" x=1 "$HOME" "C:\my \"x\"\\""#
        } else {
            r#"'a'\''b' '' x=1 '$HOME' 'C:\my "x"\'"#
        };
        // no form of these is right in both shells of Windows
        assert_eq!(line(&[NODE], &s), (want.into(), cfg!(unix)));
        assert_eq!(line(&[], &s), (String::new(), false));
    }

    #[test]
    fn a_line_for_both_shells_of_windows() {
        let dir = tempfile::tempdir().unwrap();
        let at = |path: &str| dir.path().join(path);
        for folder in ["Program Files", "other"] {
            std::fs::create_dir(at(folder)).unwrap();
            std::fs::write(at(folder).join("node.exe"), "").unwrap();
        }
        std::fs::write(at("Program Files").join("my node.exe"), "").unwrap();
        let path = |dirs: &[&str]| {
            let dirs = std::env::join_paths(dirs.iter().map(|d| at(d))).unwrap();
            vec![[OsStr::new("PATH"), &dirs].join(OsStr::new("="))]
        };
        let node = at("Program Files").join("node.exe");
        let first = |file: &Path, env: &[OsString]| {
            let cmd = [file.into(), "my server.js".into()];
            let (line, same) = typed_win(&cmd, env, env);
            // PowerShell takes one that begins with quotes for a text
            assert_eq!(same, !line.starts_with('"'), "{line}");
            line.strip_suffix(r#" "my server.js""#).unwrap().to_string()
        };
        assert_eq!(
            first(&node, &path(&["none", "Program Files", "other"])),
            "node.exe"
        );
        // that name would run another one, or nothing, or needs quotes itself
        let long = quoted_win(&node.to_string_lossy());
        assert_eq!(first(&node, &path(&["other", "Program Files"])), long);
        assert_eq!(first(&node, &path(&["none"])), long);
        assert_eq!(first(&node, &[]), long);
        let odd = at("Program Files").join("my node.exe");
        let long = quoted_win(&odd.to_string_lossy());
        assert_eq!(first(&odd, &path(&["Program Files"])), long);
        assert_eq!(first(Path::new("node"), &path(&["other"])), "node");

        // a new terminal has the PATH of HeldBy, and not that of an old one with a venv
        let cmd = [node.clone().into_os_string()];
        let with = path(&["Program Files"]);
        for own in [vec![], path(&["other"]), path(&["other", "Program Files"])] {
            assert_eq!(
                typed_win(&cmd, &with, &own),
                (quoted_win(&node.to_string_lossy()), false)
            );
        }

        let line = |word: &str| typed_win(&["node".into(), word.into()], &[], &[]);
        for (word, want) in [
            ("run", "run"),
            (r"C:\r\a.js", r"C:\r\a.js"),
            ("--port=3000", "--port=3000"),
            (
                "-Dspring.profiles.active=dev",
                "\"-Dspring.profiles.active=dev\"",
            ),
            ("a & b; c | d > e", "\"a & b; c | d > e\""),
            ("^(a|b)$", "\"^(a|b)$\""),
            ("a,b", "\"a,b\""),
            ("it's", "\"it's\""),
            ("50%", "\"50%\""),
            ("@x/y", "\"@x/y\""),
        ] {
            assert_eq!(line(word), (format!("node {want}"), true));
        }
        for word in [
            "",
            "$HOME",
            "${a}",
            "$(a)",
            "$$",
            "a`b",
            "say \"x\"",
            "%PATH%",
            r"C:\my dir\",
            "\u{201c}x\u{201d}",
            "a\nb",
        ] {
            assert!(!line(word).1, "{word}");
        }
    }

    #[test]
    fn finds_the_line_with_the_error() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log.txt");
        let first = |text: &str, from: u64| {
            std::fs::write(&log, text).unwrap();
            first_error(&log, from)
        };
        let node = "\n> shop@1.0.0 dev\n> node server.js\n\n/r/server.js:1\r\nthrow new Error('x')\n^\n\nError: no such table\n    at x\n";
        assert_eq!(first(node, 0), "Error: no such table");
        let python = "Traceback (most recent call last):\n  File \"/r/a.py\", line 1\nModuleNotFoundError: No module named 'x'\n";
        assert_eq!(first(python, 0), "ModuleNotFoundError: No module named 'x'");
        assert_eq!(
            first("> shop dev\nsh: next: command not found\n", 0),
            "sh: next: command not found"
        );
        assert_eq!(
            first("\x1b[2J\x1b[31mERROR\x1b[39m in \x1b]0;t\x07a.ts\n", 0),
            "ERROR in a.ts"
        );
        assert_eq!(first("boom\nmore\n", 0), "boom");
        assert_eq!(first("old\nnew\n", 4), "new");
        // it was emptied, because it was too long
        assert_eq!(first("new\n", 4000), "new");
        assert_eq!(first("", 0), "");
        assert_eq!(first(&"é".repeat(900), 0).chars().count(), 300);
        assert_eq!(first_error(&dir.path().join("none"), 0), "");
    }

    #[test]
    fn finds_the_program_with_the_path_it_had() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| {
            let end = if cfg!(windows) { ".exe" } else { "" };
            let path = dir.path().join(format!("{name}{end}"));
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, PermissionsExt::from_mode(0o755)).unwrap();
            }
            path
        };
        let (one, two) = (file("one/shop"), file("two/shop"));
        std::fs::create_dir_all(dir.path().join("none/shop")).unwrap();
        let mut r = recipe(&["shop"], &[3000], true);
        r.cwd = dir.path().into();
        let path = |dirs: &[&str]| {
            let dirs = std::env::join_paths(dirs.iter().map(|d| dir.path().join(d))).unwrap();
            [OsStr::new("PATH"), &dirs].join(OsStr::new("="))
        };
        r.env = vec![path(&["none", "two", "one"])];
        assert_eq!(program(&r), Some(two));
        r.env = vec![];
        assert_eq!(program(&r), None);
        // it was a path, or its folder is gone from PATH
        r.cmd = vec!["./one/shop".into()];
        assert!(program(&r)
            .unwrap()
            .ends_with(one.strip_prefix(dir.path()).unwrap()));
        r.cmd = vec!["-shop".into()];
        r.exe = Some(one.clone());
        assert_eq!(program(&r), Some(one));
        r.exe = Some(dir.path().join("gone"));
        assert_eq!(program(&r), None);
    }

    #[test]
    fn how_far_a_start_is() {
        // what `now` says to a command (0) that runs `kid` with these ports
        let ask = |ended: bool, dev: bool, kid: &[&str], ports: &[u16]| {
            let mut all = vec![proc(NODE, SH, kid)];
            if !ended {
                all.push(proc(SH, 1, &["sh", "-c", "a && b"]));
            }
            let mut set = set(SH, ended);
            set.all.push((NODE, 1));
            let r = recipe(&["sh", "-c", "a && b"], &[3000, 9229], dev);
            let up = now(&mut set, &r, &tree(all, &[(NODE, ports)]));
            up.map_or("ended".into(), |up| format!("{up:?}"))
        };
        let node = &["node", "/r/server.js"];
        assert_eq!(ask(false, true, node, &[3000]), "Ready");
        assert_eq!(ask(true, true, node, &[3000]), "Ready");
        assert_eq!(ask(false, true, node, &[]), "Still");
        assert_eq!(ask(false, true, node, &[9229]), "Still");
        assert_eq!(ask(false, true, node, &[9229, 3001]), "Moved(3001)");
        // ports of their own, open before the web is
        for tool in [
            &["dotnet", "/x/dotnet-watch.dll"][..],
            &["/r/node_modules/workerd/bin/workerd", "serve"],
        ] {
            assert_eq!(ask(false, true, tool, &[3001]), "Still", "{tool:?}");
        }
        let next = ask(false, true, &["next-server"], &[3001]);
        assert_eq!(next, "Moved(3001)");
        // a helper alone is a build while the command runs, and a leftover after it
        let tsc = &["node", "/r/node_modules/.bin/tsc"];
        assert_eq!(ask(false, true, tsc, &[]), "Still");
        assert_eq!(ask(true, true, tsc, &[]), "ended");
        assert_eq!(ask(true, true, node, &[]), "Still");
        // the command is a database, or it left one behind
        assert_eq!(ask(false, true, &["mongod"], &[27017]), "Moved(27017)");
        assert_eq!(ask(true, true, &["mongod"], &[27017]), "ended");
        assert_eq!(ask(true, false, &["mongod"], &[]), "Still");
    }

    #[test]
    fn a_database_beside_the_server_is_not_its_port() {
        let all = vec![
            proc(SH, 1, &["node", "/r/server.js"]),
            proc(NODE, SH, &["mongod"]),
        ];
        let r = recipe(&["node", "/r/server.js"], &[3000], true);
        let up = now(&mut set(SH, false), &r, &tree(all, &[(NODE, &[27017])]));
        assert!(matches!(up, Some(Up::Still)));
    }

    #[test]
    fn only_what_start_opened() {
        let with = |set: &mut Set, procs: Vec<Proc>| {
            grow(set, &tree(procs, &[]));
            let mut all: Vec<u32> = set.all.iter().map(|(pid, _)| *pid).collect();
            all.sort();
            all
        };
        let of = |pid: u32, parent: u32, session: u32, started: u64| {
            let mut p = proc(pid, parent, &["node", "/r/x.js"]);
            (p.session, p.started) = (Some(session), started);
            p
        };
        let (kid, orphan) = (of(NODE, SH, 1, 2), of(NODE + 1, 1, SH, 2));
        let other = of(NODE + 2, 1, 1, 2);
        let all = || vec![kid.clone(), orphan.clone(), other.clone()];
        let mut here = all();
        here.push(of(SH, 1, SH, 1));
        assert_eq!(with(&mut set(SH, false), here), [SH, NODE, NODE + 1]);
        // it ended, its session is still there
        assert_eq!(with(&mut set(SH, true), all()), [SH, NODE + 1]);
        // its pid belongs to someone else now
        let mut reused = all();
        reused.push(of(SH, 1, SH, 2));
        assert_eq!(with(&mut set(SH, true), reused), [SH]);
        // an app has no set, and must not get the processes of the system: their session is 0
        let mut app = set(0, false);
        app.all.clear();
        assert_eq!(with(&mut app, vec![of(0, 0, 0, 1), of(1, 0, 0, 1)]), [0; 0]);
    }

    #[test]
    fn only_the_process_that_was_meant_gets_a_signal() {
        let mut node = Command::new("node")
            .args(["-e", "setInterval(() => {}, 1000)"])
            .spawn()
            .unwrap();
        let mut p = proc(node.id(), 1, &["node"]);
        let at = scan::started(p.pid).unwrap();
        p.started = at + 1;
        let _ = send(&p, true);
        std::thread::sleep(TICK);
        let stays = node.try_wait().unwrap().is_none();
        p.started = at;
        let _ = send(&p, true);
        let end = Instant::now() + Duration::from_secs(5);
        // not `alive`: it says no a moment before the system has the end of it
        while node.try_wait().unwrap().is_none() && Instant::now() < end {
            std::thread::sleep(TICK);
        }
        let ended = node.try_wait().unwrap().is_some();
        let _ = (node.kill(), node.wait());
        assert!(stays && ended, "stays {stays}, ended {ended}");
    }

    /// Runs `cmd` in `cwd` with the files of this test's own system.
    #[cfg(unix)]
    fn opened(cmd: &[&str], cwd: &Path) -> Result<Set, Fail> {
        let mut r = recipe(cmd, &[3000], true);
        r.cwd = cwd.into();
        r.env = vec!["PATH=/usr/bin:/bin".into()];
        open(&r, &std::env::temp_dir().join("heldby-none/log"))
    }

    /// On a Mac std opens a pipe or a socket first and closes it to children a moment later: such a one is made here on purpose.
    #[cfg(target_os = "macos")]
    #[test]
    fn gets_nothing_but_its_own_stdin() {
        let mut leaks = [0; 2];
        assert_eq!(unsafe { libc::pipe(leaks.as_mut_ptr()) }, 0);
        let set = opened(&["sleep", "30"], Path::new("/")).ok().unwrap();
        let pid = set.id.to_string();
        // only numbers: not the folder, not the program itself
        let args = ["-a", "-p", &pid, "-d", "0-9999", "-Ff"];
        let files = scan::run(Path::new("/usr/sbin/lsof"), &args, Duration::from_secs(20));
        unsafe { libc::kill(set.id as i32, libc::SIGKILL) };
        for fd in leaks {
            unsafe { libc::close(fd) };
        }
        let files = files.unwrap();
        let files: Vec<&str> = files.lines().filter_map(|l| l.strip_prefix('f')).collect();
        assert_eq!((files.len(), &files[..3]), (4, &["0", "1", "2"][..]));
        assert!(!leaks.iter().any(|fd| files.contains(&&*fd.to_string())));
    }

    #[cfg(unix)]
    #[test]
    fn says_why_it_could_not_start() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let why = |cmd: &str| {
            let fail = opened(&[cmd], dir.path()).err().unwrap();
            (fail.code, fail.detail)
        };
        assert_eq!(why("heldby-none"), ("no_program", "heldby-none".into()));
        // the program is there, the folder does not let anyone in
        std::fs::set_permissions(dir.path(), PermissionsExt::from_mode(0o000)).unwrap();
        let (code, detail) = why("sleep");
        std::fs::set_permissions(dir.path(), PermissionsExt::from_mode(0o700)).unwrap();
        assert_eq!(code, "no_start");
        assert!(detail.contains("ermission denied"), "{detail}");
    }

    #[test]
    fn what_a_spared_tool_opens_is_spared() {
        let all = vec![
            proc(NPM, 1, &["node", "/r/tool.mjs"]),
            proc(SH, NPM, &["node", "/r/node_modules/.bin/ray"]),
            proc(NODE, SH, &["node", "/r/train.mjs"]),
            proc(NODE + 1, NPM, &["node", "/r/late.mjs"]),
        ];
        let mut set = set(NPM, false);
        (set.all, set.ask) = (vec![(NPM, 1), (SH, 1)], Some(vec![(NPM, 1)]));
        grow(&mut set, &tree(all, &[]));
        assert_eq!(set.all.len(), 4);
        assert_eq!(set.ask.unwrap(), [(NPM, 1), (NODE + 1, 1)]);
        assert!(set.force.is_empty());
    }
}
