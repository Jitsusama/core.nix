//! Measuring what holds the disks: a thread of its own sizes every
//! holder, and stands down as a writers' hold begins.

use super::{Guard, held_off};
use crate::band::Band;
use crate::disk_reads::{Walk, Walked};
use crate::journal::Line;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};
use std::thread::JoinHandle;

/// A measure of what holds the disks under way on its thread.
pub(super) struct Measuring {
    /// Gives how long it took, what it read from disk and how many places
    /// it spared the walk, or none where it was cut short.
    thread: JoinHandle<(Walked, Option<usize>)>,
    /// Set as a writers' hold begins, for it to stop at the next folder.
    stop: Arc<AtomicBool>,
}

impl Guard {
    /// Starts measuring what holds the disks, when one is below healthy or
    /// holds more than its budget, and a measure is due, the disks having
    /// moved since the last or it being hours old, unless one still runs.
    pub(super) fn measure_holders(&mut self, now: f64) {
        let held = held_off(self.writers_held, self.worst_band());
        if let Some(measuring) = &self.measuring
            && !measuring.thread.is_finished()
        {
            // Under way as a hold begins, it stands down: begun before a
            // call it read on through it, a quarter of an hour at 70 MB
            // a second on 8 December.
            if held && !measuring.stop.swap(true, Ordering::Relaxed) {
                say!(
                    "disk-guard: the measure of what holds the disks stands down for the \
                     writers' hold, keeping what it sized, and begins again as the hold ends"
                );
            }
            return;
        }
        if let Some(measuring) = self.measuring.take()
            && let Ok((walked, spared)) = measuring.thread.join()
        {
            self.measure_ended(now, walked, spared);
        }
        let budget = self.config.budget;
        let pressed = self.watched.values().any(|watched| {
            watched.band != Band::Healthy
                || budget
                    .zip(watched.space.as_ref())
                    .is_some_and(|(budget, space)| {
                        space.total.saturating_sub(space.free) > budget.of(space.total)
                    })
        });
        let used = self
            .watched
            .iter()
            .filter_map(|(disk, watched)| {
                let space = watched.space.as_ref()?;
                Some((*disk, space.total.saturating_sub(space.free)))
            })
            .collect();
        let sources: std::collections::BTreeSet<String> =
            self.config.sources.keys().cloned().collect();
        let last = self.memory.holders_measured.as_ref();
        // A source the last measure didn't size shows unsized until one
        // does. One gone leaves nothing unsized, so it waits; one renamed
        // is new by its name, which its holders are owned by, so it is sized.
        let unmeasured = last.is_some_and(|last| {
            last.sources
                .as_ref()
                .is_none_or(|sized| !sources.is_subset(sized))
        });
        if !pressed || !(self.remeasure || unmeasured || crate::holders::due(last, now, &used)) {
            return;
        }
        // Asked for or due, it keeps for the hold's end: it sizes every
        // holder whole, 23 GB read in seventeen minutes on 8 December,
        // begun three minutes into a call.
        if held {
            return;
        }
        self.remeasure = false;
        // Said, since restarts closer together than a measure lasts each
        // throw one away.
        if let Some(began) = self.unfinished.take() {
            say!(
                "disk-guard: the measure of what holds the disks begun at {began:.0} didn't \
                 finish, so it begins again"
            );
        }
        self.memory.holders_measured = Some(crate::holders::LastMeasure {
            at: now,
            used,
            took: 0.0,
            sources: Some(sources),
        });
        // Saved at this step, so a guard restarted while it measures finds
        // it unfinished and says so as it measures again.
        self.saved_at = None;
        let places = crate::holders::places(&self.config);
        let measured = Arc::clone(&self.measured);
        let state = self.state().to_owned();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let started = std::thread::Builder::new()
            .name("holders".to_owned())
            .spawn(move || {
                // At idle priority, so sizing never slows what the person
                // or a build does. A Mac's only way lowers the whole
                // process, passes too, so there it runs as it is.
                #[cfg(target_os = "linux")]
                crate::commands::idle();
                let walk = Walk::start();
                let boot = crate::subvolume::boot();
                let stamp = &crate::holders::stamped;
                let stop = || stopping.load(Ordering::Relaxed);
                let whole = crate::holders::measure_kept(&state, places, boot, stamp, &stop);
                let spared = whole.map(|(sized, spared)| {
                    // A ledger that won't write leaves the holders unsaid
                    // only in how much they grew.
                    let grew = crate::ledger::record(&state, now, &sized).unwrap_or_else(|error| {
                        say!("disk-guard: keeping the ledger: {error}");
                        crate::ledger::Grown::new()
                    });
                    let measured = &mut *measured.lock().unwrap_or_else(PoisonError::into_inner);
                    *measured = Some((now, sized, grew));
                    spared
                });
                (walk.end(), spared)
            });
        match started {
            Ok(thread) => self.measuring = Some(Measuring { thread, stop }),
            Err(error) => say!("disk-guard: measuring what holds the disks: {error}"),
        }
    }

    /// Journals a measure that ended, begun at the wall time kept or
    /// `now`, having `spared` so many places, or cut short where none.
    fn measure_ended(&mut self, now: f64, walked: Walked, spared: Option<usize>) {
        let began = self.memory.holders_measured.as_mut();
        // Stamped when it began, as every other walk is, so it sorts
        // beside the pass it ran with rather than at this later step.
        let at = began.as_ref().map_or(now, |began| began.at);
        if spared.is_some() {
            if let Some(began) = began {
                began.took = walked.seconds;
            }
            // Saved at this step, since how long it took spaces the next.
            self.saved_at = None;
        } else {
            // Cut short, it took no time yet, so a guard started again
            // finds it unfinished, as this one does once the hold ends.
            self.remeasure = true;
        }
        let line = Line::Walk {
            at,
            step: "holders",
            seconds: walked.seconds,
            read: walked.read,
            spared,
            cut_short: spared.is_none(),
        };
        if let Err(error) = self.journal.write(&line) {
            say!("disk-guard: journalling a walk: {error}");
        }
    }
}
