//! What the person chose. Only this writes settings.json.

use crate::logs;
use crate::scan::Fail;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::io::ErrorKind;
use std::path::PathBuf;
use std::str::FromStr;
use tauri_plugin_global_shortcut::{Modifiers, Shortcut};

/// The names are those of look.svelte.ts and logo.ts.
const TINTS: [&str; 6] = ["Ember", "Ocean", "Forest", "Grape", "Rose", "Mono"];
const LOGOS: [&str; 3] = ["Loose", "Grip", "Lift"];
const PLATES: [&str; 3] = ["night", "paper", "tone"];

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Settings {
    /// None = that of the computer, which only the page knows.
    pub language: Option<String>,
    pub shortcut: String,
    pub autostart: bool,
    pub sound: bool,
    /// None = that of the computer.
    pub theme: Option<String>,
    pub tint: String,
    /// The shape and its plate.
    pub logo: String,
    /// The logo and the tint that the pictures of `set_icon` show. "" = nobody knows.
    pub icon: String,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            language: None,
            shortcut: "Ctrl+Alt+P".into(),
            autostart: false,
            sound: true,
            theme: None,
            tint: "Ember".into(),
            logo: "Loose night".into(),
            icon: String::new(),
        }
    }
}

fn is_logo(name: &str) -> bool {
    let parts = name.split_once(' ');
    parts.is_some_and(|(shape, plate)| LOGOS.contains(&shape) && PLATES.contains(&plate))
}

/// Keys that nobody presses for something else: with fewer, writing or copying would stop in every other app.
fn usable(keys: &str) -> bool {
    Shortcut::from_str(keys).is_ok_and(|keys| {
        keys.mods.intersects(Modifiers::CONTROL | Modifiers::SUPER)
            && keys.mods.bits().count_ones() > 1
    })
}

impl Settings {
    /// What this version does not know is as it was at first.
    fn known(self) -> Settings {
        let old = Settings::default();
        let or = |fine: bool, name: String, old: String| if fine { name } else { old };
        let icon = |(logo, tint): (&str, &str)| is_logo(logo) && TINTS.contains(&tint);
        Settings {
            language: self.language.filter(|name| name == "en" || name == "th"),
            shortcut: or(usable(&self.shortcut), self.shortcut, old.shortcut),
            theme: self.theme.filter(|name| name == "light" || name == "dark"),
            tint: or(TINTS.contains(&&*self.tint), self.tint, old.tint),
            logo: or(is_logo(&self.logo), self.logo, old.logo),
            icon: or(
                self.icon.rsplit_once(' ').is_some_and(icon),
                self.icon,
                old.icon,
            ),
            ..self
        }
    }

    /// The logo and the tint, as `icon` has them.
    pub fn face(&self) -> String {
        format!("{} {}", self.logo, self.tint)
    }

    /// With these fields. Nonsense in one of them does not take the others with it.
    fn with(&self, change: &Map<String, Value>) -> Settings {
        let mut all = self.fields();
        for (key, value) in change {
            let old = all.insert(key.clone(), value.clone());
            if serde_json::from_value::<Settings>(all.clone().into()).is_err() {
                all.extend(old.map(|old| (key.clone(), old)));
            }
        }
        let all: Settings = serde_json::from_value(all.into()).unwrap_or_default();
        all.known()
    }

    fn fields(&self) -> Map<String, Value> {
        match serde_json::to_value(self) {
            Ok(Value::Object(all)) => all,
            _ => Map::new(),
        }
    }
}

/// What opens HeldBy again, and so its small screen, for a system that gives no keys to an app. None = this one does.
#[cfg(target_os = "linux")]
pub fn command() -> Option<String> {
    std::env::var_os("WAYLAND_DISPLAY")?;
    Some(opens(std::env::var("APPIMAGE").ok()))
}

#[cfg(target_os = "linux")]
fn opens(image: Option<String>) -> String {
    crate::rerun::quoted(&image.unwrap_or("heldby".into()))
}

#[cfg(not(target_os = "linux"))]
pub fn command() -> Option<String> {
    None
}

pub struct Store {
    file: PathBuf,
    /// All that is in the file, also what a newer version put there.
    all: Map<String, Value>,
    /// There is something in the file, and nobody can read it.
    broken: bool,
    pub now: Settings,
}

impl Store {
    /// file = "" when there is no folder for it, and then nothing is written.
    pub fn open(file: PathBuf) -> Store {
        let text = std::fs::read(&file);
        let none = matches!(&text, Err(e) if e.kind() == ErrorKind::NotFound);
        let all = text
            .ok()
            .and_then(|text| serde_json::from_slice(&text).ok());
        let broken = all.is_none() && !none;
        let all: Map<String, Value> = all.unwrap_or_default();
        Store {
            now: Settings::default().with(&all),
            file,
            all,
            broken,
        }
    }

    /// True once: makes the file that tells the next start it is not the first.
    pub fn first(&self) -> bool {
        let first = self.file.has_root() && !self.file.exists();
        if first {
            let _ = logs::save(&self.file, "{}").inspect_err(|e| eprintln!("settings: {e}"));
        }
        first
    }

    /// `system` makes the computer follow, from the first to the second. When one of the two fails, all is as before.
    pub fn set(
        &mut self,
        change: &Map<String, Value>,
        system: impl Fn(&Settings, &Settings) -> Result<(), Fail>,
    ) -> Result<Settings, Fail> {
        let next = self.now.with(change);
        system(&self.now, &next)?;
        // Only what was changed: the rest can have a value that only a newer version knows.
        let mut fields = next.fields();
        fields.retain(|key, _| change.contains_key(key));
        if let Err(e) = self.save(fields) {
            let _ = system(&next, &self.now);
            return Err(Fail::new("not_saved", e));
        }
        self.now = next.clone();
        Ok(next)
    }

    /// Makes the pictures for `shows`, unless another logo was chosen since then.
    pub fn draw(
        &mut self,
        shows: &str,
        draw: impl FnOnce() -> Result<(), Fail>,
    ) -> Result<Settings, Fail> {
        if shows != self.now.face() {
            return Ok(self.now.clone());
        }
        let done = draw();
        let icon = if done.is_ok() { shows } else { "" };
        let icon = [("icon".to_string(), icon.into())];
        let saved = self.set(&icon.into_iter().collect(), |_, _| Ok(()));
        done.and(saved)
    }

    fn save(&mut self, fields: Map<String, Value>) -> std::io::Result<()> {
        if self.broken {
            logs::aside(&self.file)?;
            self.broken = false;
        }
        let mut all = self.all.clone();
        all.extend(fields);
        logs::save(&self.file, serde_json::to_string_pretty(&all)?)?;
        self.all = all;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn quiet(_: &Settings, _: &Settings) -> Result<(), Fail> {
        Ok(())
    }

    fn json(file: &std::path::Path) -> Value {
        serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
    }

    #[test]
    fn it_opens_with_whatever_is_in_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("new folder/settings.json");
        let store = Store::open(file.clone());
        assert!(!file.exists() && store.first() && file.exists() && !store.first());
        assert_eq!(store.now, Settings::default());
        let mine = Settings {
            sound: false,
            tint: "Rose".into(),
            ..Default::default()
        };
        for (text, want) in [
            ("{}", Settings::default()),
            ("", Settings::default()),
            ("{\"sound\":", Settings::default()),
            ("[1]", Settings::default()),
            ("null", Settings::default()),
            ("\u{0}\u{1}", Settings::default()),
            (r#"{"sound":false,"tint":"Rose"}"#, mine.clone()),
            // one with nonsense in it does not take the others with it
            (
                r#"{"sound":false,"tint":"Rose","logo":7,"language":[]}"#,
                mine.clone(),
            ),
            (
                r#"{"sound":false,"tint":"Rose","new":{"a":1}}"#,
                mine.clone(),
            ),
        ] {
            std::fs::write(&file, text).unwrap();
            let store = Store::open(file.clone());
            assert!(!store.first());
            assert_eq!(store.now, want, "{text}");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
        }
        // no folder: nothing lands in the one that HeldBy runs in, and it is not the first start every time
        let store = Store::open("settings.json".into());
        assert!(!store.first() && !std::path::Path::new("settings.json").exists());
    }

    #[test]
    fn a_name_that_nobody_knows_is_as_it_was_at_first() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let odd =
            r#"{"language":"xx","theme":"pink","tint":"Neon","logo":"Loose neon","shortcut":"P"}"#;
        std::fs::write(&file, odd).unwrap();
        assert_eq!(Store::open(file.clone()).now, Settings::default());
        for logo in [
            "Neon night",
            "Loose",
            "",
            "Loose night night",
            "night Loose",
        ] {
            let odd = Settings {
                logo: logo.into(),
                ..Default::default()
            };
            assert_eq!(odd.known(), Settings::default(), "{logo}");
        }
        // every name of the page is known here
        let page = include_str!("../../src/look.svelte.ts");
        let logo = include_str!("../../src/logo.ts");
        let list = |all: &[&str]| format!("['{}']", all.join("', '"));
        assert!(page.contains(&format!("TINTS = {}", list(&TINTS))));
        assert!(logo.contains(&format!("LOGOS = {}", list(&LOGOS))));
        assert!(logo.contains(&format!("PLATES = {}", list(&PLATES))));
        for (shape, plate) in LOGOS.iter().flat_map(|s| PLATES.map(|p| (*s, p))) {
            let one = Settings {
                language: Some("th".into()),
                theme: Some("dark".into()),
                tint: "Mono".into(),
                logo: format!("{shape} {plate}"),
                ..Default::default()
            };
            assert_eq!(one.clone().known(), one);
        }
    }

    #[test]
    fn a_shortcut_takes_no_key_from_other_apps() {
        for keys in [
            "Ctrl+Alt+P",
            "Super+Shift+Digit5",
            "Ctrl+Shift+Space",
            "Ctrl+Super+F5",
        ] {
            assert!(usable(keys), "{keys}");
        }
        for keys in [
            "",
            "P",
            "Ctrl+C",
            "Shift+A",
            "Alt+Shift+P",
            "Ctrl+Alt",
            "Ctrl+Alt+Nope",
            "F5",
        ] {
            assert!(!usable(keys), "{keys}");
        }
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn the_command_for_wayland_can_be_pasted() {
        assert_eq!(opens(None), "heldby");
        let image = "/home/ann/My apps/HeldBy.AppImage";
        assert_eq!(opens(Some(image.into())), format!("'{image}'"));
    }

    fn one(key: &str, value: impl Into<Value>) -> Map<String, Value> {
        [(key.to_string(), value.into())].into_iter().collect()
    }

    #[test]
    fn a_change_is_in_the_file_with_all_that_was_there() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        // of a newer version, with a colour that nobody knows here
        std::fs::write(&file, r#"{"tint":"Neon","new":{"a":1}}"#).unwrap();
        let mut store = Store::open(file.clone());
        let now = store.set(&one("sound", false), quiet).unwrap();
        assert_eq!((now.sound, &*now.tint, &now), (false, "Ember", &store.now));
        let want = serde_json::json!({"tint": "Neon", "new": {"a": 1}, "sound": false});
        assert_eq!(json(&file), want);
        // another one comes on top of it
        assert!(!store.set(&one("theme", "dark"), quiet).unwrap().sound);
        assert_eq!(
            (&json(&file)["sound"], &json(&file)["theme"]),
            (&false.into(), &"dark".into())
        );
        assert_eq!(Store::open(file.clone()).now, store.now);
        // written beside it first
        assert!(!dir.path().join("settings.new").exists());
        // what a page made up changes nothing
        assert_eq!(
            store.set(&one("tint", "Pink"), quiet).unwrap().tint,
            "Ember"
        );
        assert!(store.set(&one("theme", 7), quiet).is_ok());
        store.set(&one("other", 7), quiet).unwrap();
        assert_eq!(
            (&json(&file)["theme"], json(&file).get("other")),
            (&"dark".into(), None)
        );
    }

    #[test]
    fn a_file_that_nobody_can_read_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        std::fs::write(&file, "{\"sound\":").unwrap();
        let mut store = Store::open(file.clone());
        for sound in [false, true] {
            store.set(&one("sound", sound), quiet).unwrap();
            let old = std::fs::read_to_string(dir.path().join("settings.old"));
            assert_eq!(old.unwrap(), "{\"sound\":");
            assert_eq!(json(&file)["sound"], sound);
        }
    }

    #[test]
    fn keys_of_another_app_leave_the_old_ones() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        std::fs::write(&file, "{}").unwrap();
        let mut store = Store::open(file.clone());
        let held = RefCell::new("Ctrl+Alt+P".to_string());
        let system = |_: &Settings, to: &Settings| {
            if to.shortcut == "Ctrl+Alt+T" {
                return Err(Fail::new("shortcut_taken", &to.shortcut));
            }
            *held.borrow_mut() = to.shortcut.clone();
            Ok(())
        };
        let with = |keys: &str| one("shortcut", keys);
        let fail = store.set(&with("Ctrl+Alt+T"), system).unwrap_err();
        assert_eq!((fail.code, &*fail.detail), ("shortcut_taken", "Ctrl+Alt+T"));
        let both = |store: &Store, keys: &str| {
            assert_eq!((&*store.now.shortcut, &**held.borrow()), (keys, keys));
        };
        both(&store, "Ctrl+Alt+P");
        assert_eq!(Store::open(file.clone()).now, Settings::default());

        // not saved: the computer goes back too
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir_all(file.join("x")).unwrap();
        let fail = store.set(&with("Ctrl+Alt+K"), system).unwrap_err();
        assert_eq!(fail.code, "not_saved");
        both(&store, "Ctrl+Alt+P");
        std::fs::remove_dir_all(&file).unwrap();
        store.set(&with("Ctrl+Alt+K"), system).unwrap();
        both(&store, "Ctrl+Alt+K");
    }

    #[test]
    fn it_remembers_which_logo_the_files_show() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut store = Store::open(file.clone());
        let icon = || Store::open(file.clone()).now.icon;
        assert_eq!(icon(), "");
        let drawn = RefCell::new(vec![]);
        let draw = |shows: &'static str| {
            let drawn = &drawn;
            move || {
                drawn.borrow_mut().push(shows);
                Ok(())
            }
        };
        store.set(&one("logo", "Grip paper"), quiet).unwrap();
        // an older one that comes late does not win
        let old = "Loose night Ember";
        assert_eq!(store.draw(old, draw(old)).unwrap().icon, "");
        let new = "Grip paper Ember";
        assert_eq!(store.draw(new, draw(new)).unwrap().icon, new);
        assert_eq!((&*drawn.borrow(), &*icon()), (&vec![new], new));
        // one of the two files may be new now, so nobody knows
        let fail = store.draw(new, || Err(Fail::new("icon", "full")));
        assert_eq!(fail.unwrap_err().detail, "full");
        assert_eq!((&*store.now.icon, &*icon()), ("", ""));
        let odd = Settings {
            icon: "Loose night Pink".into(),
            ..Default::default()
        };
        assert_eq!(odd.known().icon, "");
    }
}
