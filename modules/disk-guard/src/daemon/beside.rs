//! The disks beside a pass: what it gives way to as it works, and
//! what the guard holds of a disk once a pass has.

use super::surveying::heeds;
use super::unrecorded::also_on;
use super::{Guard, Watched, Why};
use crate::band::{Band, Thresholds};
use crate::giving_way::{Elsewhere, GivingWay, Way, beside};

impl Guard {
    /// The watched filesystems but `device`'s, as their last measure left
    /// them and with whether a writer stands frozen for each, for a pass
    /// there to give way to. One this step couldn't measure is among
    /// them as last measured, since the pass measures each anew as it
    /// goes; only one nothing has measured yet, whose size nobody
    /// knows, is left out. A writer taken with no record waits on
    /// every disk it has a file open on, read only where a pass in
    /// `band` could give way to its thaw, which none does of a disk
    /// given way to already: the read opens every file the writer
    /// has open, once for each writer frozen for the disk.
    pub(super) fn elsewhere(&self, device: u64, band: Band) -> Vec<Elsewhere> {
        let others = self
            .watched
            .iter()
            .filter(|&(&other, _)| other != device)
            .filter_map(|(_, watched)| {
                let bands = Thresholds::new(&self.config.bands, watched.known_room()?.total);
                Some((watched.path.clone(), bands, watched.band))
            });
        let mut others = beside(others, &self.memory.frozen);
        for other in &mut others {
            let given = |watched: &Watched| watched.path == other.path && watched.given_way();
            other.given = self.watched.values().any(given);
            if band >= Band::NearlyFull || other.band < Band::NearlyFull || other.given {
                continue;
            }
            // Each as `beside` names them: in the record's order.
            let frozen = (self.memory.frozen.iter()).filter(|frozen| frozen.path == other.path);
            for (waiting, frozen) in other.frozen.iter_mut().zip(frozen) {
                waiting.also = also_on(frozen, &self.processes, &self.watched, device);
            }
        }
        others
    }

    /// Holds that a pass ended for `way`, where it gave way to
    /// another disk: one this step couldn't measure is given way to
    /// by no pass after it until a step measures it.
    pub(super) fn gave_way(&mut self, way: Option<&Way>) {
        let Some(Way::Short(path) | Way::Thaw { path, .. }) = way else {
            return;
        };
        let to = |watched: &&mut Watched| watched.path == *path;
        for watched in self.watched.values_mut().filter(to) {
            watched.gave_way();
        }
    }

    /// What a pass in `band` on `device`, run for `why` from the
    /// monotonic time `now`, gives way to: another disk grown short of
    /// room, a thaw, and a writers' hold where one would have kept the
    /// pass from starting. A clear somebody asked for finishes, resting
    /// no more: its ask is spent whatever its pass did, and no hold
    /// keeps it off. Beside another disk and a thaw a pass is as short
    /// of room as the worse of its aim and its disk: the garbage's own
    /// aims as upkeep does on a disk of any band, and gives way to
    /// neither on a nearly full one. A hold it heeds as [`heeds`] says.
    pub(super) fn gives_way(&self, now: f64, device: u64, band: Band, why: Why) -> GivingWay {
        let measured = (self.watched.get(&device)).map_or(band, |watched| watched.band);
        let measure = std::sync::Arc::clone(&self.measure);
        let aimed = band.max(measured);
        let giving = GivingWay::new(aimed, self.elsewhere(device, aimed))
            .measured_by(Box::new(move |path| measure(path)));
        if why == Why::Clear {
            return giving.finishing();
        }
        if !heeds(why, band, measured) {
            return giving;
        }
        let looks = self.looks_for_holds(now);
        giving.heeding(Box::new(move || looks.held()))
    }
}
