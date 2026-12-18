//! The messages' copies as the store's watch hears them, and a
//! listing judged by their names.
//!
//! Where other accounts may write in `messages/` the folder is
//! closed, a listing of it names each copy this account keeps, and
//! each message listed is judged by whether a copy is kept of it.
//! The copies' folder holds a copy of every message of the week, so
//! listed at every ask it cost a node most of what naming its
//! messages did. Their names are kept in memory instead
//! ([`Copied`]), beside the listing kept of the messages: a watch
//! made where the folder opens closed hears the copies' folder too,
//! and each event it tells is taken here before any link is told.

use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;

use notify::RecursiveMode;

use super::{Folders, alters, sent_since};
use crate::store::folder::Folder;
use crate::store::folder::copied::Copied;

/// Brings the names kept of the messages' `copies` up to `event`:
/// each path it names is looked at where it lies in their folder,
/// and what is kept is let go where the watch failed, overflowed or
/// named nothing, any of which may have missed a copy, or told of
/// the folder itself moving or going. An event that alters no name,
/// as a file opened or one given a new mode is, says nothing: of
/// the folder itself too, whose own mode moves no copy in it.
pub(super) fn hears(copies: &Copied, event: &notify::Result<notify::Event>) {
    match event {
        Ok(event) if event.need_rescan() => copies.missed(),
        Ok(event) if !alters(event.kind) => {}
        // One that names nothing may be of any copy.
        Ok(event) if event.paths.is_empty() => copies.missed(),
        Ok(event) => event.paths.iter().for_each(|path| copies.moved(path)),
        Err(_) => copies.missed(),
    }
}

/// Whether the copy `name` is of a message sent at or after `since`,
/// as its name says: a listing from then names no other copy that
/// no file stands under, so it is handed no other.
pub(super) fn sent_late(name: &str, since: i64) -> bool {
    let id = name.strip_suffix(".json");
    id.is_some_and(|id| sent_since(id, since))
}

impl Folders {
    /// The folder of this account's alone that keeps a copy of each
    /// message it writes, where the messages' folder opens closed
    /// now, for a watch made now to hear beside it; none where it
    /// opens as this account's own, or not at all.
    fn messages_to_hear(&self) -> Option<PathBuf> {
        let closed = self.folder("messages").is_ok_and(|folder| folder.closed());
        closed.then(|| self.claims.join("messages-own"))
    }

    /// Has `watcher` watch `folders`, the store's own, and after
    /// them each copies' folder whose own opens closed now, in one
    /// batch: presence's and the messages', each given back where it
    /// took the watch. The fault is one of `folders` that can't be
    /// watched, by its name; a copies' folder that can't be is only
    /// unheard, and read as it was before any was.
    pub(super) fn watches(
        &self,
        watcher: &mut dyn notify::Watcher,
        folders: &[PathBuf],
    ) -> io::Result<[Option<PathBuf>; 2]> {
        let extra = [self.copies_to_hear(), self.messages_to_hear()];
        let new = (folders.iter().chain(extra.iter().flatten()))
            .map(|folder| (folder.clone(), RecursiveMode::NonRecursive))
            .collect::<Vec<_>>();
        let answers = crate::watching::watch_all(watcher, &[], &new);
        if let Some(at) = answers.iter().take(folders.len()).position(|took| !took) {
            let folder = folders.get(at).map(|folder| folder.display().to_string());
            let why = format!("{} can't be watched", folder.unwrap_or_default());
            return Err(io::Error::other(why));
        }
        // Each one asked for that took the watch, in the order asked.
        let mut took = answers.iter().skip(folders.len());
        Ok(extra.map(|asked| asked.filter(|_| took.next() == Some(&true))))
    }

    /// Those of `ids`, listed in `messages`, that are taken as
    /// messages, in the order of their ids. Where the folder is
    /// closed its listing holds each copy kept, whatever became of
    /// its file, and a file refused is left out, as is one an end
    /// from before wrote since the stricter close that isn't taken
    /// as it is judged here: judged at each ask, of a listing kept
    /// as of one read from the disk, by the names kept of the copies
    /// where they stand and by a listing of them where none do.
    pub(super) fn taken_of(&self, messages: &Folder, ids: Vec<String>) -> Vec<String> {
        if !messages.closed() {
            return ids;
        }
        let ids: BTreeSet<String> = ids.into_iter().collect();
        let taken = self.unloose(messages, self.unrefused(messages, ids));
        taken.into_iter().collect()
    }
}
