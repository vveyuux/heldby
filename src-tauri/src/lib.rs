pub mod app_icon;
pub mod chain;
pub mod docker;
pub mod icons;
pub mod logs;
pub mod owner;
pub mod panel;
pub mod rerun;
pub mod scan;
pub mod state;
pub mod stop;
pub mod watch;

use icons::Credit;
use scan::{Fail, Yes};
use std::sync::{Arc, OnceLock};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::MacosLauncher;
use watch::{Snapshot, Watch};

static WATCH: OnceLock<Arc<Watch>> = OnceLock::new();

/// Begins to read the ports. Not on the main thread, which has windows to make.
fn begin(app: AppHandle) {
    std::thread::spawn(move || {
        let path = app.path();
        // without these folders HeldBy works, and only forgets names and logs
        let names = path.app_config_dir().unwrap_or_default();
        let logs = path.app_cache_dir().unwrap_or_default();
        let screens = app.clone();
        let _ = WATCH.set(Watch::new(
            names.join("names.json"),
            &logs,
            move || panel::open(&screens),
            // also to a hidden screen: it opens with what it got last
            move |snapshot| drop(app.emit("ports", &snapshot)),
        ));
    });
}

/// Does this where it may take long. The page can ask before the start is over.
async fn away<T: Send + 'static>(work: impl FnOnce(&Arc<Watch>) -> T + Send + 'static) -> T {
    let work = tauri::async_runtime::spawn_blocking(|| work(WATCH.wait()));
    work.await.expect("the work of a command ended early")
}

#[tauri::command]
async fn snapshot() -> Result<Snapshot, Fail> {
    away(|watch| watch.snapshot()).await
}

#[tauri::command]
async fn stop(id: String, yes: Yes) -> Result<(), Fail> {
    away(move |watch| watch.stop(&[id], yes)).await
}

#[tauri::command]
async fn stop_many(ids: Vec<String>) -> Result<(), Fail> {
    away(move |watch| watch.stop(&ids, Yes::No)).await
}

#[tauri::command]
async fn start(id: String) -> Result<(), Fail> {
    away(move |watch| watch.start(&id)).await
}

#[tauri::command]
async fn cancel(id: String, yes: Yes) -> Result<(), Fail> {
    away(move |watch| watch.cancel(&id, yes)).await
}

#[tauri::command]
async fn rename(group: String, name: Option<String>) -> Result<(), Fail> {
    away(move |watch| watch.rename(&group, name)).await
}

#[tauri::command]
async fn stop_keeper(id: String) -> Result<(), Fail> {
    away(move |watch| watch.stop_keeper(&id)).await
}

#[derive(serde::Serialize)]
struct Line {
    text: String,
    whole: bool,
}

#[tauri::command]
async fn line(id: String) -> Result<Line, Fail> {
    let line = away(move |watch| watch.line(&id)).await;
    let (text, whole) = line.ok_or_else(|| Fail::new("changed", ""))?;
    Ok(Line { text, whole })
}

#[tauri::command(async)]
fn icon(slug: String) -> Option<&'static serde_json::value::RawValue> {
    icons::get(&slug)
}

#[tauri::command]
async fn app_icon(id: String) -> Option<String> {
    away(move |watch| app_icon::get(&watch.exe(&id)?)).await
}

#[tauri::command(async)]
fn credits() -> Vec<Credit> {
    icons::credits()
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
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if !args.iter().any(|a| a == panel::HIDDEN) {
                panel::toggle(app, None);
            }
        }));
    #[cfg(target_os = "macos")]
    let builder = builder
        .activate_ignoring_other_apps(false)
        .plugin(tauri_nspanel::init());
    #[allow(unused_mut)]
    let mut app = builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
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
            open_board,
            quit,
            hide,
            ready,
            fit
        ])
        .setup(|app| {
            panel::init(app.handle())?;
            begin(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while starting HeldBy");
    // Before `run`, or the Dock shows the icon for a moment.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    app.run(|_app, event| match event {
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => panel::show(_app, None),
        // also when the computer shuts down
        tauri::RunEvent::Exit => {
            if let Some(watch) = WATCH.get() {
                watch.quit();
            }
        }
        _ => {}
    });
}
