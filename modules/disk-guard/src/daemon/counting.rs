//! Counting the machine's Btrfs disks for their account: the machine's
//! guard, by night, on a thread of its own, and standing down as a
//! writers' hold begins or the night's hours end.

use super::Guard;

#[cfg(target_os = "linux")]
pub(super) use by_night::Counts;
#[cfg(target_os = "linux")]
pub use by_night::{Counter, Moving};

impl Guard {
    /// Reads what the guard reads of its disks by itself, each on a
    /// thread of its own: who holds them, and the count for their
    /// account, which begins only while the machine is `powered`.
    pub(super) fn read_disks(&mut self, now: f64, powered: bool) {
        self.measure_holders(now);
        // Anywhere but Linux no disk keeps trees a count could read.
        #[cfg(target_os = "linux")]
        self.count_disks(now, powered);
        #[cfg(not(target_os = "linux"))]
        let _ = powered;
    }
}

#[cfg(target_os = "linux")]
mod by_night {
    use super::Guard;
    use crate::accounting::Counted;
    use crate::band::Band;
    use crate::config::{Class, Scope};
    use crate::disk_reads::Walk;
    use crate::journal::Line;
    use crate::linux::Rooted;
    use std::collections::{BTreeMap, BTreeSet};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread::JoinHandle;

    /// What counts one disk, as `crate::counting::disk` does: asked of a
    /// path on it, the classes declared, the swap files the kernel
    /// lists, the state folder and whether to stop.
    pub type Counter = Arc<
        dyn Fn(
                &Path,
                &BTreeMap<String, Class>,
                &[PathBuf],
                &Path,
                &dyn Fn() -> bool,
            ) -> io::Result<Option<Counted>>
            + Send
            + Sync,
    >;

    /// What names the operation moving the disk a path is on, where one
    /// is, as `crate::moving::moving` does.
    pub type Moving = Arc<dyn Fn(&Path) -> Option<String> + Send + Sync>;

    /// How a count of the disks ended.
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub(super) enum Ended {
        /// Every disk was counted whole.
        Whole,
        /// It was told to stop, or a disk's count failed where it began.
        Short,
        /// An operation moved a disk as it was read.
        Moved,
    }

    /// How long a disk has to have been still before a count of it
    /// begins: a night's balance is a dozen short ones a moment apart,
    /// and a count begun between two is read for nothing.
    const STILL_FOR: f64 = 300.0;

    /// The guard's counts of its disks.
    #[derive(Default)]
    pub struct Counts {
        /// The thread counting, while it does: it gives the journal's lines
        /// for what it did, and how it ended.
        thread: Option<JoinHandle<(Vec<Line>, Ended)>>,
        /// Set for it to stop at the next file's runs.
        stop: Arc<AtomicBool>,
        /// When the count under way began, and when the last one that ran to
        /// its end did, in wall seconds; looked up once from what's kept.
        began: f64,
        last: Option<f64>,
        looked: bool,
        /// When a disk was last found being moved, in wall seconds, and
        /// whether the wait for it has been said.
        moved: Option<f64>,
        waits: bool,
        /// What counts a disk, where a case gave its own.
        counter: Option<Counter>,
        /// What says a disk is being moved, where a case gave its own.
        moving: Option<Moving>,
    }

    /// The first of the `classes`' roots on each disk, which a count of
    /// that disk is asked through. A root that isn't there is on none,
    /// and one that is a link, or reached through one, is no root: who
    /// owns a folder on the way could aim it at any disk.
    fn first_on_each(classes: &BTreeMap<String, Class>) -> Vec<&PathBuf> {
        let mut seen = BTreeSet::new();
        let real = |root: &&PathBuf| !matches!(crate::linux::rooted(root), Ok(Rooted::Linked));
        let roots = classes.values().flat_map(|class| &class.roots);
        roots
            .filter(real)
            .filter(|root| crate::pool::pool(root).is_ok_and(|disk| seen.insert(disk)))
            .collect()
    }

    /// Counts the disk each of the `classes`' roots is on, once each,
    /// with `by`, and gives the journal's lines for what it read
    /// and how it ended. A count that failed is said and journalled as
    /// cut short, and the next disk is counted; one whose disk an
    /// operation moved ends the count there, to begin again once the
    /// disk is still.
    fn count_each(
        classes: &BTreeMap<String, Class>,
        swaps: &Path,
        state: &Path,
        (by, stop): (&Counter, &dyn Fn() -> bool),
        now: f64,
    ) -> (Vec<Line>, Ended) {
        // A machine that swaps to no file has none to place.
        let listed = std::fs::read_to_string(swaps).unwrap_or_default();
        let swaps: Vec<_> = crate::accounting::swap_files(&listed)
            .into_iter()
            .map(|swap| swap.path)
            .collect();
        let mut lines = Vec::new();
        for root in first_on_each(classes) {
            let walk = Walk::start();
            let counted = by(root, classes, &swaps, state, stop);
            let walked = walk.end();
            let on = root.display();
            let mut moved = false;
            let spared = match counted {
                Ok(Some(counted)) => {
                    let spared = counted.subvolumes.saturating_sub(counted.read);
                    if let Err(error) = crate::accounting::keep(state, counted) {
                        say!("disk-guard: keeping the disks' account: {error}");
                    }
                    Some(spared)
                }
                Ok(None) => None,
                // A disk of another kind is none a count reads.
                Err(error) if error.kind() == io::ErrorKind::Unsupported => continue,
                Err(error) if error.kind() == io::ErrorKind::ResourceBusy => {
                    say!(
                        "disk-guard: the count of the disk that {on} is on stands down, to \
                         begin again once the disk is still: {error}"
                    );
                    moved = true;
                    None
                }
                Err(error) => {
                    say!(
                        "disk-guard: counting the disk that {on} is on, which is tried \
                         again tomorrow: {error}"
                    );
                    None
                }
            };
            lines.push(Line::Walk {
                at: now,
                step: "account",
                seconds: walked.seconds,
                read: walked.read,
                spared,
                cut_short: spared.is_none(),
            });
            if moved {
                return (lines, Ended::Moved);
            }
            if stop() {
                return (lines, Ended::Short);
            }
        }
        (lines, Ended::Whole)
    }

    impl Guard {
        /// Has `counter` count each disk in place of the search of its
        /// trees, which only root on Btrfs can make: what a case hands a
        /// guard to prove when it counts.
        pub fn count_with(&mut self, counter: Counter) {
            self.counts.counter = Some(counter);
        }

        /// Has `moving` say whether a disk is being moved in place of the
        /// kernel's own line for it: what a case hands a guard to prove
        /// what a count waits out.
        pub fn moving_with(&mut self, moving: Moving) {
            self.counts.moving = Some(moving);
        }

        /// Whether a count is under way, or has ended and isn't yet
        /// taken up: what a case asks after a step, since the count's
        /// own thread runs when the machine gives it a turn.
        pub fn counting(&self) -> bool {
            self.counts.thread.is_some()
        }

        /// Whether a count has to wait at `now` for a disk that is being
        /// moved, or was within the last few minutes, saying the first
        /// time which disk and what moves it.
        fn waits_for_stillness(&mut self, classes: &BTreeMap<String, Class>, now: f64) -> bool {
            let real: Moving = Arc::new(crate::moving::moving);
            let moving = self.counts.moving.as_ref().unwrap_or(&real);
            let found = first_on_each(classes)
                .into_iter()
                .find_map(|root| Some((root, moving(root)?)));
            if let Some((root, operation)) = found {
                self.counts.moved = Some(now);
                if !std::mem::replace(&mut self.counts.waits, true) {
                    say!(
                        "disk-guard: the count of the disks for their account waits for the \
                         {operation} of the disk that {} is on to end, and for the disk to \
                         have been still five minutes",
                        root.display()
                    );
                }
            }
            self.counts
                .moved
                .is_some_and(|moved| (0.0..STILL_FOR).contains(&(now - moved)))
        }

        /// Starts a count of the disks its classes' roots are on, when the
        /// machine declares classes, the night's hours hold, no writers' hold
        /// stands, the last count is most of a day old, the machine is
        /// `powered`, on the charger or well charged and not saving power,
        /// no disk is nearly full, since a count keeps its runs on one, and
        /// none is being moved, as by a balance, or was in the last five
        /// minutes; one under way is stopped as a hold begins or the hours
        /// end, stops itself when its disk is moved, and goes on from the
        /// subvolumes it finished the next time one may start.
        pub(super) fn count_disks(&mut self, now: f64, powered: bool) {
            let asked = &self.config.account;
            if self.config.scope != Scope::System || asked.classes.is_empty() {
                return;
            }
            let may = crate::counting::may_go(asked.hours.as_ref(), now, self.writers_held);
            let classes = asked.classes.clone();
            if let Some(thread) = &self.counts.thread
                && !thread.is_finished()
            {
                if !may && !self.counts.stop.swap(true, Ordering::Relaxed) {
                    say!(
                        "disk-guard: the count of the disks for their account stands down, for \
                         a writers' hold or the end of its hours, keeping what it read"
                    );
                }
                return;
            }
            if let Some(thread) = self.counts.thread.take() {
                self.count_ended(thread, now);
            }
            if !self.counts.looked {
                // A guard started again counts again only once the count
                // the last one kept is most of a day old.
                let kept = crate::accounting::kept(self.state());
                self.counts.last = kept.iter().map(|count| count.at).reduce(f64::max);
                self.counts.looked = true;
            }
            let roomy = self.worst_band() < Band::NearlyFull;
            if !may || !powered || !roomy || !crate::counting::due(self.counts.last, now) {
                return;
            }
            // Asked last, and only of a count that would begin.
            if self.waits_for_stillness(&classes, now) {
                return;
            }
            self.counts.waits = false;
            let state = self.state().to_owned();
            let swaps = self.processes.join("swaps");
            let stop = Arc::new(AtomicBool::new(false));
            self.counts.stop = Arc::clone(&stop);
            self.counts.began = now;
            let counter = self.counts.counter.clone();
            let started = std::thread::Builder::new()
                .name("account".to_owned())
                .spawn(move || {
                    // At idle priority, as the measure of the holders is.
                    crate::commands::idle();
                    let counter = counter.unwrap_or_else(|| Arc::new(crate::counting::disk));
                    let stop = || stop.load(Ordering::Relaxed);
                    count_each(&classes, &swaps, &state, (&counter, &stop), now)
                });
            match started {
                Ok(thread) => self.counts.thread = Some(thread),
                Err(error) => say!("disk-guard: counting the disks: {error}"),
            }
        }

        /// Journals what a count that ended at `now` did, and keeps when
        /// it began where it ran to its end, so the next waits most of a
        /// day, or that a disk was moved under it, so the next waits for
        /// the disk to be still.
        fn count_ended(&mut self, thread: JoinHandle<(Vec<Line>, Ended)>, now: f64) {
            let Ok((lines, ended)) = thread.join() else {
                say!("disk-guard: the count of the disks ended without saying what it did");
                // Not tried again until tomorrow, as one that ran through.
                self.counts.last = Some(self.counts.began);
                return;
            };
            match ended {
                Ended::Whole => self.counts.last = Some(self.counts.began),
                Ended::Moved => self.counts.moved = Some(now),
                Ended::Short => {}
            }
            for line in &lines {
                if let Err(error) = self.journal.write(line) {
                    say!("disk-guard: journalling a walk: {error}");
                }
            }
        }
    }
}
