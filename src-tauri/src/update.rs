//! Looks for a new version of HeldBy, and installs it when someone presses.

use crate::scan::{Fail, Yes};
use crate::{panel, WATCH};
use serde::Serialize;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Runtime};
use tauri_plugin_updater::{Error, Update, UpdaterBuilder, UpdaterExt};

/// Between two looks for a new version.
const HOUR: Duration = Duration::from_secs(3600);
/// How long the answer may take.
const ANSWER: Duration = Duration::from_secs(30);
/// How long a download may stand still.
const STILL: Duration = Duration::from_secs(30);

/// What both screens show of it.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Updates {
    /// This HeldBy can replace itself.
    pub able: bool,
    /// The version that can be installed, or nothing.
    pub ready: String,
    /// Someone put this version off.
    pub later: bool,
    pub busy: bool,
    /// Why it was not installed.
    pub fail: Option<Fail>,
}

static NOW: Mutex<Updates> = Mutex::new(Updates {
    able: false,
    ready: String::new(),
    later: false,
    busy: false,
    fail: None,
});

impl Updates {
    fn found(&mut self, version: Option<String>) {
        let ready = version.unwrap_or_default();
        if !self.busy && ready != self.ready {
            *self = Updates {
                able: self.able,
                ready,
                ..Updates::default()
            };
        }
    }

    fn put_off(&mut self) {
        if !self.busy {
            (self.later, self.fail) = (true, None);
        }
    }

    /// False when it is already on its way, as someone pressed in the other window too.
    fn start(&mut self) -> bool {
        let start = self.able && !self.busy;
        if start {
            (self.busy, self.fail) = (true, None);
        }
        start
    }

    /// A question is not a failure: only the window that pressed asks it.
    fn end(&mut self, result: &Result<(), Fail>) {
        self.busy = false;
        self.fail = result.clone().err().filter(|fail| fail.ask == Yes::No);
    }
}

pub fn now() -> Updates {
    NOW.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Changes it and tells both screens, under the lock, so that they hear it in order.
fn change<T>(app: &AppHandle, change: impl FnOnce(&mut Updates) -> T) -> T {
    let mut now = NOW.lock().unwrap_or_else(PoisonError::into_inner);
    let done = change(&mut now);
    let _ = app.emit("update", &*now);
    drop(now); // the menu waits for the main thread
    panel::name_update();
    done
}

/// Before the tray is made, which has an entry for it.
pub fn init(app: &AppHandle) {
    let able = builder(app).is_some() && installed();
    NOW.lock().unwrap_or_else(PoisonError::into_inner).able = able;
}

/// Looks at the start and every hour. Not in a page, as the system slows down a hidden one.
pub fn begin(app: AppHandle) {
    if !now().able {
        return;
    }
    std::thread::spawn(move || loop {
        // without a connection it just asks again the next time
        let _ = tauri::async_runtime::block_on(find(&app));
        std::thread::sleep(HOUR);
    });
}

pub async fn find(app: &AppHandle) -> Result<Option<String>, Fail> {
    if !now().able {
        return Ok(None);
    }
    let found = newer(builder(app)).await?.map(|update| update.version);
    change(app, |now| now.found(found.clone()));
    Ok(found)
}

pub fn later(app: &AppHandle) {
    change(app, Updates::put_off);
}

/// Installs the new version and starts it, or tells why not. `lost` is how many stopped programs someone agreed to lose.
pub async fn install(app: &AppHandle, lost: usize) -> Result<(), Fail> {
    if !change(app, Updates::start) {
        return Ok(());
    }
    let mut result = replace(app, lost).await;
    if let Err(fail) = &mut result {
        if fail.code == "broken" {
            fail.code = "update"; // that text is about a row
        }
    }
    change(app, |now| now.end(&result));
    result
}

async fn replace(app: &AppHandle, lost: usize) -> Result<(), Fail> {
    let agreed = move || agreed(lost, WATCH.get().map_or(0, |watch| watch.restartable()));
    crate::apart(agreed).await??;
    let handle = app.clone();
    let ask = builder(app).map(|ask| ask.on_before_exit(move || close(&handle)));
    let update = newer(ask).await?.ok_or_else(|| Fail::new("update", ""))?;
    let file = fetch(&update).await?;
    let app = app.clone();
    crate::apart(move || {
        if let Some(watch) = WATCH.get() {
            watch.finish(); // what is being stopped now is lost too
        }
        agreed()?;
        update.install(file).map_err(|e| {
            #[cfg(windows)]
            panel::back(&app);
            failed(e)
        })?;
        restart(&app);
        Ok(())
    })
    .await?
}

/// More can be stopped while it downloads.
fn agreed(lost: usize, now: usize) -> Result<(), Fail> {
    if now <= lost {
        return Ok(());
    }
    Err(Fail {
        ask: Yes::Warned,
        ..Fail::new("update", "")
    })
}

/// Windows ends HeldBy inside of `install`: what `run` does at the end is done here.
fn close(app: &AppHandle) {
    panel::vanish(app);
    if let Some(watch) = WATCH.get() {
        watch.finish();
        watch.quit();
    }
}

fn restart(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    if bundle().is_some_and(|it| reopen_when_closed(&it).is_ok()) {
        return panel::quit(app);
    }
    app.restart()
}

/// None without a key: nothing could be installed, so nobody is asked either.
fn builder<R: Runtime>(app: &AppHandle<R>) -> Option<UpdaterBuilder> {
    let config = app.config().plugins.0.get("updater")?;
    let key = config.get("pubkey")?.as_str()?;
    let ask = app.updater_builder().timeout(ANSWER);
    let ask = ask.configure_client(|client| client.connect_timeout(ANSWER).read_timeout(STILL));
    (!key.trim().is_empty()).then_some(ask)
}

async fn newer(ask: Option<UpdaterBuilder>) -> Result<Option<Update>, Fail> {
    let Some(ask) = ask else { return Ok(None) };
    ask.build().map_err(failed)?.check().await.map_err(failed)
}

/// The file, when it has our signature for that version.
async fn fetch(update: &Update) -> Result<Vec<u8>, Fail> {
    update.download(|_, _| {}, || {}).await.map_err(failed)
}

fn failed(e: Error) -> Fail {
    use std::io::ErrorKind::{PermissionDenied, ReadOnlyFilesystem};
    let code = match &e {
        Error::Reqwest(_) | Error::Network(_) => "update_net",
        Error::ReleaseNotFound
        | Error::Serialization(_)
        | Error::TargetNotFound(_)
        | Error::TargetsNotFound(_) => "update_look",
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => "update_key",
        Error::TempDirNotOnSameMountPoint => "update_place",
        Error::Io(e) if matches!(e.kind(), PermissionDenied | ReadOnlyFilesystem) => "update_place",
        Error::PreviousAppNotRestored(at) => return Fail::new("update_moved", at.display()),
        _ => "update",
    };
    eprintln!("update: {e}");
    Fail::new(code, e)
}

/// Not in development: there the updater would replace the folder of the build.
fn installed() -> bool {
    #[cfg(target_os = "macos")]
    return bundle().is_some();
    #[cfg(not(target_os = "macos"))]
    tauri::utils::platform::bundle_type().is_some()
}

/// The app that this runs from.
#[cfg(target_os = "macos")]
fn bundle() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?; // HeldBy.app/Contents/MacOS/heldby
    let app = exe.ancestors().nth(3)?;
    let is = app.extension().is_some_and(|e| e == "app");
    is.then(|| app.into())
}

/// `restart` opens the new version while this one still runs, so there would be two icons for a moment.
#[cfg(target_os = "macos")]
fn reopen_when_closed(app: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    let script = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.1; done; open "$1" || { sleep 1; open "$1"; }"#;
    let mut wait = std::process::Command::new("/bin/sh");
    wait.args(["-c", script, &std::process::id().to_string()]);
    wait.arg(app).process_group(0).spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::{BufRead, BufReader, Write};
    use std::sync::{atomic::AtomicUsize, atomic::Ordering::SeqCst, Arc};
    use tauri::test::{mock_builder, mock_context, noop_assets, MockRuntime};

    // A key that was thrown away. `GOOD` and `OLD` are by it, for the versions 0.2.0 and 0.1.5, `OTHER` is by another one.
    const KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEU5RkU1QTU3REVFRkJCQUQKUldTdHUrL2VWMXIrNlQ4N2loVXB5ZysxNmdPMW00NlJFTnJUV3dGbWFraDhDRlovakJQZUdqcUMK";
    const GOOD: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTdHUrL2VWMXIrNldJMHZCL0hDOFBteExNQW04a0I0VjZLczE2N1Jza0o3UVlpUG9YdFYwSno1U216cDRhU0ZvU2NsUG8vWGtVem1JMkVwdW5xQTFzQzIra2FmTDVhMGc4PQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4NzMwNzkyCWZpbGU6Z29vZC5iaW4JdmVyc2lvbjowLjIuMApwdTBxYnErcGxHY3piejdvamJqdit3T2tIbCthOUdXU0NQSksvbWNEWjFyUlZnS3ZvQmx4YjBEc2hnTEU5RTFidmRyeEVtTjB3dkxjdnFicW52RlNCdz09Cg==";
    const OLD: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTdHUrL2VWMXIrNldSTEI1QTJBWERURGl1R1FhL0ovY1ZQRFRYaENJMkIyaGFBOUZIOEJlTEJOdjNCODRnUmdqL0t3aWZ3dkN4bXlrN3ovN2dSSjdib3FPbjR4OFc4aEFnPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4NzMwNzkyCWZpbGU6b2xkLmJpbgl2ZXJzaW9uOjAuMS41CkxXVGJRT25yUGV2MXFWQVJiam5TK2ZPeG9aQ0tJT05yeWpNbmV2Q0JRTXFBbHg2U3huL3BEaXNvcDFyRHdOSHh5T3p2bFhIV0dFK2llelJDVUZ3NkFRPT0K";
    const OTHER: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRRmU5dlVpMlN5dUhrbEFhbWZ5a0tCSjNwTXZXYjU1VE1uRlF2blA5enRISnNhZkdhQm9SQWlZcXZNNHpPN0NiT24rQnFZYkRKTCtpeFZ4TWJ6SFZqQlNpMHZBQnpVMXdRPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4NzMwNzkyCWZpbGU6b3RoZXIuYmluCXZlcnNpb246MC4yLjAKY1hLYnRWK2R0aU5sNVZDZlo3cDFBenN4U2xuRTE2U2FzV0JLWXBEV2E1b25zZEtWcXV3U20yQjdPbFVBMkVkSFhqSysrWHZCTkVVV0c0Nml2T2VBQkE9PQo=";
    const FILE: &str = "a new HeldBy";

    /// A GitHub that offers this version, and how often it was asked.
    fn hub(version: &str, sign: &str, file: &'static str) -> (String, Arc<AtomicUsize>) {
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", door.local_addr().unwrap());
        let its = json!({ "url": format!("{url}/file"), "signature": sign });
        let arch = std::env::consts::ARCH;
        let platforms = json!({ format!("darwin-{arch}"): its, format!("linux-{arch}"): its, format!("windows-{arch}"): its });
        let list = json!({ "version": version, "platforms": platforms }).to_string();
        let asked = Arc::new(AtomicUsize::new(0));
        let count = asked.clone();
        std::thread::spawn(move || {
            for guest in door.incoming() {
                let mut guest = guest.unwrap();
                count.fetch_add(1, SeqCst);
                let mut lines = BufReader::new(&guest).lines().map_while(Result::ok);
                let ask = lines.next().unwrap_or_default();
                lines.by_ref().take_while(|line| !line.is_empty()).count();
                drop(lines);
                let (code, text) = match ask.split(' ').nth(1) {
                    Some("/latest.json") => (200, &*list),
                    Some("/file") => (200, file),
                    _ => (404, ""),
                };
                let head = format!(
                    "HTTP/1.1 {code} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    text.len()
                );
                let _ = guest.write_all((head + text).as_bytes());
            }
        });
        (url, asked)
    }

    /// Version 0.1.0 of an app with this key.
    fn app(key: &str, endpoint: &str) -> tauri::App<MockRuntime> {
        let mut context = mock_context(noop_assets());
        let config = json!({
            "pubkey": key,
            "endpoints": [endpoint],
            "requireSignedVersion": true,
            "dangerousInsecureTransportProtocol": true,
        });
        context
            .config_mut()
            .plugins
            .0
            .insert("updater".into(), config);
        let plugin = tauri_plugin_updater::Builder::new().build();
        mock_builder().plugin(plugin).build(context).unwrap()
    }

    fn wait<T>(of: impl std::future::Future<Output = T>) -> T {
        tauri::async_runtime::block_on(of)
    }

    fn look(key: &str, url: &str) -> Result<Option<Update>, Fail> {
        wait(newer(builder(app(key, url).handle())))
    }

    #[test]
    fn without_a_key_nobody_is_asked() {
        let (url, asked) = hub("9.9.9", GOOD, FILE);
        let url = format!("{url}/latest.json");
        for none in ["", " "] {
            assert!(look(none, &url).unwrap().is_none());
        }
        assert_eq!(asked.load(SeqCst), 0);
        assert!(look(KEY, &url).unwrap().is_some());
        assert_eq!(asked.load(SeqCst), 1);
    }

    /// What a try on this computer needs must not go out.
    #[test]
    fn it_asks_only_our_own_releases() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let mut config = config["plugins"]["updater"].clone();
        assert!(config["pubkey"].take().is_string());
        let ours = "https://github.com/vveyuux/heldby/releases/latest/download/latest.json";
        let want = json!({ "pubkey": null, "endpoints": [ours], "requireSignedVersion": true });
        assert_eq!(config, want);
    }

    #[test]
    fn only_a_later_version_is_new() {
        for (version, new) in [
            ("0.0.9", false),
            ("0.1.0", false),
            ("0.1.0-beta.1", false),
            ("0.1.1", true),
            ("v0.2.0", true),
            ("0.10.0", true),
            ("1.0.0-beta.1", true),
        ] {
            let (url, _) = hub(version, GOOD, FILE);
            let found = look(KEY, &format!("{url}/latest.json")).unwrap();
            let found = found.map(|update| update.version);
            let want = new.then(|| version.trim_start_matches('v').to_string());
            assert_eq!(found, want, "{version}");
        }
    }

    #[test]
    fn only_our_own_file_is_taken() {
        for (sign, file, want) in [
            (GOOD, FILE, Ok(FILE.into())),
            (OTHER, FILE, Err("update_key")),
            // ours, but not this file
            (GOOD, "another HeldBy", Err("update_key")),
            // ours, but an older one that says it is new
            (OLD, FILE, Err("update_key")),
            ("", FILE, Err("update_key")),
            ("not a signature", FILE, Err("update_key")),
        ] {
            let (url, _) = hub("0.2.0", sign, file);
            let update = look(KEY, &format!("{url}/latest.json")).unwrap().unwrap();
            let got = wait(fetch(&update)).map_err(|fail| fail.code);
            assert_eq!(got, want, "{sign} {file}");
        }
    }

    #[test]
    fn why_it_did_not_work() {
        let (url, _) = hub("0.2.0", GOOD, FILE);
        let code = |url: &str| look(KEY, url).err().unwrap().code;
        assert_eq!(code(&format!("{url}/nothing")), "update_look");
        assert_eq!(code("http://127.0.0.1:1/latest.json"), "update_net");
        let io = |kind: std::io::ErrorKind| Error::Io(kind.into());
        for (e, code) in [
            (Error::Network("404".into()), "update_net"),
            (Error::TargetsNotFound(vec![]), "update_look"),
            (Error::TempDirNotOnSameMountPoint, "update_place"),
            (io(std::io::ErrorKind::ReadOnlyFilesystem), "update_place"),
            (io(std::io::ErrorKind::PermissionDenied), "update_place"),
            (io(std::io::ErrorKind::StorageFull), "update"),
            (Error::PackageInstallFailed, "update"),
        ] {
            assert_eq!(failed(e).code, code);
        }
        let moved = failed(Error::PreviousAppNotRestored("/old/HeldBy.app".into()));
        assert_eq!(
            (moved.code, &*moved.detail),
            ("update_moved", "/old/HeldBy.app")
        );
    }

    #[test]
    fn what_the_screens_are_told() {
        let mut now = Updates::default();
        assert!(!now.start(), "nothing can be installed without a key");
        now.able = true;
        now.found(Some("0.2.0".into()));
        now.put_off();
        // the same one an hour later
        now.found(Some("0.2.0".into()));
        assert!(now.later);
        now.found(Some("0.3.0".into()));
        assert_eq!((&*now.ready, now.later, now.able), ("0.3.0", false, true));

        assert!(now.start());
        assert!(!now.start(), "one press in each window is one update");
        now.found(None);
        now.put_off();
        assert_eq!((&*now.ready, now.later, now.busy), ("0.3.0", false, true));
        let broken = Err(Fail::new("update_net", ""));
        now.end(&broken);
        assert_eq!(
            (now.busy, now.fail.as_ref().unwrap().code),
            (false, "update_net")
        );
        // it can be pressed again, or put off
        assert!(now.start() && now.fail.is_none());
        now.end(&broken);
        now.put_off();
        assert!(now.later && now.fail.is_none());
        // it was taken back
        now.found(None);
        assert_eq!(
            now,
            Updates {
                able: true,
                ..Updates::default()
            }
        );
    }

    #[test]
    fn it_asks_before_more_is_lost_than_was_said() {
        for (lost, now) in [(0, 0), (2, 2), (2, 1)] {
            assert!(agreed(lost, now).is_ok());
        }
        let mut told = Updates {
            able: true,
            ..Updates::default()
        };
        for (lost, now) in [(0, 1), (2, 3)] {
            let asks = agreed(lost, now);
            assert_eq!(asks.as_ref().unwrap_err().ask, Yes::Warned);
            told.start();
            told.end(&asks);
            assert_eq!((told.busy, &told.fail), (false, &None));
        }
    }
}
