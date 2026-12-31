//! The icon set of the app, and which of its icons a command or a container image is.

use crate::chain::{self, LANGS, MEMORY, SERVERS, TOOLS};
use crate::scan::Proc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

/// What a row shows: an icon of the set, the one the OS has for the app, or a letter.
#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(tag = "kind", content = "is")]
pub enum Face {
    Set(String),
    App,
    Letter(char),
}

#[derive(Serialize)]
pub struct Credit {
    pub title: String,
    pub license: String,
    pub source: String,
}

/// The slugs a command answers to, one of each sort.
#[derive(Default)]
pub struct Hit {
    pub framework: Option<String>,
    pub tool: Option<String>,
    pub runtime: Option<String>,
}

/// Names that are spelled another way in the set. "" = the icon of that name is of another maker.
#[rustfmt::skip]
const ALIAS: &[(&str, &str)] = &[
    ("amazonwebservices", "aws"), ("cassandra", "apachecassandra"), ("couchdb", "apachecouchdb"),
    ("mosquitto", "eclipsemosquitto"), ("sinatra", "rubysinatra"), ("sonarqube", "sonarqubeserver"),
    ("loki", "grafanaloki"), ("visualstudiocode", "vscode"), ("adobecreativecloud", "adobe"),
    ("vuedotjs", "vuejs"), ("windows", "microsoftwindows"), ("wslrelay", "microsoftwindows"),
    ("uvicorn", "python"), ("minikube", "kubernetes"), ("graalvm", "openjdk"), ("linode", "akamai"),
    ("claude-code", "claudecode"), ("gemini-cli", "geminicli"), ("node", "nodedotjs"),
    ("postgres", "postgresql"), ("mongo", "mongodb"), ("next", "nextdotjs"),
    ("next-server", "nextdotjs"), ("nuxi", "nuxt"), ("ng", "angular"), ("nest", "nestjs"),
    ("rails", "rubyonrails"), ("react-scripts", "createreactapp"), ("vue-cli-service", "vuejs"),
    ("mssql", "microsoftsqlserver"), ("claude", "claudecode"), ("gemini", "geminicli"),
    ("mysqld", "mysql"), ("mariadbd", "mariadb"), ("mongod", "mongodb"), ("redis-server", "redis"),
    ("valkey-server", "valkey"), ("sqlservr", "microsoftsqlserver"), ("kafka", "apachekafka"),
    ("nats-server", "natsdotio"), ("traefik", "traefikproxy"), ("httpd", "apache"),
    ("adb", "android"), ("cloudflared", "cloudflare"), ("tailscaled", "tailscale"),
    ("puma", ""),
];

/// The icons by their slug, read at the first use.
fn set() -> &'static BTreeMap<String, Value> {
    #[derive(Deserialize)]
    struct File {
        icons: Vec<Value>,
    }
    static SET: OnceLock<BTreeMap<String, Value>> = OnceLock::new();
    SET.get_or_init(|| {
        let file: File = serde_json::from_str(include_str!("../icon-set/icons.json"))
            .expect("icons.json is made by scripts/icons.mjs");
        let slug = |i: &Value| i["s"].as_str().unwrap_or_default().to_string();
        file.icons.into_iter().map(|i| (slug(&i), i)).collect()
    })
}

/// The slug of the icon of this name.
fn slug(name: &str) -> Option<String> {
    let slug = ALIAS.iter().find(|a| a.0 == name).map_or(name, |a| a.1);
    set().contains_key(slug).then(|| slug.into())
}

/// `{s,t,h,b,v}` of an icon: slug, title, colour, body of the svg and its view box.
pub fn get(slug: &str) -> Option<&'static Value> {
    set().get(slug)
}

/// Every icon that has a licence of its own or of its set.
pub fn credits() -> Vec<Credit> {
    let credit = |i: &Value| {
        Some(Credit {
            title: i["t"].as_str()?.into(),
            license: i["l"].as_str()?.into(),
            source: i["from"].as_str()?.into(),
        })
    };
    set().values().filter_map(credit).collect()
}

/// The last part of the name that has an icon: the server of mssql/server has none, mssql has.
pub fn image(image: &str) -> Option<String> {
    let image = image.split('@').next().unwrap_or_default().to_lowercase();
    let mut parts: Vec<&str> = image.split('/').collect();
    let host = |x: &str| x.contains(['.', ':']) || x == "localhost";
    if parts.len() > 1 && host(parts[0]) {
        parts.remove(0);
    }
    let tag = parts.pop()?.split(':').next()?;
    std::iter::once(tag)
        .chain(parts.into_iter().rev())
        .find_map(slug)
}

/// The icon for a program that holds its work in memory and is not a tool of its own.
fn held(name: &str) -> Option<String> {
    slug(match name {
        "irb" | "pry" => "ruby",
        "firebase" => "firebase",
        n if n.starts_with("ipykernel") || n.starts_with("jupyter") => "jupyter",
        _ => "python",
    })
}

pub fn command(p: &Proc, root: Option<&Path>) -> Hit {
    let (own, kind) = (chain::own(p, root), chain::kind(p));
    let lang = LANGS.contains(&kind);
    // of the project's own files, `known` keeps what a language runs by a telling name
    let names = chain::known(p, root);
    let framework = names
        .iter()
        .filter(|n| SERVERS.contains(n) && (lang || !own))
        // reflex of Python has the icon, not the file watcher of Go
        .filter(|n| **n != "reflex" || kind == "python")
        .find_map(|n| slug(n));
    let tool = names.iter().filter(|_| !own).find_map(|n| {
        if TOOLS.contains(n) {
            slug(n)
        } else {
            MEMORY.contains(n).then(|| held(n)).flatten()
        }
    });
    Hit {
        framework,
        tool,
        runtime: lang.then(|| slug(kind)).flatten(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proc(cmd: &[&str], exe: &str) -> Proc {
        Proc {
            pid: 1,
            parent: None,
            started: 1,
            name: String::new(),
            exe: (!exe.is_empty()).then(|| exe.into()),
            cmd: cmd.iter().map(Into::into).collect(),
            whole: true,
            cwd: None,
            env: vec![],
            mem: 0,
            same_user: true,
            session: None,
            boxed: false,
            app: false,
            memo: chain::Memo::default(),
        }
    }

    fn of(cmd: &[&str]) -> Hit {
        command(&proc(cmd, ""), None)
    }

    /// A title written over the command: only the first part is left.
    fn title(title: &str, exe: &str) -> Hit {
        let mut p = proc(&[title], exe);
        p.whole = false;
        command(&p, None)
    }

    #[test]
    fn an_image_is_known_by_its_name() {
        for (name, slug) in [
            ("postgres:17", "postgresql"),
            ("ghcr.io/x/postgres:17", "postgresql"),
            (
                "mcr.microsoft.com/mssql/server:2022-latest",
                "microsoftsqlserver",
            ),
            ("localhost:5000/postgres", "postgresql"),
            ("localhost/redis:7", "redis"),
            ("redis@sha256:0123abcd", "redis"),
            ("docker.io/library/nginx:1.27@sha256:0123abcd", "nginx"),
            ("grafana/loki:3", "grafanaloki"),
            ("MONGO:LATEST", "mongodb"),
        ] {
            assert_eq!(image(name).as_deref(), Some(slug), "{name}");
        }
    }

    #[test]
    fn an_unknown_image_has_no_icon() {
        for name in [
            "shop-api:dev",
            "",
            ":",
            "/",
            "@sha256:0123abcd",
            "sha256:0123abcd",
            "0123456789ab",
            // the host of a registry is not the program
            "redis.example.com/shop-api",
            // puma of the set is the maker of shoes
            "puma",
        ] {
            assert_eq!(image(name), None, "{name}");
        }
    }

    #[test]
    fn a_framework_is_found_in_the_command() {
        for (cmd, slug) in [
            (
                &["node", "/x/node_modules/.bin/next", "dev"][..],
                "nextdotjs",
            ),
            (&["node", "/x/node_modules/vite/bin/vite.js"], "vite"),
            (
                &["node", "/x/node_modules/@angular/cli/bin/ng.js"],
                "angular",
            ),
            (
                &[
                    r"C:\Program Files\nodejs\node.exe",
                    r"C:\shop\node_modules\.bin\\..\next\dist\bin\next",
                ],
                "nextdotjs",
            ),
            (&["python3", "-m", "uvicorn", "app:app"], "python"),
            (&["python", "/x/venv/bin/reflex", "run"], "reflex"),
        ] {
            assert_eq!(of(cmd).framework.as_deref(), Some(slug), "{cmd:?}");
        }
        // Next.js renames itself
        let next = title("next-server (v16.0.1)", "/usr/bin/node");
        assert_eq!(next.framework.as_deref(), Some("nextdotjs"));
        assert_eq!(next.runtime.as_deref(), Some("nodedotjs"));
        // no icon for these, or one of another maker
        assert_eq!(of(&["/usr/bin/puma"]).framework, None);
        assert_eq!(of(&["/usr/bin/reflex"]).framework, None);
        // not a server, though the set has it
        assert_eq!(of(&["node", "/x/react.js"]).framework, None);
    }

    #[test]
    fn a_tool_is_found_by_its_name() {
        let claude = command(
            &proc(&["claude"], "/h/.local/share/claude/versions/2.1.358"),
            None,
        );
        assert_eq!(claude.tool.as_deref(), Some("claudecode"));
        for (cmd, slug) in [
            (
                &["node", "/x/node_modules/@anthropic-ai/claude-code/cli.js"][..],
                "claudecode",
            ),
            (&["gemini"], "geminicli"),
            (&[r"C:\pg\bin\POSTGRES.EXE"], "postgresql"),
            (&["python", "-m", "ipykernel_launcher"], "jupyter"),
            (&["python", "-m", "torch.distributed.run"], "python"),
            (&["ruby", "/usr/bin/irb"], "ruby"),
        ] {
            assert_eq!(of(cmd).tool.as_deref(), Some(slug), "{cmd:?}");
        }
        let server = title("postgres: walwriter", "/usr/lib/postgresql/17/bin/postgres");
        assert_eq!(server.tool.as_deref(), Some("postgresql"));
        // the whole set has these, the list of tools has not; aider has no icon
        assert_eq!(of(&["/usr/bin/arc"]).tool, None);
        assert_eq!(of(&["/usr/bin/aider"]).tool, None);
    }

    #[test]
    fn a_runtime_is_the_language_that_runs() {
        for (cmd, slug) in [
            (&["python3", "-m", "http.server"][..], "python"),
            (&["dotnet", "run"], "dotnet"),
            (&[r"C:\node\Node.EXE", "server.js"], "nodedotjs"),
            (&["java", "-jar", "app.jar"], "java"),
        ] {
            assert_eq!(of(cmd).runtime.as_deref(), Some(slug), "{cmd:?}");
        }
        assert_eq!(of(&["/usr/bin/nginx"]).runtime, None);
    }

    #[test]
    fn the_project_is_not_guessed() {
        for (file, root) in [
            ("/code/arc/server", "/code/arc"),
            ("/code/ghost/target/debug/ghost", "/code/ghost"),
            // a program of the project may sound like a tool or a server
            ("/code/shop/target/debug/caddy", "/code/shop"),
            ("/code/shop/bin/hugo", "/code/shop"),
        ] {
            let hit = command(&proc(&[file], file), Some(Path::new(root)));
            assert_eq!((hit.tool, hit.framework), (None, None), "{file}");
        }
        let manage = command(
            &proc(&["ruby", "/code/shop/bin/rails", "s"], ""),
            Some(Path::new("/code/shop")),
        );
        assert_eq!(manage.framework.as_deref(), Some("rubyonrails"));
    }

    #[test]
    fn the_set_is_free_to_use() {
        assert_eq!(set().len(), 3841);
        let claude = get("claudecode").unwrap();
        assert!(["s", "t", "h", "b", "v"]
            .iter()
            .all(|k| !claude[k].is_null()));
        assert!(get("no such icon").is_none());
        let credits = credits();
        assert!(credits.iter().any(|c| c.source == "lobe"));
        for c in &credits {
            let bad = ["GPL", "SA"].iter().any(|x| c.license.contains(x));
            assert!(!bad, "{} {}", c.title, c.license);
        }
        // no icon slips past the check above by having its licence under another key
        assert!(set()
            .values()
            .all(|i| i["l"].is_string() || i["from"] == "si"));
    }
}
