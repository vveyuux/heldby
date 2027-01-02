use crate::scan::Fail;
use crate::settings::{Settings, Store};
use crate::watch::{clock, Snapshot, View};
use crate::{logs, update, WATCH};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, Once};
use std::time::{Duration, Instant};
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalRect, LogicalSize, Manager, Monitor, Position,
    Rect, Webview, WebviewWindow, WindowEvent, Wry,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Autostart adds this: start in the tray and open nothing.
pub const HIDDEN: &str = "--hidden";
/// The way to the small screen for a system that gives no keys to an app.
pub const SMALL_SCREEN: &str = "--small";
const GAP: f64 = 8.0;
/// How wide and high the pictures of `set_icon` are: for the Dock or the windows, and for the tray.
const BIG: u32 = 512;
const SMALL: u32 = 36;

/// How high the page wants the small screen, in points. None until it tells, and it is as it was made.
static HEIGHT: Mutex<Option<f64>> = Mutex::new(None);
/// Where the small screen was put. None when the system picked the place.
static PLACE: Mutex<Option<Place>> = Mutex::new(None);
/// When the small screen last closed because it lost the focus.
static LEFT: Mutex<Option<Instant>> = Mutex::new(None);
static START: Mutex<Start> = Mutex::new(Start {
    by_hand: false,
    ready: false,
});
/// `watch` runs.
static WATCHING: AtomicBool = AtomicBool::new(false);
/// The page got `shown` and no `hidden` yet.
static OPEN: AtomicBool = AtomicBool::new(false);
/// The big window can be seen, as far as is known without asking the main thread.
static BOARD: AtomicBool = AtomicBool::new(false);
/// The big window has the focus, or was just opened.
static USED: AtomicBool = AtomicBool::new(false);
/// The big window was closed with its button, or never opened.
static CLOSED: AtomicBool = AtomicBool::new(true);
/// Since when the big window leaves full screen, to close then.
#[cfg(target_os = "macos")]
static LEAVES: Mutex<Option<Instant>> = Mutex::new(None);
/// The language on the screens is Thai.
static THAI: AtomicBool = AtomicBool::new(false);
/// What gives an entry of a menu another text, and its text in English and in Thai.
static ENTRIES: Mutex<Vec<(Rename, [&str; 2])>> = Mutex::new(vec![]);
type Rename = Arc<dyn Fn(&str) -> tauri::Result<()> + Send + Sync>;
/// The entry of the tray for a new version. None when HeldBy cannot replace itself, and where the tray has no menu.
static UPDATE: Mutex<Option<MenuItem<Wry>>> = Mutex::new(None);
/// The icon that was chosen, as a PNG.
static ICON: Mutex<Option<Vec<u8>>> = Mutex::new(None);

#[cfg(target_os = "macos")]
mod mac {
    tauri_nspanel::tauri_panel! {
        Popover {
            config: {
                can_become_key_window: true,
                is_floating_panel: true,
                hides_on_deactivate: false
            }
        }
    }
}

/// Tauri tells every new size on the way, but not when a window has left full screen.
#[cfg(target_os = "macos")]
mod full_screen {
    use objc2::rc::Retained;
    use objc2::runtime::NSObject;
    use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass};
    use objc2_foundation::{ns_string, NSNotification, NSNotificationCenter};

    define_class!(
        #[unsafe(super(NSObject))]
        #[name = "HeldByFullScreen"]
        #[ivars = Box<dyn Fn()>]
        struct Listener;

        impl Listener {
            #[unsafe(method(left:))]
            fn left(&self, _: &NSNotification) {
                self.ivars()()
            }
        }
    );

    /// Does this each time a window has left full screen, on the main thread.
    pub fn when_left(then: impl Fn() + 'static) {
        let it = Listener::alloc().set_ivars(Box::new(then));
        // SAFETY: `init` is that of NSObject, and `left:` takes the notification
        unsafe {
            let it: Retained<Listener> = msg_send![super(it), init];
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &it,
                sel!(left:),
                Some(ns_string!("NSWindowDidExitFullScreenNotification")),
                None,
            );
            std::mem::forget(it); // it listens until HeldBy ends
        }
    }
}

/// A window that grows, from a double click on its top or from Zoom in the menu.
#[cfg(target_os = "macos")]
mod grow {
    use objc2::ffi::class_addMethod;
    use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
    use objc2::{class, msg_send, sel};
    use objc2_foundation::{ns_string, NSRect};
    use std::mem::transmute;

    type SetFrame = extern "C-unwind" fn(*mut AnyObject, Sel, NSRect, Bool, Bool);

    /// AppKit holds up the main thread until the window has its new size, and the page keeps the old one until then.
    /// The animator does not, so the page grows with the window.
    extern "C-unwind" fn set_frame(
        this: *mut AnyObject,
        name: Sel,
        to: NSRect,
        display: Bool,
        animate: Bool,
    ) {
        // SAFETY: AppKit calls this on the main thread with a window, and the method of NSWindow has this shape
        unsafe {
            if !animate.as_bool() {
                let own = class!(NSWindow)
                    .instance_method(name)
                    .unwrap()
                    .implementation();
                return transmute::<Imp, SetFrame>(own)(this, name, to, display, animate);
            }
            let context = class!(NSAnimationContext);
            let _: () = msg_send![context, beginGrouping];
            let now: *mut AnyObject = msg_send![context, currentContext];
            let curve: *mut AnyObject = msg_send![class!(CAMediaTimingFunction), functionWithName: ns_string!("easeInEaseOut")];
            let _: () = msg_send![now, setDuration: 0.35f64];
            let _: () = msg_send![now, setTimingFunction: curve];
            let animator: *mut AnyObject = msg_send![this, animator];
            let _: () = msg_send![animator, setFrame: to, display: display];
            let _: () = msg_send![context, endGrouping];
        }
    }

    pub fn with_page(window: &tauri::WebviewWindow) -> tauri::Result<()> {
        let it: *mut AnyObject = window.ns_window()?.cast();
        // SAFETY: it is a window, on the main thread, and `set_frame` has the shape of the method that it takes the place of
        unsafe {
            let class: &AnyClass = msg_send![it, class];
            let types = c"v@:{CGRect={CGPoint=dd}{CGSize=dd}}BB";
            let imp = transmute::<SetFrame, Imp>(set_frame);
            class_addMethod(
                class as *const _ as *mut _,
                sel!(setFrame:display:animate:),
                imp,
                types.as_ptr().cast(),
            );
        }
        Ok(())
    }
}

/// Mission Control shows the big window while another app has the focus, and then it has to move.
#[cfg(target_os = "macos")]
mod exposed {
    use super::*;
    use objc2::rc::{autoreleasepool, Retained};
    use objc2::runtime::AnyObject;
    use objc2_foundation::{ns_string, NSArray, NSDictionary, NSNumber, NSString};
    use std::sync::atomic::AtomicU32;

    type Windows = NSArray<NSDictionary<NSString, AnyObject>>;
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGWindowListCopyWindowInfo(option: u32, relative: u32) -> *mut Windows;
    }
    const ON_SCREEN: u32 = 1;
    /// The windows that the Dock lays over every screen then, seen on macOS 26.5. The system tells it in no other way.
    const LAYER: isize = 18;

    pub fn now() -> bool {
        autoreleasepool(|_| {
            // SAFETY: the array is ours, and a list of windows is what its type says
            let all = unsafe { Retained::from_raw(CGWindowListCopyWindowInfo(ON_SCREEN, 0)) };
            let is = |window: &NSDictionary<NSString, AnyObject>| {
                let layer = window.objectForKey(ns_string!("kCGWindowLayer"))?;
                let owner = window.objectForKey(ns_string!("kCGWindowOwnerName"))?;
                let dock = owner
                    .downcast::<NSString>()
                    .ok()?
                    .isEqualToString(ns_string!("Dock"));
                Some(dock && layer.downcast::<NSNumber>().ok()?.as_isize() == LAYER)
            };
            all.is_some_and(|all| all.iter().any(|window| is(&window) == Some(true)))
        })
    }

    /// Tells the page, until the window has the focus again or is closed. One look takes about 0.3 ms.
    pub fn watch(app: &AppHandle) {
        static TURN: AtomicU32 = AtomicU32::new(0);
        let turn = TURN.fetch_add(1, Ordering::Relaxed) + 1;
        let app = app.clone();
        std::thread::spawn(move || {
            let mut was = None;
            let mut tell = |is: bool| {
                if was.replace(is) != Some(is) {
                    let _ = app.emit_to("board", "exposed", is);
                }
            };
            let waits = || {
                let other = USED.load(Ordering::Relaxed) || CLOSED.load(Ordering::Relaxed);
                !other && TURN.load(Ordering::Relaxed) == turn
            };
            // minimized or hidden there is nothing to move
            let seen = || {
                window(&app, "board").is_ok_and(|w| {
                    w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(true)
                })
            };
            while waits() {
                tell(seen() && now());
                std::thread::sleep(Duration::from_millis(250));
            }
            // a later one tells by itself
            if TURN.load(Ordering::Relaxed) == turn {
                tell(false);
            }
        });
    }
}

/// Someone who starts HeldBy sees the big window. Only the start with the computer opens nothing.
struct Start {
    /// The big window still has to open.
    by_hand: bool,
    /// Its page listens, so the first `shown` is not lost. The first time and after an update it has opened itself by then.
    ready: bool,
}

impl Start {
    /// Is it time to open it? Yes only once. Windows can run the page while it still makes the windows, so this is asked after every step.
    fn opens(&mut self) -> bool {
        self.ready && std::mem::take(&mut self.by_hand)
    }
}

pub fn init(app: &AppHandle, store: &mut Store) -> tauri::Result<()> {
    // The page says which language it is when nobody chose one.
    THAI.store(
        store.now.language.as_deref() == Some("th"),
        Ordering::Relaxed,
    );
    let popover = window(app, "popover")?;
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::{CollectionBehavior, StyleMask, WebviewWindowExt};
        let panel = popover.to_panel::<mac::Popover<_>>()?;
        // Without this mask a click on the icon would take the other app out of full screen.
        panel
            .add_style_mask(StyleMask::empty().nonactivating_panel().value())
            .map_err(|e| tauri::Error::Anyhow(e.into()))?;
        panel.set_collection_behavior(
            CollectionBehavior::new()
                .can_join_all_spaces()
                .full_screen_auxiliary()
                .value(),
        );
    }
    let handle = app.clone();
    popover.on_window_event(move |event| match event {
        WindowEvent::Focused(false) => {
            if !seen(&handle, "popover") {
                // Cmd+H hides only the app: without this the screen comes back with it, and no `shown`.
                hide(&handle);
            } else if let Some(pid) = asking() {
                watch(&handle, pid);
            } else {
                lost(&handle);
            }
        }
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide(&handle);
        }
        _ => {}
    });
    let board = window(app, "board")?;
    #[cfg(target_os = "macos")]
    grow::with_page(&board)?;
    #[cfg(target_os = "macos")]
    let away = app.clone();
    board.clone().on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            // A Mac keeps the empty black screen of a window that hides in full screen, also while it leaves that.
            #[cfg(target_os = "macos")]
            {
                let (mut leaves, now) = (LEAVES.lock().unwrap(), Instant::now());
                if leaving_full_screen(*leaves, now) {
                    return;
                }
                if board.is_fullscreen().unwrap_or(false) {
                    *leaves = Some(now);
                    drop(leaves);
                    let _ = board.set_fullscreen(false);
                    return;
                }
                *leaves = None;
            }
            close_board(board.app_handle());
        }
        // It can come back by itself: from the Dock, or after Cmd+H. And while nobody used it, not all of it was read.
        WindowEvent::Focused(on) => {
            let used = USED.swap(*on, Ordering::Relaxed);
            #[cfg(target_os = "macos")]
            if !on {
                exposed::watch(&away);
            }
            if *on && !(BOARD.swap(true, Ordering::Relaxed) && used) {
                opened();
            }
        }
        _ => {}
    });
    #[cfg(target_os = "macos")]
    {
        let handle = app.clone();
        full_screen::when_left(move || {
            let leaves = LEAVES.lock().unwrap().take();
            if leaves.is_some() {
                close_board(&handle);
            }
        });
        menu(app)?;
    }

    // Another app may own these keys, and Wayland gives none: HeldBy works without them.
    #[cfg(not(feature = "budget"))]
    let _ = bind(app, None, &store.now.shortcut);

    let _ = tray(app).inspect_err(|e| eprintln!("tray: {e}"));
    match icons(app) {
        Some((big, small)) => dress(app, big, small),
        // then it shows the one it was made with
        None => store.now.icon = Settings::default().face(),
    }
    if opens(std::env::args()) != Opens::Nothing {
        begin(app, |start| start.by_hand = true);
    }
    Ok(())
}

#[derive(Debug, PartialEq)]
pub enum Opens {
    Nothing,
    /// Only when HeldBy runs already: the first start opens the big window then too.
    Small,
    Big,
}

/// What a start with these arguments asks for.
pub fn opens(args: impl IntoIterator<Item = String>) -> Opens {
    args.into_iter()
        .find_map(|arg| match arg.as_str() {
            HIDDEN => Some(Opens::Nothing),
            SMALL_SCREEN => Some(Opens::Small),
            _ => None,
        })
        .unwrap_or(Opens::Big)
}

/// The page of the big window calls this once it listens.
pub fn ready(app: &AppHandle) {
    begin(app, |start| start.ready = true);
}

fn begin(app: &AppHandle, step: impl FnOnce(&mut Start)) {
    let mut start = START.lock().unwrap();
    step(&mut start);
    let opens = start.opens();
    drop(start);
    if opens {
        board_soon(app, None);
    }
}

/// Opens the small screen with these keys from now on. The old ones stay when another app has the new ones.
pub fn bind(app: &AppHandle, old: Option<&str>, new: &str) -> Result<(), Fail> {
    let all = app.global_shortcut();
    // the same keys can be written in another order
    if all.is_registered(new) {
        return Ok(());
    }
    all.on_shortcut(new, |app, _, event| {
        if event.state == ShortcutState::Pressed {
            toggle(app, None);
        }
    })
    .map_err(|e| {
        eprintln!("{new}: {e}");
        Fail::new("shortcut_taken", new)
    })?;
    if let Some(old) = old {
        let _ = all.unregister(old);
    }
    Ok(())
}

/// The menus follow the language of the screens.
pub fn speak(thai: bool) {
    THAI.store(thai, Ordering::Relaxed);
    // each rename waits for the main thread, which may want this lock
    let all = ENTRIES.lock().unwrap().clone();
    for (rename, texts) in all {
        let _ = rename(text(texts));
    }
    name_update();
}

/// Its entry in the tray says when there is a new version.
pub fn name_update() {
    let item = UPDATE.lock().unwrap().clone();
    if let Some(item) = item {
        let _ = item.set_text(about_update(&update::now().ready));
    }
}

fn about_update(ready: &str) -> String {
    if ready.is_empty() {
        return text(["Check for updates", "เช็คเวอร์ชันใหม่"]).into();
    }
    text(["HeldBy {version} is ready", "HeldBy {version} พร้อมแล้ว"]).replace("{version}", ready)
}

fn text(texts: [&'static str; 2]) -> &'static str {
    texts[THAI.load(Ordering::Relaxed) as usize]
}

fn remember(
    texts: [&'static str; 2],
    rename: impl Fn(&str) -> tauri::Result<()> + Send + Sync + 'static,
) {
    ENTRIES.lock().unwrap().push((Arc::new(rename), texts));
}

fn entry(
    app: &AppHandle,
    id: &str,
    texts: [&'static str; 2],
    keys: Option<&str>,
) -> tauri::Result<MenuItem<Wry>> {
    let item = MenuItem::with_id(app, id, text(texts), true, keys)?;
    let same = item.clone();
    remember(texts, move |text| same.set_text(text));
    Ok(item)
}

/// This picture, if it is a PNG of this size. A page sent it, so the size is read before anything is made of it.
fn picture(png: &[u8], size: u32) -> Option<Image<'static>> {
    let size = size.to_be_bytes();
    let head = png.starts_with(b"\x89PNG\r\n\x1a\n") && png.get(16..24)? == [size, size].concat();
    if !head || png.len() > 1 << 20 {
        return None;
    }
    Image::from_bytes(png).ok()
}

/// Where the chosen icons wait for the next start.
fn files(app: &AppHandle) -> tauri::Result<[PathBuf; 2]> {
    let dir = app.path().app_config_dir()?;
    Ok(["icon.png", "tray.png"].map(|name| dir.join(name)))
}

/// Those from the last time, so the old one is never seen first.
fn icons(app: &AppHandle) -> Option<(Vec<u8>, Image<'static>)> {
    let [big, small] = files(app).ok()?.map(|file| std::fs::read(file).ok());
    let (big, small) = (big?, small?);
    picture(&big, BIG)?;
    Some((big, picture(&small, SMALL)?))
}

/// The icon of the app and that of the tray, both as PNG.
pub fn set_icon(app: &AppHandle, big: Vec<u8>, small: &[u8]) -> Result<(), Fail> {
    let bad = || Fail::new("icon", "");
    picture(&big, BIG).ok_or_else(bad)?;
    let image = picture(small, SMALL).ok_or_else(bad)?;
    let failed = |e: String| Fail::new("icon", e);
    let [one, two] = files(app).map_err(|e| failed(e.to_string()))?;
    logs::save(&one, &big)
        .and_then(|()| logs::save(&two, small))
        .map_err(|e| failed(e.to_string()))?;
    dress(app, big, image);
    Ok(())
}

fn dress(app: &AppHandle, big: Vec<u8>, small: Image) {
    *ICON.lock().unwrap() = Some(big);
    wear(app);
    if let Some(tray) = app.tray_by_id("heldby") {
        let _ = tray.set_icon_templated(Some(small));
    }
}

/// Shows the chosen icon in the Dock.
#[cfg(target_os = "macos")]
fn wear(app: &AppHandle) {
    use objc2::{AllocAnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    let _ = app.run_on_main_thread(|| {
        let icon = ICON.lock().unwrap();
        let data = icon.as_deref().map(objc2_foundation::NSData::with_bytes);
        let image = data.and_then(|data| NSImage::initWithData(NSImage::alloc(), &data));
        if let (Some(image), Some(main)) = (image, MainThreadMarker::new()) {
            // SAFETY: it is a picture, on the main thread
            unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(Some(&image)) };
        }
    });
}

/// Shows the chosen icon on the windows, and so in the taskbar.
#[cfg(not(target_os = "macos"))]
fn wear(app: &AppHandle) {
    let icon = ICON.lock().unwrap();
    let Some(image) = icon.as_deref().and_then(|png| picture(png, BIG)) else {
        return;
    };
    for label in ["popover", "board"] {
        let _ = window(app, label).and_then(|w| w.set_icon(image.clone()));
    }
    #[cfg(windows)]
    wear_big(app);
}

/// `set_icon` sets only the icon of the title bar, and the taskbar takes the big one: here it is the same picture.
#[cfg(windows)]
fn wear_big(app: &AppHandle) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        SendMessageW, ICON_BIG, ICON_SMALL, WM_GETICON, WM_SETICON,
    };
    let handle = app.clone();
    // After `set_icon`, which waits for the main thread too.
    let _ = app.run_on_main_thread(move || {
        let Ok(Ok(board)) = window(&handle, "board").map(|w| w.hwnd()) else {
            return;
        };
        let board = HWND(board.0);
        let ask = |what, which: u32, icon| {
            // SAFETY: the window is there as long as HeldBy, and it keeps the icon
            unsafe {
                SendMessageW(
                    board,
                    what,
                    Some(WPARAM(which as usize)),
                    Some(LPARAM(icon)),
                )
            }
        };
        let icon = ask(WM_GETICON, ICON_SMALL, 0).0;
        ask(WM_SETICON, ICON_BIG, icon);
    });
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let mut tray = TrayIconBuilder::with_id("heldby")
        // Grey, to be seen on a light and on a dark taskbar; macOS picks its own colour.
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("HeldBy")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show(app, None),
            "update" => board_soon(app, Some("update")),
            // also of the menu bar of a Mac
            "quit" => ask_quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            let TrayIconEvent::Click {
                button,
                button_state,
                rect,
                ..
            } = event
            else {
                return;
            };
            // Linux only tells when the button goes up, and there the right one opens the menu.
            let (press, right) = if cfg!(target_os = "linux") {
                (MouseButtonState::Up, false)
            } else {
                (MouseButtonState::Down, button == MouseButton::Right)
            };
            #[cfg(target_os = "macos")]
            if right && button_state == MouseButtonState::Up {
                unlight(tray);
            }
            if button_state == press && (right || button == MouseButton::Left) {
                toggle(tray.app_handle(), Some(rect));
            }
        });
    // The small screen has a button for each of these. But many a Linux opens only a menu from an icon.
    if cfg!(target_os = "linux") {
        let open = entry(app, "open", ["Open", "เปิด"], None)?;
        let quit = entry(app, "quit", ["Quit", "ออก"], None)?;
        let menu = Menu::with_items(app, &[&open, &quit])?;
        if update::now().able {
            let new = MenuItem::with_id(app, "update", about_update(""), true, None::<&str>)?;
            menu.insert(&new, 1)?;
            *UPDATE.lock().unwrap() = Some(new);
        }
        tray = tray.menu(&menu).show_menu_on_left_click(false);
    }
    tray.build(app)?;
    Ok(())
}

/// After a right click without a menu the icon would stay lit: only the left button turns that off by itself.
#[cfg(target_os = "macos")]
fn unlight(tray: &tauri::tray::TrayIcon) {
    let _ = tray.with_inner_tray_icon(|icon| {
        let main = objc2::MainThreadMarker::new()?;
        icon.ns_status_item()?.button(main)?.highlight(false);
        Some(())
    });
}

/// The menu of a Mac, as Tauri makes it, but in the language of the screens and with a Quit of our own, as nothing can hold back the one of the system.
/// Edit is there because without it no text could be pasted, and stays English: the system puts entries of its own in it.
#[cfg(target_os = "macos")]
fn menu(app: &AppHandle) -> tauri::Result<()> {
    use tauri::menu::{
        AboutMetadata, IsMenuItem, PredefinedMenuItem as Of, Submenu, HELP_SUBMENU_ID,
        WINDOW_SUBMENU_ID,
    };
    let keep = |item: Of<Wry>, texts| {
        let same = item.clone();
        remember(texts, move |text| same.set_text(text));
        item
    };
    let of = |make: fn(&AppHandle, Option<&str>) -> tauri::Result<Of<Wry>>, texts| {
        Ok::<_, tauri::Error>(keep(make(app, Some(text(texts)))?, texts))
    };
    let menu = |id: &str, texts, items: &[&dyn IsMenuItem<Wry>]| {
        let menu = Submenu::with_id_and_items(app, id, text(texts), true, items)?;
        let same = menu.clone();
        remember(texts, move |text| same.set_text(text));
        Ok::<_, tauri::Error>(menu)
    };
    let line = || Of::separator(app);

    let about = ["About HeldBy", "เกี่ยวกับ HeldBy"];
    let version = AboutMetadata {
        name: Some("HeldBy".into()),
        version: Some(app.package_info().version.to_string()),
        ..Default::default()
    };
    let close = ["Close Window", "ปิดหน้าต่าง"];
    let own = menu(
        "app",
        ["HeldBy"; 2],
        &[
            &keep(Of::about(app, Some(text(about)), Some(version))?, about),
            &line()?,
            &of(Of::services, ["Services", "บริการ"])?,
            &line()?,
            &of(Of::hide, ["Hide HeldBy", "ซ่อน HeldBy"])?,
            &of(Of::hide_others, ["Hide Others", "ซ่อนแอปอื่น"])?,
            &of(Of::show_all, ["Show All", "แสดงทั้งหมด"])?,
            &line()?,
            &entry(app, "quit", ["Quit HeldBy", "ออกจาก HeldBy"], Some("Cmd+Q"))?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &Of::undo(app, None)?,
            &Of::redo(app, None)?,
            &line()?,
            &Of::cut(app, None)?,
            &Of::copy(app, None)?,
            &Of::paste(app, None)?,
            &Of::select_all(app, None)?,
        ],
    )?;
    let full = ["Toggle Full Screen", "เข้าหรือออกจากเต็มจอ"];
    let window = menu(
        WINDOW_SUBMENU_ID,
        ["Window", "หน้าต่าง"],
        &[
            &of(Of::minimize, ["Minimize", "ย่อหน้าต่าง"])?,
            &of(Of::maximize, ["Zoom", "ขยายหน้าต่าง"])?,
            &line()?,
            &of(Of::close_window, close)?,
        ],
    )?;
    let file = menu("file", ["File", "ไฟล์"], &[&of(Of::close_window, close)?])?;
    let view = menu("view", ["View", "มุมมอง"], &[&of(Of::fullscreen, full)?])?;
    let help = menu(HELP_SUBMENU_ID, ["Help", "วิธีใช้"], &[])?;
    app.set_menu(Menu::with_items(
        app,
        &[&own, &file, &edit, &view, &window, &help],
    )?)?;
    Ok(())
}

/// Quits, or asks first when that would lose stopped programs that can start again.
fn ask_quit(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if WATCH.get().is_some_and(|watch| watch.restartable() > 0) {
            open_board(&app, Some("quit"));
        } else {
            quit(&app);
        }
    });
}

/// Quits without a question. The windows go at once, a stop that is not over gets its time.
pub fn quit(app: &AppHandle) {
    leave(app);
    app.exit(0);
}

/// The end of HeldBy has begun.
static LEAVING: AtomicBool = AtomicBool::new(false);

pub fn leaving() -> bool {
    LEAVING.load(Ordering::Relaxed)
}

/// Takes HeldBy off the screen, and waits for a stop that is not over. A second Quit waits with the first.
pub fn leave(app: &AppHandle) {
    static WAIT: Once = Once::new();
    LEAVING.store(true, Ordering::Relaxed);
    vanish(app);
    // Not around the tray: that waits for the main thread, which can be the second one here.
    if let Some(watch) = WATCH.get() {
        WAIT.call_once(|| watch.finish());
    }
}

/// Nothing can be pressed any more.
pub fn vanish(app: &AppHandle) {
    for label in ["popover", "board"] {
        let _ = window(app, label).and_then(|w| w.hide());
    }
    if let Some(tray) = app.tray_by_id("heldby") {
        let _ = tray.set_visible(false);
    }
}

/// After `vanish`, when HeldBy did not end after all.
pub fn back(app: &AppHandle) {
    if let Some(tray) = app.tray_by_id("heldby") {
        let _ = tray.set_visible(true);
    }
    open_board(app, None);
}

/// Opens the small screen, or closes it when it is open.
pub fn toggle(app: &AppHandle, anchor: Option<Rect>) {
    #[cfg(all(feature = "budget", target_os = "macos"))]
    crate::budget::say("toggle");
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if seen(&handle, "popover") {
            hide(&handle);
        } else if !same_click(*LEFT.lock().unwrap(), Instant::now()) {
            show(&handle, anchor);
        }
    });
}

pub fn show(app: &AppHandle, anchor: Option<Rect>) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Err(e) = reveal(&handle, anchor) {
            eprintln!("popover: {e}");
        }
    });
}

fn reveal(app: &AppHandle, anchor: Option<Rect>) -> tauri::Result<()> {
    let began = clock();
    let popover = window(app, "popover")?;
    let place = spot(app, &popover, anchor)?;
    *PLACE.lock().unwrap() = place;
    if let Some(place) = place {
        popover.set_position(place.position())?;
    }
    focus(&popover)?;
    OPEN.store(true, Ordering::Relaxed);
    app.emit_to("popover", "shown", began)?;
    opened();
    Ok(())
}

/// A screen is there to be seen, so the ports are read.
fn opened() {
    if let Some(watch) = WATCH.get() {
        watch.opened();
    }
}

/// Makes the small screen as high as its page. While it is open the top edge stays, so nothing moves under the eyes.
pub fn fit(app: &AppHandle, height: f64) {
    if !usable(height) {
        return;
    }
    *HEIGHT.lock().unwrap() = Some(height);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Err(e) = refit(&handle) {
            eprintln!("fit: {e}");
        }
    });
}

fn refit(app: &AppHandle) -> tauri::Result<()> {
    let popover = window(app, "popover")?;
    // shortcut: `PLACE` is stale when its monitor is unplugged while the screen is open, look at the monitors again here when someone sees it leave the screen
    // Not asked of the window: right after it opened X11 still tells where it was the last time.
    let open = seen(app, "popover");
    let place = *PLACE.lock().unwrap();
    let Some(mut place) = place.filter(|_| open) else {
        // A hidden window is on no screen. `reveal` looks again, at the one it opens on.
        let screen = popover.current_monitor()?.or(app.primary_monitor()?);
        return resize(&popover, size(app, screen.as_ref().map(area)), 0.0);
    };
    let size = size(app, Some(place.area));
    let up = place.rise(around(&popover, size)?.height);
    *PLACE.lock().unwrap() = Some(place);
    #[cfg(not(target_os = "macos"))]
    if up > 0.0 {
        popover.set_position(place.position())?;
    }
    resize(&popover, size, up)
}

/// A new size with the top edge `up` points higher than now.
#[cfg(target_os = "macos")]
fn resize(popover: &WebviewWindow, size: LogicalSize<f64>, up: f64) -> tauri::Result<()> {
    use tauri_nspanel::ManagerExt;
    let panel = popover
        .get_webview_panel("popover")
        .map_err(|_| tauri::Error::WindowNotFound)?;
    let mut frame = panel.as_panel().frame();
    // Not `set_size`: a Mac counts from the bottom, so that would move the top edge. This is one step.
    frame.origin.y += frame.size.height - size.height + up;
    frame.size.width = size.width;
    frame.size.height = size.height;
    panel.as_panel().setFrame_display(frame, true);
    // The body of the page can have opened since the last time, in a window that was as high before.
    panel.as_panel().invalidateShadow();
    Ok(())
}

/// The top edge stays by itself, and `refit` has moved it.
#[cfg(not(target_os = "macos"))]
fn resize(popover: &WebviewWindow, size: LogicalSize<f64>, _up: f64) -> tauri::Result<()> {
    popover.set_size(size)
}

/// As high as the page wants, or as fits in `area`. The width is the one in tauri.conf.json.
fn size(app: &AppHandle, area: Option<LogicalRect<f64, f64>>) -> LogicalSize<f64> {
    let windows = &app.config().app.windows;
    let made = windows.iter().find(|w| w.label == "popover");
    let made = made.expect("tauri.conf.json has the small screen");
    let height = HEIGHT.lock().unwrap().unwrap_or(made.height);
    LogicalSize::new(made.width, area.map_or(height, |area| limit(height, area)))
}

/// The outer size a window of this size has. Asked of the window itself, it can still be the one before.
fn around(popover: &WebviewWindow, size: LogicalSize<f64>) -> tauri::Result<LogicalSize<f64>> {
    let (outer, inner) = (popover.outer_size()?, popover.inner_size()?);
    let edge = |outer: u32, inner: u32| outer.saturating_sub(inner) as f64;
    let scale = popover.scale_factor()?;
    Ok(LogicalSize::new(
        size.width + edge(outer.width, inner.width) / scale,
        size.height + edge(outer.height, inner.height) / scale,
    ))
}

fn area(screen: &Monitor) -> LogicalRect<f64, f64> {
    let (area, scale) = (screen.work_area(), screen.scale_factor());
    LogicalRect {
        position: area.position.to_logical(scale),
        size: area.size.to_logical(scale),
    }
}

/// Shows the small screen and gives its page the keys.
fn focus(popover: &WebviewWindow) -> tauri::Result<()> {
    let webview: &Webview = popover.as_ref();
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::ManagerExt;
        let panel = popover
            .get_webview_panel("popover")
            .map_err(|_| tauri::Error::WindowNotFound)?;
        // Not `show_and_make_key`: it gives the keys to the view around the page, which drops them.
        webview.set_focus()?;
        // After Cmd+H no window of the app shows.
        if let Some(main) = objc2::MainThreadMarker::new() {
            objc2_app_kit::NSApplication::sharedApplication(main).unhideWithoutActivation();
        }
        panel.order_front_regardless();
        panel.make_key_window();
    }
    #[cfg(not(target_os = "macos"))]
    {
        popover.show()?;
        popover.set_focus()?;
        webview.set_focus()?;
    }
    Ok(())
}

/// A permission window took the keys and does not give them back: take them when it is gone, close when the user went to another app.
fn watch(app: &AppHandle, mut pid: i32) {
    if WATCHING.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let mut left = false;
        loop {
            std::thread::sleep(Duration::from_millis(200));
            let (send, receive) = mpsc::channel();
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                let front = asking();
                let pid = front.unwrap_or(pid);
                let open = seen(&handle, "popover");
                let next = next(open, front.is_some(), has_window(pid), left);
                let wait = next == Next::Wait;
                WATCHING.store(wait, Ordering::Relaxed);
                match next {
                    Next::Focus => drop(window(&handle, "popover").and_then(|w| focus(&w))),
                    Next::Close => lost(&handle),
                    Next::Wait | Next::Stop => {}
                }
                let _ = send.send(wait.then_some((pid, front.is_none())));
            });
            match receive.recv() {
                Ok(Some(now)) => (pid, left) = now,
                _ => return,
            }
        }
    });
}

pub fn hide(app: &AppHandle) {
    if window(app, "popover").and_then(|w| w.hide()).is_ok() {
        closed(app);
    }
}

fn lost(app: &AppHandle) {
    hide(app);
    *LEFT.lock().unwrap() = Some(Instant::now());
}

/// Tells the page with `hidden`, once: losing the focus alone does not mean it closed.
fn closed(app: &AppHandle) {
    if OPEN.swap(false, Ordering::Relaxed) {
        let _ = app.emit_to("popover", "hidden", ());
    }
}

/// Is it on its way out of full screen? Not for ever, so that a window that never tells the end can be closed with another press.
#[cfg(any(test, target_os = "macos"))]
fn leaving_full_screen(since: Option<Instant>, now: Instant) -> bool {
    since.is_some_and(|since| now < since + Duration::from_secs(2))
}

/// Closes the big window, which is only hidden, and takes HeldBy out of the Dock.
fn close_board(app: &AppHandle) {
    let _ = window(app, "board").and_then(|w| w.hide());
    BOARD.store(false, Ordering::Relaxed);
    CLOSED.store(true, Ordering::Relaxed);
    let _ = app.emit_to("board", "hidden", ());
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

/// For the main thread, which must not wait for the Dock.
pub fn board_soon(app: &AppHandle, show: Option<&'static str>) {
    let app = app.clone();
    std::thread::spawn(move || open_board(&app, show));
}

/// Opens the big window, and tells its page what to show in it. Only then is HeldBy in the Dock.
pub fn open_board(app: &AppHandle, show: Option<&str>) {
    START.lock().unwrap().by_hand = false; // once is enough
    #[cfg(target_os = "macos")]
    LEAVES.lock().unwrap().take();
    let open = || {
        let began = clock();
        #[cfg(target_os = "macos")]
        app.set_activation_policy(tauri::ActivationPolicy::Regular)?;
        let board = window(app, "board")?;
        // before it gets the focus, or that would count as another opening
        BOARD.store(true, Ordering::Relaxed);
        USED.store(true, Ordering::Relaxed);
        CLOSED.store(false, Ordering::Relaxed);
        board.show()?;
        board.unminimize()?; // one that is minimized gets no focus
        board.set_focus()?;
        app.emit_to("board", "shown", began)?;
        opened();
        show.map_or(Ok(()), |show| app.emit_to("board", "show", show))?;
        // Again, as the Dock may not remember it. Last, as the Dock is slow and all else waits.
        #[cfg(target_os = "macos")]
        wear(app);
        Ok::<_, tauri::Error>(())
    };
    if let Err(e) = open() {
        eprintln!("board: {e}");
    }
}

/// Can a screen be seen? Asks the main thread.
pub fn open(app: &AppHandle) -> View {
    let small = window(app, "board").is_ok_and(|w| w.is_minimized().unwrap_or(false));
    let closed = CLOSED.load(Ordering::Relaxed);
    // the system may not have told that it has the focus
    let has = |w: WebviewWindow| w.is_focused().unwrap_or(false);
    let used = USED.load(Ordering::Relaxed) || window(app, "board").is_ok_and(has);
    let board = view(closed, seen(app, "board"), small, used);
    let open = matches!(board, View::Open | View::Idle);
    BOARD.store(open, Ordering::Relaxed);
    if seen(app, "popover") {
        View::Open
    } else {
        board
    }
}

/// Sends the ports to the screens that are open. Asks nobody, as it is called under a lock. A screen that opens gets the last ones by itself.
// The feature `tracing` of Tauri has to stay off: with it, sending waits for the main thread, and that waits for this lock when HeldBy ends.
pub fn send(app: &AppHandle, ports: &Snapshot) {
    for (label, open) in [("popover", &OPEN), ("board", &BOARD)] {
        if open.load(Ordering::Relaxed) {
            let _ = app.emit_to(label, "ports", ports);
        }
    }
}

fn window(app: &AppHandle, label: &str) -> tauri::Result<WebviewWindow> {
    app.get_webview_window(label)
        .ok_or(tauri::Error::WindowNotFound)
}

fn seen(app: &AppHandle, label: &str) -> bool {
    window(app, label).is_ok_and(|w| w.is_visible().unwrap_or(false))
}

/// The process of the system's permission window when it has the keys: no click outside took them.
fn asking() -> Option<i32> {
    #[cfg(target_os = "macos")]
    return objc2_app_kit::NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .filter(|app| {
            app.bundleIdentifier()
                .is_some_and(|id| id.to_string() == "com.apple.UserNotificationCenter")
        })
        .map(|app| app.processIdentifier());
    #[cfg(not(target_os = "macos"))]
    None
}

/// Has this process a window, also on another Space? Yes when the system does not tell.
#[cfg(target_os = "macos")]
fn has_window(pid: i32) -> bool {
    use objc2::{rc::Retained, runtime::AnyObject};
    use objc2_foundation::{ns_string, NSArray, NSDictionary, NSNumber, NSString};
    type Windows = NSArray<NSDictionary<NSString, AnyObject>>;
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGWindowListCopyWindowInfo(option: u32, window: u32) -> *mut Windows;
    }
    // 0: all windows. SAFETY: a Copy function gives a list we own, or null.
    let windows = unsafe { Retained::from_raw(CGWindowListCopyWindowInfo(0, 0)) };
    let other = |w: Retained<NSDictionary<NSString, AnyObject>>| {
        w.objectForKey(ns_string!("kCGWindowOwnerPID"))
            .and_then(|owner| owner.downcast::<NSNumber>().ok())
            .is_some_and(|owner| owner.as_i32() != pid)
    };
    !windows.is_some_and(|list| !list.is_empty() && list.iter().all(other))
}

#[cfg(not(target_os = "macos"))]
fn has_window(_pid: i32) -> bool {
    true
}

/// Gives the small screen its size for the screen it opens on, and tells its place there.
/// None: the system tells nothing about its screens, so it picks the place.
fn spot(
    app: &AppHandle,
    popover: &WebviewWindow,
    anchor: Option<Rect>,
) -> tauri::Result<Option<Place>> {
    let Some(main) = app.primary_monitor()? else {
        return Ok(None);
    };
    // Windows counts all screens together in pixels, the others in points.
    let mouse = app.cursor_position()?;
    let mouse = if cfg!(windows) {
        (mouse.x, mouse.y)
    } else {
        mouse.to_logical::<f64>(main.scale_factor()).into()
    };
    let screen = app.monitor_from_point(mouse.0, mouse.1)?.unwrap_or(main);
    let scale = screen.scale_factor();
    // It comes from a click, so the mouse is on the screen of the icon.
    let icon = anchor.map(|r| LogicalRect {
        position: r.position.to_logical(scale),
        size: r.size.to_logical(scale),
    });
    let area = area(&screen);
    // The page may have wanted more than the last screen had, or this one has.
    let size = size(app, Some(area));
    resize(popover, size, 0.0)?;
    let at = place(
        icon,
        around(popover, size)?,
        area,
        cfg!(target_os = "macos"),
    );
    Ok(Some(Place { at, area, scale }))
}

/// Where the small screen is, and the free part of that screen, in its points.
#[derive(Clone, Copy)]
struct Place {
    at: LogicalPosition<f64>,
    area: LogicalRect<f64, f64>,
    scale: f64,
}

impl Place {
    fn position(&self) -> Position {
        // Windows counts all screens together in pixels.
        if cfg!(windows) {
            self.at.to_physical::<i32>(self.scale).into()
        } else {
            self.at.into()
        }
    }

    /// Goes up as far as this height needs, and tells how far.
    fn rise(&mut self, height: f64) -> f64 {
        let up = up(self.at.y, height, self.area);
        self.at.y -= up;
        up
    }
}

/// Where the small screen goes, never outside `screen`.
fn place(
    anchor: Option<LogicalRect<f64, f64>>,
    size: LogicalSize<f64>,
    screen: LogicalRect<f64, f64>,
    below: bool,
) -> LogicalPosition<f64> {
    let (from, room) = (screen.position, screen.size);
    let (x, y) = match anchor.filter(|a| a.size.width > 0.0 && a.size.height > 0.0) {
        Some(LogicalRect {
            position,
            size: icon,
        }) => (
            position.x + (icon.width - size.width) / 2.0,
            if below {
                position.y + icon.height + GAP
            } else {
                position.y - size.height - GAP
            },
        ),
        None => (from.x + (room.width - size.width) / 2.0, from.y),
    };
    LogicalPosition::new(
        x.min(from.x + room.width - size.width - GAP)
            .max(from.x + GAP),
        y.min(from.y + room.height - size.height - GAP)
            .max(from.y + GAP),
    )
}

/// How far the small screen has to go up to stay inside `area` with this height.
fn up(top: f64, height: f64, area: LogicalRect<f64, f64>) -> f64 {
    let lowest = area.position.y + area.size.height - GAP - height;
    (top - lowest).max(0.0)
}

fn limit(height: f64, area: LogicalRect<f64, f64>) -> f64 {
    height.min(area.size.height - 2.0 * GAP).max(1.0)
}

fn usable(height: f64) -> bool {
    height.is_finite() && height >= 1.0
}

/// A click on the icon first takes the focus, which closes the small screen: that click must not open it again.
fn same_click(left: Option<Instant>, now: Instant) -> bool {
    left.is_some_and(|left| now.duration_since(left) < Duration::from_millis(200))
}

/// What to do next about a permission window that took the keys.
#[derive(Debug, PartialEq)]
enum Next {
    Wait,
    Focus,
    Close,
    Stop,
}

/// `front`: the permission window has the keys. `up`: it still exists, maybe on another Space. `left`: it had lost the keys at the last look too.
fn next(open: bool, front: bool, up: bool, left: bool) -> Next {
    match (open, front, up) {
        (false, ..) => Next::Stop,
        (_, true, _) => Next::Wait,
        (.., false) => Next::Focus,
        _ if left => Next::Close,
        _ => Next::Wait,
    }
}

/// Of the big window. seen = the system says that it is visible, small = that it is minimized: Windows and Linux can say both.
fn view(closed: bool, seen: bool, small: bool, used: bool) -> View {
    match (closed, seen && !small) {
        (true, _) => View::Closed,
        (_, true) if used => View::Open,
        (_, true) => View::Idle,
        _ => View::Away,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_can_come_back_is_only_away() {
        for (closed, seen, small, want) in [
            (false, true, false, View::Open),
            // a Mac says that a minimized window is not visible, the others say it is
            (false, true, true, View::Away),
            (false, false, true, View::Away),
            // Cmd+H, or "Hide Others"
            (false, false, false, View::Away),
            (true, false, false, View::Closed),
            // it is still on its way out
            (true, true, false, View::Closed),
        ] {
            assert_eq!(view(closed, seen, small, true), want);
        }
        assert_eq!(view(false, true, false, false), View::Idle);
        assert_eq!(view(false, true, true, false), View::Away);
    }

    /// Only that the system can be asked: Mission Control itself can only be seen by hand.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_windows_on_the_screen_can_be_read() {
        exposed::now();
    }

    #[test]
    fn what_a_start_opens() {
        let of = |all: &[&str]| opens(all.iter().map(|a| a.to_string()));
        assert_eq!(of(&["heldby"]), Opens::Big);
        assert_eq!(of(&["heldby", "--small"]), Opens::Small);
        assert_eq!(of(&["heldby", "--hidden"]), Opens::Nothing);
    }

    #[test]
    fn every_start_by_hand_opens_the_big_window() {
        type Step = fn(&mut Start);
        let made: Step = |start| start.by_hand = true;
        let listens: Step = |start| start.ready = true;
        // when it opens
        let opens = |steps: &[Step]| {
            let mut start = Start {
                by_hand: false,
                ready: false,
            };
            let step = |step: &Step| {
                step(&mut start);
                start.opens()
            };
            steps.iter().map(step).collect::<Vec<_>>()
        };
        assert_eq!(opens(&[made, listens]), [false, true]);
        assert_eq!(opens(&[listens, made]), [false, true]);
        // once, also when the page is loaded again
        assert_eq!(opens(&[made, listens, listens]), [false, true, false]);
        // with the computer
        assert_eq!(opens(&[listens]), [false]);
        // the first time and after an update it has opened itself
        let itself: Step = |start| start.by_hand = false;
        assert_eq!(opens(&[made, itself, listens]), [false; 3]);
    }

    #[test]
    fn a_second_press_waits_for_the_end_of_full_screen() {
        let since = Instant::now();
        let waits = |ms| leaving_full_screen(Some(since), since + Duration::from_millis(ms));
        assert!(waits(0) && waits(1900) && !waits(2000));
        assert!(!leaving_full_screen(None, since));
    }

    /// That AppKit sends it can only be seen by hand.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_end_of_full_screen_is_heard() {
        use objc2_foundation::{ns_string, NSNotificationCenter};
        let heard = std::rc::Rc::new(std::cell::Cell::new(0));
        let count = heard.clone();
        full_screen::when_left(move || count.set(count.get() + 1));
        let center = NSNotificationCenter::defaultCenter();
        for name in ["NSWindowDidEnterFullScreenNotification", "x"] {
            let name = objc2_foundation::NSString::from_str(name);
            unsafe { center.postNotificationName_object(&name, None) };
        }
        assert_eq!(heard.get(), 0);
        let name = ns_string!("NSWindowDidExitFullScreenNotification");
        unsafe { center.postNotificationName_object(name, None) };
        assert_eq!(heard.get(), 1);
    }

    #[test]
    fn a_rename_can_wait_for_who_adds_an_entry() {
        static FREE: AtomicBool = AtomicBool::new(false);
        remember(["Open", "เปิด"], |_| {
            FREE.store(ENTRIES.try_lock().is_ok(), Ordering::Relaxed);
            Ok(())
        });
        speak(false);
        assert!(FREE.load(Ordering::Relaxed));
    }

    #[test]
    fn an_icon_is_a_png_of_the_right_size() {
        let make = |width: u32, height: u32| {
            let mut out = vec![];
            let mut png = png::Encoder::new(&mut out, width, height);
            png.set_color(png::ColorType::Rgba);
            let mut png = png.write_header().unwrap();
            png.write_image_data(&vec![7; (width * height * 4) as usize])
                .unwrap();
            png.finish().unwrap();
            out
        };
        let good = make(36, 36);
        let image = picture(&good, 36).unwrap();
        assert_eq!((image.width(), image.height()), (36, 36));
        assert_eq!(image.rgba()[..4], [7; 4]);
        for (width, height) in [(37, 36), (36, 1), (512, 512)] {
            assert!(picture(&make(width, height), 36).is_none());
        }
        // it says that it is small, and is cut off, too long, or something else
        let mut long = good.clone();
        long.resize((1 << 20) + 1, 0);
        let mut other = good.clone();
        other[1] = b'J';
        for bad in [&good[..30], &long, &other, b"", b"/a/path", &good[..8]] {
            assert!(picture(bad, 36).is_none());
        }
    }

    const SIZE: LogicalSize<f64> = LogicalSize::new(376.0, 560.0);

    fn rect(x: f64, y: f64, w: f64, h: f64) -> LogicalRect<f64, f64> {
        LogicalRect {
            position: LogicalPosition::new(x, y),
            size: LogicalSize::new(w, h),
        }
    }

    // 1440x900 without the menu bar or the taskbar
    fn mac() -> LogicalRect<f64, f64> {
        rect(0.0, 24.0, 1440.0, 876.0)
    }
    fn windows() -> LogicalRect<f64, f64> {
        rect(0.0, 0.0, 1440.0, 852.0)
    }

    fn at(
        anchor: Option<LogicalRect<f64, f64>>,
        screen: LogicalRect<f64, f64>,
        below: bool,
    ) -> (f64, f64) {
        let at = place(anchor, SIZE, screen, below);
        (at.x, at.y)
    }

    #[test]
    fn mac_opens_centred_8_below_the_icon() {
        let icon = rect(800.0, 0.0, 30.0, 24.0);
        assert_eq!(at(Some(icon), mac(), true), (627.0, 32.0));
    }

    #[test]
    fn windows_opens_8_above_the_taskbar() {
        let icon = rect(900.0, 856.0, 24.0, 40.0);
        assert_eq!(at(Some(icon), windows(), false), (724.0, 284.0));
    }

    #[test]
    fn a_taskbar_on_top_does_not_push_it_off() {
        let icon = rect(900.0, 4.0, 24.0, 40.0);
        let screen = rect(0.0, 48.0, 1440.0, 852.0);
        assert_eq!(at(Some(icon), screen, false), (724.0, 56.0));
    }

    #[test]
    fn stays_inside_at_both_edges() {
        let right = rect(1410.0, 0.0, 30.0, 24.0);
        assert_eq!(at(Some(right), mac(), true), (1056.0, 32.0));
        let left = rect(0.0, 0.0, 30.0, 24.0);
        assert_eq!(at(Some(left), mac(), true), (8.0, 32.0));
    }

    #[test]
    fn no_icon_opens_at_the_top_in_the_middle_of_that_screen() {
        let second = rect(-1920.0, 100.0, 1920.0, 1080.0);
        assert_eq!(at(None, second, true), (-1148.0, 108.0));
        let empty = rect(0.0, 0.0, 0.0, 0.0);
        assert_eq!(at(Some(empty), second, false), (-1148.0, 108.0));
    }

    #[test]
    fn a_screen_too_small_shows_the_top_left() {
        assert_eq!(at(None, rect(0.0, 0.0, 300.0, 400.0), true), (8.0, 8.0));
    }

    const LOW: LogicalSize<f64> = LogicalSize::new(376.0, 310.0);
    const HIGH: LogicalSize<f64> = LogicalSize::new(376.0, 583.0);

    #[test]
    fn opens_at_the_icon_with_any_height() {
        let y = |icon, size, screen, below| place(Some(icon), size, screen, below).y;
        let bar = rect(800.0, 0.0, 30.0, 24.0);
        assert_eq!(y(bar, LOW, mac(), true), 32.0);
        assert_eq!(y(bar, HIGH, mac(), true), 32.0);
        let taskbar = rect(900.0, 856.0, 24.0, 40.0);
        assert_eq!(y(taskbar, LOW, windows(), false), 534.0);
        assert_eq!(y(taskbar, HIGH, windows(), false), 261.0);
        for size in [LOW, HIGH] {
            let at = place(None, size, mac(), true);
            assert_eq!((at.x, at.y), (532.0, 32.0));
        }
    }

    #[test]
    fn a_new_height_keeps_the_top_where_it_is() {
        assert_eq!(up(32.0, 583.0, mac()), 0.0);
        assert_eq!(up(32.0, 310.0, mac()), 0.0);
        // It gets smaller above the taskbar: a gap, but the field stays under the eyes.
        assert_eq!(up(261.0, 310.0, windows()), 0.0);
        assert_eq!(up(261.0, 583.0, windows()), 0.0);
    }

    #[test]
    fn it_remembers_where_it_went() {
        let mut place = Place {
            at: LogicalPosition::new(724.0, 534.0),
            area: windows(),
            scale: 1.25,
        };
        assert_eq!(place.rise(583.0), 273.0);
        assert_eq!((place.at.x, place.at.y), (724.0, 261.0));
        // Smaller and as high again: it is already where it has to be.
        assert_eq!((place.rise(310.0), place.rise(583.0)), (0.0, 0.0));
        assert_eq!(place.at.y, 261.0);
    }

    #[test]
    fn it_goes_up_only_as_far_as_it_has_to() {
        assert_eq!(up(534.0, 583.0, windows()), 273.0);
        assert_eq!(up(534.0, 320.0, windows()), 10.0);
        let second = rect(-1920.0, 100.0, 1920.0, 1080.0);
        assert_eq!(up(800.0, 583.0, second), 211.0);
    }

    #[test]
    fn no_higher_than_the_screen_and_no_nonsense() {
        assert_eq!(limit(583.0, mac()), 583.0);
        let low = rect(0.0, 24.0, 910.0, 488.0);
        assert_eq!(limit(583.0, low), 472.0);
        assert_eq!(up(32.0, limit(583.0, low), low), 0.0);
        assert_eq!(limit(583.0, rect(0.0, 0.0, 0.0, 0.0)), 1.0);
        assert!(usable(1.0) && usable(583.0));
        for height in [0.0, 0.9, -5.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(!usable(height), "{height}");
        }
    }

    /// GTK never makes a window that is not resizable by hand smaller than it was made.
    #[test]
    fn it_is_made_as_low_as_it_can_get() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let popover = &config["app"]["windows"][0];
        assert_eq!(popover["label"], "popover");
        assert!(popover["height"].as_f64().unwrap() <= LOW.height);
    }

    #[test]
    fn the_click_that_took_the_focus_does_not_open_it_again() {
        let left = Instant::now();
        let after = |ms| left + Duration::from_millis(ms);
        assert!(same_click(Some(left), after(0)));
        assert!(same_click(Some(left), after(199)));
        assert!(!same_click(Some(left), after(200)));
        assert!(!same_click(None, left));
    }

    #[test]
    fn takes_the_keys_back_only_when_the_permission_window_is_gone() {
        assert_eq!(next(true, true, true, false), Next::Wait);
        assert_eq!(next(true, false, false, false), Next::Focus);
        // The user went to another app: one more look, as the window may be on its way out.
        assert_eq!(next(true, false, true, false), Next::Wait);
        assert_eq!(next(true, false, false, true), Next::Focus);
        assert_eq!(next(true, false, true, true), Next::Close);
        assert_eq!(next(false, false, false, true), Next::Stop);
        assert_eq!(next(false, true, true, false), Next::Stop);
    }
}
