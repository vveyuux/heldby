//! The files with what the programs print that HeldBy started again.

use crate::rerun::{self, Set};
use crate::scan::{self, Scan};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Id = (u32, u64);

/// A longer file is emptied.
const MOST: u64 = 5 * 1024 * 1024;

pub struct Logs {
    dir: PathBuf,
    /// Who writes in the log of this port.
    sets: Vec<(u16, Set)>,
    /// What is in the file with their pids.
    saved: String,
}

/// Writes all of the file, or leaves the one that is there.
pub fn save(file: &Path, text: impl AsRef<[u8]>) -> std::io::Result<()> {
    // the system told no folder, so it would land in the one that HeldBy runs in
    if !file.has_root() {
        return Err(std::io::ErrorKind::NotFound.into());
    }
    std::fs::create_dir_all(file.parent().unwrap_or(file))?;
    let new = file.with_extension("new");
    std::fs::write(&new, text)?;
    std::fs::rename(new, file)
}

/// For a file that nobody can read: it gets another name, so that `save` does not write over it.
pub fn aside(file: &Path) -> std::io::Result<()> {
    let name = |n: u32| match n {
        1 => file.with_extension("old"),
        n => file.with_extension(format!("old{n}")),
    };
    let free = (1..).map(name).find(|old| !old.exists());
    std::fs::rename(file, free.unwrap_or_default())
}

fn empty(file: &Path) {
    let file = std::fs::OpenOptions::new().write(true).open(file);
    // someone still writes in it, so it is not deleted: that would only hide what it takes
    let _ = file.and_then(|file| file.set_len(0));
}

fn cap(file: &Path) {
    if file.metadata().is_ok_and(|m| m.len() > MOST) {
        empty(file);
    }
}

impl Logs {
    /// Deletes the logs from before that nobody writes in any more. dir = "" when there is no folder for them.
    pub fn new(dir: &Path) -> Logs {
        let _ = std::fs::create_dir_all(dir);
        let mut logs = Logs {
            dir: dir.into(),
            sets: vec![],
            saved: String::new(),
        };
        let old = std::fs::read(logs.pids()).ok();
        let old = old.and_then(|text| serde_json::from_slice(&text).ok());
        // Nobody can say who still writes: then all are emptied, and that file stays until there is a new start.
        let broken = old.is_none() && logs.pids().exists();
        let old: BTreeMap<u16, Vec<Id>> = old.unwrap_or_default();
        for (port, ids) in old {
            let all = ids.into_iter().filter_map(|(pid, at)| {
                // on Linux it can be another second after HeldBy starts again
                let now = scan::started(pid).filter(|now| now.abs_diff(at) <= 2)?;
                Some((pid, now))
            });
            let all: Vec<Id> = all.collect();
            if let Some((id, _)) = all.first() {
                let set = Set {
                    id: *id,
                    ended: std::sync::Arc::new(true.into()),
                    from: 0,
                    all,
                    ask: None,
                    force: vec![],
                };
                logs.sets.push((port, set));
            }
        }
        for (port, file) in logs.files() {
            if broken {
                empty(&file);
            } else if logs.sets.iter().any(|(own, _)| *own == port) {
                cap(&file);
            } else {
                let _ = std::fs::remove_file(file);
            }
        }
        if !broken {
            logs.save();
        }
        logs
    }

    fn pids(&self) -> PathBuf {
        self.dir.join("rerun.json")
    }

    /// Empty when there is no folder for it, and then `rerun` writes none.
    pub fn file(&self, port: u16) -> PathBuf {
        if !self.dir.has_root() {
            return PathBuf::new();
        }
        self.dir.join(format!("rerun-{port}.log"))
    }

    fn files(&self) -> Vec<(u16, PathBuf)> {
        let all = std::fs::read_dir(&self.dir).into_iter().flatten().flatten();
        let log = |file: std::fs::DirEntry| {
            let name = file.file_name().into_string().ok()?;
            let port = name.strip_prefix("rerun-")?.strip_suffix(".log")?;
            Some((port.parse().ok()?, file.path()))
        };
        all.filter_map(log).collect()
    }

    /// Only pids and when they started: what else is known of them stays in memory.
    fn save(&mut self) {
        let mut all: BTreeMap<u16, Vec<Id>> = BTreeMap::new();
        for (port, set) in &self.sets {
            all.entry(*port).or_default().extend(&set.all);
        }
        let text = serde_json::to_string(&all).unwrap_or_default();
        if text != self.saved && save(&self.pids(), &text).is_ok() {
            self.saved = text;
        }
    }

    /// What a start opened until now.
    pub fn seen(&mut self, port: u16, set: &Set) {
        self.sets.retain(|(_, old)| old.id != set.id);
        // an app that the system opened has no log
        if !set.all.is_empty() {
            self.sets.push((port, set.clone()));
            self.save();
        }
    }

    /// Is there someone who can write in a log?
    pub fn busy(&self) -> bool {
        !self.sets.is_empty()
    }

    /// Keeps the logs short, and forgets who ended.
    pub fn check(&mut self, scan: &Scan) {
        self.sets.retain_mut(|(_, set)| {
            rerun::grow(set, scan);
            let runs = |(pid, at): &Id| scan.procs.get(pid).is_some_and(|p| p.started == *at);
            set.all.retain(runs);
            !set.all.is_empty()
        });
        self.sets
            .iter()
            .for_each(|(port, _)| cap(&self.file(*port)));
        self.save();
    }

    pub fn empty(&self) {
        self.files().iter().for_each(|(_, file)| empty(file));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This test itself, which surely runs.
    fn me() -> Id {
        let pid = std::process::id();
        (pid, scan::started(pid).unwrap())
    }

    fn set(id: Id) -> Set {
        Set {
            id: id.0,
            ended: Default::default(),
            from: 0,
            all: vec![id],
            ask: None,
            force: vec![],
        }
    }

    #[test]
    fn a_log_stays_while_someone_writes_in_it() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let size = |port: u16| {
            let file = dir.join(format!("rerun-{port}.log"));
            file.metadata().ok().map(|m| m.len())
        };
        let write = |port: u16, len: u64| {
            let file = std::fs::File::create(dir.join(format!("rerun-{port}.log")));
            file.unwrap().set_len(len).unwrap();
        };
        let (pid, at) = me();
        let mut logs = Logs::new(dir);
        assert!(!logs.busy());
        logs.seen(3000, &set((pid, at)));
        logs.seen(3001, &set((1 << 30, 100)));
        logs.seen(
            3001,
            &Set {
                all: vec![],
                ..set((0, 0))
            },
        );
        assert!(logs.busy());
        for port in 3000..3003 {
            write(port, 100);
        }
        // HeldBy starts again
        let logs = Logs::new(dir);
        assert_eq!(
            [size(3000), size(3001), size(3002)],
            [Some(100), None, None]
        );
        assert_eq!(logs.saved, format!("{{\"3000\":[[{pid},{at}]]}}"));
        assert_eq!(std::fs::read_to_string(logs.pids()).unwrap(), logs.saved);
        assert!(logs.busy());

        // the start time moved by a second on Linux, 3 seconds is someone else
        for (off, stays) in [(2, true), (3, false)] {
            write(3000, MOST + 1);
            let ids = format!("{{\"3000\":[[{pid},{}]]}}", at - off);
            std::fs::write(dir.join("rerun.json"), ids).unwrap();
            assert_eq!(Logs::new(dir).busy(), stays);
            // too long, and still in use
            assert_eq!(size(3000), stays.then_some(0));
        }
        // nobody can say who writes in it, not even the next time
        std::fs::write(dir.join("rerun.json"), "{").unwrap();
        for _ in 0..2 {
            write(3000, 100);
            assert!(!Logs::new(dir).busy());
            assert_eq!(size(3000), Some(0));
        }
        // without a folder there is no log
        let mut logs = Logs::new(Path::new(""));
        assert_eq!(logs.file(3000), Path::new(""));
        logs.seen(3000, &set((pid, at)));
        assert!(!Path::new("rerun.json").exists());
    }

    #[test]
    fn a_long_log_is_emptied() {
        let dir = tempfile::tempdir().unwrap();
        let mut logs = Logs::new(dir.path());
        logs.seen(3000, &set(me()));
        logs.seen(3001, &set((1 << 30, 100)));
        let file = logs.file(3000);
        let len = || file.metadata().unwrap().len();
        for (size, want) in [(MOST, MOST), (MOST + 1, 0)] {
            std::fs::File::create(&file).unwrap().set_len(size).unwrap();
            logs.check(&scan::scan().ok().unwrap());
            assert_eq!(len(), want);
        }
        assert_eq!(logs.sets.len(), 1);
        std::fs::write(&file, "text").unwrap();
        logs.empty();
        assert_eq!(len(), 0);
    }
}
