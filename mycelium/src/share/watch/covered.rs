//! The records' store heard by one root, in the place of a path a
//! record.
//!
//! macOS's file-events stream is told to watch each path's own root, and
//! for as long as it runs it holds open a descriptor for the path and
//! for every folder above it. A watch of one path a record so held some
//! twelve descriptors a record a link, which took a Mac's node past the
//! 10,240 its system counts to as it starts a program with a pipe:
//! nothing the node started so began. A stream hears everything under a
//! path it is given at no cost a folder, so on a Mac the store is given
//! once, whole, and a record under it costs the watcher nothing.
//!
//! The root hears every record of the machine, this end's or not. What
//! it hears of a record this end doesn't watch is let go as the watcher
//! tells of it, by the first name of its path under the store, before
//! anything is kept of it. A record that is a link out of the store is
//! not under the root as the system sees it, so it is watched by its
//! own path, and said. Linux's watch holds no descriptor a path, and a
//! root there would hear every record of the machine for nothing, so it
//! names each record, as it did.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock, mpsc};

use notify::event::ModifyKind;
use notify::{EventKind, RecursiveMode};

use super::{Watch, alters};
use crate::watching::Answer;

/// Whether a watch on this system hears the records' store by one root.
pub(super) const HERE: bool = cfg!(target_os = "macos");

/// What the watcher heard.
pub(super) enum Heard {
    /// Something changed at this path.
    At(PathBuf),
    /// The watch failed or overflowed, so anything may have changed.
    Anything,
}

/// The records one root hears for a watch, which the watcher's own
/// thread reads to let the rest go.
pub(super) struct Wanted {
    /// The store, as the watch names it.
    root: PathBuf,
    /// The store with every link in it resolved, once it is there.
    resolved: Option<PathBuf>,
    /// The records this end watches, by their quests' ids.
    records: BTreeSet<String>,
}

impl Wanted {
    /// The `records` wanted of the store at `root`, which the system
    /// may name as `resolved`.
    pub(super) fn holding(root: PathBuf, resolved: Option<PathBuf>, records: &[&str]) -> Self {
        Self {
            root,
            resolved,
            records: records.iter().map(|id| (*id).to_owned()).collect(),
        }
    }

    /// Whether a change of `kind` at `path` is let go unheard: one in a
    /// record under the store that isn't wanted, and one at the store's
    /// own folder unless it is the store gone. What lies outside the
    /// store is heard. Nothing is allocated to say so.
    pub(super) fn drops(&self, path: &Path, kind: EventKind) -> bool {
        let under = |root: &Path| path.strip_prefix(root).ok();
        let Some(within) = under(&self.root).or_else(|| under(self.resolved.as_deref()?)) else {
            return false;
        };
        match within.iter().next() {
            Some(first) => !first.to_str().is_some_and(|id| self.records.contains(id)),
            None => !matches!(
                kind,
                EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_))
            ),
        }
    }
}

/// How a watch that hears the records' store by one root stands.
pub(super) struct Covered {
    /// The records it watches, shared with the watcher's thread.
    wanted: Arc<RwLock<Wanted>>,
    /// Whether the watcher holds the store's root, watched.
    rooted: bool,
    /// The records watched by their own paths, each a link out of the
    /// store.
    alone: BTreeSet<String>,
}

impl Covered {
    /// One for the store at `root`, wanting no record and holding no
    /// root.
    pub(super) fn of(root: &Path) -> Self {
        Self {
            wanted: Arc::new(RwLock::new(Wanted::holding(root.to_owned(), None, &[]))),
            rooted: false,
            alone: BTreeSet::new(),
        }
    }
}

/// What a watcher tells a [`Watch`].
pub(super) struct Hears {
    /// Where what it hears goes.
    tells: mpsc::Sender<Heard>,
    /// The records wanted of a store heard by one root, where it is.
    wanted: Option<Arc<RwLock<Wanted>>>,
}

impl Hears {
    /// A watcher's telling to `tells`, letting go what `covered` doesn't
    /// want of its store.
    pub(super) fn telling(tells: mpsc::Sender<Heard>, covered: Option<&Covered>) -> Self {
        let wanted = covered.map(|covered| Arc::clone(&covered.wanted));
        Self { tells, wanted }
    }
}

impl notify::EventHandler for Hears {
    fn handle_event(&mut self, event: notify::Result<notify::Event>) {
        let heard = match event {
            Err(_) => vec![Heard::Anything],
            Ok(event) if event.need_rescan() => vec![Heard::Anything],
            // A file opened or read holds nothing new; a look's own reads
            // would otherwise bring another look.
            Ok(event) if !alters(event.kind) => Vec::new(),
            Ok(event) => {
                let kind = event.kind;
                let wanted = self.wanted.as_ref();
                let wanted = wanted.map(|all| all.read().unwrap_or_else(PoisonError::into_inner));
                let dropped =
                    |path: &PathBuf| wanted.as_ref().is_some_and(|all| all.drops(path, kind));
                let kept = event.paths.into_iter().filter(|path| !dropped(path));
                kept.map(Heard::At).collect()
            }
        };
        for heard in heard {
            // Nobody hears once the link has gone; the watcher goes with
            // it.
            let _ = self.tells.send(heard);
        }
    }
}

impl Watch {
    /// Splits `records`, each there, into those the store's one root
    /// hears and those watched by their own paths: all of them the
    /// second where the store is heard by no root, and only a record
    /// that is a link out of the store where it is, which is said as
    /// it is first found. Each is wanted of the root from now on.
    pub(super) fn under_the_root<'a>(
        &mut self,
        records: Vec<&'a str>,
    ) -> (Vec<&'a str>, Vec<&'a str>) {
        let Some(covered) = self.covered.as_mut() else {
            return (Vec::new(), records);
        };
        let linked = |id: &&str| {
            fs::symlink_metadata(self.records.path.join(id))
                .is_ok_and(|at| at.file_type().is_symlink())
        };
        let (alone, under): (Vec<&str>, Vec<&str>) = records.into_iter().partition(linked);
        let mut wanted = covered
            .wanted
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        wanted.resolved.clone_from(&self.records.resolved);
        let all = under.iter().chain(&alone);
        wanted.records.extend(all.map(|id| (*id).to_owned()));
        drop(wanted);
        for id in &alone {
            if covered.alone.insert((*id).to_owned()) {
                said!(
                    "hypha {id}'s record is a link that leads out of the records' folder, \
                     so it is watched by its own path"
                );
            }
        }
        (under, alone)
    }

    /// The store's root, to put to the watcher ahead of a batch whose
    /// records `under` it hears, where the watcher doesn't hold it
    /// watched; else nothing.
    pub(super) fn root_to_ask(&self, under: &[&str]) -> Vec<(PathBuf, RecursiveMode)> {
        match &self.covered {
            Some(covered) if !covered.rooted && !under.is_empty() => {
                vec![(self.records.path.clone(), RecursiveMode::Recursive)]
            }
            _ => Vec::new(),
        }
    }

    /// Keeps what the watcher answered of the store's root, where a
    /// batch asked for it, and answers how each record under the root
    /// stands by it.
    pub(super) fn root_answered(&mut self, answer: Option<Answer>) -> Answer {
        let Some(covered) = self.covered.as_mut() else {
            return Answer::Refused;
        };
        if let Some(answer) = answer {
            covered.rooted = answer == Answer::Watched;
            return answer;
        }
        if covered.rooted {
            Answer::Watched
        } else {
            Answer::Refused
        }
    }

    /// Takes the store's root as held unheard, so the next batch with
    /// a record under it asks the watcher for it again: only the
    /// watcher says whether its stream runs.
    pub(super) fn unroot(&mut self) {
        if let Some(covered) = self.covered.as_mut() {
            covered.rooted = false;
        }
    }

    /// Whether `path` is the store a root hears, heard gone, as a
    /// change told at the store itself is: each record under it is
    /// then watched no longer and heard to change, and the root is
    /// asked for again as the first of them is looked at.
    pub(super) fn root_gone(&mut self, path: &Path) -> bool {
        let Some(covered) = self.covered.as_mut() else {
            return false;
        };
        if path != self.records.path && self.records.resolved.as_deref() != Some(path) {
            return false;
        }
        covered.rooted = false;
        let wanted = covered
            .wanted
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        let under = wanted
            .records
            .iter()
            .filter(|id| !covered.alone.contains(*id));
        self.beats += 1;
        for id in under {
            if self.records_watched.remove(id) {
                self.records_stale.insert(id.clone());
            }
            self.records_heard.insert(id.clone(), self.beats);
            self.records_changed.insert(id.clone());
        }
        true
    }

    /// Wants quest `id`'s record of the store's root no longer,
    /// answering whether the root was what heard it, so the watcher
    /// holds no path of its own to give back.
    pub(super) fn let_go(&mut self, id: &str) -> bool {
        let Some(covered) = self.covered.as_mut() else {
            return false;
        };
        let mut wanted = covered
            .wanted
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        wanted.records.remove(id);
        !covered.alone.remove(id)
    }
}

#[cfg(test)]
impl Watch {
    /// A watch that hears `records` by one root whatever the system,
    /// by `counting`, as [`Watch::counted`] makes one.
    pub(in crate::share) fn counted_under_one_root(
        scratch: PathBuf,
        records: PathBuf,
        counting: impl notify::Watcher + Send + 'static,
    ) -> Self {
        Self::watched_by(scratch, records, true, |_| {
            let watcher: Box<dyn notify::Watcher + Send> = Box::new(counting);
            Ok(watcher)
        })
    }

    /// A watch that hears `records` by one root whatever the system,
    /// by the system's own watcher.
    pub(in crate::share) fn under_one_root(scratch: PathBuf, records: PathBuf) -> Self {
        Self::watched_by(scratch, records, true, |hears| {
            let watcher = crate::watching::watcher(hears)?;
            Ok(super::super::remade::Remade::boxed(watcher))
        })
    }
}
