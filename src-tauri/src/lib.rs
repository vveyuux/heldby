pub mod app_icon;
#[cfg(all(feature = "budget", target_os = "macos"))]
mod budget;
pub mod chain;
pub mod docker;
pub mod icons;
pub mod logs;
pub mod owner;
pub mod panel;
pub mod rerun;
pub mod scan;
pub mod settings;
pub mod state;
pub mod stop;
mod update;
pub mod watch;

use icons::Credit;
use scan::{Fail, Yes};
use settings::{Settings, Store};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use update::Updates;
use watch::{Snapshot, Watch};

static WATCH: OnceLock<Arc<Watch>> = OnceLock::new();
/// Never locked on the main thread: a change waits for that one while it holds this.
static SETTINGS: OnceLock<Mutex<Store>> = OnceLock::new();

/// Begins to read the ports. Not on the main thread, which has windows to make.
fn begin(app: AppHandle) {
    std::thread::spawn(move || {
        let path = app.path();
        // An empty path is no folder: then nothing is written.
        let names = path.app_config_dir().map(|dir| dir.join("names.json"));
        let logs = path.app_cache_dir().unwrap_or_default();
        let screens = app.clone();
        let _ = WATCH.set(Watch::new(
            names.unwrap_or_default(),
            &logs,
            move || panel::open(&screens),
            move |snapshot| panel::send(&app, &snapshot),
        ));
    });
}

/// Does this where it may take long, and gives an answer also after a panic.
async fn apart<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, Fail> {
    let work = tauri::async_runtime::spawn_blocking(work);
    work.await.map_err(|_| Fail::new("broken", ""))
}

/// The page can ask before the start is over.
async fn away<T: Send + 'static>(
    work: impl FnOnce(&Arc<Watch>) -> T + Send + 'static,
) -> Result<T, Fail> {
    apart(|| work(WATCH.wait())).await
}

async fn store<T: Send + 'static>(
    work: impl FnOnce(&mut Store) -> T + Send + 'static,
) -> Result<T, Fail> {
    let store = || SETTINGS.wait().lock();
    apart(move || work(&mut store().unwrap_or_else(PoisonError::into_inner))).await
}

#[tauri::command]
async fn snapshot() -> Result<Snapshot, Fail> {
    away(|watch| watch.snapshot()).await?
}

#[tauri::command]
async fn stop(id: String, yes: Yes) -> Result<(), Fail> {
    away(move |watch| watch.stop(&[id], yes)).await?
}

#[tauri::command]
async fn stop_many(ids: Vec<String>) -> Result<(), Fail> {
    away(move |watch| watch.stop(&ids, Yes::No)).await?
}

#[tauri::command]
async fn start(id: String) -> Result<(), Fail> {
    away(move |watch| watch.start(&id)).await?
}

#[tauri::command]
async fn cancel(id: String, yes: Yes) -> Result<(), Fail> {
    away(move |watch| watch.cancel(&id, yes)).await?
}

#[tauri::command]
async fn rename(group: String, name: Option<String>) -> Result<(), Fail> {
    away(move |watch| watch.rename(&group, name)).await?
}

#[tauri::command]
async fn stop_keeper(id: String) -> Result<(), Fail> {
    away(move |watch| watch.stop_keeper(&id)).await?
}

#[derive(serde::Serialize)]
struct Line {
    text: String,
    whole: bool,
}

#[tauri::command]
async fn line(id: String) -> Result<Line, Fail> {
    let line = away(move |watch| watch.line(&id)).await?;
    let (text, whole) = line.ok_or_else(|| Fail::new("changed", ""))?;
    Ok(Line { text, whole })
}

#[tauri::command(async)]
fn icon(slug: String) -> Option<&'static serde_json::value::RawValue> {
    icons::get(&slug)
}

#[tauri::command]
async fn app_icon(id: String) -> Result<Option<String>, Fail> {
    away(move |watch| app_icon::get(&watch.exe(&id)?)).await
}

#[tauri::command(async)]
fn credits() -> Vec<Credit> {
    icons::credits()
}

#[tauri::command]
async fn settings() -> Result<Settings, Fail> {
    store(|store| store.now.clone()).await
}

/// The fields that a page changed.
type Change = serde_json::Map<String, serde_json::Value>;

/// Makes the computer follow a change of the settings.
fn follow(app: &AppHandle, old: &Settings, new: &Settings) -> Result<(), Fail> {
    if new.shortcut != old.shortcut {
        panel::bind(app, Some(&old.shortcut), &new.shortcut)?;
    }
    if new.autostart != old.autostart {
        let start = app.autolaunch();
        let done = if new.autostart {
            start.enable()
        } else {
            start.disable()
        };
        done.map_err(|e| Fail::new("not_saved", e))?;
    }
    Ok(())
}

#[tauri::command]
async fn set_settings(app: AppHandle, change: Change) -> Result<Settings, Fail> {
    store(move |store| {
        let now = store.set(&change, |old, new| follow(&app, old, new))?;
        let _ = app.emit("settings", &now);
        Ok(now)
    })
    .await?
}

#[derive(serde::Serialize)]
struct Keys {
    /// They open the small screen. No when another app had them first.
    works: bool,
    /// Wayland gives no keys to an app: this is what the system can run instead.
    command: Option<String>,
}

#[tauri::command]
async fn keys(app: AppHandle) -> Result<Keys, Fail> {
    store(move |store| Keys {
        // the other app can be gone by now
        works: panel::bind(&app, None, &store.now.shortcut).is_ok(),
        command: settings::command(),
    })
    .await
}

/// Not async: the calls run on the main thread one after the other, so the last choice wins.
#[tauri::command]
fn speak(language: String) {
    panel::speak(language == "th");
}

#[tauri::command]
async fn set_icon(
    handle: AppHandle,
    app: Vec<u8>,
    tray: Vec<u8>,
    shows: String,
) -> Result<Settings, Fail> {
    store(move |store| {
        let now = store.draw(&shows, || panel::set_icon(&handle, app, &tray))?;
        let _ = handle.emit("settings", &now);
        Ok(now)
    })
    .await?
}

#[tauri::command(async)]
fn updates() -> Updates {
    update::now()
}

#[tauri::command]
async fn find_update(app: AppHandle) -> Result<Option<String>, Fail> {
    update::find(&app).await
}

#[tauri::command]
async fn install_update(app: AppHandle, lost: usize) -> Result<(), Fail> {
    update::install(&app, lost).await
}

#[tauri::command(async)]
fn put_off_update(app: AppHandle) {
    update::later(&app);
}

#[tauri::command(async)]
fn open_board(app: AppHandle, show: Option<String>) {
    panel::open_board(&app, show.as_deref());
}

#[tauri::command(async)]
fn quit(app: AppHandle) {
    panel::quit(&app);
}

#[tauri::command]
fn hide(app: AppHandle) {
    panel::hide(&app);
}

#[tauri::command]
fn ready(app: AppHandle) {
    panel::ready(&app);
}

#[tauri::command]
fn fit(app: AppHandle, height: f64) {
    panel::fit(&app, height);
}

pub fn run() {
    let builder = tauri::Builder::default()
        // The first plugin, so a second start ends before it makes anything.
        .plugin(tauri_plugin_single_instance::init(
            |app, args, _| match panel::opens(args) {
                panel::Opens::Nothing => {}
                panel::Opens::Small => panel::toggle(app, None),
                panel::Opens::Big => panel::board_soon(app, None),
            },
        ));
    #[cfg(target_os = "macos")]
    let builder = builder
        .activate_ignoring_other_apps(false)
        .plugin(tauri_nspanel::init());
    #[allow(unused_mut)]
    let mut app = builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![panel::HIDDEN]),
        ))
        .invoke_handler(tauri::generate_handler![
            snapshot,
            stop,
            stop_many,
            start,
            cancel,
            rename,
            stop_keeper,
            line,
            icon,
            app_icon,
            credits,
            settings,
            set_settings,
            keys,
            speak,
            set_icon,
            updates,
            find_update,
            install_update,
            put_off_update,
            open_board,
            quit,
            hide,
            ready,
            fit
        ])
        .setup(|app| {
            let file = app.path().app_config_dir().map(|d| d.join("settings.json"));
            let mut store = Store::open(file.unwrap_or_default());
            // It can also be taken out in the system.
            if let Ok(on) = app.autolaunch().is_enabled() {
                store.now.autostart = on;
            }
            update::init(app.handle());
            panel::init(app.handle(), &mut store)?;
            #[cfg(all(feature = "budget", target_os = "macos"))]
            budget::begin(app.handle());
            let _ = SETTINGS.set(Mutex::new(store));
            begin(app.handle().clone());
            update::begin(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while starting HeldBy");
    // Before `run`, or the Dock shows the icon for a moment.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    app.run(|app, event| match event {
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => panel::board_soon(app, None),
        // Also after a Quit in the Dock, or when the system ends the app: Windows gives 5 seconds then.
        tauri::RunEvent::Exit => {
            panel::leave(app);
            update::hold();
            if let Some(watch) = WATCH.get() {
                watch.quit();
            }
        }
        _ => {}
    });
}
