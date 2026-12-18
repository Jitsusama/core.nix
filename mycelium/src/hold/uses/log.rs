//! The bytes a session's own log holds.
//!
//! Pi keeps each session's log as one file named for it,
//! `<time>_<id>.jsonl`, in a folder of the one it keeps its sessions
//! in that is named for where the session began, or in that one
//! itself. A node holds a session's id and where its presence says
//! it began, so its log is the one file whose name ends so in those
//! two folders: a hidden file is never one, as a fork's own copy
//! isn't, and where several there go by the id, which is the
//! session's own can't be told and none is. A session whose log
//! lies in neither folder says none.
//!
//! The folders are another account's on a machine whose sessions run
//! as one, so nothing in them is followed and nothing below them
//! entered: a folder is listed by its names alone, and a log that is
//! a link, or anything but a plain file, says no bytes. A folder is
//! listed once a laying at the most, however many sessions began in
//! it, and only where a hold's log isn't known: a log found is kept
//! with its hold and asked its length alone from then on.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::Logged;
use crate::record::Session;

/// The most names one folder is listed to. A folder holding more
/// says no log, since which were left out would be told by none.
const LISTED_MOST: usize = 1 << 16;

/// How a log's name ends.
const ENDS: &str = ".jsonl";

/// The logs pi keeps of a machine's sessions, each folder of them
/// listed the first time a log is looked for in it and never again.
pub(super) struct Logs<'a> {
    /// Where they are looked for.
    logged: Logged<'a>,
    /// The logs' names each folder listed held, or none of one that
    /// can't be listed or lists more names than [`LISTED_MOST`].
    listed: HashMap<PathBuf, Option<Vec<String>>>,
}

impl<'a> Logs<'a> {
    /// The logs looked for as `logged` says, no folder listed yet.
    pub(super) fn of(logged: Logged<'a>) -> Self {
        Self {
            logged,
            listed: HashMap::new(),
        }
    }

    /// The log of `session`: the one file whose name ends
    /// `_<id>.jsonl` in the folder named for where its presence says
    /// it began, or in the folder of the logs itself. None where
    /// the two hold none, or several between them.
    pub(super) fn found(&mut self, session: &Session) -> Option<PathBuf> {
        let ending = format!("_{}{ENDS}", session.id);
        let began = began_in(session, self.logged.home)
            .map(|began| crate::fork::folder_of(self.logged.logs, &began));
        let mut found = None;
        for folder in began.into_iter().chain([self.logged.logs.to_owned()]) {
            let names = (self.listed.entry(folder.clone())).or_insert_with(|| listed(&folder));
            for name in (names.iter().flatten()).filter(|name| name.ends_with(&ending)) {
                if found.is_some() {
                    return None;
                }
                found = Some(folder.join(name));
            }
        }
        found
    }
}

/// The folder `session`'s presence says it began in, whole from the
/// root: one it says so, or one it says under `~/`, within `home`.
/// None where it says none, or one that is neither.
fn began_in(session: &Session, home: Option<&Path>) -> Option<PathBuf> {
    let cwd = session.presence.get("cwd")?.as_str()?;
    match cwd.strip_prefix("~/") {
        Some(under) => Some(home?.join(under)),
        None if cwd == "~" => home.map(Path::to_owned),
        None => Some(PathBuf::from(cwd)).filter(|cwd| cwd.is_absolute()),
    }
}

/// The bytes the log at `log` holds: its length where it is a plain
/// file at that very name, and none where it is a link, anything
/// else or gone.
pub(super) fn bytes(log: &Path) -> Option<u64> {
    let kept = fs::symlink_metadata(log).ok()?;
    kept.is_file().then_some(kept.len())
}

/// The name of each entry of `folder` that is named as a log is: it
/// ends `.jsonl` and opens with no dot. None where `folder` can't be
/// listed or holds more names than [`LISTED_MOST`]. Nothing in it is
/// opened or entered.
fn listed(folder: &Path) -> Option<Vec<String>> {
    let mut logs = Vec::new();
    for (nth, entry) in fs::read_dir(folder).ok()?.flatten().enumerate() {
        if nth >= LISTED_MOST {
            return None;
        }
        let name = entry.file_name();
        if let Some(name) = name.to_str()
            && name.ends_with(ENDS)
            && !name.starts_with('.')
        {
            logs.push(name.to_owned());
        }
    }
    Some(logs)
}
