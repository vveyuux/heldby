//! Which processes belong together, which ones a stop reaches, and what must never be touched.

use crate::scan::{Proc, Raw, Scan};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

pub use lists::*;

#[rustfmt::skip]
mod lists {
/// Several lists as one.
macro_rules! all {
    ($($list:expr),*) => {{
        const LEN: usize = 0 $(+ $list.len())*;
        const ALL: [&str; LEN] = {
            let (parts, mut all): (&[&[&str]], _) = (&[$($list),*], [""; LEN]);
            let (mut part, mut word, mut at) = (0, 0, 0);
            while part < parts.len() {
                if word < parts[part].len() {
                    all[at] = parts[part][word];
                    word += 1;
                    at += 1;
                } else {
                    part += 1;
                    word = 0;
                }
            }
            all
        };
        &ALL
    }};
}

pub const SHELLS: &[&str] = &[
    "sh", "bash", "zsh", "fish", "dash", "ksh", "tcsh", "csh", "nu", "pwsh", "powershell", "cmd",
];
pub const LANGS: &[&str] = &[
    "node", "bun", "deno", "python", "ruby", "php", "java", "dotnet", "perl",
];
pub const SERVERS: &[&str] = &[
    "next", "next-server", "nuxt", "nuxi", "vite", "astro", "remix", "gatsby", "ng", "nest",
    "react-scripts", "vue-cli-service", "webpack", "webpack-dev-server", "parcel", "rsbuild",
    "expo", "storybook", "wrangler", "nodemon", "ts-node-dev", "uvicorn", "fastapi",
    "hypercorn", "flask", "gunicorn", "streamlit", "puma", "rails", "cargo-watch", "watchexec",
    "air", "dotnet-watch", "http.server", "http-server", "live-server", "hugo", "jekyll",
    "mkdocs", "eleventy", "trunk", "tsup", "tsc-watch", "rollup", "tsnd", "entr", "reflex",
    "watchfiles", "watchmedo", "daphne", "granian", "sanic", "react-router", "vitepress",
    "docusaurus", "rspack",
];
pub const PACK: &[&str] = &[
    "npm", "npx", "pnpm", "yarn", "bun", "bunx", "deno", "npm-cli", "npx-cli", "lerna", "uv",
    "uvx", "poetry", "pipenv",
];
/// All they know is the name of a script
pub const SAYS: &[&str] = all![PACK, &["turbo", "nx", "npm-run-all", "npm-run-all2", "run-p"]];
pub const MULTI: &[&str] = &[
    "turbo", "nx", "concurrently", "npm-run-all", "npm-run-all2", "run-p", "foreman", "run-foreman",
    "honcho", "hivemind", "goreman", "forego", "process-compose", "task", "mise", "moon",
    "cargo-tauri",
];
pub const RUNNERS: &[&str] = all![SERVERS, PACK, MULTI, &[
    "tsx", "cross-env", "dotenv", "env-cmd", "manage", "artisan", "dotnet", "go", "cargo",
    "vercel", "vc", "netlify", "netlify-cli", "ntl",
]];
pub const FETCH: &[&str] = &["npx", "npx-cli", "bunx", "uvx"];
pub const BUILDERS: &[&str] = &[
    "go", "cargo", "dotnet", "dotnet-watch", "cargo-watch", "air", "watchexec",
];
pub const HELPERS: &[&str] = &[
    "tailwindcss", "tailwind", "tsc", "tsgo", "vue-tsc", "svelte-check", "esbuild", "rollup",
    "sass", "postcss", "swc", "babel", "chokidar", "tsup", "graphql-codegen", "eslint",
    "vitest", "jest",
];
/// Reads the log of a server through a pipe
pub const LOGS: &[&str] = &[
    "awk", "gawk", "sed", "grep", "tee", "tail", "cat", "less", "ts", "jq", "pino-pretty",
    "bunyan",
];
/// Only start another program: never the name of the work
pub const PASSERS: &[&str] = &[
    "make", "gmake", "just", "doppler", "dotenvx", "direnv", "op", "infisical", "sudo", "env",
    "time", "caffeinate", "nice", "nohup", "cross-env", "dotenv", "env-cmd",
];
/// Only starts the work: the name is further down
pub const WRAPS: &[&str] = all![PACK, MULTI, HELPERS, LOGS, PASSERS, &[
    "tsx", "nodemon", "ts-node-dev", "tsnd", "cross-env", "dotenv", "env-cmd", "cargo", "go",
    "dotnet", "dotnet-watch", "cargo-watch", "air", "watchexec", "entr", "watchfiles",
    "watchmedo", "tsc-watch",
]];
/// A file of the project with this name
pub const GO_WORDS: &[&str] = &["dev", "start", "serve", "server", "watch", "preview"];
/// A script of the package manager with this name, or dev:web
pub const SCRIPTS: &[&str] = &["dev", "start", "serve", "watch", "preview"];
pub const ONLY: &[&str] = &["manage", "artisan", "rails", "flask"];
/// Run anything, a server only with the command in SUBS
pub const ONLY_RUNS: &[&str] = all![ONLY, &["vercel", "vc", "netlify", "netlify-cli", "ntl"]];
/// Flags whose value is a folder or a package, not a script
pub const PICK: &[&str] = &[
    "--filter", "-F", "-C", "--dir", "--cwd", "--directory", "--prefix", "--workspace",
    "--scope", "--project", "--projects", "--package", "-p", "--app", "-A",
];
/// Hold a port of their own beside the port of what they run
pub const FRONTS: &[&str] = &[
    "dotnet-watch", "wrangler", "air", "vercel", "vc", "netlify", "netlify-cli", "ntl",
];
/// Closes itself when the command it runs ends (read in its source), vercel dev does not
pub const ENDS: &[&str] = &["netlify", "netlify-cli", "ntl"];
pub const CLI: &[&str] = &["docker", "docker-compose", "podman", "podman-compose", "nerdctl"];
/// Keeps many programs that have nothing to do with each other
pub const KEEP: &[&str] = &["pm2", "supervisord"];
pub const TOOLS: &[&str] = all![KEEP, &[
    "claude", "claude-code", "codex", "gemini", "gemini-cli", "opencode", "aider", "ollama",
    "lmstudio", "postgres", "mysqld", "mariadbd", "redis-server", "valkey-server", "mongod",
    "sqlservr", "elasticsearch", "opensearch", "rabbitmq", "nats-server", "kafka", "minio",
    "nginx", "caddy", "httpd", "traefik", "haproxy", "grafana", "prometheus", "loki", "jupyter",
    "adb", "ngrok", "cloudflared", "tailscaled", "syncthing",
]];
pub const MEMORY: &[&str] = &[
    "ipykernel", "ipykernel_launcher", "jupyter", "jupyter-lab", "jupyter-notebook",
    "jupyter-server", "torchrun", "torch", "accelerate", "deepspeed", "ray", "dask", "pyspark",
    "marimo", "firebase", "ipython", "ptpython", "bpython", "irb", "pry",
];
pub const JAVA_MEMORY: &[&str] = &["pyspark", "sparksubmit"];
pub const DATABASES: &[&str] = &[
    "postgres", "mysqld", "mariadbd", "mongod", "redis-server", "valkey-server", "sqlservr",
    "etcd", "cockroach", "clickhouse", "influxd", "couchdb", "neo4j", "cassandra",
    "elasticsearch", "opensearch", "kafka", "chroma", "qdrant", "weaviate", "milvus",
    "meilisearch", "typesense", "typesense-server", "surreal", "arangod", "questdb",
    "couchbase", "dynamodblocal", "scylla", "keydb-server", "dragonfly", "pocketbase", "sqld",
    "pglite-server", "tidb-server", "tikv-server", "yb-tserver", "yb-master", "firebird",
    "rethinkdb", "h2", "minio", "azurite", "activemq", "clickhouse-server", "consul", "dolt",
    "ferretdb", "immudb", "influxdb3", "kvrocks", "mongos", "mosquitto", "nats-server",
    "orientdb", "postmaster", "ravendb", "redpanda", "rqlited", "rustfs", "solr", "temporal",
    "temporal-server", "tigerbeetle", "vault", "victoria-metrics", "zookeeper",
];
/// Dev:db is a database, not a dev server
pub const DB_WORDS: &[&str] = all![DATABASES, &[
    "db", "database", "mysql", "mariadb", "mongo", "redis", "valkey",
]];
pub const JOBS: &[&str] = &["job", "jobs", "task", "tasks", "sync", "etl"];
/// Start:worker, dev:email-worker: loses its work when it is forced
pub const JOB_STEMS: &[&str] = &[
    "worker", "train", "queue", "consum", "cron", "schedul", "seed", "import", "migrat",
    "scrap", "crawl", "indexer", "indexing", "batch", "ingest", "backfill", "process",
    "pipeline", "backup", "export",
];
/// Does the work itself, even when a package brought it
pub const WORK: &[&str] = &[
    "alembic", "flyway", "liquibase", "dbmate", "goose", "prisma", "drizzle-kit", "ef", "psql",
    "mysql", "mongoimport", "ffmpeg", "ffprobe", "yt-dlp", "pg_dump", "pg_restore", "mysqldump",
    "mongodump", "rsync", "rclone",
];
/// A virtual machine, and qemu-system-*: goes down like a power cut
pub const MACHINES: &[&str] = &[
    "container-runtime-linux", "qemulauncher", "vboxheadless", "virtualboxvm", "vmware-vmx",
    "prl_vm_app",
];
pub const TERMINALS: &[&str] = &[
    "tmux", "screen", "zellij", "terminal", "iterm2", "alacritty", "kitty", "wezterm",
    "wezterm-gui", "ghostty", "windowsterminal", "openconsole", "conhost",
    "gnome-terminal-server", "konsole", "xterm", "sshd", "login", "mosh-server", "ttyd",
];
pub const EDITORS: &[&str] = &[
    "vim", "nvim", "vi", "emacs", "nano", "hx", "micro", "helix", "code", "cursor", "windsurf",
    "zed", "zeditor", "subl", "sublime_text", "idea", "webstorm", "pycharm", "rider", "goland",
    "rubymine", "phpstorm", "clion", "devenv", "code-server",
];
pub const BROWSERS: &[&str] = &[
    "chrome-headless-shell", "headless_shell", "chrome", "chromium", "firefox", "safari",
    "msedge", "brave", "arc", "opera", "vivaldi", "google chrome", "microsoft edge",
    "brave browser",
];
/// The whole name, or followed by something that is no letter
pub const FORWARDERS: &[&str] = &[
    "com.docker.", "dockerd", "containerd", "vpnkit", "docker-proxy", "rootlesskit", "orbstack",
    "colima", "limactl", "rancher-desktop", "rancher desktop", "host-switch", "docker desktop",
    "gvproxy", "vfkit", "krunkit", "rootlessport", "pasta", "slirp4netns", "podman",
];
pub const VALUE: &[&str] = &[
    "--env-file-if-exists", "-r", "--require", "--import", "--loader", "--experimental-loader",
    "--env-file", "--conditions", "-C", "-X", "-W", "-c", "-e", "-I", "--config", "--rcfile",
    "--init-file", "-o", "--depsfile", "--runtimeconfig", "--additionalprobingpath",
];
/// Of ts-node and vite-node, only for given()
pub const TS_VALUE: &[&str] = &[
    "-P", "--tsconfig", "-O", "--compiler-options", "--compiler", "--ignore", "-D",
    "--ignore-diagnostics", "-m", "--mode", "--root",
];
pub const DEBUG_VALUE: &[&str] = &[
    "--connect", "--listen", "--client", "--port", "--configure-qt", "--adapter-access-token",
    "--log-to", "--parent-session-pid",
];
/// Tools that serve only with this command
pub const SUBS: &[(&str, &[&str])] = &[
    ("dotnet", &["watch"]), ("tsx", &["watch"]), ("manage", &["runserver"]), ("artisan", &["serve"]),
    ("rails", &["server", "s"]), ("flask", &["run"]), ("vercel", &["dev"]), ("vc", &["dev"]),
    ("netlify", &["dev"]), ("netlify-cli", &["dev"]), ("ntl", &["dev"]), ("wrangler", &["dev", "pages"]),
];
/// Only ever runs behind the program that started it, the second one only when that is next
pub const BACKS: &[(&str, Option<&str>)] = &[("workerd", None), ("next-server", Some("next"))];
pub const EXE_VALUE: &[(&str, &[&str])] = &[
    ("php", &["-d"]),
    ("java", &["--add-opens", "--add-exports", "--add-reads", "--add-modules", "--module-path", "-p"]),
    ("bun", &["--cwd", "--filter", "-F"]),
    ("deno", &["--cwd"]),
];
}

pub struct Program {
    pub names: Vec<String>,
    pub file: At,
    pub words: Vec<String>,
    pub flags: Vec<String>,
}

#[derive(PartialEq)]
pub enum At {
    File(PathBuf),
    /// A module or a package without a file in the project.
    Outside,
    Unknown,
}

/// Kept in `Proc`, because the same process is asked the same questions many times.
#[derive(Default)]
pub struct Memo {
    told: OnceLock<Told>,
    spot: Mutex<Option<(Option<PathBuf>, Spot)>>,
}

impl Clone for Memo {
    fn clone(&self) -> Self {
        Self::default()
    }
}

struct Told {
    cmd: Vec<String>,
    /// The name of the file that runs: node, sh, postgres
    kind: String,
    program: Program,
    runs: Option<String>,
}

/// Where the file of a program is, seen from the project.
#[derive(Clone, Copy, Default)]
struct Spot {
    place: Option<bool>,
    own: bool,
    built: bool,
    command: bool,
}

fn told(p: &Proc) -> &Told {
    p.memo.told.get_or_init(|| {
        let cmd: Vec<String> = p.cmd.iter().map(|a| a.to_string_lossy().into()).collect();
        let exe = p.exe.as_ref().map_or("".into(), |e| e.to_string_lossy());
        let first = cmd.first().map_or("", |a| a);
        let kind = base(if exe.is_empty() { first } else { &exe });
        let cwd = p.cwd.as_ref().map_or("".into(), |c| c.to_string_lossy());
        Told {
            program: read(&cmd, &exe, &cwd, p.whole, &kind),
            runs: script_of(&cmd, p.whole, &kind),
            cmd,
            kind,
        }
    })
}

fn hits<T: AsRef<str>>(names: &[T], lists: &[&[&str]]) -> bool {
    names
        .iter()
        .any(|n| lists.iter().any(|l| l.contains(&n.as_ref())))
}

const SEPS: [char; 2] = ['/', '\\'];

fn space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn digits(x: &str) -> bool {
    !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit())
}

/// Only digits and dots, such as 3.12
fn version(x: &str) -> bool {
    !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit() || b == b'.')
}

fn unique(mut names: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    names.retain(|n| seen.insert(n.clone()));
    names
}

/// The folders in a path: all between two separators.
fn folders(path: &str) -> impl Iterator<Item = &str> + Clone {
    let from = path.find(SEPS).map_or(path.len(), |i| i + 1);
    let to = path.rfind(SEPS).map_or(from, |i| i.max(from));
    path[from..to].split(SEPS)
}

/// Starts with a drive, such as C:
fn drive(x: &str) -> bool {
    x.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && x.as_bytes().get(1) == Some(&b':')
}

fn drive_path(x: &str) -> bool {
    drive(x) && matches!(x.as_bytes().get(2), Some(b'/' | b'\\'))
}

fn is_file(path: &str) -> bool {
    // a path without a root would be looked up in the folder of HeldBy
    Path::new(path).has_root() && Path::new(path).is_file()
}

fn forwards(name: &str) -> bool {
    FORWARDERS.iter().any(|f| {
        name.strip_prefix(f)
            .is_some_and(|rest| f.ends_with('.') || !rest.starts_with(char::is_alphabetic))
    })
}

/// The name of a program or a file, without its folder, ending and version.
fn base(x: &str) -> String {
    let x = x.rsplit(SEPS).next().unwrap_or_default().to_lowercase();
    let x = x.trim_start_matches('-');
    let x = x.find(" helper").map_or(x, |end| &x[..end]);
    let x = [
        "js", "cjs", "mjs", "ts", "mts", "py", "exe", "cmd", "bat", "dll", "rb",
    ]
    .iter()
    .find_map(|end| x.strip_suffix(end)?.strip_suffix('.'))
    .unwrap_or(x);
    for lang in ["python", "ruby", "php", "node", "perl"] {
        if x.strip_prefix(lang).is_some_and(version) {
            return lang.into();
        }
    }
    for tool in ["yarn", "pnpm"] {
        let rest = x.strip_prefix(tool).and_then(|r| r.strip_prefix('-'));
        if rest.is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit())) {
            return tool.into();
        }
    }
    // ray::A is a worker of ray
    if x.starts_with("ray::") || x.starts_with("ray-dashboard") {
        return "ray".into();
    }
    x.into()
}

/// The names of a file: its package first, because many tools run from a file called cli.js or index.js
fn called(x: &str) -> Vec<String> {
    let (mut name, mut left) = (None, x);
    while let Some((at, word)) = ["node_modules", "site-packages"]
        .iter()
        .filter_map(|w| Some((left.find(w)?, w)))
        .min()
    {
        left = &left[at + word.len()..];
        let Some(rest) = left.strip_prefix(SEPS).filter(|r| !r.starts_with('.')) else {
            continue;
        };
        let mut parts = rest.split(SEPS);
        let mut part = || parts.next().unwrap_or_default();
        let (first, second, third) = (part(), part(), parts.next());
        let scope = first.strip_prefix('@').filter(|s| !s.is_empty());
        if let (Some(scope), false, Some(_)) = (scope, second.is_empty(), third) {
            name = Some(if second == "cli" { scope } else { second });
            left = &rest[first.len() + second.len() + 2..];
        } else if !first.is_empty() && first.len() < rest.len() {
            name = Some(first);
            left = &rest[first.len() + 1..];
        }
    }
    unique(
        name.map(String::from)
            .into_iter()
            .chain([base(x)])
            .collect(),
    )
}

/// The whole path without .. : npm on Windows starts tools as node_modules\.bin\\..\tsx\dist\cli.mjs
pub fn full(cwd: &str, x: &str) -> String {
    if drive_path(x) || drive(cwd) {
        return full_windows(cwd, x);
    }
    let path = match cwd {
        _ if x.starts_with('/') => x.into(),
        "" => x.into(),
        _ if cwd.ends_with('/') => format!("{cwd}{x}"),
        _ => format!("{cwd}/{x}"),
    };
    let root = match path.len() - path.trim_start_matches('/').len() {
        0 => "",
        2 => "//",
        _ => "/",
    };
    let path = root.to_string() + &no_dots(&path, '/', !root.is_empty());
    if path.is_empty() {
        ".".into()
    } else {
        path
    }
}

fn full_windows(cwd: &str, x: &str) -> String {
    let (cwd, x) = (cwd.replace('/', "\\"), x.replace('/', "\\"));
    let ((on, folder), (to, path)) = (split_drive(&cwd), split_drive(&x));
    let on = if to.is_empty() { on } else { to };
    let same = to.is_empty() || to.to_lowercase() == split_drive(&cwd).0.to_lowercase();
    let path = if path.starts_with('\\') || !same {
        path.to_string()
    } else if folder.is_empty() || folder.ends_with('\\') {
        format!("{folder}{path}")
    } else {
        format!("{folder}\\{path}")
    };
    let rooted = path.starts_with('\\') || on.starts_with('\\') && !path.is_empty();
    let root = on.to_string() + if rooted { "\\" } else { "" };
    // nothing in such a path is a dot that means something
    if on.starts_with(r"\\?\") || on.starts_with(r"\\.\") {
        return root + path.trim_start_matches('\\');
    }
    let path = root + &no_dots(&path, '\\', rooted);
    if path.is_empty() {
        ".".into()
    } else {
        path
    }
}

/// The drive, or the server and its share, and the rest.
fn split_drive(x: &str) -> (&str, &str) {
    if drive(x) {
        return x.split_at(2);
    }
    let Some(name) = x.strip_prefix(r"\\").filter(|n| !n.starts_with('\\')) else {
        return ("", x);
    };
    match name.split_once('\\') {
        Some((_, share)) if share.starts_with('\\') => ("", x),
        Some((server, share)) => {
            let share = share.find('\\').unwrap_or(share.len());
            x.split_at(2 + server.len() + 1 + share)
        }
        None => ("", x),
    }
}

fn no_dots(path: &str, sep: char, rooted: bool) -> String {
    let mut parts: Vec<&str> = vec![];
    for part in path.split(sep) {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if rooted && parts.is_empty() => {}
            _ => parts.push(part),
        }
    }
    parts.join(&sep.to_string())
}

/// What follows `root` in `f`, when `f` is in it.
pub fn after_root<'a>(f: &'a str, root: &str) -> Option<&'a str> {
    let same = |a: char, b: char| {
        a == b
            || SEPS.contains(&a) && SEPS.contains(&b)
            // windows does not tell c: from C:
            || drive(f) && a.to_lowercase().eq(b.to_lowercase())
    };
    let mut rest = f.chars();
    for c in root.trim_end_matches(SEPS).chars() {
        rest.next().filter(|a| same(*a, c))?;
    }
    let rest = rest.as_str();
    (rest.is_empty() || rest.starts_with(SEPS)).then_some(rest)
}

/// The path without symlinks, as a program that runs there has it. None = it is not there.
pub fn real(path: &str) -> Option<String> {
    let path = Path::new(path).has_root().then_some(path)?;
    let path = std::fs::canonicalize(path)
        .ok()?
        .to_string_lossy()
        .into_owned();
    Some(match path.strip_prefix(r"\\?\") {
        Some(short) if drive(short) => short.into(),
        _ => path,
    })
}

/// `after_root`, where the root or the way to `f` may be a symlink: /tmp on a Mac is /private/tmp
fn inside(f: &str, root: &Path) -> Option<String> {
    let root = root.to_string_lossy();
    let rest = after_root(f, &root).map(String::from);
    rest.or_else(|| {
        let root = real(&root)?;
        let rest = after_root(f, &root).map(String::from);
        rest.or_else(|| after_root(&real(f)?, &root).map(String::from))
    })
}

pub fn within(f: &str, root: &Path) -> bool {
    inside(f, root).is_some()
}

/// What this process really runs: `node /x/some-agent serve` is some-agent, not node.
pub fn program(p: &Proc) -> &Program {
    &told(p).program
}

fn read(cmd: &[String], exe: &str, cwd: &str, whole: bool, kind: &str) -> Program {
    let first = cmd.first().map_or("", |a| a);
    let lang = LANGS.contains(&kind);
    let file = |path: &str| At::File(path.into());
    if !whole {
        let mut words = first
            .split(space)
            .filter(|w| !w.is_empty())
            .map(String::from);
        let name = words.next();
        let mut names = vec![name.map_or(kind.into(), |n| base(n.trim_end_matches(':')))];
        if !exe.is_empty() && !lang {
            // a path with a space cuts the first word short
            let at = if first.to_lowercase().contains(kind) {
                0
            } else {
                1
            };
            names.insert(at, kind.into());
        }
        return Program {
            names: unique(names),
            file: if exe.is_empty() || lang {
                At::Unknown
            } else {
                file(exe)
            },
            words: words.collect(),
            flags: vec![],
        };
    }
    let a = cmd.get(1..).unwrap_or_default();
    if !lang {
        let path = if exe.is_empty() { first } else { exe };
        let mut names = if path.contains("site-packages") {
            called(path)
        } else {
            vec![]
        };
        names.extend([kind.into(), base(first)]);
        names.sort_by_key(|n| version(n)); // claude runs from a file called 2.1.358
        return Program {
            names: unique(names),
            file: file(path),
            words: a.to_vec(),
            flags: vec![],
        };
    }
    let runs = |names: Vec<String>, file: At, words: &[String], flags: Vec<String>| Program {
        names,
        file,
        words: words.to_vec(),
        flags,
    };
    let first = base(first);
    if hits(&[&first], &[PACK]) && first != "bun" && first != "deno" {
        return runs(vec![first], At::Unknown, a, vec![]);
    }
    let values = EXE_VALUE.iter().find(|(name, _)| *name == kind);
    let values = values.map_or(&[][..], |(_, flags)| flags);
    let (mut i, mut flags, mut ran, mut debug) = (0, vec![], false, false);
    while let Some(x) = a.get(i) {
        let next = a.get(i + 1);
        let module = kind == "python" && x == "-m" && next.is_some();
        // an editor runs the program inside its debugger
        if kind == "python" && debugger(if module { next.unwrap_or(x) } else { x }) {
            debug = true;
            i += if x == "-m" { 2 } else { 1 };
            continue;
        }
        if debug && DEBUG_VALUE.contains(&&**x) {
            i += 2;
            continue;
        }
        if module || debug && !x.starts_with('-') && flags.iter().any(|f| f == "--module") {
            i += module as usize;
            let path = a[i].replace('.', "/");
            let found = ["", "src/"].iter().find_map(|folder| {
                ["{}.py", "{}/__main__.py", "{}"]
                    .iter()
                    .map(|end| full(cwd, &(folder.to_string() + &end.replace("{}", &path))))
                    .find(|path| is_file(path))
            });
            let top = a[i].split('.').next().unwrap_or_default();
            let names = vec![a[i].to_lowercase(), top.to_lowercase()];
            return runs(
                names,
                found.map_or(At::Outside, |f| file(&f)),
                &a[i + 1..],
                flags,
            );
        }
        if kind == "java" && x.starts_with('@') {
            i += 1;
            continue;
        }
        if let (true, Some(v)) = (
            kind == "java" && ["-jar", "-cp", "-classpath"].contains(&&**x),
            next,
        ) {
            let cut = if v.contains(';') || drive_path(v) {
                ';'
            } else {
                ':'
            };
            let mut paths = v.split(cut).map(|q| full(cwd, q));
            let one = paths
                .clone()
                .find(|q| q.starts_with(cwd))
                .or_else(|| paths.next());
            return runs(
                vec!["java".into()],
                file(&one.unwrap_or_default()),
                &a[i + 2..],
                flags,
            );
        }
        if hits(&[x], &[VALUE, values]) {
            flags.push(x.clone());
            i += 2;
            continue;
        }
        if x.starts_with('-') {
            flags.push(x.clone());
            i += 1;
            continue;
        }
        if [("bun", "run"), ("deno", "run"), ("dotnet", "exec")].contains(&(kind, x)) {
            ran = true;
            i += 1;
            continue;
        }
        // the value of a flag such as --port 3000
        if digits(x) {
            i += 1;
            continue;
        }
        if let Some(package) = ["npm:", "jsr:", "http:", "https:"]
            .iter()
            .find_map(|scheme| x.strip_prefix(scheme))
        {
            // npm:@x/some-agent@1.2 without the version
            let end = package
                .match_indices('@')
                .map(|(at, _)| at)
                .find(|at| *at > 0 && !package[*at..].contains('/'));
            let name = base(&package[..end.unwrap_or(package.len())]);
            return runs(vec![name], At::Outside, &a[i + 1..], flags);
        }
        let ending = x.rsplit_once('.').is_some_and(|(_, end)| {
            !end.is_empty() && end.chars().all(|c| c.is_alphanumeric() || c == '_')
        });
        let there = || is_file(&format!("{}/{x}", cwd.trim_end_matches(SEPS)));
        if x.contains(SEPS) || ending || !cwd.is_empty() && there() {
            let path = full(cwd, x);
            return runs(called(&path), file(&path), &a[i + 1..], flags);
        }
        // deno run always runs a program, never a script name
        if kind == "deno" && ran {
            return runs(vec![base(x)], At::Unknown, &a[i + 1..], flags);
        }
        break;
    }
    let name = if ran && i >= a.len() { "?" } else { kind };
    runs(vec![name.into()], At::Unknown, a, flags)
}

fn debugger(x: &str) -> bool {
    x.split(SEPS).any(|part| {
        let mut names = ["debugpy", "pydevd"].iter();
        names.any(|n| {
            part.strip_prefix(n)
                .is_some_and(|r| r.is_empty() || r.starts_with('.'))
        })
    })
}

/// The name of the file that runs: node, sh, postgres
pub fn kind(p: &Proc) -> &str {
    &told(p).kind
}

pub fn names(p: &Proc) -> &[String] {
    &program(p).names
}

fn spot(p: &Proc, root: Option<&Path>) -> Spot {
    let mut kept = p.memo.spot.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, spot)) = kept.as_ref().filter(|(of, _)| of.as_deref() == root) {
        return *spot;
    }
    let spot = match &program(p).file {
        At::Unknown => Spot::default(),
        At::Outside => Spot {
            place: Some(false),
            ..Default::default()
        },
        At::File(f) => {
            let f = f.to_string_lossy();
            let rest = project(root).and_then(|root| inside(&f, root));
            let own = rest
                .as_ref()
                .is_some_and(|rest| !installed(rest) && !venv(&f));
            Spot {
                place: Some(rest.is_some()),
                own,
                built: rest.as_ref().is_some_and(|rest| built(rest)),
                command: rest.is_some_and(|rest| command(&rest)),
            }
        }
    };
    *kept = Some((root.map(Path::to_path_buf), spot));
    spot
}

/// A folder that can be a project: not unknown, not / and not a whole drive or share, because every program is in those.
fn project(root: Option<&Path>) -> Option<&Path> {
    root.filter(|r| {
        let path = r.to_string_lossy().replace('\\', "/");
        let path = path.trim_end_matches('/');
        let share = path.strip_prefix("//").is_some_and(|share| {
            let parts: Vec<&str> = share.split('/').collect();
            parts.len() < 3 && !parts.contains(&"")
        });
        !path.is_empty() && !(drive(path) && path.len() == 2) && !share
    })
}

/// Inside the project, but not the project's own code: .venv, .next
fn installed(rest: &str) -> bool {
    folders(rest).any(|f| {
        ["node_modules", "site-packages", "venv", "env"].contains(&f)
            || f.len() > 1 && f.starts_with('.')
    })
}

/// A program of the project that was built here
fn built(rest: &str) -> bool {
    let next = folders(rest).skip(1).map(Some).chain([None]);
    folders(rest).zip(next).any(|(f, next)| {
        ["target", "build", "dist", "out", "tmp", "zig-out"].contains(&f)
            || f == "bin" && matches!(next, Some("Debug" | "Release"))
    })
}

/// An installed file that is started as a command, not a worker that a package opens for itself
fn command(rest: &str) -> bool {
    let name = rest.rsplit_once(SEPS).map_or("", |(_, name)| name);
    folders(rest).any(|f| ["bin", ".bin", "Scripts"].contains(&f))
        || ["cli", "bin"].iter().any(|n| {
            let end = name.strip_prefix(n).and_then(|r| r.strip_prefix('.'));
            end.is_some_and(|e| ["js", "cjs", "mjs"].contains(&e))
        })
}

/// A python environment, whatever the folder is called.
fn venv(f: &str) -> bool {
    let home = ["bin", "Scripts", "lib"].iter().filter_map(|folder| {
        f.rmatch_indices(folder)
            .map(|(at, _)| at)
            .find(|at| f[..*at].ends_with(SEPS) && f[at + folder.len()..].starts_with(SEPS))
    });
    home.max().is_some_and(|at| {
        let home = &f[..at - 1];
        ["/pyvenv.cfg", "/conda-meta/history"]
            .iter()
            .any(|x| is_file(&(home.to_string() + x)))
    })
}

/// Is the file in the project? None = nobody can say.
pub fn place(p: &Proc, root: Option<&Path>) -> Option<bool> {
    spot(p, root).place
}

/// The project's own code.
pub fn own(p: &Proc, root: Option<&Path>) -> bool {
    spot(p, root).own
}

/// The names that may be looked up in a list. The project's own task.py only sounds like a tool,
/// but manage.py, esbuild.mjs and ./bin/tailwindcss are what they say.
pub fn known<'a>(p: &'a Proc, root: Option<&Path>) -> Vec<&'a str> {
    let spot = spot(p, root);
    let only = hits(&[kind(p)], &[LANGS]) || spot.built;
    let mut names: Vec<&str> = names(p).iter().map(String::as_str).collect();
    names.retain(|n| {
        !spot.own
            || if only {
                hits(&[n], &[ONLY, HELPERS])
            } else {
                !hits(&[n], &[BROWSERS, CLI])
            }
    });
    names
}

/// The words of the command, without flags and without the values of PICK.
pub fn words(p: &Proc) -> Vec<&str> {
    let npm = hits(names(p), &[&["npm", "npm-cli"]]);
    let (mut found, mut all) = (vec![], program(p).words.iter());
    while let Some(word) = all.next() {
        if hits(&[word], &[PICK]) || npm && word == "-w" {
            all.next();
        } else if !word.starts_with('-') {
            found.push(word.as_str());
        }
    }
    found
}

/// Runs a package: the next word is a program, not the name of a script. npm rewrites npx x to "npm exec x".
pub fn fetched(p: &Proc) -> bool {
    hits(names(p), &[FETCH])
        || hits(names(p), &[PACK]) && matches!(words(p).first(), Some(&("exec" | "x" | "dlx")))
}

/// kafka, elasticsearch and cassandra are only a class name after java
pub fn database(p: &Proc) -> bool {
    hits(names(p), &[DATABASES]) || java(p, DATABASES)
}

/// Is one of these a word in a java command? Without the class path: a library called h2.jar does not make a database.
fn java(p: &Proc, list: &[&str]) -> bool {
    let cmd = &told(p).cmd;
    kind(p) == "java"
        && cmd.iter().enumerate().any(|(i, x)| {
            let path = i > 0 && ["-cp", "-classpath", "--class-path", "-p"].contains(&&*cmd[i - 1]);
            let x = x.to_lowercase();
            let mut words = x.split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit());
            !path && words.any(|w| list.contains(&w))
        })
}

/// python, node: whatever was typed lives in memory
fn typed(p: &Proc) -> bool {
    let quiet = |a: &String| ["-i", "-q", "--interactive"].contains(&&**a);
    p.whole
        && ["python", "node", "ruby", "php", "bun", "deno"].contains(&kind(p))
        && told(p).cmd.iter().skip(1).all(quiet)
}

/// Keeps its work in memory.
pub fn memory(p: &Proc) -> bool {
    hits(names(p), &[MEMORY]) || java(p, JAVA_MEMORY) || typed(p)
}

/// What `kubectl port-forward` leads to, such as svc/api. All of them are called kubectl.
pub fn forward(p: &Proc) -> Option<String> {
    // the only options without a value
    const ALONE: &[&str] = &[
        "--disable-compression",
        "--insecure-skip-tls-verify",
        "--match-server-version",
        "--warnings-as-errors",
    ];
    if !["kubectl", "oc"].contains(&&*names(p)[0]) {
        return None;
    }
    let mut args = told(p).cmd.iter().skip_while(|a| *a != "port-forward");
    args.next();
    while let Some(arg) = args.next() {
        if !arg.starts_with('-') {
            return Some(arg.clone());
        }
        // not -nshop or --namespace=shop, which have it with them
        let short = arg.len() == 2 || arg.starts_with("--");
        if short && !arg.contains('=') && !ALONE.contains(&&**arg) {
            args.next();
        }
    }
    None
}

/// A virtual machine: goes down like a power cut.
pub fn machine(p: &Proc, root: Option<&Path>) -> bool {
    !own(p, root)
        && (hits(names(p), &[MACHINES]) || names(p).iter().any(|n| n.starts_with("qemu-system")))
}

/// The first word when it is a file with one of these endings. A full path may have spaces.
fn first_file<'a>(text: &'a str, endings: &[&str]) -> Option<&'a str> {
    let dots = text.len() - text.trim_start_matches('.').len();
    let path = if drive(text) || text.starts_with(r"\\") {
        2
    } else if dots < 3 && text[dots..].starts_with(SEPS) {
        dots + 1
    } else {
        0
    };
    for (at, c) in text.char_indices() {
        if "\"'&|;<>".contains(c) || path == 0 && space(c) {
            return None;
        }
        if c != '.' || at < path.max(1) {
            continue;
        }
        for end in endings {
            let to = at + 1 + end.len();
            let same = text
                .get(at + 1..to)
                .is_some_and(|e| e.eq_ignore_ascii_case(end));
            if same
                && text[to..]
                    .chars()
                    .next()
                    .is_none_or(|c| space(c) || c == '"' || c == '\'')
            {
                return Some(&text[..to]);
            }
        }
    }
    None
}

/// Without `activate.bat &&` in front.
fn after_venv(line: &str) -> &str {
    let Some((first, rest)) = line
        .split_once('&')
        .filter(|(first, _)| !first.contains('|'))
    else {
        return line;
    };
    let first = first
        .trim_end_matches(|c| c == '"' || space(c))
        .to_ascii_lowercase();
    let first = first.strip_suffix(".bat").unwrap_or(&first);
    match first.strip_suffix("activate") {
        Some(folder) if folder.ends_with(SEPS) => rest.strip_prefix('&').unwrap_or(rest),
        _ => line,
    }
}

/// The text after a word such as `call` and the space behind it.
fn skip_word<'a>(text: &'a str, words: &[&str]) -> &'a str {
    let after = words.iter().find_map(|w| {
        let word = text.get(..w.len()).filter(|t| t.eq_ignore_ascii_case(w))?;
        text[word.len()..].strip_prefix(space)
    });
    after.map_or(text, |rest| rest.trim_start_matches(space))
}

fn script_of(cmd: &[String], whole: bool, kind: &str) -> Option<String> {
    if !SHELLS.contains(&kind) || !whole {
        return None;
    }
    let a = cmd.get(1..).unwrap_or_default();
    let low: Vec<String> = a.iter().map(|x| x.to_lowercase()).collect();
    let has = |flag: &str| low.iter().position(|x| x == flag);
    if has("-noexit").is_some() || has("/k").is_some() {
        return None;
    }
    if let Some(at) = has("/c") {
        let line = a[at + 1..].join(" ");
        let line = after_venv(&line).trim_start_matches(|c| c == '"' || space(c));
        // npm.cmd and the files in .bin only start a tool
        let file = first_file(skip_word(line, &["call"]), &["bat", "cmd"]).filter(|f| {
            !folders(f).any(|folder| folder == ".bin") && !hits(&[base(f)], &[RUNNERS, HELPERS])
        });
        return Some(file.unwrap_or_default().into());
    }
    if kind == "pwsh" || kind == "powershell" {
        for (i, x) in low.iter().enumerate() {
            match x.as_str() {
                // runs in this same process
                "-command" | "-c" => {
                    let quote = |c| c == '"' || c == '\'';
                    let line = a[i + 1..].join(" ");
                    let line = line.trim_start_matches(|c| quote(c) || space(c));
                    let line = skip_word(line, &["&", "."]);
                    let file = first_file(line.strip_prefix(quote).unwrap_or(line), &["ps1"]);
                    return Some(file.unwrap_or_default().into());
                }
                "-encodedcommand" | "-e" | "-ec" => return Some(String::new()),
                "-file" | "-f" => return Some(a.get(i + 1).cloned().unwrap_or_default()),
                _ => {}
            }
        }
        return low
            .iter()
            .position(|x| x.ends_with(".ps1"))
            .map(|i| a[i].clone());
    }
    let mut i = 0;
    while let Some(x) = a.get(i) {
        let letters = x.strip_prefix('-').unwrap_or_default();
        let plain = letters.trim_start_matches(|c: char| c.is_ascii_lowercase());
        let own = ["--rcfile", "--init-file", "--init-command", "-C"].contains(&&**x);
        // -euo pipefail
        if own || plain.is_empty() && letters.ends_with('o') {
            i += 2;
            continue;
        }
        if letters[..letters.len() - plain.len()].contains('c') {
            return Some(String::new());
        }
        if !x.starts_with('-') {
            return Some(x.clone());
        }
        i += 1;
    }
    None
}

/// What a shell is running: the file of a script, "" for a command written inline, None when it waits for someone to type.
pub fn runs(p: &Proc) -> Option<&str> {
    told(p).runs.as_deref()
}

pub fn passes(p: &Proc) -> bool {
    runs(p).is_some()
}

fn shell(p: &Proc) -> bool {
    SHELLS.contains(&kind(p))
}

/// A shell that runs the file of a script.
fn script_file(p: &Proc) -> Option<&str> {
    runs(p).filter(|file| !file.is_empty())
}

fn reload(p: &Proc, root: Option<&Path>) -> bool {
    LANGS.contains(&kind(p))
        && program(p).flags.iter().any(|f| {
            let flag = f.split('=').next().unwrap_or_default();
            ["--watch", "--watch-path", "--hot"].contains(&flag)
        })
        && place(p, root) != Some(false)
}

/// For the tools of SUBS: is this the command that serves? None for any other program.
pub fn serving(p: &Proc) -> Option<bool> {
    let mut names = names(p).iter();
    let (_, serve) = names.find_map(|n| SUBS.iter().find(|(tool, _)| tool == n))?;
    Some(words(p).first().is_some_and(|w| serve.contains(w)))
}

pub fn runner(p: &Proc, root: Option<&Path>) -> bool {
    if hits(names(p), &[ONLY_RUNS]) {
        return serving(p) == Some(true);
    }
    // bun and deno run the program in the watching process itself
    hits(&known(p, root), &[RUNNERS]) || kind(p) == "node" && reload(p, root)
}

/// The first word that is no flag and not the value of one: ts-node -r x src/worker.ts was given src/worker.ts
pub fn given(p: &Proc) -> &str {
    let mut before = "";
    for word in &program(p).words {
        if !word.starts_with('-') && !hits(&[before], &[VALUE, PICK, TS_VALUE]) {
            return word;
        }
        before = word;
    }
    ""
}

/// What an installed program was given to run, when that is a script: ts-node src/worker.ts is worker
pub fn subject(p: &Proc, root: Option<&Path>) -> String {
    let word = given(p);
    let script = word.rsplit_once('.').is_some_and(|(_, end)| {
        let js = end.strip_prefix(['c', 'm']).unwrap_or(end);
        ["js", "ts", "jsx", "tsx"].contains(&js) || ["py", "rb", "php"].contains(&end)
    });
    if script && !own(p, root) && !hits(names(p), &[TOOLS, EDITORS]) {
        return base(word);
    }
    names(p)[0].clone()
}

fn job<T: AsRef<str>>(names: &[T]) -> bool {
    let mut words = names
        .iter()
        .flat_map(|n| n.as_ref().split(['.', ':', '_', '-']));
    words.any(|w| JOBS.contains(&w) || w != "workerd" && JOB_STEMS.iter().any(|s| w.starts_with(s)))
}

/// What npm, turbo and the like were asked to run: npm run seed is seed
fn script(p: &Proc) -> Option<&str> {
    let mut words = words(p).into_iter();
    loop {
        match words.next()? {
            "workspace" => words.next(),
            "run" | "run-script" | "task" | "run-many" | "workspaces" | "foreach" => continue,
            word => return Some(word),
        };
    }
}

/// Is this the sign of a dev server? Only the name of a script counts, never its arguments.
pub fn serves(p: &Proc, root: Option<&Path>) -> bool {
    let known = known(p, root);
    if reload(p, root) {
        return true;
    }
    if let Some(serving) = serving(p) {
        return serving;
    }
    if hits(&known, &[SERVERS]) {
        return true;
    }
    if hits(&known, &[FETCH]) {
        return false;
    }
    if hits(&known, &[SAYS]) {
        let Some(script) = script(p) else {
            return false;
        };
        let all: Vec<&str> = script.split(':').collect();
        // nx run project:target
        let nx = known.contains(&"nx") && all.len() > 1;
        let own = if nx { &all[1..] } else { &all[..] };
        let mut words = own
            .iter()
            .flat_map(|w| w.split(['_', '-']))
            .chain(all.iter().copied());
        return SCRIPTS.contains(&own[0]) && !words.any(|w| DB_WORDS.contains(&w)) && !job(own);
    }
    if kind(p) == "php" && told(p).cmd.iter().any(|a| a == "-S") {
        return true;
    }
    own(p, root) && LANGS.contains(&kind(p)) && hits(names(p), &[GO_WORDS])
}

/// Opened by the system or by a runner for itself, shared with others: not a command of the user, and not ours to stop.
pub fn extra(p: &Proc) -> bool {
    let daemon = || {
        let At::File(file) = &program(p).file else {
            return false;
        };
        let file = file.to_string_lossy();
        let nx = ["/", "\\"].map(|a| ["/", "\\"].map(|b| format!("node_modules{a}nx{b}")));
        nx.iter().flatten().any(|nx| {
            file.split_once(nx)
                .is_some_and(|(_, f)| f.contains("daemon") || f.contains("plugin-worker"))
        })
    };
    hits(
        names(p),
        &[&["conhost", "openconsole", "vbcscompiler", "msbuild"]],
    ) || hits(names(p), &[&["nx", "turbo"]]) && (words(p).first() == Some(&"daemon") || daemon())
        || watchdog(p)
}

/// pnpm 11 and later open this shell beside a script. It ends with pnpm, and closes what pnpm left when that was killed.
fn watchdog(p: &Proc) -> bool {
    let text = |c: &String| {
        c.starts_with("trap '' INT TERM HUP\n") && c.contains("\nwhile read -r line; do\n")
    };
    runs(p) == Some("") && told(p).cmd.iter().any(text)
}

/// overmind keeps all it opens in a tmux of its own, and closes it when one of them ends.
fn overmind(p: &Proc) -> bool {
    let own = |c: &[String]| c[0] == "-L" && c[1].starts_with("overmind-");
    names(p).iter().any(|n| n == "tmux") && told(p).cmd.windows(2).any(own)
}

/// Never climbed through, and never stopped when it is found below something else.
pub fn barrier(p: &Proc, root: Option<&Path>) -> bool {
    if p.pid == std::process::id() {
        return true;
    }
    if shell(p) {
        return !passes(p);
    }
    if own(p, root) {
        return database(p);
    }
    extra(p)
        || database(p)
        || memory(p)
        || hits(names(p), &[TOOLS, TERMINALS, EDITORS, BROWSERS, CLI])
        || names(p).iter().any(|n| forwards(n))
        || p.app && place(p, root) != Some(true)
        || ["launchd", "systemd", "init"].contains(&kind(p))
}

type Ids = Vec<(u32, u64)>;

/// What a stop may close above the chain, and the first one that does it.
pub struct Shared {
    pub by: String,
    pub ports: Vec<u16>,
    pub also: Vec<String>,
}

#[derive(Clone)]
pub struct Pair {
    pub runner: (u32, u64),
    pub helper: (u32, u64),
    /// Of the helper, because it may be gone when the name is needed.
    pub name: String,
}

#[derive(Clone)]
pub struct Above {
    pub parent: Option<(u32, u64)>,
    pub name: String,
    pub stoppable: bool,
}

fn ids(scan: &Scan, pids: Vec<u32>) -> Ids {
    let started = |pid| Some((pid, scan.procs.get(&pid)?.started));
    pids.into_iter().filter_map(started).collect()
}

fn up(scan: &Scan, pid: u32) -> Option<&Proc> {
    scan.parent(scan.procs.get(&pid)?)
}

fn kids(scan: &Scan, pid: u32) -> impl DoubleEndedIterator<Item = &Proc> {
    scan.kids(pid).iter().filter_map(|k| scan.procs.get(k))
}

fn under(scan: &Scan, pid: u32) -> impl Iterator<Item = &Proc> {
    scan.under(pid).iter().filter_map(|k| scan.procs.get(k))
}

fn ports(scan: &Scan, pid: u32) -> &[u16] {
    scan.ports.get(&pid).map_or(&[], |ports| ports)
}

fn same_port(scan: &Scan, a: u32, b: u32) -> bool {
    ports(scan, a)
        .iter()
        .any(|port| ports(scan, b).contains(port))
}

fn same_name(a: &Proc, b: &Proc) -> bool {
    names(a).iter().any(|n| names(b).contains(n))
}

/// Does something in this branch hold a port?
fn holds(scan: &Scan, branch: u32) -> bool {
    scan.holders(branch).next().is_some()
}

fn any_under(scan: &Scan, pids: &[u32], branch: u32) -> bool {
    pids.iter().any(|pid| scan.is_under(*pid, branch))
}

fn many(scan: &Scan, pid: u32) -> bool {
    kids(scan, pid).filter(|k| !extra(k)).nth(1).is_some()
}

/// Is `p`, a child of `a`, known to be a part of it? Anything else that goes down with `a` is named first.
pub fn part(p: &Proc, a: &Proc, root: Option<&Path>) -> bool {
    let (mine, theirs) = (program(p), program(a));
    let known = known(p, root);
    let file = mine.file == theirs.file || mine.file == At::Unknown || theirs.file == At::Unknown;
    let command = || {
        !(p.whole && a.whole)
            || hits(&mine.names, &[TOOLS])
            || database(p)
            || if own(p, root) {
                mine.words == theirs.words
            } else {
                words(p).first() == words(a).first() && given(p) == given(a)
            }
    };
    // the same program again
    if mine.names == theirs.names && file && command() {
        return true;
    }
    // containers() speaks for the commands of CLI
    if extra(p) || hits(&known, &[CLI, BROWSERS]) {
        return true;
    }
    // the script of a shell is work
    if hits(&mine.names, &[TOOLS, WORK]) || memory(p) || database(p) || script_file(p).is_some() {
        return false;
    }
    if p.app {
        return true;
    }
    if hits(&known, &[ONLY]) {
        return serving(p) == Some(true);
    }
    if passes(p)
        || hits(&known, &[RUNNERS, HELPERS, LOGS])
        || BACKS.iter().any(|(name, _)| known.contains(name))
    {
        return true;
    }
    // python -c, node -e: a worker written inline
    let inline = |f: &String| {
        ["-c", "-e", "--eval", "-p", "--print"].contains(&&**f) || f == "-r" && kind(p) == "php"
    };
    if LANGS.contains(&kind(p))
        && mine.names == [kind(p)]
        && mine.file == At::Unknown
        && mine.flags.iter().any(inline)
    {
        return true;
    }
    // pnpm: .bin/../.pnpm/x/build/index.js
    let spot = spot(p, root);
    let bin = |x: &String| folders(x).any(|f| f == ".bin");
    spot.place == Some(true) && !spot.own && !spot.command && !told(p).cmd.iter().any(bin)
}

/// `part`, but a runner that opened nothing does the work itself: vercel deploy, npm publish
pub fn piece(k: u32, parent: u32, scan: &Scan, root: Option<&Path>) -> bool {
    let (Some(p), Some(a)) = (scan.procs.get(&k), scan.procs.get(&parent)) else {
        return false;
    };
    let known = known(p, root);
    let works = !extra(p)
        && hits(&known, &[RUNNERS])
        && !hits(&known, &[SERVERS, HELPERS, ONLY])
        && scan.kids(k).is_empty();
    !works && part(p, a, root)
}

/// A program of the project: its file is there, or go run built it.
pub fn made(pid: u32, scan: &Scan, root: Option<&Path>) -> bool {
    scan.procs.get(&pid).is_some_and(|p| {
        place(p, root) == Some(true)
            || !shell(p)
                && scan
                    .parent(p)
                    .is_some_and(|a| hits(&known(a, root), &[BUILDERS]))
    })
}

/// Forwards ports for containers: never stopped.
pub fn forwarder(p: &Proc, scan: &Scan, root: Option<&Path>) -> bool {
    if own(p, root) {
        return false;
    }
    let names = names(p);
    let lima = || {
        told(p).cmd.join(" ").contains("lima/")
            || scan
                .parent(p)
                .is_some_and(|a| self::names(a).iter().any(|n| n == "limactl"))
    };
    names.iter().any(|n| forwards(n))
        || (names[0] == "ssh" || names[0].starts_with("qemu-system")) && lima()
}

/// What is never stopped with something else is never in its row. a = what it hangs under: a browser that runs in its own folder is no project.
fn guarded(p: &Proc, a: &Proc) -> bool {
    barrier(p, a.cwd.as_deref())
}

fn with_rows(mut scan: Scan, rows: Vec<Vec<u32>>) -> Scan {
    scan.raws = rows
        .into_iter()
        .map(|pids| Raw {
            proc: scan.procs[&pids[0]].clone(),
            ports: pids
                .iter()
                .flat_map(|pid| ports(&scan, *pid))
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            pids,
        })
        .collect();
    scan
}

/// Puts the pids that have the same top in one row, the top first, in the order in which they come.
fn rows(pids: impl Iterator<Item = (u32, u32)>) -> Vec<Vec<u32>> {
    let (mut rows, mut at): (Vec<Vec<u32>>, HashMap<u32, usize>) = Default::default();
    for (top, pid) in pids {
        let row = *at.entry(top).or_insert_with(|| {
            rows.push(vec![top]);
            rows.len() - 1
        });
        if pid != top {
            rows[row].push(pid);
        }
    }
    rows
}

/// A child that holds a port of its parent is in the row of its parent. Not a database, a tool, a browser or an app that only inherited the socket of something else.
pub fn raws(scan: Scan) -> Scan {
    let top = |pid: u32| {
        let mut p = &scan.procs[&pid];
        while let Some(a) = scan.parent(p) {
            let apart = || guarded(p, a) && !same_name(p, a) && !(memory(p) && memory(a));
            if !same_port(&scan, a.pid, p.pid) || apart() {
                break;
            }
            p = a;
        }
        p.pid
    };
    let holds = |pid: &&u32| !ports(&scan, **pid).is_empty() && scan.procs.contains_key(pid);
    let pids: BTreeSet<u32> = scan.ports.keys().filter(holds).copied().collect();
    let rows = rows(pids.into_iter().map(|pid| (top(pid), pid)));
    with_rows(scan, rows)
}

/// A row whose top is in FRONTS takes in the rows it runs, through shells and runners only. One in BACKS goes to the row of its own parent.
pub fn join(scan: Scan) -> Scan {
    let at: HashMap<u32, u32> = scan
        .raws
        .iter()
        .flat_map(|r| r.pids.iter().map(|pid| (*pid, r.pids[0])))
        .collect();
    let home = |mut top: u32| loop {
        let p = &scan.procs[&top];
        let parent = scan.parent(p);
        let back = |a: &Proc| {
            let known = known(p, a.cwd.as_deref());
            let mut backs = BACKS.iter().filter(|(name, _)| known.contains(name));
            backs.any(|(_, by)| by.is_none_or(|by| names(a).iter().any(|n| n == by)))
        };
        if let Some(a) = parent.filter(|a| at.contains_key(&a.pid) && !guarded(p, a) && back(a)) {
            top = at[&a.pid];
            continue;
        }
        let through = |a: &&Proc| {
            let cwd = a.cwd.as_deref();
            !at.contains_key(&a.pid)
                && !scan.cut.contains(&a.pid)
                && !many(&scan, a.pid)
                && (passes(a) || runner(a, cwd) && !hits(&known(a, cwd), &[MULTI]))
        };
        let mut above = parent;
        while let Some(a) = above.filter(through) {
            above = scan.parent(a);
        }
        let front = above.and_then(|a| scan.procs.get(at.get(&a.pid)?));
        match front.filter(|a| hits(&known(a, a.cwd.as_deref()), &[FRONTS]) && !guarded(p, a)) {
            Some(a) => top = a.pid,
            None => return top,
        }
    };
    let homes = scan.raws.iter().map(|r| (home(r.pids[0]), &r.pids));
    let rows = rows(homes.flat_map(|(home, pids)| pids.iter().map(move |pid| (home, *pid))));
    with_rows(scan, rows)
}

/// Only known helpers, or what reads a log, and what opened them.
pub fn helper(b: u32, scan: &Scan, root: Option<&Path>) -> bool {
    let mut found = false;
    let all = under(scan, b).all(|p| {
        let helps = hits(&known(p, root), &[HELPERS, LOGS]);
        found |= helps;
        helps || runs(p) == Some("") || extra(p) || hits(names(p), &[PACK, PASSERS, &["rails"]])
    });
    all && found
}

fn commander(p: &Proc, root: Option<&Path>) -> bool {
    shell(p)
        || overmind(p)
        || hits(&known(p, root), &[PACK, MULTI, KEEP, PASSERS])
        || place(p, root) == Some(true) && !runner(p, root)
}

/// Names of the work under b, not of the tools that started it: one for each command.
pub fn labels(b: u32, scan: &Scan, root: Option<&Path>) -> Vec<String> {
    let (mut found, mut todo) = (vec![], vec![b]);
    while let Some(p) = todo.pop().and_then(|pid| scan.procs.get(&pid)) {
        let names = names(p);
        if names == ["java"] && program(p).file != At::Unknown {
            let file = match &program(p).file {
                At::File(file) => file.to_string_lossy(),
                _ => "outside".into(),
            };
            found.push(base(file.strip_suffix(".jar").unwrap_or(&file)));
            continue;
        }
        if let Some(file) = script_file(p) {
            let name = base(file);
            let mut ends = [".sh", ".bash", ".zsh", ".ps1"].iter();
            found.push(
                ends.find_map(|e| name.strip_suffix(e))
                    .unwrap_or(&name)
                    .into(),
            );
            continue;
        }
        let before = todo.len();
        if shell(p) || hits(&known(p, root), &[WRAPS]) {
            let work = kids(scan, p.pid)
                .rev()
                .filter(|k| !extra(k) && !helper(k.pid, scan, root));
            todo.extend(work.map(|k| k.pid));
        }
        if todo.len() == before {
            found.push(if hits(names, &[&["artisan", "rails", "manage"]]) {
                let word = words(p).into_iter().next();
                [Some(names[0].as_str()), word]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                subject(p, root)
            });
        }
    }
    found
}

/// k, a command under x with ports further down, when nobody else speaks for it: an agent or make that opened a server.
fn stranger(k: &Proc, x: u32, scan: &Scan, root: Option<&Path>, cmd: bool) -> Option<String> {
    if !cmd
        || !ports(scan, k.pid).is_empty()
        || shell(k)
        || hits(&known(k, root), &[PACK, MULTI, KEEP, PASSERS])
        || runner(k, root)
        || piece(k.pid, x, scan, root)
    {
        return None;
    }
    let name = subject(k, root);
    // dev-all.mjs of the project only starts servers, train.py does not
    let mut words = name.split(['.', ':', '_', '-']);
    let starts = made(k.pid, scan, root) && words.any(|w| GO_WORDS.contains(&w)) && !job(&[&name]);
    (!starts).then_some(name)
}

/// Names of the work without a port under x, when x goes down as a whole.
fn below(x: u32, pids: &[u32], scan: &Scan, root: Option<&Path>) -> Vec<String> {
    let (mut found, mut todo): (_, Vec<&Proc>) = (vec![], kids(scan, x).rev().collect());
    while let Some(k) = todo.pop() {
        // what hangs below a member is for left()
        if extra(k) || pids.contains(&k.pid) {
            continue;
        }
        let Some(a) = scan.parent(k) else { continue };
        let cmd = commander(a, root) && (ports(scan, a.pid).is_empty() || !own(a, root));
        let mine = runner(a, root) || place(a, root) != Some(false) || made(a.pid, scan, root);
        if holds(scan, k.pid) {
            found.extend(stranger(k, a.pid, scan, root, cmd || mine));
            todo.extend(kids(scan, k.pid).rev());
        } else if helper(k.pid, scan, root) {
            continue;
        } else if cmd || mine && !piece(k.pid, a.pid, scan, root) {
            found.extend(labels(k.pid, scan, root));
        } else if mine {
            // a shell or a runner that belongs to the server: the work is under it
            todo.extend(kids(scan, k.pid).rev());
        }
    }
    found
}

/// What else lives under a, beside the branch `from`: ports of processes outside pids, and names of portless commands. What hangs below `from` is for left().
fn others(
    a: &Proc,
    from: Option<u32>,
    pids: &[u32],
    scan: &Scan,
    root: Option<&Path>,
) -> (Vec<u16>, Vec<String>) {
    let beside = |i: &u32| !from.is_some_and(|f| scan.is_under(*i, f)) && !pids.contains(i);
    let all = scan.holders(a.pid).filter(beside);
    let found: BTreeSet<u16> = all.flat_map(|i| ports(scan, i)).copied().collect();
    let mut also = vec![];
    let cmd = commander(a, root) || made(a.pid, scan, root) && !runner(a, root);
    for k in kids(scan, a.pid) {
        if Some(k.pid) == from || extra(k) || pids.contains(&k.pid) {
            continue;
        }
        if holds(scan, k.pid) {
            also.extend(stranger(k, a.pid, scan, root, cmd));
            also.extend(below(k.pid, pids, scan, root));
        } else if cmd && !helper(k.pid, scan, root) {
            also.extend(labels(k.pid, scan, root));
        }
    }
    (found.into_iter().collect(), also)
}

fn alone(a: &Proc, from: Option<u32>, pids: &[u32], scan: &Scan, root: Option<&Path>) -> bool {
    let (ports, also) = others(a, from, pids, scan, root);
    ports.is_empty() && also.is_empty()
}

/// The way from the top of what started `pid` down to `pid` itself.
pub fn chain(pid: u32, pids: &[u32], scan: &Scan, root: Option<&Path>) -> Vec<u32> {
    let cwd = scan.procs.get(&pid).and_then(|me| me.cwd.as_deref());
    let (mut path, mut top, mut at) = (vec![pid], 0, pid);
    // nobody knows what belongs together
    let Some(folder) = project(root).or(project(cwd)) else {
        return path;
    };
    let root = Some(folder);
    while let Some(a) = up(scan, at).filter(|a| a.pid != 0) {
        if same_port(scan, a.pid, pid) && pids.contains(&a.pid) {
            path.push(a.pid);
            top = path.len() - 1;
            at = a.pid;
            continue;
        }
        let cwd = a.cwd.as_ref().map_or("".into(), |c| c.to_string_lossy());
        if !a.same_user
            || !(passes(a) || runner(a, root))
            || barrier(a, root)
            || !within(&cwd, folder)
            || scan.cut.contains(&a.pid)
            || !alone(a, Some(at), pids, scan, root)
        {
            break;
        }
        path.push(a.pid);
        at = a.pid;
        // a shell with several branches opened the helpers too
        if runner(a, root) || scan.mine.contains_key(&a.pid) || passes(a) && many(scan, a.pid) {
            top = path.len() - 1;
        }
    }
    path.truncate(top + 1);
    path.reverse();
    path
}

/// Asked before a stop, kept in `Scan.cut`: the runners above top that opened other things beside it, and all above them. Started again they would bring back what is stopped now, so a later chain() ends below them.
pub fn cuts(top: u32, pids: &[u32], scan: &Scan, root: Option<&Path>) -> Ids {
    let (mut found, mut at) = (vec![], top);
    while let Some(a) = up(scan, at).filter(|a| !barrier(a, root)) {
        if !found.is_empty()
            || ports(scan, a.pid).is_empty()
                && (passes(a) || runner(a, root))
                && many(scan, a.pid)
                && !alone(a, Some(at), pids, scan, root)
        {
            found.push(a.pid);
        }
        at = a.pid;
    }
    ids(scan, found)
}

/// HeldBy itself and programs of another user: never stopped, whatever they belong to.
pub(crate) fn foreign(p: &Proc) -> bool {
    p.pid == std::process::id() || !p.same_user
}

/// pids without the ones that stay anyway: such a member of a row is treated like a stranger.
fn stoppable(scan: &Scan, pids: &[u32]) -> Vec<u32> {
    let stops = |pid: &&u32| !scan.procs.get(pid).is_some_and(foreign);
    pids.iter().filter(stops).copied().collect()
}

fn family_pids(top: u32, pids: &[u32], scan: &Scan, root: Option<&Path>) -> Vec<u32> {
    let (root, pids) = (project(root), stoppable(scan, pids));
    let stays = |k: &Proc, a: &Proc| {
        let (member, inner) = (pids.contains(&k.pid), any_under(scan, &pids, k.pid));
        // a branch with a member of this row is entered, so that member is stopped
        foreign(k)
            || !member && !ports(scan, k.pid).is_empty()
            || !inner && holds(scan, k.pid)
            // not known and not of the project: not ours to stop
            || !member
                && root.is_some()
                && place(k, root) == Some(false)
                && !part(k, a, root)
                && !(passes(k) && inner)
            || !member && (extra(k) || barrier(k, root) && !same_name(k, a))
    };
    let (mut found, mut todo) = (vec![], vec![top]);
    todo.retain(|pid| scan.procs.get(pid).is_some_and(|p| !foreign(p)));
    while let Some(a) = todo.pop().and_then(|pid| scan.procs.get(&pid)) {
        found.push(a.pid);
        todo.extend(
            kids(scan, a.pid)
                .rev()
                .filter(|k| !stays(k, a))
                .map(|k| k.pid),
        );
    }
    found
}

/// Everything that is stopped with top, top first.
pub fn family(top: u32, pids: &[u32], scan: &Scan, root: Option<&Path>) -> Ids {
    ids(scan, family_pids(top, pids, scan, root))
}

/// k, a child of parent, only holds the port because it inherited the socket: still a job of its own.
pub fn heir(k: u32, parent: u32, pids: &[u32], scan: &Scan, root: Option<&Path>) -> bool {
    if !pids.contains(&k) || !same_port(scan, k, parent) {
        return false;
    }
    // systemfd, cargo watch: everything above only starts it, so this is the server
    let mut above = scan.procs.get(&parent).filter(|a| pids.contains(&a.pid));
    let mut only = true;
    while let Some(a) = above.filter(|_| only) {
        only = shell(a) || hits(&known(a, root), &[WRAPS]);
        above = scan.parent(a).filter(|a| pids.contains(&a.pid));
    }
    !only && !helper(k, scan, root) && !piece(k, parent, scan, root)
}

/// What goes down with top, or may: ports of others, and names of what has no port. Under a program of the project that is everything not known to be a part of it, under any other only what barrier protects.
/// pids = of this row, press = of every row stopped in one press
pub fn left(
    top: u32,
    pids: &[u32],
    press: &[u32],
    scan: &Scan,
    root: Option<&Path>,
) -> (Vec<u16>, Vec<String>) {
    let press = stoppable(scan, if press.is_empty() { pids } else { press });
    let (pids, press) = (&stoppable(scan, pids)[..], &press[..]);
    let Some(t) = scan.procs.get(&top) else {
        return Default::default();
    };
    let family = family_pids(top, pids, scan, root);
    let stops: HashSet<u32> = family.iter().copied().collect();
    let mut also = vec![];
    let exe = t.exe.as_ref().map_or("".into(), |e| e.to_string_lossy());
    let exe = if exe.is_empty() {
        told(t).cmd.first().map_or("", |c| c)
    } else {
        &exe
    };
    if t.app && hits(names(t), &[EDITORS]) && exe.to_lowercase().contains(" helper") {
        also.push("extensions".into());
    }
    let mine = passes(t)
        || runner(t, root)
        || place(t, root) != Some(false) && !(hits(names(t), &[TOOLS]) || memory(t) || t.app);
    for i in &family {
        let p = &scan.procs[i];
        if hits(&known(p, root), &[MULTI, KEEP]) {
            also.extend(others(p, None, press, scan, root).1);
        }
        for k in kids(scan, *i) {
            let cmd = mine || barrier(k, root);
            let (holds, member) = (holds(scan, k.pid), any_under(scan, pids, k.pid));
            if !member && holds {
                also.extend(stranger(k, *i, scan, root, cmd));
            } else if !member && cmd && !helper(k.pid, scan, root) && !piece(k.pid, *i, scan, root)
            {
                also.extend(labels(k.pid, scan, root));
            }
            if mine && heir(k.pid, *i, pids, scan, root) {
                also.extend(labels(k.pid, scan, root));
            }
            if mine && !stops.contains(&k.pid) && holds {
                also.extend(below(k.pid, press, scan, root));
            }
        }
    }
    let rest = scan
        .holders(top)
        .filter(|i| !stops.contains(i) && !press.contains(i));
    let found: BTreeSet<u16> = rest.flat_map(|i| ports(scan, i)).copied().collect();
    (found.into_iter().collect(), unique(also))
}

/// The parent of the top of a chain, also when it cannot be stopped.
pub fn above(top: u32, scan: &Scan, root: Option<&Path>) -> Above {
    let a = up(scan, top);
    Above {
        parent: a.map(|a| (a.pid, a.started)),
        name: a.map_or(String::new(), |a| names(a)[0].clone()),
        stoppable: a.is_some_and(|a| {
            !shell(a)
                && !foreign(a)
                && !barrier(a, root)
                && ports(scan, a.pid).is_empty()
                && !many(scan, a.pid)
        }),
    }
}

/// For when the sh -c above top ended with the server, as that of concurrently does: who had opened it, the nearest first.
pub fn over(top: u32, scan: &Scan, root: Option<&Path>) -> Vec<Above> {
    let (mut found, mut a) = (vec![], up(scan, top));
    while let Some(shell) = a.filter(|a| runs(a) == Some("") && !many(scan, a.pid)) {
        a = up(scan, shell.pid).filter(|a| !barrier(a, root));
        found.extend(a.map(|_| above(shell.pid, scan, root)));
    }
    found
}

/// The names that make it a runner.
fn runs_as<'a>(a: &'a Proc, root: Option<&Path>) -> Vec<&'a str> {
    let names = names(a).iter().map(String::as_str);
    names
        .filter(|n| RUNNERS.contains(n) && runner(a, root))
        .collect()
}

/// The words before the name of the script. A flag after it belongs to the script.
fn first<'a>(words: &'a [String], run: &[&str]) -> &'a [String] {
    let mut seen = false;
    // a script can be called run too
    let own = |x: &String| {
        x.starts_with('-') || run.contains(&&**x) && !std::mem::replace(&mut seen, true)
    };
    let name = words.iter().map(own).position(|own| !own);
    &words[..name.unwrap_or(words.len())]
}

/// Does a close the rest when one of them ends? A shell with & ends with its last command and leaves the rest running (seen on a Mac), a trap closes it.
pub fn closes(a: &Proc, scan: &Scan, root: Option<&Path>) -> bool {
    let as_ = runs_as(a, root);
    if runs(a) == Some("") {
        let letter = |c: char| c.is_alphanumeric() || c == '_';
        let mut cmd = told(a).cmd.iter();
        return cmd.any(|x| x.split(|c| !letter(c)).any(|word| word == "trap"));
    }
    let words = &program(a).words;
    // what follows is for the script
    let own = words.split(|x| x == "--").next().unwrap_or_default();
    if as_.contains(&"turbo") {
        let flags = own.iter();
        let mut flags = flags.filter(|x| x.split('=').next() == Some("--continue"));
        return flags.clone().next().is_none() || flags.any(|x| x == "--continue=never");
    }
    if as_.contains(&"concurrently") {
        return words.iter().any(|x| {
            let Some(flag) = x.strip_prefix('-').map(str::to_ascii_lowercase) else {
                return false;
            };
            let mut letters = flag.chars().take_while(char::is_ascii_lowercase);
            letters.any(|c| c == 'k')
                || flag.starts_with("-killothers")
                || flag.starts_with("-kill-others")
        });
    }
    if hits(&as_, &[&["npm-run-all", "npm-run-all2", "run-p"]]) {
        let flag = |letter: char, long: &str| {
            own.iter().any(|x| {
                let short = x.strip_prefix('-').unwrap_or_default();
                let mut letters = short.chars().take_while(char::is_ascii_lowercase);
                x == long || letters.any(|c| c == letter)
            })
        };
        return !flag('c', "--continue-on-error") || flag('r', "--race");
    }
    if as_.contains(&"mise") {
        let flags = first(own, &["run", "r"]);
        return !hits(flags, &[&["-c", "--continue-on-error"]]);
    }
    if as_.contains(&"pnpm") {
        let flags = first(own, &["run"]);
        if hits(flags, &[&["--no-bail"]]) && !hits(flags, &[&["--bail"]]) {
            return false;
        }
    }
    passes(a)
        || !as_.is_empty()
        || overmind(a)
        || names(a).iter().any(|n| n == "firebase")
        || made(a.pid, scan, root)
}

/// nx run-many leaves the others running (17, 20 and 24, also with --nxBail). Commands that it runs itself can be of one task, which closes them all.
fn apart(a: &Proc, branch: u32, scan: &Scan) -> bool {
    let named = |p: &Proc, name: &str| names(p).iter().any(|n| n == name);
    let task = scan.procs.get(&branch);
    named(a, "nx")
        && words(a).first() == Some(&"run-many")
        && task.is_some_and(|p| named(p, "run-executor"))
}

/// What may close other things above, and everything that goes down. Ends at the first one that does not.
/// Known runners, a script (a file for a shell, or a command with trap) or a tool of the project that opened several things, and firebase emulators:exec.
pub fn shared(top: u32, pids: &[u32], scan: &Scan, root: Option<&Path>) -> Option<Shared> {
    let (mut at, mut by) = (top, String::new());
    let (mut found, mut also) = (BTreeSet::new(), vec![]);
    while let Some(a) = up(scan, at) {
        let as_ = runs_as(a, root);
        let fire = names(a).iter().any(|n| n == "firebase");
        // docker compose up is two processes
        if barrier(a, root) && !fire && !hits(names(a), &[CLI]) && !overmind(a) {
            break;
        }
        let (more, work) = others(a, Some(at), pids, scan, root);
        let own = ports(scan, a.pid);
        let many = made(a.pid, scan, root)
            && !runner(a, root)
            && (!work.is_empty() || more.iter().any(|port| !own.contains(port)));
        if !own.is_empty()
            && !pids.contains(&a.pid)
            && !hits(&as_, &[PACK, MULTI, ENDS])
            && !fire
            && !many
        {
            break;
        }
        let beside = kids(scan, a.pid).filter(|k| k.pid != at);
        let docker: Vec<String> = beside.flat_map(|k| open(k.pid, pids, scan)).collect();
        if !more.is_empty() || !work.is_empty() || !docker.is_empty() {
            if !apart(a, at, scan) && closes(a, scan, root) {
                if by.is_empty() {
                    by = match script_file(a) {
                        Some(file) => file.rsplit(SEPS).next().unwrap_or_default().into(),
                        None if overmind(a) => "overmind".into(),
                        None => as_.first().map_or(names(a)[0].clone(), |n| n.to_string()),
                    };
                }
                found.extend(more);
                also.extend(work);
                also.extend(docker);
            } else if runs(a) != Some("") {
                break; // it stays, with everything above it
            }
        }
        at = a.pid;
    }
    (!by.is_empty()).then(|| Shared {
        by,
        ports: found.into_iter().collect(),
        also: unique(also),
    })
}

/// Every container command that is still open under x, only the outer one of the two of `docker compose up`. What hangs below a member of pids is for its own `containers()`.
fn open(x: u32, pids: &[u32], scan: &Scan) -> Vec<String> {
    let (mut found, mut todo) = (vec![], vec![x]);
    while let Some(p) = todo.pop().and_then(|pid| scan.procs.get(&pid)) {
        match opens(p) {
            _ if pids.contains(&p.pid) => {}
            Some((name, _)) => found.push(name.into()),
            None => todo.extend(scan.kids(p.pid).iter().rev()),
        }
    }
    found
}

/// A container command that is still open under top.
pub fn containers(top: u32, scan: &Scan) -> Option<String> {
    under(scan, top).find_map(|p| Some(opens(p)?.0.into()))
}

/// The container command that this is and its word, when it holds containers open: `docker` and `run`.
pub fn opens(p: &Proc) -> Option<(&str, &str)> {
    const STAYS: &[&str] = &["up", "run", "start", "watch"];
    const ENDS: &[&str] = &[
        "exec", "logs", "ps", "build", "pull", "push", "stop", "down", "attach", "cp",
    ];
    let name = names(p).iter().find(|n| CLI.contains(&n.as_str()))?;
    let mut words = program(p).words.iter();
    let word = words.find(|w| hits(&[w], &[STAYS, ENDS]))?;
    hits(&[word], &[STAYS]).then_some((name, word))
}

/// Is the program that holds the port of the project? None = nobody can say.
pub fn ours(pid: u32, chain: &[u32], scan: &Scan, root: &Path) -> Option<bool> {
    let p = scan.procs.get(&pid)?;
    let root = Some(root);
    let builder = |a: &Proc| hits(names(a), &[BUILDERS]);
    if hits(&known(p, root), &[RUNNERS]) || runner(p, root) || scan.parent(p).is_some_and(builder) {
        return Some(true);
    }
    let mut chain = chain.iter().filter_map(|i| scan.procs.get(i));
    place(p, root).or_else(|| chain.any(fetched).then_some(false))
}

/// A job that keeps its work in memory runs this one, directly or through processes of its own.
pub fn remembers(pid: u32, scan: &Scan, root: Option<&Path>) -> bool {
    let mut above = up(scan, pid);
    while let Some(a) = above.filter(|a| !shell(a) && !runner(a, root)) {
        if memory(a) && !own(a, root) {
            return true;
        }
        above = scan.parent(a);
    }
    false
}

/// A known tool, or a program that keeps its work in memory, and not the project's own code.
pub fn tool(p: &Proc, root: Option<&Path>) -> bool {
    !own(p, root) && (hits(names(p), &[TOOLS]) || memory(p))
}

/// (of the project, a dev server). The order before this is Docker, WSL, tools, system.
pub fn judge(pid: u32, pids: &[u32], scan: &Scan, root: Option<&Path>) -> (bool, bool) {
    let (Some(p), Some(folder)) = (scan.procs.get(&pid), project(root)) else {
        return (false, false);
    };
    let chain = chain(pid, pids, scan, root);
    let other = hits(names(p), &[CLI, EDITORS, BROWSERS, TERMINALS]) && !own(p, root);
    if tool(p, root)
        || other
        || remembers(pid, scan, root)
        || p.app && place(p, root) != Some(true)
        || ours(pid, &chain, scan, folder) == Some(false)
    {
        return (false, false);
    }
    // npm start says nothing about worker.js
    let work = place(p, root) != Some(false) && job(&[subject(p, root)]);
    let serves = |i: &u32| {
        let a = &scan.procs[i];
        serves(a, root) && !(work && hits(&known(a, root), &[SAYS]))
    };
    let mine = scan.mine.get(&chain[0]) == Some(&true);
    (true, !database(p) && (mine || chain.iter().any(serves)))
}

fn signal_pids(raw: &Raw, scan: &Scan, root: Option<&Path>) -> Vec<u32> {
    // the holder stays, so nothing around it is stopped either
    if foreign(&raw.proc) {
        return vec![];
    }
    let pid = raw.proc.pid;
    let chain = chain(pid, &raw.pids, scan, root);
    let Some(top) = scan.procs.get(&chain[0]) else {
        return vec![];
    };
    if judge(pid, &raw.pids, scan, root).1 {
        return family_pids(top.pid, &raw.pids, scan, root);
    }
    let folder = project(root).or(raw.proc.cwd.as_deref());
    let watches = serving(top) == Some(true) || reload(top, folder);
    let mut found = if hits(names(top), &[SERVERS]) || watches {
        chain
    } else {
        vec![pid]
    };
    found.retain(|pid| scan.procs.get(pid).is_some_and(|p| !foreign(p)));
    found
}

/// Who is asked to stop, top first: a dev server with its family, a watcher with what it runs even without a project, any other program alone.
pub fn signals(raw: &Raw, scan: &Scan, root: Option<&Path>) -> Ids {
    ids(scan, signal_pids(raw, scan, root))
}

/// Of signals, what may be forced after 3 seconds. A job that had to be named is asked only, and gets its time to finish.
pub fn forced(raw: &Raw, scan: &Scan, root: Option<&Path>) -> Ids {
    let (pid, pids) = (raw.proc.pid, &raw.pids);
    if foreign(&raw.proc) || !judge(pid, pids, scan, root).1 {
        return vec![];
    }
    let top = chain(pid, pids, scan, root)[0];
    let family: HashSet<u32> = family_pids(top, pids, scan, root).into_iter().collect();
    let goes = |k: &Proc, i: u32| {
        family.contains(&k.pid)
            && !heir(k.pid, i, pids, scan, root)
            && (any_under(scan, pids, k.pid)
                || helper(k.pid, scan, root)
                || piece(k.pid, i, scan, root))
    };
    if !family.contains(&top) {
        return vec![];
    }
    ids(scan, walk(top, scan, goes))
}

/// top and all below it, but no branch that `goes` says no to.
fn walk(top: u32, scan: &Scan, goes: impl Fn(&Proc, u32) -> bool) -> Vec<u32> {
    let (mut found, mut todo) = (vec![], vec![top]);
    while let Some(i) = todo.pop() {
        found.push(i);
        todo.extend(kids(scan, i).rev().filter(|k| goes(k, i)).map(|k| k.pid));
    }
    found
}

/// The way from top down to the first program below what only starts one: the last one is what the command is for.
pub fn target(top: u32, scan: &Scan, root: Option<&Path>) -> Vec<u32> {
    let mut way = vec![top];
    let mut at = scan.procs.get(&top);
    while let Some(p) = at {
        if !shell(p)
            && !hits(&known(p, root), &[WRAPS, FRONTS, &["nest"]])
            && !(reload(p, root) && runner(p, root))
        {
            break;
        }
        let mut work = kids(scan, p.pid).filter(|k| !extra(k) && !helper(k.pid, scan, root));
        at = work.next().filter(|_| work.next().is_none());
        way.extend(at.map(|k| k.pid));
    }
    way
}

/// Of what start opened and that does not hold its port yet: (who is asked, who may be forced after 3 seconds when it was a dev server). No port tells which one is the server, so the end of target() is.
/// whole = top is the command itself, not something that outlived it
pub fn unopened(top: u32, scan: &Scan, root: Option<&Path>, whole: bool) -> (Ids, Ids) {
    let safe = |i: u32| scan.procs.get(&i).is_none_or(|p| barrier(p, root));
    // a database that the server had opened
    if !scan.procs.contains_key(&top) || !whole && safe(top) {
        return Default::default();
    }
    let mut way = if whole {
        target(top, scan, root)
    } else {
        vec![top]
    };
    let main = way[way.len() - 1];
    let holders = scan.holders(top).filter(|i| !safe(*i));
    let row: Vec<u32> = way.iter().copied().chain(holders).collect();
    let mut family = family_pids(top, &row, scan, root);
    if safe(main) {
        family.retain(|i| *i == main || !scan.is_under(*i, main));
    }
    let work = |i: u32| {
        let p = &scan.procs[&i];
        let known = known(p, root);
        let named = i == main && !hits(&known, &[MULTI]);
        let word = words(p).into_iter().next().filter(|_| named);
        let file = base(&script_file(p).map_or_else(|| subject(p, root), String::from));
        let says =
            hits(&known, &[PACK]) && !fetched(p) || hits(names(p), &[&["make", "gmake", "just"]]);
        let script = script(p).filter(|_| says);
        let words: Vec<&str> = [Some(file.as_str()), word].into_iter().flatten().collect();
        hits(names(p), &[WORK])
            || hits(&words, &[WORK])
            || hits(names(p), &[ONLY]) && serving(p) == Some(false)
            || job(&words)
            || job(&Vec::from_iter(script))
    };
    // what comes before the server, and all it runs, is asked only
    let first = (0..way.len()).find(|n| {
        let mut after = way[n + 1..].iter();
        work(way[*n]) && !after.any(|j| serves(&scan.procs[j], root))
    });
    let first = first.map(|n| {
        let pid = way[n];
        way.truncate(n);
        pid
    });
    let sure = |i: u32| {
        helper(i, scan, root)
            || serves(&scan.procs[&i], root)
            || whole && way.contains(&i) && !safe(i)
    };
    let stops: HashSet<u32> = family.iter().copied().collect();
    let goes = |k: &Proc, i: u32| {
        stops.contains(&k.pid)
            && Some(k.pid) != first
            && !safe(k.pid)
            && (sure(k.pid) || piece(k.pid, i, scan, root))
    };
    let force = if stops.contains(&top) && Some(top) != first && !safe(top) && sure(top) {
        walk(top, scan, goes)
    } else {
        vec![]
    };
    (ids(scan, family), ids(scan, force))
}

/// (the command that brings everything back, the helpers under the runners above top), where top is the first one that gets a signal. What becomes of them is seen afterwards, never guessed.
pub fn beside(top: u32, scan: &Scan, root: Option<&Path>) -> (Option<u32>, Vec<Pair>) {
    // tsup, not the esbuild it opened
    let outer = |branch: u32| {
        let (mut found, mut todo) = (vec![], vec![branch]);
        while let Some(p) = todo.pop().and_then(|i| scan.procs.get(&i)) {
            if hits(&known(p, root), &[HELPERS]) {
                found.push(p);
            } else {
                todo.extend(scan.kids(p.pid).iter().rev());
            }
        }
        found
    };
    let (mut by, mut pairs, mut at) = (None, vec![], top);
    while let Some(a) = up(scan, at) {
        // what an unknown program opened is its own business
        if barrier(a, root) || !(commander(a, root) || runner(a, root) || made(a.pid, scan, root)) {
            break;
        }
        let before = pairs.len();
        for k in kids(scan, a.pid).filter(|k| k.pid != at && helper(k.pid, scan, root)) {
            pairs.extend(outer(k.pid).into_iter().map(|h| Pair {
                runner: (a.pid, a.started),
                helper: (h.pid, h.started),
                name: names(h)[0].clone(),
            }));
        }
        let passes = passes(a) || hits(&known(a, root), &[PACK]);
        if pairs.len() > before || by.is_some() && passes && !many(scan, a.pid) {
            by = Some(a.pid);
        }
        at = a.pid;
    }
    (by, pairs)
}

/// 2 seconds after a stop, for the pairs of beside(): (helpers that went down too, what still runs with nothing left to help). back = the part of the chain that start brings back, with its helpers.
pub fn after(
    now: &Scan,
    pairs: &[Pair],
    root: Option<&Path>,
    back: &[u32],
) -> (Vec<String>, Vec<String>) {
    // the pid may belong to another process by now
    let still = |(pid, started): (u32, u64)| now.procs.get(&pid).filter(|p| p.started == started);
    let (mut lost, mut rest) = (vec![], vec![]);
    for pair in pairs {
        let runner = still(pair.runner);
        let Some(helper) = still(pair.helper) else {
            if !back.contains(&pair.runner.0) {
                lost.push(pair.name.clone());
            }
            continue;
        };
        if runner.is_some_and(|a| !alone(a, None, &[], now, root)) {
            continue;
        }
        if let Some(a) = runner.filter(|a| !shell(a) && !hits(&known(a, root), &[PACK])) {
            rest.push(names(a)[0].clone());
        }
        rest.push(names(helper)[0].clone());
    }
    (unique(lost), unique(rest))
}

/// What start may bring back, the whole chain first: (part of the chain, helpers that must be gone by then). A helper that still runs keeps its runner, and must not get a second one. The last one waits for nobody.
pub fn again(raw: &Raw, scan: &Scan, root: Option<&Path>) -> Vec<(Vec<u32>, Vec<u32>)> {
    let chain = chain(raw.proc.pid, &raw.pids, scan, root);
    let family = family_pids(chain[0], &raw.pids, scan, root);
    let stopped = signal_pids(raw, scan, root);
    let mut gone: HashSet<u32> = chain.iter().copied().collect();
    gone.extend(stopped.first().map_or(&[][..], |top| scan.under(*top)));
    let mut ways = vec![];
    for (n, top) in chain.iter().enumerate() {
        let waits = |i: &&u32| scan.is_under(**i, *top) && !gone.contains(i);
        let wait: Vec<u32> = family.iter().filter(waits).copied().collect();
        let last = wait.is_empty();
        ways.push((chain[n..].to_vec(), wait));
        if last {
            break;
        }
    }
    ways
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::collections::BTreeMap;
    use std::io::BufRead;
    use std::sync::atomic::{AtomicU32, Ordering};
    use tempfile::TempDir;

    /// Added to every pid of an example, so that none of them is the pid of this test.
    const UP: u32 = 1 << 30;

    /// Not the random name of `tempdir`: its dot, or a word in it, can have a meaning in the rules.
    fn folder() -> TempDir {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let (test, n) = (std::process::id(), MADE.fetch_add(1, Ordering::Relaxed));
        let name = format!("heldby-{test}-{n}");
        let mut folder = tempfile::Builder::new();
        folder.prefix(&name).rand_bytes(0).tempdir().unwrap()
    }

    /// `/r` of the examples is a folder on this disk, with the files that the model has.
    fn on_disk(text: &str, r: &str) -> String {
        let (mut out, mut rest) = (String::new(), text);
        while let Some(at) = rest.find("/r") {
            let (before, after) = (&rest[..at], &rest[at + 2..]);
            let starts = before.is_empty()
                || before.ends_with([' ', '"', '\'', ':', ';', '=', '(']) && !drive(before);
            let ends = after.is_empty() || after.starts_with(['/', ' ', '"', '\'', ':', ';']);
            out += before;
            out += if starts && ends { r } else { "/r" };
            rest = after;
        }
        out + rest
    }

    fn proc(v: &Value, r: &str) -> Proc {
        let text = |key: &str| Some(on_disk(v[key].as_str()?, r)).filter(|t| !t.is_empty());
        Proc {
            pid: pid(&v["i"]),
            parent: v["p"].as_u64().map(|p| p as u32 + UP),
            started: 1,
            name: String::new(),
            exe: text("x").map(PathBuf::from),
            cmd: strings(&v["c"])
                .iter()
                .map(|a| on_disk(a, r).into())
                .collect(),
            whole: v["w"].is_null(),
            cwd: if v["d"].is_null() {
                Some(r.into())
            } else {
                text("d").map(PathBuf::from)
            },
            env: vec![],
            mem: 0,
            same_user: true,
            session: None,
            boxed: false,
            app: !v["a"].is_null(),
            memo: Memo::default(),
        }
    }

    fn tree(procs: Vec<Proc>, ports: &[(u32, &[u16])]) -> Scan {
        Scan {
            raws: vec![],
            procs: procs.into_iter().map(|p| (p.pid, p)).collect(),
            ports: ports
                .iter()
                .map(|(pid, ports)| (*pid, ports.to_vec()))
                .collect(),
            taken: BTreeSet::new(),
            names: HashMap::new(),
            cut: HashSet::new(),
            mine: HashMap::new(),
            tree: Default::default(),
        }
    }

    fn scan(v: &Value, r: &str) -> Scan {
        let procs = v["ps"].as_array().unwrap();
        let mut scan = tree(procs.iter().map(|p| proc(p, r)).collect(), &[]);
        for p in procs.iter().filter(|p| !p["o"].is_null()) {
            let ports = p["o"].as_array().unwrap();
            let ports = ports
                .iter()
                .map(|port| port.as_u64().unwrap() as u16)
                .collect();
            scan.ports.insert(pid(&p["i"]), ports);
        }
        scan.cut = pids(&v["cut"]).into_iter().collect();
        let mine = v["mine"].as_array().into_iter().flatten();
        scan.mine = mine.map(|m| (pid(&m[0]), m[1] == true)).collect();
        scan
    }

    fn pid(v: &Value) -> u32 {
        v.as_u64().unwrap() as u32 + UP
    }

    fn pids(v: &Value) -> Vec<u32> {
        v.as_array().into_iter().flatten().map(pid).collect()
    }

    fn strings(v: &Value) -> Vec<String> {
        let all = v.as_array().unwrap().iter();
        all.map(|x| x.as_str().unwrap().to_string()).collect()
    }

    fn down(pids: &[u32]) -> Vec<u32> {
        pids.iter().map(|pid| pid - UP).collect()
    }

    fn first(ids: &[(u32, u64)]) -> Vec<u32> {
        ids.iter().map(|(pid, _)| pid - UP).collect()
    }

    fn sorted<T: Ord>(names: impl IntoIterator<Item = T>) -> Vec<T> {
        names
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// What the Rust rule says to a question that was put to the model.
    fn answer(name: &str, args: &[Value], line: &Value, trees: &[Scan], r: &str) -> Value {
        let text = |i: usize| args[i].as_str().unwrap();
        let n = |i: usize| pid(&args[i]);
        let row = |i: usize| pids(&args[i]);
        let folder = |i: usize| args.get(i)?.as_str().map(|f| PathBuf::from(on_disk(f, r)));
        let s = &trees[args[0]["tree"].as_u64().unwrap_or(0) as usize..];
        let one = |i: usize| proc(&args[i]["proc"], r);
        let raw = |pid: u32, pids: Vec<u32>| Raw {
            proc: s[0].procs[&pid].clone(),
            pids,
            ports: vec![],
        };
        // raws and join take the whole scan
        let rows = |of: &dyn Fn(Scan) -> Scan| {
            let fresh = scan(
                &line["trees"][args[0]["tree"].as_u64().unwrap() as usize],
                r,
            );
            let done = of(fresh);
            for row in &done.raws {
                let held = row
                    .pids
                    .iter()
                    .flat_map(|p| ports(&done, *p).iter().copied());
                assert_eq!((row.proc.pid, &row.ports), (row.pids[0], &sorted(held)));
            }
            json!(done.raws.iter().map(|r| down(&r.pids)).collect::<Vec<_>>())
        };
        if s.is_empty() || args[0]["tree"].is_null() {
            let (p, root) = (|| one(0), folder(1));
            let root = root.as_deref();
            return match name {
                "names" => json!(names(&p())),
                "words" => json!(words(&p())),
                "known" => json!(sorted(known(&p(), root))),
                "program" => {
                    let p = p();
                    let g = program(&p);
                    let file = match &g.file {
                        At::File(f) => json!(f),
                        At::Outside => json!("outside"),
                        At::Unknown => Value::Null,
                    };
                    json!([g.names, file, g.words, g.flags])
                }
                "place" => json!(place(&p(), root)),
                "own" => json!(own(&p(), root)),
                "runs" => json!(runs(&p())),
                "passes" => json!(passes(&p())),
                "fetched" => json!(fetched(&p())),
                "database" => json!(database(&p())),
                "memory" => json!(memory(&p())),
                "machine" => json!(machine(&p(), root)),
                "serving" => json!(serving(&p())),
                "runner" => json!(runner(&p(), root)),
                "serves" => json!(serves(&p(), root)),
                "barrier" => json!(barrier(&p(), root)),
                "extra" => json!(extra(&p())),
                "given" => json!(given(&p())),
                "subject" => json!(subject(&p(), root)),
                "script" => json!(script(&p()).into_iter().collect::<Vec<_>>()),
                "part" => json!(part(&p(), &one(1), folder(2).as_deref())),
                "within" => json!(within(text(0), Path::new(text(1)))),
                "base" => json!(base(text(0))),
                "called" => json!(called(text(0))),
                "full" => json!(full(
                    &p().cwd.unwrap_or_default().to_string_lossy(),
                    text(1)
                )),
                _ => panic!("nothing asks {name} yet"),
            };
        }
        let s0 = &s[0];
        let (r2, r3) = (folder(2), folder(3));
        let (r2, r3) = (r2.as_deref(), r3.as_deref());
        match name {
            "raws" => rows(&raws),
            "join" => rows(&|mut fresh| {
                let rows = args[1].as_array().unwrap().iter().map(pids).collect();
                fresh = with_rows(fresh, rows);
                join(fresh)
            }),
            "chain" => json!(down(&chain(n(1), &row(2), s0, r3))),
            "family" => json!(first(&family(n(1), &row(2), s0, r3))),
            "cuts" => json!(first(&cuts(n(1), &row(2), s0, r3))),
            "judge" => {
                let (project, dev) = judge(n(1), &row(2), s0, r3);
                json!([if project { "Project" } else { "App" }, dev])
            }
            "signals" => json!(first(&signals(&raw(n(1), row(2)), s0, r3))),
            "forced" => json!(first(&forced(&raw(n(1), row(2)), s0, r3))),
            "again" => {
                let ways = again(&raw(n(1), row(2)), s0, r3);
                json!(ways
                    .iter()
                    .map(|(a, b)| (down(a), down(b)))
                    .collect::<Vec<_>>())
            }
            "left" => {
                let press = args.get(4).map(pids).unwrap_or(row(2));
                json!(left(n(1), &row(2), &press, s0, r3))
            }
            "shared" => {
                let shared = shared(n(1), &row(2), s0, r3);
                json!(shared.map(|s| (s.by, s.ports, s.also)))
            }
            "above" => {
                let above = above(n(1), s0, r2);
                json!(above.parent.map(|_| (above.name, above.stoppable)))
            }
            "over" => {
                let all = over(n(1), s0, r2).into_iter();
                json!(all.map(|a| (a.name, a.stoppable)).collect::<Vec<_>>())
            }
            "beside" => {
                let (by, pairs) = beside(n(1), s0, r2);
                for p in &pairs {
                    assert_eq!(p.name, names(&s0.procs[&p.helper.0])[0]);
                }
                let pairs = pairs.iter().map(|p| (p.runner.0 - UP, p.helper.0 - UP));
                json!([by.map(|by| by - UP), pairs.collect::<Vec<_>>()])
            }
            "after" => {
                let was = &trees[args[1]["tree"].as_u64().unwrap() as usize];
                let pairs = args[2].as_array().unwrap().iter().map(|p| Pair {
                    runner: (pid(&p[0]), 1),
                    helper: (pid(&p[1]), 1),
                    name: names(&was.procs[&pid(&p[1])])[0].clone(),
                });
                let back = args.get(4).map(pids).unwrap_or_default();
                json!(after(s0, &pairs.collect::<Vec<_>>(), r3, &back))
            }
            "unopened" => {
                let whole = args.get(3).is_none_or(|w| *w == true);
                let (ask, force) = unopened(n(1), s0, r2, whole);
                json!([first(&ask), first(&force)])
            }
            "target" => json!(down(&target(n(1), s0, r2))),
            "containers" => json!(containers(n(1), s0)),
            "forwarder" => json!(forwarder(&s0.procs[&n(1)], s0, r2)),
            "helper" => json!(helper(n(1), s0, r2)),
            "labels" => json!(labels(n(1), s0, r2)),
            "remembers" => json!(remembers(n(1), s0, r2)),
            "made" => json!(made(pid(&args[1]["proc"]["i"]), s0, r2)),
            "closes" => json!(closes(&s0.procs[&pid(&args[1]["proc"]["i"])], s0, r2)),
            "piece" => json!(piece(n(1), n(2), s0, r3)),
            "heir" => json!(heir(n(1), n(2), &row(3), s0, folder(4).as_deref())),
            "ours" => json!(ours(n(1), &row(2), s0, r3.unwrap())),
            _ => panic!("nothing asks {name} yet"),
        }
    }

    /// Asks everything the model was asked: (examples, questions, names of the examples with another answer).
    fn compare(file: impl BufRead) -> (usize, usize, Vec<String>) {
        let mut disks: HashMap<String, TempDir> = HashMap::new();
        let (mut files, mut lines, mut calls, mut wrong) = (String::new(), 0, 0, vec![]);
        for line in file.lines() {
            let line = line.unwrap();
            let line = line.trim_end_matches(',');
            if line.len() < 2 {
                continue;
            }
            let line: Value = serde_json::from_str(line).unwrap();
            if !line["lists"].is_null() {
                continue;
            }
            if let Some(all) = line["files"].as_array() {
                files = json!(all).to_string();
                disks.entry(files.clone()).or_insert_with(|| {
                    let disk = folder();
                    for file in strings(&line["files"]) {
                        let file = disk.path().join(&file[1..]);
                        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                        std::fs::write(file, "").unwrap();
                    }
                    disk
                });
            }
            let disk = disks.entry(files.clone()).or_insert_with(folder);
            let r = disk.path().join("r");
            let r = r.to_str().unwrap();
            let trees = line["trees"].as_array().unwrap();
            let trees: Vec<Scan> = trees.iter().map(|t| scan(t, r)).collect();
            lines += 1;
            for call in line["calls"].as_array().unwrap() {
                calls += 1;
                let name = call[0].as_str().unwrap();
                let got = answer(name, call[1].as_array().unwrap(), &line, &trees, r);
                let (got, want) = (in_model(got, r), &call[2]);
                if got != *want {
                    wrong.push(format!(
                        "{}\n   {name} {}\n   got  {got}\n   want {want}",
                        line["name"], call[1]
                    ));
                }
            }
        }
        (lines, calls, wrong)
    }

    /// The other way round from `on_disk`, for an answer.
    fn in_model(answer: Value, r: &str) -> Value {
        match answer {
            Value::String(text) => {
                let up = &r[..r.len() - 2];
                let text = text.replace(r, "/r").replace(&r.to_lowercase(), "/r");
                let text = text.replace(&(up.to_string() + "/"), "/");
                json!(if text == up { "/" } else { &text }.replace(&r.replace('/', "\\"), "\\r"))
            }
            Value::Array(all) => all.into_iter().map(|v| in_model(v, r)).collect(),
            _ => answer,
        }
    }

    /// What turbo closes has a container open: nobody else names that one.
    #[test]
    fn a_container_of_a_neighbour_is_named() {
        let at = |i: u32, p: u32, cmd: &str| {
            let cmd: Vec<&str> = cmd.split(' ').collect();
            proc(&json!({ "i": i, "p": p, "c": cmd }), "/r")
        };
        let of = |runner: &str, docker: &[&str], pids: &[u32]| {
            let mut all = vec![
                at(1, 0, runner),
                at(2, 1, "node web.js"),
                at(3, 1, "node api.js"),
            ];
            let docker = docker.iter().zip(3..);
            all.extend(docker.map(|(cmd, up)| at(up + 1, up, cmd)));
            let s = tree(all, &[(UP + 2, &[3000]), (UP + 3, &[4000])]);
            let pids: Vec<u32> = pids.iter().map(|pid| pid + UP).collect();
            shared(UP + 2, &pids, &s, Some(Path::new("/r"))).map(|s| (s.ports, s.also))
        };
        let (none, docker) = (vec![], vec!["docker".to_string()]);
        let run = &["docker run redis:8"][..];
        assert_eq!(
            of("turbo dev", run, &[2]),
            Some((vec![4000], docker.clone()))
        );
        // one command that is two processes
        let up = &["docker compose up", "docker-compose compose up"];
        assert_eq!(of("turbo dev", up, &[2]), Some((vec![4000], docker)));
        // it only looks
        let logs = &["docker logs -f x"][..];
        assert_eq!(of("turbo dev", logs, &[2]), Some((vec![4000], none)));
        // api is stopped in the same press and speaks for its own, or nothing is closed
        assert_eq!(of("turbo dev", run, &[2, 3]), None);
        assert_eq!(of("turbo dev --continue", run, &[2]), None);
        // the only thing beside the server: a runner of one program does not name it as a command
        let vite = Proc {
            cwd: Some("/h".into()),
            ..at(1, 0, "node /r/node_modules/.bin/vite")
        };
        let all = vec![vite, at(2, 1, "node server.js"), at(3, 1, run[0])];
        let s = tree(all, &[(UP + 2, &[3000])]);
        let found = shared(UP + 2, &[UP + 2], &s, Some(Path::new("/r"))).unwrap();
        assert_eq!(
            (&*found.by, found.also),
            ("vite", vec!["docker".to_string()])
        );
    }

    /// Every example of the model that the rules were written with: tests/chain.json has what it was asked and what it said.
    #[test]
    fn every_example_of_the_model() {
        let file = include_str!("../tests/chain.json");
        let (examples, calls, wrong) = compare(file.as_bytes());
        assert_eq!((examples, calls), (788, 1057));
        assert!(
            wrong.is_empty(),
            "{} differ:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    #[test]
    fn every_list_of_the_model() {
        let line = include_str!("../tests/chain.json").lines().nth(1).unwrap();
        let line: Value = serde_json::from_str(line.trim_end_matches(',')).unwrap();
        let mut ours: BTreeMap<String, Value> = BTreeMap::new();
        macro_rules! add {
            ($($name:ident)*) => {
                $(ours.insert(stringify!($name).into(), json!(sorted($name.iter()))));*
            };
        }
        add!(SHELLS LANGS SERVERS PACK SAYS MULTI RUNNERS FETCH BUILDERS HELPERS LOGS PASSERS WRAPS
            GO_WORDS SCRIPTS ONLY ONLY_RUNS PICK FRONTS ENDS CLI KEEP TOOLS MEMORY JAVA_MEMORY DATABASES
            DB_WORDS JOBS JOB_STEMS WORK MACHINES TERMINALS EDITORS BROWSERS FORWARDERS VALUE TS_VALUE
            DEBUG_VALUE);
        let words = |list: &[(&str, &[&str])]| -> Value {
            let all = list
                .iter()
                .map(|(name, words)| (name.to_string(), json!(sorted(words.iter()))));
            Value::Object(all.collect())
        };
        ours.insert("SUBS".into(), words(SUBS));
        ours.insert("EXE_VALUE".into(), words(EXE_VALUE));
        let backs = BACKS.iter().map(|(name, by)| (name.to_string(), json!(by)));
        ours.insert("BACKS".into(), Value::Object(backs.collect()));
        let model = line["lists"].as_object().unwrap();
        for (name, words) in model {
            assert_eq!(ours.get(name), Some(words), "{name}");
        }
        assert_eq!(model.len(), ours.len());
    }

    /// HELDBY_CASES = a file like tests/chain.json, made from random trees.
    #[test]
    #[ignore = "needs a file from the model"]
    fn the_same_as_the_model() {
        // CI runs the ignored tests too, and has no such file
        let Ok(file) = std::env::var("HELDBY_CASES") else {
            return;
        };
        let file = std::fs::File::open(file).unwrap();
        let (cases, calls, wrong) = compare(std::io::BufReader::new(file));
        println!("{cases} cases, {calls} questions, {} differ", wrong.len());
        assert!(
            wrong.is_empty(),
            "{}",
            wrong[..wrong.len().min(20)].join("\n")
        );
    }

    fn p(pid: u32, parent: u32, cmd: &str) -> Proc {
        let cmd: Vec<&str> = cmd.split_whitespace().collect();
        proc(&json!({ "i": pid, "p": parent, "c": cmd }), "/r")
    }

    /// One row with these pids, the first one on top.
    fn row(scan: &Scan, all: &[u32]) -> Raw {
        let pids: Vec<u32> = all.iter().map(|pid| pid + UP).collect();
        Raw {
            proc: scan.procs[&pids[0]].clone(),
            pids,
            ports: vec![],
        }
    }

    fn r() -> Option<&'static Path> {
        Some(Path::new("/r"))
    }

    #[test]
    fn a_reused_pid_is_no_parent() {
        // 1 was started after 2, so it only has the pid of the parent that 2 once had
        for (started, chained) in [(1, true), (5, false)] {
            let mut top = p(1, 0, "concurrently -k a b");
            let (mut web, mut api) = (p(2, 1, "node web.js"), p(3, 1, "node api.js"));
            (top.started, web.started, api.started) = (started, 3, 9);
            let s = tree(vec![top, web, api], &[(UP + 2, &[3000]), (UP + 3, &[4000])]);
            let me = UP + 2;
            assert_eq!(down(&chain(me, &[me], &s, r())), [2]);
            assert_eq!(shared(me, &[me], &s, r()).is_some(), chained);
            assert_eq!(above(me, &s, r()).parent.is_some(), chained);

            let mut npm = p(1, 0, "npm run dev");
            let (mut web, mut tsc) = (
                p(2, 1, "node web.js"),
                p(3, 2, "node node_modules/.bin/tsc"),
            );
            (npm.started, web.started, tsc.started) = (started, 3, started);
            let s = tree(vec![npm, web, tsc], &[(me, &[3000])]);
            let want: (&[u32], &[u32]) = if chained {
                (&[1, 2], &[2])
            } else {
                (&[2], &[2, 3])
            };
            assert_eq!(down(&chain(me, &[me], &s, r())), want.0);
            assert_eq!(first(&family(me, &[me], &s, r())), want.1);
        }
    }

    #[test]
    fn climbs_to_nobody_else() {
        let tree = |parent: u32, mine: bool| {
            let mut npm = p(1, 0, "npm run dev");
            (npm.pid, npm.same_user) = (parent, mine);
            let mut web = p(2, 0, "node web.js");
            web.parent = Some(parent);
            tree(vec![npm, web], &[(UP + 2, &[3000])])
        };
        let me = UP + 2;
        assert_eq!(chain(me, &[me], &tree(UP + 1, true), r()).len(), 2);
        assert_eq!(chain(me, &[me], &tree(UP + 1, false), r()), [me]);
        assert_eq!(chain(me, &[me], &tree(std::process::id(), true), r()), [me]);
    }

    #[test]
    fn heldby_is_never_in_a_family() {
        // `npm run tauri dev` of HeldBy itself
        let mut me = p(3, 2, "/r/target/debug/heldby");
        me.pid = std::process::id();
        let s = tree(
            vec![p(1, 0, "npm run dev"), p(2, 1, "node web.js"), me],
            &[(UP + 2, &[3000])],
        );
        assert!(barrier(&s.procs[&std::process::id()], r()));
        assert_eq!(first(&signals(&row(&s, &[2]), &s, r())), [1, 2]);
    }

    #[test]
    fn what_is_not_ours_gets_no_signal() {
        let me = UP + 2;
        let heldby = std::process::id();
        for pid in [UP + 3, heldby] {
            // the name of its parent does not make it stoppable, nor does the port it inherited
            for (cmd, held, stays) in [
                ("node web.js", &[][..], (vec![], vec![])),
                ("node train.js", &[], (vec![], vec!["train".to_string()])),
                (
                    "node web.js",
                    &[3000],
                    (vec![3000], vec!["below".to_string()]),
                ),
            ] {
                let mut kid = p(3, 2, cmd);
                (kid.pid, kid.same_user) = (pid, pid == heldby);
                let mut below = p(4, 0, "node below.js");
                below.parent = Some(pid);
                let all = vec![p(1, 0, "npm run dev"), p(2, 1, "node web.js"), kid, below];
                let s = tree(all, &[(me, &[3000]), (pid, held)]);
                let pids = if held.is_empty() {
                    vec![me]
                } else {
                    vec![me, pid]
                };
                let raw = Raw {
                    proc: s.procs[&me].clone(),
                    pids: pids.clone(),
                    ports: vec![],
                };
                assert_eq!(first(&signals(&raw, &s, r())), [1, 2]);
                assert_eq!(first(&forced(&raw, &s, r())), [1, 2]);
                assert_eq!(first(&family(UP + 1, &pids, &s, r())), [1, 2]);
                let left = left(UP + 1, &pids, &pids, &s, r());
                assert_eq!(left, stays, "{cmd} {held:?}");
                // its own row
                let raw = Raw {
                    proc: s.procs[&pid].clone(),
                    pids: vec![pid],
                    ports: vec![],
                };
                assert!(signals(&raw, &s, r()).is_empty() && forced(&raw, &s, r()).is_empty());
                assert!(family(pid, &[pid], &s, r()).is_empty());
                assert!(!above(UP + 4, &s, r()).stoppable);
            }
        }
    }

    #[test]
    fn a_row_of_someone_else_gets_no_signal() {
        // npm of this user runs a server of another user, with a worker of this user on the same socket
        for pid in [UP + 2, std::process::id()] {
            let mut web = p(2, 1, "node server.js");
            (web.pid, web.same_user) = (pid, pid != UP + 2);
            let mut worker = p(3, 0, "node server.js");
            worker.parent = Some(pid);
            let all = vec![p(1, 0, "npm run dev"), web, worker];
            let s = raws(tree(all, &[(pid, &[3000]), (UP + 3, &[3000])]));
            let row = s.raws.iter().find(|r| r.pids[0] == pid).unwrap();
            assert!(signals(row, &s, r()).is_empty() && forced(row, &s, r()).is_empty());
        }
    }

    #[test]
    fn an_app_is_spared_but_not_electron_of_the_project() {
        let mut app = p(
            3,
            1,
            "/System/Applications/TextEdit.app/Contents/MacOS/TextEdit",
        );
        app.app = true;
        let s = tree(
            vec![p(1, 0, "npm run dev"), p(2, 1, "node web.js"), app],
            &[(UP + 2, &[3000])],
        );
        assert_eq!(first(&family(UP + 1, &[UP + 2], &s, r())), [1, 2]);

        let electron = "/r/node_modules/electron/dist/Electron.app/Contents/MacOS/Electron";
        let mut app = p(3, 2, electron);
        app.app = true;
        let s = tree(
            vec![p(1, 0, "npm run dev"), p(2, 1, "node web.js"), app],
            &[(UP + 2, &[3000])],
        );
        assert_eq!(first(&signals(&row(&s, &[2]), &s, r())), [1, 2, 3]);
    }

    #[cfg(unix)]
    #[test]
    fn a_project_behind_a_symlink() {
        let disk = folder();
        let real = disk.path().canonicalize().unwrap().join("real");
        let link = disk.path().join("link");
        std::fs::create_dir_all(real.join("node_modules/x")).unwrap();
        for file in ["server.js", "node_modules/x/server.js"] {
            std::fs::write(real.join(file), "").unwrap();
        }
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let server = |cwd: &Path, file: &str| {
            let mut p = p(1, 0, &format!("node {file}"));
            p.cwd = Some(cwd.into());
            p
        };
        for (cwd, root) in [
            (&real, &link),
            (&link, &real),
            (&link, &link),
            (&real, &real),
        ] {
            assert!(within(&cwd.to_string_lossy(), root));
            let root = Some(root.as_path());
            let own_file = server(cwd, "server.js");
            assert_eq!(place(&own_file, root), Some(true));
            assert!(own(&own_file, root) && serves(&own_file, root));
            // what is cut off is the path that was compared, so node_modules is still seen
            let package = server(cwd, "node_modules/x/server.js");
            assert_eq!(place(&package, root), Some(true));
            assert!(!own(&package, root) && !serves(&package, root));
            assert_eq!(place(&server(cwd, "../other/server.js"), root), Some(false));
        }
        // the folder is gone, the program still runs
        std::fs::remove_dir_all(&real).unwrap();
        assert_eq!(place(&server(&real, "server.js"), Some(&real)), Some(true));
        assert_eq!(place(&server(&link, "server.js"), Some(&real)), Some(false));
    }

    #[test]
    fn a_folder_is_not_a_script() {
        let disk = folder();
        let of = |name: &str| {
            let mut p = p(1, 0, &format!("node {name}"));
            p.cwd = Some(disk.path().into());
            p
        };
        std::fs::create_dir(disk.path().join("server")).unwrap();
        std::fs::write(disk.path().join("dev"), "").unwrap();
        assert!(!serves(&of("server"), Some(disk.path())));
        assert!(serves(&of("dev"), Some(disk.path())));
        // nothing is looked up in the folder of HeldBy when the folder is not known
        let mut lost = of("Cargo.toml");
        lost.cwd = None;
        assert!(program(&lost).file == At::File("Cargo.toml".into()));
        let mut lost = p(1, 0, "node src");
        lost.cwd = None;
        assert!(program(&lost).file == At::Unknown);
    }

    #[test]
    fn a_root_with_a_slash_at_the_end() {
        let vite = |cwd: &str| {
            let cmd = ["node", "node_modules\\vite\\server.js"];
            proc(&json!({ "i": 1, "c": cmd, "d": cwd }), "/r")
        };
        for root in ["C:\\r", "C:\\r\\", "c:/R/"] {
            let vite = vite("C:\\r\\");
            assert_eq!(place(&vite, Some(Path::new(root))), Some(true));
            assert!(!own(&vite, Some(Path::new(root))), "{root}");
        }
    }

    /// Asks everything there is to ask.
    fn ask_all(s: &Scan, pids: &[u32]) {
        for root in [r(), None] {
            for &pid in pids {
                let raw = |pids: &[u32]| {
                    let proc = s.procs.get(&pid)?.clone();
                    let (pids, ports) = (pids.to_vec(), vec![]);
                    Some(Raw { proc, pids, ports })
                };
                for row in [&[pid][..], &[], &[7]] {
                    let _ = (chain(pid, row, s, root), judge(pid, row, s, root));
                    let _ = (family(pid, row, s, root), left(pid, row, row, s, root));
                    let _ = (shared(pid, row, s, root), cuts(pid, row, s, root));
                    if let Some(raw) = raw(row) {
                        let _ = (
                            signals(&raw, s, root),
                            forced(&raw, s, root),
                            again(&raw, s, root),
                        );
                    }
                }
                let _ = (
                    labels(pid, s, root),
                    helper(pid, s, root),
                    target(pid, s, root),
                );
                let _ = (unopened(pid, s, root, true), unopened(pid, s, root, false));
                let _ = (
                    above(pid, s, root),
                    containers(pid, s),
                    remembers(pid, s, root),
                );
                let (_, pairs) = beside(pid, s, root);
                let _ = after(s, &pairs, root, &[]);
                let parent = pid.wrapping_sub(1);
                let _ = (
                    heir(pid, parent, pids, s, root),
                    piece(pid, parent, s, root),
                );
                let _ = (made(pid, s, root), ours(pid, &[pid], s, Path::new("/r")));
                if let Some(p) = s.procs.get(&pid) {
                    let _ = (forwarder(p, s, root), closes(p, s, root), part(p, p, root));
                }
            }
        }
    }

    #[test]
    fn a_process_that_makes_no_sense() {
        use std::ffi::OsString;
        #[cfg(unix)]
        let broken: OsString =
            std::os::unix::ffi::OsStringExt::from_vec(b"/r/\xff.\xe0\xb8".to_vec());
        #[cfg(windows)]
        let broken: OsString = std::os::windows::ffi::OsStringExt::from_wide(&[0xd800, 0x2e]);
        let words = [
            "",
            " ",
            "-",
            "--",
            ".",
            "..",
            "/",
            "\\",
            "@",
            ":",
            "=",
            "C:",
            "\\\\",
            "npm:",
            "-m",
            "-jar",
            "/c",
            "node_modules/",
            "node_modules/@",
            "@/x",
            "งาน.py",
            "ก",
            "/r/งาน ของฉัน/เว็บ.js",
            "é.bat",
            "x.ก",
            "İ",
        ];
        let words = words.map(OsString::from).into_iter().chain([broken]);
        let words: Vec<OsString> = words.collect();
        let mut cmds: Vec<Vec<OsString>> = vec![vec![]];
        for first in words
            .iter()
            .cloned()
            .chain(["node", "python", "java", "sh", "cmd", "pwsh"].map(OsString::from))
        {
            cmds.push(vec![first.clone()]);
            cmds.extend(words.iter().map(|w| vec![first.clone(), w.clone()]));
            cmds.extend(
                words
                    .iter()
                    .map(|w| vec![first.clone(), "-c".into(), w.clone(), w.clone()]),
            );
        }
        for cmd in cmds {
            for (whole, exe) in [(true, None), (false, Some("/x/งาน"))] {
                let mut one = p(1, 0, "x");
                (one.cmd, one.whole, one.exe) = (cmd.clone(), whole, exe.map(PathBuf::from));
                let mut two = one.clone();
                (two.pid, two.parent, two.cwd) = (UP + 2, Some(UP + 1), None);
                let s = tree(vec![one, two], &[(UP + 1, &[1]), (UP + 2, &[1, 2])]);
                ask_all(&s, &[UP + 1, UP + 2, 7]);
                assert!(!join(raws(s)).raws.is_empty());
            }
        }
    }

    #[test]
    fn a_strange_tree_comes_to_an_end() {
        // parents of each other, all of one second
        let s = |ports: bool| {
            let mut all: Vec<Proc> = (1..=9)
                .map(|i| p(i, i % 3 + (i - 1) / 3 * 3 + 1, "sh -c x"))
                .collect();
            all.push(p(10, 1, "node server.js"));
            all.push(p(11, 11, "node server.js"));
            let held: Vec<(u32, &[u16])> = (1..=11).map(|i| (UP + i, &[3000][..])).collect();
            tree(all, if ports { &held } else { &[] })
        };
        for ports in [true, false] {
            let s = s(ports);
            ask_all(&s, &(0..=12).map(|i| UP + i).collect::<Vec<_>>());
            assert_eq!(join(raws(s)).raws.len(), if ports { 10 } else { 0 });
        }
        // each one below the one before, and all below one
        for cmd in [
            "sh -c x",
            "node server.js",
            "node worker.js",
            "/x/node_modules/.bin/concurrently a",
        ] {
            for deep in [true, false] {
                let n = if deep { 200 } else { 500 };
                let all = (1..=n)
                    .map(|i| p(i, if deep { i - 1 } else { (i > 1) as u32 }, cmd))
                    .collect();
                let s = tree(all, &[(UP + n, &[3000]), (UP + 1, &[3000, 1])]);
                ask_all(&s, &[UP + 1, UP + n / 2, UP + n]);
                assert_eq!(s.under(UP + 1).len(), n as usize);
                assert_eq!(join(raws(s)).raws.len(), if deep { 2 } else { 1 });
            }
        }
    }
}
