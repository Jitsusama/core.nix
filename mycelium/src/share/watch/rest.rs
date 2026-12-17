//! Which quests a watch heard something of, so the look that would
//! ask it what to walk looks at those alone, or rests where there is
//! none ([`super::super::exchange::Exchange::look`]).

use std::collections::BTreeSet;

use super::Watch;

impl Watch {
    /// The quests a look now would find something to walk of, where
    /// the watch can say: those a record or a folder of which was
    /// heard to change and is unwalked. None where it can't, so any
    /// quest may have something to walk or to ask the watcher for:
    /// the watcher doesn't hear, a record or folder waits to be
    /// watched again, or a folder a look found gone is there now.
    /// What was heard is taken as a look takes it, and kept for
    /// that look.
    pub(in crate::share) fn stirred(&mut self) -> Option<BTreeSet<String>> {
        self.take_heard();
        let hears = self.watcher.is_some() && self.deaf.is_none();
        let watched = self.stale.is_empty() && self.records_stale.is_empty();
        let back = |folder| self.folder_path(folder).exists();
        if !(hears && watched) || self.absent.iter().any(back) {
            return None;
        }
        let folders = self.changed.iter().map(|(quest, _)| quest);
        Some(folders.chain(&self.records_changed).cloned().collect())
    }
}
