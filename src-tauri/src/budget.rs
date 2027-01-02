//! For scripts/budget.mjs, and only in the build that it measures: tells when something happened, and does what the script asks.
//! That build is not seen or heard and never takes the keys, as someone may work on this Mac. Its pages do not know.

use crate::{panel, scan, watch::clock};
use objc2::ffi::class_replaceMethod;
use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
use objc2::{class, msg_send, sel};
use objc2_app_kit::NSWindowCollectionBehavior;
use objc2_foundation::{ns_string, NSNotificationCenter, NSString};
use std::io::BufRead;
use std::mem::transmute;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::time::Instant;
use tauri::{AppHandle, Listener, Manager, WebviewWindow};

type Object = *mut AnyObject;

/// The window that has the keys, as far as it knows.
static KEY: AtomicPtr<AnyObject> = AtomicPtr::new(null_mut());

fn on() -> bool {
    std::env::var("HELDBY_BUDGET").is_ok_and(|on| on == "1")
}

/// This happened now.
pub fn say(what: &str) {
    if on() {
        println!("{what} {}", clock());
    }
}

/// Tells a window that it has the keys now, and the one before that it lost them.
fn give(to: Object) {
    let from = KEY.swap(to, Ordering::Relaxed);
    let tell = |window: Object, name: &NSString| {
        // SAFETY: both windows are there until HeldBy ends, and this is the main thread
        if let Some(window) = unsafe { window.as_ref() } {
            let center = NSNotificationCenter::defaultCenter();
            unsafe { center.postNotificationName_object(name, Some(window)) };
        }
    };
    if from != to {
        tell(from, ns_string!("NSWindowDidResignKeyNotification"));
    }
    tell(to, ns_string!("NSWindowDidBecomeKeyNotification"));
}

extern "C-unwind" fn has_keys(this: Object, _: Sel) -> Bool {
    let seen: bool = unsafe { msg_send![this, isVisible] };
    (seen && this == KEY.load(Ordering::Relaxed)).into()
}
extern "C-unwind" fn take_keys(this: Object, _: Sel) {
    give(this);
}
extern "C-unwind" fn show(this: Object, _: Sel, _: Object) {
    let _: () = unsafe { msg_send![this, orderFrontRegardless] };
    give(this);
}
extern "C-unwind" fn never(_: Object, _: Sel) -> Bool {
    Bool::NO
}
extern "C-unwind" fn stay(_: Object, _: Sel, _: Bool) {}
extern "C-unwind" fn same(_: Object, _: Sel, _: isize) -> Bool {
    Bool::YES
}

fn replace(class: &AnyClass, name: Sel, with: Imp, types: &std::ffi::CStr) {
    // SAFETY: each caller gives a function of the shape that `types` tells
    unsafe {
        class_replaceMethod(
            class as *const _ as *mut _,
            name,
            with,
            types.as_ptr().cast(),
        )
    };
}

/// Nobody sees this window, and the system never gives it the keys.
fn hide(window: &WebviewWindow) -> tauri::Result<()> {
    let it: Object = window.ns_window()?.cast();
    // SAFETY: it is a window, on the main thread, and the functions have the shapes that AppKit wants
    unsafe {
        let _: () = msg_send![it, setAlphaValue: 0.0f64];
        let _: () = msg_send![it, setIgnoresMouseEvents: true];
        // Mission Control would show it by its name. The small screen stays on every Space.
        let every = NSWindowCollectionBehavior::CanJoinAllSpaces;
        let on: NSWindowCollectionBehavior = msg_send![it, collectionBehavior];
        let hidden =
            NSWindowCollectionBehavior::Transient | NSWindowCollectionBehavior::IgnoresCycle;
        let _: () = msg_send![it, setCollectionBehavior: (on & every) | hidden];
        let class: &AnyClass = msg_send![it, class];
        let ask = |f: extern "C-unwind" fn(Object, Sel) -> Bool| transmute::<_, Imp>(f);
        replace(class, sel!(isKeyWindow), ask(has_keys), c"B@:");
        replace(class, sel!(canBecomeKeyWindow), ask(never), c"B@:");
        let take: extern "C-unwind" fn(Object, Sel) = take_keys;
        replace(
            class,
            sel!(makeKeyWindow),
            transmute::<_, Imp>(take),
            c"v@:",
        );
        let show: extern "C-unwind" fn(Object, Sel, Object) = show;
        let name = sel!(makeKeyAndOrderFront:);
        replace(class, name, transmute::<_, Imp>(show), c"v@:@");
    }
    // Behind other windows WebKit would stop to draw.
    window.with_webview(|view| {
        let view: Object = view.inner().cast();
        let _: () = unsafe { msg_send![view, _setWindowOcclusionDetectionEnabled: false] };
    })
}

pub fn begin(app: &AppHandle) {
    if !on() {
        return;
    }
    say("tray");
    if let Some(tray) = app.tray_by_id("heldby") {
        let _ = tray.set_visible(false);
    }
    // Neither in the Dock nor in front.
    let app_class: &AnyClass = unsafe {
        let all: Object = msg_send![class!(NSApplication), sharedApplication];
        msg_send![all, class]
    };
    let stay: extern "C-unwind" fn(Object, Sel, Bool) = stay;
    let same: extern "C-unwind" fn(Object, Sel, isize) -> Bool = same;
    let (stay, same) = unsafe { (transmute::<_, Imp>(stay), transmute::<_, Imp>(same)) };
    replace(app_class, sel!(activateIgnoringOtherApps:), stay, c"v@:B");
    replace(app_class, sel!(setActivationPolicy:), same, c"B@:q");
    for label in ["popover", "board"] {
        let window = app.get_webview_window(label).unwrap();
        hide(&window).unwrap();
        window.eval(include_str!("budget.js")).unwrap();
    }
    app.listen_any("budget", |event| {
        let said: String = serde_json::from_str(event.payload()).unwrap();
        println!("{said}");
    });
    let app = app.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            act(&app, &line);
        }
        // the script is gone, so this goes too
        panel::quit(&app);
    });
}

fn act(app: &AppHandle, wish: &str) {
    let window = |label: &str| app.get_webview_window(label).unwrap();
    let focus = |to: usize| app.run_on_main_thread(move || give(to as Object)).unwrap();
    match wish {
        "board" => {
            say("ask");
            panel::open_board(app, None);
        }
        "close" => window("board").close().unwrap(),
        // A pointer in the middle of the map, which the page cannot tell from a real one, and off it again.
        "point" => window("board").eval("{const {x,y,width,height}=document.querySelector('.map').getBoundingClientRect();dispatchEvent(new PointerEvent('pointermove',{clientX:x+width/2,clientY:y+height/2}))}").unwrap(),
        "leave" => window("board").eval("document.documentElement.dispatchEvent(new PointerEvent('pointerleave'))").unwrap(),
        "away" => focus(0),
        "back" => focus(window("board").ns_window().unwrap() as usize),
        // Only the port that was given at the start, as text for the field and nothing else.
        "type" => {
            let port = std::env::var("HELDBY_BUDGET_PORT").ok();
            if let Some(port) = port.and_then(|port| port.parse::<u16>().ok()) {
                window("popover").eval(format!("budget({port})")).unwrap();
            }
        }
        "scan" => {
            let began = Instant::now();
            let found = scan::scan().map_or(0, |scan| scan.procs.len());
            println!("scan {} {found}", began.elapsed().as_secs_f64() * 1000.0);
        }
        "pids" => pids(app),
        _ => {}
    }
}

/// The processes of this app and of its pages, after the CPU time of the commands that it ran, in ms.
fn pids(app: &AppHandle) {
    let (send, all) = std::sync::mpsc::channel();
    for label in ["popover", "board"] {
        let send = send.clone();
        let window = app.get_webview_window(label).unwrap();
        let ask = move |view: tauri::webview::PlatformWebview| {
            let view: Object = view.inner().cast();
            // SAFETY: WebKit has these since macOS 12
            let its: [i32; 3] = unsafe {
                let setup: Object = msg_send![view, configuration];
                let store: Object = msg_send![setup, websiteDataStore];
                [
                    msg_send![view, _webProcessIdentifier],
                    msg_send![view, _gpuProcessIdentifier],
                    msg_send![store, _networkProcessIdentifier],
                ]
            };
            send.send(its).unwrap();
        };
        window.with_webview(ask).unwrap();
    }
    drop(send);
    let mut all: Vec<i32> = all.iter().flatten().filter(|pid| *pid > 0).collect();
    all.push(std::process::id() as i32);
    all.sort();
    all.dedup();
    let all: Vec<String> = all.iter().map(i32::to_string).collect();
    // SAFETY: a plain struct that the call fills in
    let used = unsafe {
        let mut used: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_CHILDREN, &mut used);
        [used.ru_utime, used.ru_stime].map(|t| t.tv_sec as f64 * 1000.0 + t.tv_usec as f64 / 1000.0)
    };
    println!("pids {} {}", used[0] + used[1], all.join(" "));
}
