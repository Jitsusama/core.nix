//! The writers' hold: the mark and the call that keep the guard's own
//! reading and writing off the disk while its owner is using it.

use super::Guard;
use crate::calls::{Heard, LONGEST};
use std::fs;
use std::path::{Path, PathBuf};

/// The first of the `marks` that stands, where one does: a mark
/// another program leaves while it reads or writes the disk hard, of
/// which only the presence counts.
pub(super) fn standing(marks: &[PathBuf]) -> Option<&Path> {
    marks
        .iter()
        .find(|mark| fs::symlink_metadata(mark).is_ok())
        .map(PathBuf::as_path)
}

impl Guard {
    /// Notes whether a writers' hold stands, and says so in the log as one
    /// begins and ends: a mark another program leaves while the disk's
    /// writes must wait for what Joel is using, of which only the presence
    /// counts, or a call an account's calls-heard says is on, at the
    /// monotonic time `now`.
    pub(super) fn heed_holds(&mut self, now: f64) {
        let mark = standing(&self.config.writer_holds);
        let heard = self
            .config
            .calls_heard
            .as_ref()
            .map_or_else(Heard::default, |runtimes| {
                crate::calls::heard(runtimes, std::time::SystemTime::now())
            });
        self.call.look(&heard, now);
        let held = mark.is_some() || self.call.holds(now);
        if held != self.writers_held {
            let holds = "so no pass, listing, collection, measure or walk for the marks \
                         starts short of nearly full";
            match (mark, self.call.file(now)) {
                (Some(mark), _) => say!("disk-guard: {} stands, {holds}", mark.display()),
                (None, Some(file)) if held => {
                    say!(
                        "disk-guard: a call is on, as {} says, {holds}",
                        file.display()
                    );
                }
                (None, Some(file)) => say!(
                    "disk-guard: {} has said a call is on for {} hours, so the writers' hold \
                     is over until it has said otherwise",
                    file.display(),
                    LONGEST / 3600.0
                ),
                (None, None) => say!("disk-guard: the writers' hold is over"),
            }
        }
        self.writers_held = held;
    }
}
