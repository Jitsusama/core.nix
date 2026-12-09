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
    /// is, as `crate::counting::moving` does.
    pub type Moving = Arc<dyn Fn(&Path) -> Option<String> + Send + Sync>;

    /// The guard's counts of its disks.
    #[derive(Default)]
    pub struct Counts {
        /// The thread counting, while it does: it gives the journal's lines
        /// for what it did, and whether it counted every disk whole.
        thread: Option<JoinHandle<(Vec<Line>, bool)>>,
        /// Set for it to stop at the next file's runs.
        stop: Arc<AtomicBool>,
        /// When the count under way began, and when the last one that ran to
        /// its end did, in wall seconds; looked up once from what's kept.
        began: f64,
        last: Option<f64>,
        looked: bool,
        /// What counts a disk, where a case gave its own.
        counter: Option<Counter>,
        /// What says a disk is being moved, where a case gave its own.
        moving: Option<Moving>,
    }

    /// Counts the disk each of the `classes`' roots is on, once each,
    /// with `by`, and gives the journal's lines for what it read
    /// and whether every disk was counted whole. A count that failed is
    /// said and journalled as cut short, and the next disk is counted.
    fn count_each(
        classes: &BTreeMap<String, Class>,
        swaps: &Path,
        state: &Path,
        (by, stop): (&Counter, &dyn Fn() -> bool),
        now: f64,
    ) -> (Vec<Line>, bool) {
        // A machine that swaps to no file has none to place.
        let listed = std::fs::read_to_string(swaps).unwrap_or_default();
        let swaps: Vec<_> = crate::accounting::swap_files(&listed)
            .into_iter()
            .map(|swap| swap.path)
            .collect();
        let (mut lines, mut seen) = (Vec::new(), BTreeSet::new());
        for root in classes.values().flat_map(|class| &class.roots) {
            // A root that isn't there is on no disk to count.
            let Ok(disk) = crate::pool::pool(root) else {
                continue;
            };
            if !seen.insert(disk) {
                continue;
            }
            let walk = Walk::start();
            let counted = by(root, classes, &swaps, state, stop);
            let walked = walk.end();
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
                Err(error) => {
                    say!(
                        "disk-guard: counting the disk that {} is on, which is tried \
                         again tomorrow: {error}",
                        root.display()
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
            if stop() {
                return (lines, false);
            }
        }
        (lines, true)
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

        /// The operation moving a disk one of the `classes`' roots is on,
        /// where one is.
        fn moved(&self, classes: &BTreeMap<String, Class>) -> Option<String> {
            let roots = classes.values().flat_map(|class| &class.roots);
            match &self.counts.moving {
                Some(moving) => roots.into_iter().find_map(|root| moving(root)),
                None => roots
                    .into_iter()
                    .find_map(|root| crate::counting::moving(root)),
            }
        }

        /// Starts a count of the disks its classes' roots are on, when the
        /// machine declares classes, the night's hours hold, no writers' hold
        /// stands, the last count is most of a day old, the machine is
        /// `powered`, on the charger or well charged and not saving power,
        /// no disk is nearly full, since a count keeps its runs on one, and
        /// none is being moved, as by a balance; one under way is stopped
        /// as a hold or such an operation begins or the hours end, and
        /// goes on from the subvolumes it finished the next time one may
        /// start.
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
                let why = match self.moved(&classes) {
                    Some(operation) => format!("the disk's {operation}, which moves what it reads"),
                    None if may => return,
                    None => "a writers' hold or the end of its hours".to_owned(),
                };
                if !self.counts.stop.swap(true, Ordering::Relaxed) {
                    say!(
                        "disk-guard: the count of the disks for their account stands down for \
                         {why}, keeping what it read"
                    );
                }
                return;
            }
            if let Some(thread) = self.counts.thread.take() {
                self.count_ended(thread);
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
            if self.moved(&classes).is_some() {
                return;
            }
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

        /// Journals what a count that ended did, and keeps when it began
        /// where it ran to its end, so the next waits most of a day.
        fn count_ended(&mut self, thread: JoinHandle<(Vec<Line>, bool)>) {
            let Ok((lines, whole)) = thread.join() else {
                say!("disk-guard: the count of the disks ended without saying what it did");
                // Not tried again until tomorrow, as one that ran through.
                self.counts.last = Some(self.counts.began);
                return;
            };
            if whole {
                self.counts.last = Some(self.counts.began);
            }
            for line in &lines {
                if let Err(error) = self.journal.write(line) {
                    say!("disk-guard: journalling a walk: {error}");
                }
            }
        }
    }
}
