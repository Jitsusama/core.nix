//! The marks of the quests workers began, read: whether any worker
//! began one quest, asked of the disk for that quest alone, and
//! every worker's marks listed once, for a reader that asks of many
//! quests at a time. A node with 35 links, at rest, listed the
//! workers' folders 6,679 times a minute while it read one quest
//! at a time: once for each quest a round of its links' judging
//! asked of, each worker's folder then asked for that quest's mark.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{Places, is_quest, may_be_machine};

/// A fault met looking at the workers' marks, kept to be said again:
/// its kind and its words, which name what couldn't be looked at.
type Fault = (io::ErrorKind, String);

/// One worker's folder of marks with the names in it, or none where
/// they couldn't be listed.
type Folder = (PathBuf, Option<BTreeSet<OsString>>);

/// Every worker's marks of the quests it began, as one listing found
/// them ([`Places::begun_listed`]). Whether any worker began a quest
/// is answered from it as [`Places::begun_read`] answers, and the
/// disk is asked only of a folder that names the quest, whether its
/// mark stands, and of one whose names couldn't be listed. So it
/// answers no mark for a quest that a folder which can be listed
/// and not looked into doesn't name, where the one-quest read can't
/// say. A mark written since the listing is none to it, where its
/// folder didn't name its quest then or wasn't there, until that
/// worker's marks are listed again ([`Self::again`]). It holds every
/// name in every worker's folder, and a mark is kept for good: what
/// a listing costs grows with the marks kept.
#[derive(Debug)]
pub struct BegunListed {
    /// This machine's state, which what couldn't be looked at is said
    /// as lying under.
    state: PathBuf,
    /// The workers' folders in the order listed, and in a folder's
    /// place the fault that kept it from being named.
    workers: Vec<Result<Folder, Fault>>,
}

impl BegunListed {
    /// Whether any worker began quest `id`, by this listing: as
    /// [`Places::begun_read`] says it of the marks as they were
    /// listed, a mark found being the answer whatever else failed.
    ///
    /// # Errors
    ///
    /// As [`Places::begun_read`], of a fault met as the workers'
    /// marks were listed or as a folder is asked for `id`'s mark.
    pub fn began(&self, id: &str) -> io::Result<bool> {
        if !is_quest(id) {
            return Ok(false);
        }
        any_marked(self.workers.iter().map(|worker| match worker {
            Ok((_, Some(names))) if !names.contains(OsStr::new(id)) => Ok(false),
            Ok((folder, _)) => marked(&self.state, folder, id),
            Err((kind, why)) => Err(io::Error::new(*kind, why.clone())),
        }))
    }

    /// Lists worker `worker`'s marks again, as they stand now, in
    /// place of what this held of them: for a reader that has since
    /// read that worker's gifts, as a worker's mark of a quest it
    /// begins is written before its gift of the quest
    /// ([`Places::begin_for`]), so a gift read after the marks were
    /// listed may be one whose mark they lack. A folder this didn't
    /// hold, as it wasn't there, is held from now. A name that can
    /// be no machine's has no folder of marks, and nothing is listed
    /// for it.
    pub fn again(&mut self, worker: &str) {
        if !may_be_machine(worker) {
            return;
        }
        let folder = self.state.join("begun").join(worker);
        let listed = named(&folder);
        let held = self.workers.iter_mut().find_map(|held| match held {
            Ok((path, names)) if *path == folder => Some(names),
            _ => None,
        });
        if let Some(names) = held {
            *names = listed;
        } else {
            self.workers.push(Ok((folder, listed)));
        }
    }
}

/// `error`, met looking at `path`, said with where `path` lies under
/// `state`.
fn at(state: &Path, path: &Path, error: &io::Error) -> io::Error {
    let path = path.strip_prefix(state).unwrap_or(path);
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

/// Whether `error` says a name isn't there, or hangs from what is no
/// folder.
fn absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// Whether quest `id`'s mark stands in `folder`, one worker's marks:
/// a name that isn't there, or that hangs from what is no folder, is
/// no mark. A fault says what couldn't be looked at as it lies under
/// `state`: the mark where its folder can be looked into, and else
/// the folder.
fn marked(state: &Path, folder: &Path, id: &str) -> io::Result<bool> {
    let mark = folder.join(id);
    match fs::metadata(&mark) {
        Ok(_) => Ok(true),
        Err(error) if absent(&error) => Ok(false),
        Err(error) => {
            let looked_into = fs::metadata(folder.join(".")).is_ok();
            let unlooked = if looked_into { mark.as_path() } else { folder };
            Err(at(state, unlooked, &error))
        }
    }
}

/// The names in `folder`, one worker's marks: none where it isn't
/// there or is no folder, and no word of them where it can't be
/// listed, each or all.
fn named(folder: &Path) -> Option<BTreeSet<OsString>> {
    match fs::read_dir(folder) {
        Ok(marks) => marks
            .map(|mark| mark.map(|mark| mark.file_name()))
            .collect::<io::Result<_>>()
            .ok(),
        Err(error) if absent(&error) => Some(BTreeSet::new()),
        Err(_) => None,
    }
}

/// Whether any of `looks` found a mark, each one worker's folder
/// asked for it: one found is the answer whatever else failed, and
/// with none found the first fault is.
fn any_marked(looks: impl Iterator<Item = io::Result<bool>>) -> io::Result<bool> {
    let mut unread = None;
    for looked in looks {
        match looked {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(fault) => unread = unread.or(Some(fault)),
        }
    }
    unread.map_or(Ok(false), Err)
}

impl Places {
    /// The workers' folders of the marks of quests they began, in
    /// the order listed, none where no worker began one. Where the
    /// folders can't be listed, each or all, the fault stands in a
    /// folder's place, said of the marks' own folder.
    fn begun_folders(&self) -> Vec<io::Result<PathBuf>> {
        let begun = self.state.join("begun");
        let fault = |error: &io::Error| at(&self.state, &begun, error);
        match fs::read_dir(&begun) {
            Ok(workers) => workers
                .map(|worker| {
                    worker
                        .map(|worker| worker.path())
                        .map_err(|error| fault(&error))
                })
                .collect(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(error) => vec![Err(fault(&error))],
        }
    }

    /// Whether any worker began quest `id` ([`Self::began`]). A mark
    /// that can't be looked at reads as none here, as it always has:
    /// [`Self::begun_read`] says so instead.
    #[must_use]
    pub fn begun(&self, id: &str) -> bool {
        self.begun_read(id).unwrap_or(false)
    }

    /// Whether any worker began quest `id`, for a reader that must
    /// not take a mark it couldn't look at as no mark: one found is
    /// the answer whatever else failed, and a name that isn't there,
    /// or that hangs from what is no folder, is no mark.
    ///
    /// # Errors
    ///
    /// When no mark was found and the workers' marks couldn't be
    /// listed, or one of them couldn't be looked at: the first such
    /// fault, saying what couldn't be looked at as it lies under this
    /// machine's state. That is the marks' folder or one worker's
    /// where the fault is its own, so it reads the same whichever
    /// quest was asked of, and a mark's own path only where its
    /// worker's folder can be looked into.
    pub fn begun_read(&self, id: &str) -> io::Result<bool> {
        if !is_quest(id) {
            return Ok(false);
        }
        let folders = self.begun_folders().into_iter();
        any_marked(folders.map(|folder| marked(&self.state, &folder?, id)))
    }

    /// Every worker's marks of the quests it began, listed now, for a
    /// reader that asks of many quests and may answer each by what
    /// one listing found ([`BegunListed::began`]): the marks' folder
    /// is listed once and each worker's once, where
    /// [`Self::begun_read`] lists the first and asks each worker's
    /// for a mark, for every quest. What can't be listed is kept as
    /// the fault it is, to be said for each quest asked of.
    #[must_use]
    pub fn begun_listed(&self) -> BegunListed {
        let workers = self.begun_folders().into_iter().map(|folder| match folder {
            Ok(folder) => {
                let names = named(&folder);
                Ok((folder, names))
            }
            Err(error) => Err((error.kind(), error.to_string())),
        });
        BegunListed {
            state: self.state.clone(),
            workers: workers.collect(),
        }
    }
}
