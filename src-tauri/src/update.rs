//! Looks for a new version of HeldBy, and installs it when someone presses.

use crate::scan::{Fail, Yes};
use crate::{docker, panel, WATCH};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tauri::utils::{config::BundleType, platform::bundle_type};
use tauri::{AppHandle, Emitter, Runtime};
use tauri_plugin_updater::{Error, Update, UpdaterBuilder, UpdaterExt};

/// Between two looks for a new version.
const HOUR: Duration = Duration::from_secs(3600);
/// How long the answer may take.
const ANSWER: Duration = Duration::from_secs(30);
/// How long a download may stand still.
const STILL: Duration = Duration::from_secs(30);

/// Longer than any stop: the slowest is a container that Docker has to close.
const STOPS: Duration = Duration::from_secs(docker::ACT.as_secs() + 2 * docker::LOOK.as_secs());
/// How long the end waits for the file of an AppImage.
const WRITE: Duration = Duration::from_secs(5);

/// The AppImage was moved away, and the new one is not all there yet.
static WRITING: AtomicBool = AtomicBool::new(false);

/// What both screens show of it.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Updates {
    /// This HeldBy can replace itself.
    pub able: bool,
    /// The version that can be installed, or nothing.
    pub ready: String,
    /// The one that is in place already, and only has to be opened.
    pub installed: String,
    /// Someone put this version off.
    pub later: bool,
    pub busy: bool,
    /// Why it was not installed.
    pub fail: Option<Fail>,
    /// The new version was not opened, as more is stopped by now than someone agreed to lose.
    pub more: bool,
}

static NOW: Mutex<Updates> = Mutex::new(Updates {
    able: false,
    ready: String::new(),
    installed: String::new(),
    later: false,
    busy: false,
    fail: None,
    more: false,
});

impl Updates {
    fn found(&mut self, version: Option<String>) {
        let ready = version.unwrap_or_else(|| self.installed.clone());
        if !self.busy && ready != self.ready {
            *self = Updates {
                able: self.able,
                ready,
                installed: self.installed.clone(),
                ..Updates::default()
            };
        }
    }

    fn put_off(&mut self) {
        if !self.busy {
            (self.later, self.fail, self.more) = (true, None, false);
        }
    }

    /// False when it is already on its way, as someone pressed in the other window too.
    fn start(&mut self) -> bool {
        let start = self.able && !self.busy;
        if start {
            (self.busy, self.fail, self.more) = (true, None, false);
        }
        start
    }

    fn end(&mut self, result: &Result<(), Fail>) {
        self.busy = false;
        self.more = matches!(result, Err(fail) if fail.ask != Yes::No);
        self.fail = result.clone().err().filter(|_| !self.more);
        if matches!(&self.fail, Some(fail) if fail.code == "update_none") {
            self.ready.clear();
        }
    }
}

pub fn now() -> Updates {
    NOW.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Changes it and tells both screens, under the lock, so that they hear it in order.
fn change<R: Runtime, T>(app: &AppHandle<R>, change: impl FnOnce(&mut Updates) -> T) -> T {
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
    let found = newer(builder(app), now().installed)
        .await?
        .map(|update| update.version);
    change(app, |now| now.found(found.clone()));
    Ok(found)
}

pub fn later(app: &AppHandle) {
    change(app, Updates::put_off);
}

/// Installs the new version and starts it, or tells why not. `lost` is how many stopped programs someone agreed to lose.
pub async fn install(app: &AppHandle, lost: usize) -> Result<(), Fail> {
    let gone = Arc::new(AtomicBool::new(false));
    let (closing, close) = (gone.clone(), app.clone());
    let opening = app.clone();
    let close = move || {
        closing.store(true, Ordering::Relaxed);
        end(&close);
    };
    let result = carry_out(app, lost, close, move || restart(&opening)).await;
    if result.is_err() && gone.load(Ordering::Relaxed) {
        panel::back(app);
    }
    result
}

/// An update on its way. However it goes, also with a panic, both screens hear the result.
struct Busy<'a, R: Runtime> {
    app: &'a AppHandle<R>,
    result: Result<(), Fail>,
}

impl<R: Runtime> Drop for Busy<'_, R> {
    fn drop(&mut self) {
        // after a success HeldBy is about to end
        if let Some(watch) = WATCH.get().filter(|_| self.result.is_err()) {
            watch.reopen();
        }
        change(self.app, |now| now.end(&self.result));
    }
}

/// `close`: Windows ends HeldBy inside of the installation. `open`: the others go on, and start the new one.
async fn carry_out<R: Runtime>(
    app: &AppHandle<R>,
    lost: usize,
    close: impl Fn() + Send + Sync + 'static,
    open: impl FnOnce() + Send + 'static,
) -> Result<(), Fail> {
    if !change(app, Updates::start) {
        return Ok(());
    }
    let mut busy = Busy {
        app,
        result: Err(Fail::new("update", "")),
    };
    let result = replace(app, lost, close, open).await;
    // the text of `broken` is about a row
    busy.result = result.map_err(|fail| match fail.code {
        "broken" => Fail::new("update", ""),
        _ => fail,
    });
    busy.result.clone()
}

async fn replace<R: Runtime>(
    app: &AppHandle<R>,
    lost: usize,
    close: impl Fn() + Send + Sync + 'static,
    open: impl FnOnce() + Send + 'static,
) -> Result<(), Fail> {
    let stopped = || WATCH.get().map_or(0, |watch| watch.restartable());
    crate::apart(move || agreed(lost, stopped())).await??;
    let installed = now().installed;
    let ask = builder(app).map(|ask| ask.on_before_exit(close));
    let new = match offer(app, ask, &installed).await {
        // whatever keeps HeldBy from a later one, this one can be opened
        Err(_) if !installed.is_empty() => {
            change(app, |now| now.ready = installed);
            None
        }
        new => Some(new?),
    };
    let (here, app) = (here(app), app.clone());
    crate::apart(move || {
        let shut = || WATCH.get().is_none_or(|watch| watch.shut(STOPS));
        let install = || {
            let Some((update, file)) = new else {
                return in_place(here.as_deref());
            };
            let image = bundle_type() == Some(BundleType::AppImage);
            WRITING.fetch_or(image, Ordering::Relaxed);
            let done = update.install(file);
            WRITING.fetch_and(!image, Ordering::Relaxed);
            done.map_err(|e| refused(e, here.is_some_and(|it| it.exists())))?;
            change(&app, |now| now.installed = update.version.clone());
            Ok(())
        };
        let agreed = || agreed(lost, stopped());
        let settled = || WATCH.get().is_none_or(|watch| watch.settled(STOPS));
        swap(shut, agreed, panel::leaving, install, settled, open)
    })
    .await?
}

/// The new version and its file, when there is a later one than `installed`.
async fn offer<R: Runtime>(
    app: &AppHandle<R>,
    ask: Option<UpdaterBuilder>,
    installed: &str,
) -> Result<(Update, Vec<u8>), Fail> {
    let update = newer(ask, installed.into()).await?;
    let update = update.ok_or_else(|| Fail::new("update_none", ""))?;
    // it can be a later one than the screens have
    change(app, |now| now.ready = update.version.clone());
    let file = fetch(&update).await?;
    Ok((update, file))
}

/// Nothing that is being stopped is cut off, and what it adds to the stopped rows is counted. When someone quits meanwhile, that goes first: HeldBy stays closed.
fn swap(
    shut: impl FnOnce() -> bool,
    agreed: impl Fn() -> Result<(), Fail>,
    leaving: impl Fn() -> bool,
    install: impl FnOnce() -> Result<(), Fail>,
    settled: impl FnOnce() -> bool,
    open: impl FnOnce(),
) -> Result<(), Fail> {
    if !shut() {
        return Err(Fail::new("update_wait", ""));
    }
    agreed()?;
    if leaving() {
        return Ok(());
    }
    install()?;
    // a start can have failed meanwhile: what is left of it is closed first, and then its row is stopped again
    settled();
    agreed()?;
    if !leaving() {
        open();
    }
    Ok(())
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

/// What `run` does at the end, where HeldBy ends without it. Nobody can stop anything since `shut`, but HeldBy itself closes what is left of a failed start.
fn end(app: &AppHandle) {
    panel::vanish(app);
    if let Some(watch) = WATCH.get() {
        watch.settled(STOPS);
        watch.quit();
    }
    // the installer would open HeldBy again after someone quit
    while panel::leaving() {
        std::thread::park();
    }
}

/// For the end of HeldBy: waits while there is no whole AppImage.
pub fn hold() {
    let end = Instant::now() + WRITE;
    while WRITING.load(Ordering::Relaxed) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(20));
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

/// A later version than this one, and than the one that was `installed` since.
async fn newer(ask: Option<UpdaterBuilder>, installed: String) -> Result<Option<Update>, Fail> {
    let Some(ask) = ask else { return Ok(None) };
    let ask = ask.version_comparator(move |current, new| {
        let installed = installed.parse().unwrap_or(current);
        new.version > installed
    });
    ask.build().map_err(failed)?.check().await.map_err(failed)
}

/// The file, when it has our signature for that version.
async fn fetch(update: &Update) -> Result<Vec<u8>, Fail> {
    update.download(|_, _| {}, || {}).await.map_err(failed)
}

fn failed(e: Error) -> Fail {
    use std::io::ErrorKind::{PermissionDenied, ReadOnlyFilesystem};
    let code = match &e {
        // `Network` is an answer too: that GitHub does not give the file now
        Error::Reqwest(_) => "update_net",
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
        Error::Io(e) if e.kind() == ReadOnlyFilesystem => "update_place",
        // also when the person said no to the system
        Error::Io(e) if e.kind() == PermissionDenied => "update_denied",
        Error::PreviousAppNotRestored(at) => return Fail::new("update_moved", at.display()),
        _ => "update",
    };
    Fail::new(code, e)
}

/// Why the installation failed. `there`: HeldBy is still where it was opened.
fn refused(e: Error, there: bool) -> Fail {
    match &e {
        Error::Io(why) if why.kind() == std::io::ErrorKind::NotFound && !there => {
            Fail::new("update_gone", "")
        }
        _ => failed(e),
    }
}

/// Before HeldBy closes only to open what is installed: someone can have moved the app since.
fn in_place(here: Option<&Path>) -> Result<(), Fail> {
    if here.is_some_and(|here| !here.exists()) {
        return Err(Fail::new("update_gone", ""));
    }
    Ok(())
}

/// What the installation replaces.
fn here<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    // As it was at the start: once a package was installed over it, Linux calls the running one "heldby (deleted)".
    #[cfg(target_os = "linux")]
    return match tauri::Manager::env(app).appimage {
        Some(image) => Some(image.into()),
        None => tauri::utils::platform::current_exe().ok(),
    };
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        std::env::current_exe().ok()
    }
}

/// Not in development: there the updater would replace the folder of the build. Nor what a package manager without an updater of ours has put there.
fn installed() -> bool {
    #[cfg(target_os = "macos")]
    return bundle().is_some();
    #[cfg(not(target_os = "macos"))]
    {
        use BundleType::{AppImage, Deb, Nsis, Rpm};
        matches!(bundle_type(), Some(Nsis | Deb | Rpm | AppImage))
    }
}

/// The app that this runs from.
#[cfg(target_os = "macos")]
fn bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?; // HeldBy.app/Contents/MacOS/heldby
    let app = exe.ancestors().nth(3)?;
    let is = app.extension().is_some_and(|e| e == "app");
    is.then(|| app.into())
}

/// `restart` opens the new version while this one still runs, so there would be two icons for a moment.
#[cfg(target_os = "macos")]
fn reopen_when_closed(app: &Path) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    let script = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.1; done; open "$1" || { sleep 1; open "$1"; }"#;
    let mut wait = std::process::Command::new("/bin/sh");
    wait.args(["-c", script, &std::process::id().to_string()]);
    wait.arg(app).process_group(0).spawn().map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watch::View;
    use serde_json::json;
    use std::io::{BufRead, BufReader, Write};
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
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
        wait(newer(builder(app(key, url).handle()), String::new()))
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
            // GitHub answered, so nobody is offline
            (Error::Network("403".into()), "update"),
            (Error::TargetsNotFound(vec![]), "update_look"),
            (Error::TempDirNotOnSameMountPoint, "update_place"),
            (io(std::io::ErrorKind::ReadOnlyFilesystem), "update_place"),
            (io(std::io::ErrorKind::PermissionDenied), "update_denied"),
            (io(std::io::ErrorKind::StorageFull), "update"),
            (io(std::io::ErrorKind::NotFound), "update"),
            (Error::PackageInstallFailed, "update"),
        ] {
            assert_eq!(failed(e).code, code);
        }
        let missing = || io(std::io::ErrorKind::NotFound);
        assert_eq!(refused(missing(), false).code, "update_gone");
        assert_eq!(refused(missing(), true).code, "update");
        let moved = failed(Error::PreviousAppNotRestored("/old/HeldBy.app".into()));
        assert_eq!(
            (moved.code, &*moved.detail),
            ("update_moved", "/old/HeldBy.app")
        );
    }

    #[test]
    fn what_is_installed_is_opened_only_where_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path().join("heldby");
        std::fs::write(&app, "").unwrap();
        assert!(in_place(Some(&app)).is_ok());
        std::fs::remove_file(&app).unwrap();
        assert_eq!(in_place(Some(&app)).unwrap_err().code, "update_gone");
        // nobody can say where it is
        assert!(in_place(None).is_ok());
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
        // it was taken back, as seen by a press
        assert!(now.start());
        now.end(&Err(Fail::new("update_none", "")));
        assert!(now.ready.is_empty() && now.fail.is_some());
        now.put_off();
        now.found(Some("0.3.0".into()));
        // not when it is in place already, as the next start opens it
        now.installed = "0.3.0".into();
        now.found(None);
        assert_eq!(&*now.ready, "0.3.0");
        now.found(Some("0.4.0".into()));
        assert_eq!((&*now.ready, &*now.installed), ("0.4.0", "0.3.0"));
        now.installed.clear();
        // or an hour later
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
            // both windows ask, as the one that pressed may be closed
            assert_eq!((told.busy, &told.fail, told.more), (false, &None, true));
        }
        told.put_off();
        assert!(!told.more);
    }

    #[test]
    fn a_stop_is_over_and_counted_before_anything_is_replaced() {
        // more: how many rows more than agreed there are, before and after. quits: before which step someone quits
        let run = |settled: bool, more: [usize; 2], fails: bool, quits: &str| {
            let did = std::cell::RefCell::new(vec![]);
            let step = |name: &'static str| did.borrow_mut().push(name);
            let installed = || did.borrow().contains(&"install");
            let result = swap(
                || {
                    step("shut");
                    settled
                },
                || {
                    step("count");
                    agreed(0, more[installed() as usize])
                },
                || quits == "install" || quits == "open" && installed(),
                || {
                    step("install");
                    if fails {
                        return Err(Fail::new("update_denied", ""));
                    }
                    Ok(())
                },
                || {
                    step("settled");
                    true
                },
                || step("open"),
            );
            (did.take(), result.err().map(|fail| (fail.code, fail.ask)))
        };
        let all = vec!["shut", "count", "install", "settled", "count", "open"];
        assert_eq!(run(true, [0, 0], false, ""), (all.clone(), None));
        let cut = |n: usize, code, ask| (all[..n].to_vec(), Some((code, ask)));
        assert_eq!(
            run(false, [0, 0], false, ""),
            cut(1, "update_wait", Yes::No)
        );
        assert_eq!(run(true, [1, 1], false, ""), cut(2, "update", Yes::Warned));
        assert_eq!(
            run(true, [0, 0], true, ""),
            cut(3, "update_denied", Yes::No)
        );
        // a row that came during the installation is asked for too
        assert_eq!(run(true, [0, 1], false, ""), cut(5, "update", Yes::Warned));
        // whoever quits does not want it to open again
        for (n, quits) in [(2, "install"), (5, "open")] {
            let want = (all[..n].to_vec(), None);
            assert_eq!(run(true, [0, 0], false, quits), want);
        }
        // as long as Docker may take, and it looks before and after
        assert!(STOPS > docker::ACT + docker::LOOK);
    }

    /// The only test that uses the state of the app itself.
    #[test]
    fn it_can_be_pressed_again_however_it_ends() {
        NOW.lock().unwrap().able = true;
        let dir = tempfile::tempdir().unwrap();
        let names = dir.path().join("names.json");
        let watch = crate::watch::Watch::new(names, dir.path(), || View::Closed, |_| ());
        assert!(WATCH.set(watch).is_ok());
        // there is no such row, so nothing is stopped
        let stop = || WATCH.wait().stop(&["1:1".into()], Yes::No);
        let install = |sign: &str, version: &str| {
            assert!(WATCH.wait().shut(Duration::ZERO));
            assert_eq!(stop().unwrap_err().code, "updating");
            let (url, _) = hub(version, sign, FILE);
            let app = app(KEY, &format!("{url}/latest.json"));
            let (close, open) = (|| panic!("it closed"), || panic!("it opened"));
            let result = wait(carry_out(app.handle(), 0, close, open));
            let now = now();
            assert!(!now.busy);
            assert_eq!(stop().unwrap_err().code, "changed");
            assert_eq!(result.as_ref().err(), now.fail.as_ref());
            (now.fail.unwrap().code, now.ready)
        };
        assert_eq!(install(OTHER, "0.2.0"), ("update_key", "0.2.0".into()));
        // ours, and no app at all: the plugin itself refuses to install it
        assert_eq!(install(GOOD, "0.2.0"), ("update", "0.2.0".into()));
        assert_eq!(install(GOOD, "0.1.0"), ("update_none", "".into()));

        // it is in place, and only waits to be opened
        let press = |installed: &str, version: &str, url: Option<&str>| {
            NOW.lock().unwrap().installed = installed.into();
            let (hub, asked) = hub(version, GOOD, FILE);
            let app = app(KEY, &format!("{}/latest.json", url.unwrap_or(&hub)));
            let opened = Arc::new(AtomicBool::new(false));
            let (close, open) = (|| panic!("it closed"), opened.clone());
            let open = move || open.store(true, SeqCst);
            let code = wait(carry_out(app.handle(), 0, close, open)).err();
            let code = code.map(|fail| fail.code);
            (code, opened.load(SeqCst), asked.load(SeqCst), now().ready)
        };
        let opened = |asked: usize| (None, true, asked, "0.2.0".to_string());
        assert_eq!(press("0.2.0", "0.2.0", None), opened(1));
        // taken back, also for an older one
        assert_eq!(press("0.2.0", "0.1.0", None), opened(1));
        assert_eq!(press("0.2.0", "0.1.9", None), opened(1));
        // offline
        assert_eq!(
            press("0.2.0", "0.2.0", Some("http://127.0.0.1:1")),
            opened(0)
        );
        // a later one that is not ours
        assert_eq!(press("0.2.0", "0.3.0", None), opened(2));
        // a later one is installed as ever, and here the plugin refuses
        let later = (Some("update"), false, 2, "0.2.0".into());
        assert_eq!(press("0.1.5", "0.2.0", None), later);
        NOW.lock().unwrap().installed.clear();

        let app = app(KEY, "https://127.0.0.1:1");
        let broken = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            change(app.handle(), Updates::start);
            let _busy = Busy {
                app: app.handle(),
                result: Err(Fail::new("update", "")),
            };
            panic!("this panic is part of the test");
        }));
        assert!(broken.is_err());
        assert_eq!((now().busy, now().fail.unwrap().code), (false, "update"));
    }

    #[test]
    fn the_end_waits_for_a_whole_file() {
        let began = Instant::now();
        hold();
        assert!(began.elapsed() < Duration::from_millis(100));
        WRITING.store(true, Ordering::Relaxed);
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(300));
            WRITING.store(false, Ordering::Relaxed);
        });
        hold();
        assert!((300..3000).contains(&began.elapsed().as_millis()));
    }

    /// What nobody can update must not be made, and release.yml looks for the others.
    #[test]
    fn windows_gets_one_installer() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let targets = &config["bundle"]["targets"];
        let want = json!(["app", "dmg", "nsis", "deb", "rpm", "appimage", "pacman"]);
        assert_eq!(targets, &want);
    }
}
