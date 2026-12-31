//! The icon set of the app, and which of its icons a command or a container image is.

use crate::chain::{self, LANGS, MEMORY, SERVERS, TOOLS};
use crate::scan::Proc;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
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
    /// Where an icon with a licence of its own is from, and its copyright lines.
    pub url: Option<String>,
    pub notice: Option<String>,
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
    ("cassandra", "apachecassandra"), ("couchdb", "apachecouchdb"),
    ("mosquitto", "eclipsemosquitto"), ("sinatra", "rubysinatra"), ("sonarqube", "sonarqubeserver"),
    ("loki", "grafanaloki"),
    ("vuedotjs", "vuejs"),
    ("uvicorn", "python"), ("minikube", "kubernetes"), ("graalvm", "openjdk"), ("linode", "akamai"),
    ("claude-code", "claudecode"), ("gemini-cli", "geminicli"), ("node", "nodedotjs"),
    ("postgres", "postgresql"), ("mongo", "mongodb"), ("next", "nextdotjs"),
    ("next-server", "nextdotjs"), ("nuxi", "nuxt"), ("ng", "angular"), ("nest", "nestjs"),
    ("rails", "rubyonrails"), ("react-scripts", "createreactapp"), ("vue-cli-service", "vuejs"),
    ("claude", "claudecode"), ("gemini", "geminicli"),
    ("mariadbd", "mariadb"), ("mongod", "mongodb"), ("redis-server", "redis"),
    ("valkey-server", "valkey"), ("kafka", "apachekafka"),
    ("nats-server", "natsdotio"), ("traefik", "traefikproxy"), ("httpd", "apache"),
    ("adb", "android"), ("cloudflared", "cloudflare"), ("tailscaled", "tailscale"),
    ("puma", ""),
    // Duke, not the coffee cup: docs/brands.md
    ("java", "openjdk"),
];

/// Proper names of programs whose icon is not in the set: docs/brands.md forbids the logo, not the name.
const TITLES: &[(&str, &str)] = &[("codex", "Codex"), ("mysqld", "MySQL")];

/// The text of each icon by its slug: slices of the embedded file, so the set costs no copy of it.
fn set() -> &'static BTreeMap<&'static str, &'static RawValue> {
    #[derive(Deserialize)]
    struct File<'a> {
        #[serde(borrow)]
        icons: Vec<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Slug<'a> {
        s: &'a str,
    }
    static SET: OnceLock<BTreeMap<&str, &RawValue>> = OnceLock::new();
    SET.get_or_init(|| {
        const MADE: &str = "icons.json is made by scripts/icons.mjs";
        let file: File<'static> =
            serde_json::from_str(include_str!("../icon-set/icons.json")).expect(MADE);
        let slug = |i: &'static RawValue| serde_json::from_str::<Slug>(i.get()).expect(MADE).s;
        file.icons.into_iter().map(|i| (slug(i), i)).collect()
    })
}

/// The slug of the icon of this name.
fn slug(name: &str) -> Option<String> {
    let slug = ALIAS.iter().find(|a| a.0 == name).map_or(name, |a| a.1);
    set().contains_key(slug).then(|| slug.into())
}

/// `{s,t,h,b,v}` of an icon: slug, title, colour, body of the svg and its view box.
pub fn get(slug: &str) -> Option<&'static RawValue> {
    set().get(slug).copied()
}

/// The name of an icon as its maker writes it.
pub fn title(slug: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Entry {
        t: String,
    }
    let entry: Entry = serde_json::from_str(get(slug)?.get()).ok()?;
    Some(entry.t)
}

/// The proper name of the tool that a command runs.
pub fn tool_name(p: &Proc, root: Option<&Path>) -> Option<String> {
    if let Some(slug) = command(p, root).tool {
        return title(&slug);
    }
    if chain::own(p, root) {
        return None;
    }
    let names = chain::known(p, root);
    let lost = |n: &&str| TITLES.iter().find(|t| t.0 == *n);
    names.iter().find_map(lost).map(|t| t.1.into())
}

/// Every icon that has a licence of its own or of its set. Simple Icons without a licence of their own are CC0 as a set and not listed here.
pub fn credits() -> Vec<Credit> {
    #[derive(Deserialize)]
    struct Entry {
        t: String,
        l: Option<String>,
        from: String,
        u: Option<String>,
        c: Option<String>,
    }
    let credit = |i: &&RawValue| {
        let entry: Entry = serde_json::from_str(i.get()).ok()?;
        Some(Credit {
            title: entry.t,
            license: entry.l?,
            source: entry.from,
            url: entry.u,
            notice: entry.c,
        })
    };
    set().values().filter_map(credit).collect()
}

/// The icon of the last part of the name: what is before it is its owner, not the program.
pub fn image(image: &str) -> Option<String> {
    let image = image.split('@').next().unwrap_or_default().to_lowercase();
    let mut parts: Vec<&str> = image.split('/').collect();
    let host = |x: &str| x.contains(['.', ':']) || x == "localhost";
    if parts.len() > 1 && host(parts[0]) {
        parts.remove(0);
    }
    let mut name = parts.pop()?.split(':').next()?;
    // a generic name says nothing: redis/server
    if name == "server" {
        name = parts.pop()?;
    }
    slug(name)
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
            // a desktop app may be called the same, such as Ray
            (!p.app && MEMORY.contains(n)).then(|| held(n)).flatten()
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
    use serde_json::Value;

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
            // a generic name: the part before it says what it is
            ("ghcr.io/x/redis/server:1", "redis"),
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
            // the owner of an image is not the program
            "ghcr.io/x/api-gateway",
            "ghcr.io/vercel/shop-api",
            "registry.example.com/linear/shop-api:1",
            "hashicorp/http-echo",
            // of an owner who does not allow the icon
            "mcr.microsoft.com/mssql/server:2022-latest",
            "mcr.microsoft.com/dotnet/aspnet:9.0",
            "mysql:8",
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
    fn an_app_is_not_a_tool_that_holds_work() {
        // the app Ray is not the ray of Python
        let exe = "/Applications/Ray.app/Contents/MacOS/Ray";
        let mut ray = proc(&[exe], exe);
        assert_eq!(command(&ray, None).tool.as_deref(), Some("python"));
        ray = proc(&[exe], exe);
        ray.app = true;
        assert_eq!(command(&ray, None).tool, None);
    }

    #[test]
    fn a_runtime_is_the_language_that_runs() {
        for (cmd, slug) in [
            (&["python3", "-m", "http.server"][..], "python"),
            (&[r"C:\node\Node.EXE", "server.js"], "nodedotjs"),
            // Duke, not the coffee cup of Oracle
            (&["java", "-jar", "app.jar"], "openjdk"),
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

    /// docs/brands.md. The names stay in TOOLS, which keeps HeldBy from stopping the wrong program.
    #[test]
    fn an_icon_its_owner_forbids_is_gone_and_the_name_stays() {
        for name in ["codex", "sqlservr", "mysqld"] {
            assert!(TOOLS.contains(&name), "{name}");
            assert_eq!(of(&[name]).tool, None, "{name}");
        }
        assert_eq!(of(&["dotnet", "run"]).runtime, None);
        #[rustfmt::skip]
        let gone = [
            "aws", "bedrock", "nova", "kiro", "dynamodb", "slack", "oracle", "mysql",
            "mysqlworkbench", "plsql", "sqldeveloper", "virtualbox", "java", "dotnet", "dotnetcore",
            "blazor", "nuget", "typescript", "azure", "azureai", "bing", "copilot",
            "azuredatafactory", "azuredevops", "azurelogicapps", "azuresqldatabase", "cosmosdb",
            "csharp", "entityframeworkcore", "hyperv", "microsoftentraid", "microsoftgraph",
            "microsoftsqlserver", "msbuild", "msdos", "playwright", "powershell",
            "visualbasic", "visualstudio", "vscode", "githubcodespaces", "microsoftwindows",
            "microsoftedge", "adobe", "adobefirefly", "behance", "aftereffects", "dreamweaver",
            "illustrator", "photoshop", "premierepro", "xd", "linkedin", "salesforce", "lwc",
            "heroku", "openai", "openaigym", "codex", "dalle", "sora",
            // the same marks, as a later set calls them
            "amazonwebservices",
        ];
        for slug in gone {
            assert!(get(slug).is_none(), "{slug}");
        }
        assert!(ALIAS.iter().all(|a| a.1.is_empty() || get(a.1).is_some()));
    }

    #[test]
    fn a_licence_of_its_own_comes_with_its_source_and_notice() {
        let credits = credits();
        let own: Vec<&Credit> = credits
            .iter()
            .filter(|c| c.source == "si" && c.license != "CC0-1.0")
            .collect();
        assert_eq!(own.len(), 115);
        assert!(own.iter().all(|c| c.url.is_some()));
        // the two whose terms ask for the notice itself; Setuptools has none at its source
        let silent: Vec<&str> = own
            .iter()
            .filter(|c| ["MIT", "BSD-3-Clause"].contains(&c.license.as_str()))
            .filter(|c| c.notice.is_none())
            .map(|c| c.title.as_str())
            .collect();
        assert_eq!(silent, ["Setuptools"]);
        let duke = own.iter().find(|c| c.title == "OpenJDK").unwrap();
        assert!(duke.notice.as_deref().unwrap().contains("Sun"));
    }

    #[test]
    fn the_set_is_free_to_use() {
        assert_eq!(set().len(), 3780);
        let icon = |raw: &RawValue| serde_json::from_str::<Value>(raw.get()).unwrap();
        let claude = icon(get("claudecode").unwrap());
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
            .map(|raw| icon(raw))
            .all(|i| i["l"].is_string() || i["from"] == "si"));
    }
}
