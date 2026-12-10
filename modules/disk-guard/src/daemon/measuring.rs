//! Measuring what holds the disks: a thread of its own sizes every
//! holder, and stands down as a writers' hold begins.

use super::{Guard, held_off};
use crate::band::Band;
use crate::disk_reads::{Walk, Walked};
use crate::holders::{Asking, LastWalk};
use crate::journal::Line;
use crate::ledger::Noted;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};
use std::thread::JoinHandle;

/// How many paths clears took from are kept for the next measure. Past
/// it the root stands for them all, and no place rests that once.
const CLEARED: usize = 4096;

/// What the next measure of what holds the disks goes by.
#[derive(Default)]
pub(super) struct Again {
    /// Whether it is to begin on the next step, a clear asked for having
    /// just changed the holders.
    pub(super) asked: bool,
    /// The paths clears took from since the last measure began. A place
    /// one lies in, or under, is sized whatever rest its last walk
    /// earned, so no holder says for a day what a clear has since
    /// taken. A guard started again has lost them, and such a place
    /// then says its older size, with the day it is of, until its rest
    /// ends.
    cleared: BTreeSet<PathBuf>,
}

impl Again {
    /// Notes that a clear took from `path`.
    pub(super) fn took(&mut self, path: &Path) {
        if self.cleared.len() >= CLEARED {
            // Every place lies under the root.
            self.cleared = BTreeSet::from([PathBuf::from("/")]);
        }
        self.cleared.insert(path.to_owned());
    }

    /// Begins a measure: no longer asked for, it is handed the paths
    /// clears took from, and those from here on are the next one's.
    fn begins(&mut self) -> BTreeSet<PathBuf> {
        self.asked = false;
        std::mem::take(&mut self.cleared)
    }

    /// Takes back what a measure cut short was handed: it is asked for
    /// again, and goes by what clears took from before it as well as
    /// since.
    fn cut_short(&mut self, handed: BTreeSet<PathBuf>) {
        self.asked = true;
        self.cleared.extend(handed);
    }
}

/// What a whole measure did: how many places it spared the walk, how
/// many it rested, and the costliest of the walks it made.
struct Ended {
    spared: usize,
    rested: usize,
    costliest: Vec<(PathBuf, LastWalk)>,
}

/// What a measure's thread gives: how long it took and what it read
/// from disk, with what it did, or where it was cut short the paths
/// clears took from, which it was handed and the measure begun again
/// goes by.
type Gave = (Walked, Result<Ended, BTreeSet<PathBuf>>);

/// What a measure's thread is handed: the state folder, when it began in
/// wall seconds, the paths clears took from, what tells it to stop, and
/// where its sizes go.
struct Handed {
    state: PathBuf,
    now: f64,
    cleared: BTreeSet<PathBuf>,
    stop: Arc<AtomicBool>,
    measured: super::Measured,
}

impl Handed {
    /// Measures `places` on the thread it is called on, at idle priority.
    fn measure(self, places: Vec<crate::holders::Place>) -> Gave {
        // At idle priority, so sizing never slows what the person or a
        // build does. A Mac's only way lowers the whole process, passes
        // too, so there it runs as it is.
        #[cfg(target_os = "linux")]
        crate::commands::idle();
        let walk = Walk::start();
        let boot = crate::subvolume::boot();
        let asking = Asking {
            now: self.now,
            stamp: &crate::holders::stamped,
            stop: &|| self.stop.load(Ordering::Relaxed),
            read: &crate::disk_reads::so_far,
            cleared: &self.cleared,
        };
        let Some(whole) = crate::holders::measure_kept(&self.state, places, boot, &asking) else {
            return (walk.end(), Err(self.cleared));
        };
        // A ledger that won't write leaves the holders unsaid only in
        // how much they grew.
        let grew = crate::ledger::record(&self.state, self.now, &whole.sized);
        let grew = grew.unwrap_or_else(|error| {
            say!("disk-guard: keeping the ledger: {error}");
            crate::ledger::Grown::new()
        });
        let ended = Ended {
            spared: whole.spared,
            rested: whole.rested.len(),
            costliest: whole.costliest,
        };
        let noted = Noted {
            grew,
            sized_at: whole.rested,
        };
        let measured = &mut *self.measured.lock().unwrap_or_else(PoisonError::into_inner);
        *measured = Some((self.now, whole.sized, noted));
        (walk.end(), Ok(ended))
    }
}

/// A measure of what holds the disks under way on its thread.
pub(super) struct Measuring {
    thread: JoinHandle<Gave>,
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
            && let Ok((walked, ended)) = measuring.thread.join()
        {
            self.measure_ended(now, walked, ended);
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
        let asked = self.remeasure.asked || unmeasured;
        if !pressed || !(asked || crate::holders::due(last, now, &used)) {
            return;
        }
        // Asked for or due, it keeps for the hold's end: it sizes every
        // holder whole, 23 GB read in seventeen minutes on 8 December,
        // begun three minutes into a call.
        if held {
            return;
        }
        let cleared = self.remeasure.begins();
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
        let stop = Arc::new(AtomicBool::new(false));
        let handed = Handed {
            state: self.state().to_owned(),
            now,
            cleared,
            stop: Arc::clone(&stop),
            measured: Arc::clone(&self.measured),
        };
        let started = std::thread::Builder::new()
            .name("holders".to_owned())
            .spawn(move || handed.measure(places));
        match started {
            Ok(thread) => self.measuring = Some(Measuring { thread, stop }),
            Err(error) => say!("disk-guard: measuring what holds the disks: {error}"),
        }
    }

    /// Journals a measure that ended, begun at the wall time kept or
    /// `now`, with what it `ended` having done, or cut short where it
    /// hands back the paths clears took from; and after a whole one's
    /// line, one for each of the costliest walks it made.
    fn measure_ended(&mut self, now: f64, walked: Walked, ended: Result<Ended, BTreeSet<PathBuf>>) {
        let began = self.memory.holders_measured.as_mut();
        // Stamped when it began, as every other walk is, so it sorts
        // beside the pass it ran with rather than at this later step.
        let at = began.as_ref().map_or(now, |began| began.at);
        let ended = match ended {
            Ok(ended) => {
                if let Some(began) = began {
                    began.took = walked.seconds;
                }
                // Saved at this step, since how long it took spaces the
                // next.
                self.saved_at = None;
                Some(ended)
            }
            Err(cleared) => {
                // Cut short, it took no time yet, so a guard started again
                // finds it unfinished, as this one does once the hold ends.
                self.remeasure.cut_short(cleared);
                None
            }
        };
        let mut lines = vec![Line::Walk {
            at,
            step: "holders",
            seconds: walked.seconds,
            read: walked.read,
            spared: ended.as_ref().map(|ended| ended.spared),
            rested: ended.as_ref().map(|ended| ended.rested),
            cut_short: ended.is_none(),
        }];
        let costliest = ended.map(|ended| ended.costliest).unwrap_or_default();
        lines.extend(
            costliest
                .into_iter()
                .map(|(path, walk)| Line::Sized { at, path, walk }),
        );
        for line in &lines {
            if let Err(error) = self.journal.write(line) {
                say!("disk-guard: journalling a walk: {error}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Again, CLEARED};
    use std::path::{Path, PathBuf};

    #[test]
    fn past_what_it_keeps_of_clears_the_root_stands_for_them_all() {
        let mut again = Again::default();
        for cleared in 0..CLEARED {
            again.took(&PathBuf::from(format!("/home/u/trees/{cleared}")));
        }
        assert_eq!(again.cleared.len(), CLEARED, "each path a clear took from");
        assert!(
            !again.cleared.contains(Path::new("/")),
            "the root stood for them before there were too many"
        );
        again.took(Path::new("/home/u/trees/one-more"));
        assert_eq!(
            again.cleared.iter().collect::<Vec<_>>(),
            [Path::new("/"), Path::new("/home/u/trees/one-more")],
            "the root, which every place lies under, and what came after"
        );
    }

    #[test]
    fn a_measure_cut_short_is_asked_again_and_goes_by_the_clears_before_it_too() {
        let mut again = Again::default();
        again.took(Path::new("/home/u/scratch/old"));
        again.asked = true;
        let handed = again.begins();
        assert!(
            !again.asked && again.cleared.is_empty(),
            "a measure begun is still asked for, or left what it was handed"
        );
        again.took(Path::new("/home/u/trees/gone"));
        again.cut_short(handed);
        assert!(again.asked, "a measure cut short isn't asked for again");
        assert_eq!(
            again.cleared.iter().collect::<Vec<_>>(),
            [
                Path::new("/home/u/scratch/old"),
                Path::new("/home/u/trees/gone")
            ],
            "what clears took from before the measure and since"
        );
    }
}
