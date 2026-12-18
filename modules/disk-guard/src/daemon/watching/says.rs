//! What the guard says of a disk it watches as its folders stop
//! being looked up, are looked up again, and as the disk goes.

use super::super::outage::{Told, lasted};
use super::super::unmeasured::Missing;
use super::super::{Moment, Watched};
use crate::WARNING_LEVEL;
use crate::band::Band;
use crate::clock::Tick;
use std::path::PathBuf;

impl Watched {
    /// Says that its pass goes though the writers' hold stands, as one
    /// on a disk nearly full or worse does.
    pub(in crate::daemon) fn says_it_goes_held(&self) {
        let full = match self.band {
            Band::CriticallyFull => "critically",
            _ => "nearly",
        };
        say!(
            "disk-guard: {} is {full} full, so its pass goes though the writers' hold stands",
            self.path.display()
        );
    }

    /// Says of the folders on it at `tick` that one can't be looked
    /// up, `unfound` naming the first with why, as that begins and a
    /// day on, and once none has failed for a minute, which a folder
    /// that went brings as one found does: held with a measure that
    /// reads, the disk looks as any other, and nothing else says its
    /// folders went unread.
    pub(super) fn looked_up(&mut self, tick: &Tick, unfound: Option<&str>) {
        let disk = self.path.display();
        let Some(why) = unfound else {
            if let Some(over) = self.lookups.read(tick) {
                say!(
                    "disk-guard: looking up the folders on {disk} fails no longer: {}",
                    lasted(&over, "step")
                );
            }
            return;
        };
        match self.lookups.failed(tick, why) {
            None => {}
            Some(Told::Begins) => say!(
                "{WARNING_LEVEL}disk-guard: looking up {why}; {disk} stays watched as the \
                 disk it lay on"
            ),
            Some(Told::Lasts { since, failed, .. }) => say!(
                "{WARNING_LEVEL}disk-guard: looking up {why}; {disk} stays watched as the \
                 disk it lay on, {failed} steps since {}",
                crate::clock::stamp(since)
            ),
        }
    }

    /// Says in one line that it is watched no longer. Where a lookup
    /// of its folders or a measure of it failed and nothing has said
    /// that over, the last said of it was that it stays, and its row
    /// is gone: a warning as those were, since it goes with something
    /// failing, and one who reads the warnings would end on a disk
    /// that stays. With no failure open the line is plain: its last
    /// folder was removed or lies elsewhere now, and unsaid, the disk
    /// stopped being measured, forecast and cleared with nothing in
    /// the log to tell when. It is named by where it was watched, so
    /// where another disk answers there and is watched there by now
    /// (`taken`), the plain line says that: said to hold no folder
    /// of the guard's, a place the status goes on showing read as
    /// one left unguarded. What failed is said as still open, not as
    /// why it went: a folder removed takes its disk as a device lost
    /// does. What its beats couldn't measure since the last write,
    /// in `missing`, is counted in a measure's outage still open,
    /// and said in a line of its own where none is.
    pub(super) fn goes(
        &mut self,
        missing: &mut Missing,
        word: (bool, Option<Moment>),
        taken: bool,
    ) {
        let unfound = self.lookups.ends();
        let unfound = unfound.map(|over| {
            let lasted = lasted(&over, "step");
            format!("looking up its folders, {lasted}")
        });
        let unmeasured = self.went_unmeasured(missing, word);
        let said: Vec<String> = unfound.into_iter().chain(unmeasured).collect();
        let (path, missed) = (self.path.display(), missing.went(&self.path));
        if !said.is_empty() {
            say!(
                "{WARNING_LEVEL}disk-guard: the disk watched at {path} is watched no longer, \
                 with failures still open: {}",
                said.join("; ")
            );
        } else if missed.is_none() {
            let why = if taken {
                "another disk answers there now, and is watched in its place"
            } else {
                "none of the guard's folders lies on it now"
            };
            say!("disk-guard: the disk watched at {path} is watched no longer: {why}");
        }
        if let Some(missed) = missed {
            say!("{WARNING_LEVEL}disk-guard: measuring {path}: {missed}");
        }
    }
}

/// Says of each place in `back`, where a disk was said to go with
/// none watched in its place, that a disk is watched there again:
/// unsaid, a folder made again left the log's last word on its disk
/// that it is watched no longer.
pub(super) fn again(back: &[PathBuf]) {
    for at in back {
        say!(
            "disk-guard: a disk is watched at {} again: a folder of the guard's lies on it",
            at.display()
        );
    }
}
