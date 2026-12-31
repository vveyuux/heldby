pub mod chain;
pub mod docker;
pub mod icons;
pub mod owner;
pub mod panel;
pub mod rerun;
pub mod scan;
pub mod stop;

use tauri::AppHandle;
use tauri_plugin_autostart::MacosLauncher;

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
        .invoke_handler(tauri::generate_handler![hide, ready, fit])
        .setup(|app| Ok(panel::init(app.handle())?))
        .build(tauri::generate_context!())
        .expect("error while starting HeldBy");
    // Before `run`, or the Dock shows the icon for a moment.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    app.run(|_app, _event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } = _event
        {
            panel::show(_app, None);
        }
    });
}
