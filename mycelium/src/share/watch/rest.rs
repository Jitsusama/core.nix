//! Whether a watch is quiet, so the look that would ask it what to
//! walk may rest instead ([`super::super::exchange::Exchange::look`]).

use super::Watch;

impl Watch {
    /// Whether a look now would find nothing to walk and nothing to
    /// ask the watcher for: the watcher hears, nothing it heard is
    /// unwalked, no record or folder waits to be watched again, and
    /// no folder a look found gone is there now. What was heard is
    /// taken as a look takes it, and kept for that look.
    pub(in crate::share) fn quiet(&mut self) -> bool {
        self.take_heard();
        let hears = self.watcher.is_some() && self.deaf.is_none();
        let walked = self.changed.is_empty() && self.records_changed.is_empty();
        let watched = self.stale.is_empty() && self.records_stale.is_empty();
        let back = |folder| self.folder_path(folder).exists();
        hears && walked && watched && !self.absent.iter().any(back)
    }
}
