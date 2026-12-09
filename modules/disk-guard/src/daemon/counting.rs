//! Counting the machine's Btrfs disks for their account: the machine's
//! guard, by night, on a thread of its own, and standing down as a
//! writers' hold begins or the night's hours end.

use super::Guard;

#[cfg(target_os = "linux")]
pub(super) use by_night::Counts;

impl Guard {
    /// Reads what the guard reads of its disks by itself, each on a
    /// thread of its own: who holds them, and the count for their
    /// account.
    pub(super) fn read_disks(&mut self, now: f64) {
        self.measure_holders(now);
        // Anywhere but Linux no disk keeps trees a count could read.
        #[cfg(target_os = "linux")]
        self.count_disks(now);
    }
}

#[cfg(target_os = "linux")]
mod by_night {
    use super::Guard;
    use crate::config::Scope;
    use crate::disk_reads::Walk;
    use crate::journal::Line;
    use std::collections::BTreeSet;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread::JoinHandle;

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
    }

    impl Guard {
        /// Starts a count of the disks its classes' roots are on, when the
        /// machine declares classes, the night's hours hold, no writers' hold
        /// stands and the last count is most of a day old; one under way is
        /// stopped as a hold begins or the hours end, and goes on from the
        /// subvolumes it finished the next time one may start.
        pub(super) fn count_disks(&mut self, now: f64) {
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
                self.count_ended(thread);
            }
            if !self.counts.looked {
                // A guard started again counts again only once the count
                // the last one kept is most of a day old.
                let kept = crate::accounting::kept(self.state());
                self.counts.last = kept.iter().map(|count| count.at).reduce(f64::max);
                self.counts.looked = true;
            }
            if !may || !crate::counting::due(self.counts.last, now) {
                return;
            }
            let state = self.state().to_owned();
            let swaps = self.processes.join("swaps");
            let stop = Arc::new(AtomicBool::new(false));
            self.counts.stop = Arc::clone(&stop);
            self.counts.began = now;
            let started = std::thread::Builder::new()
                .name("account".to_owned())
                .spawn(move || {
                    // At idle priority, as the measure of the holders is.
                    crate::commands::idle();
                    // A machine that swaps to no file has none to place.
                    let listed = std::fs::read_to_string(&swaps).unwrap_or_default();
                    let swaps: Vec<_> = crate::accounting::swap_files(&listed)
                        .into_iter()
                        .map(|swap| swap.path)
                        .collect();
                    let stop = || stop.load(Ordering::Relaxed);
                    let (mut lines, mut whole, mut seen) = (Vec::new(), true, BTreeSet::new());
                    for root in classes.values().flat_map(|class| &class.roots) {
                        let btrfs =
                            crate::pool::btrfs_sysfs(root).is_ok_and(|sysfs| sysfs.is_some());
                        let Ok(disk) = crate::pool::pool(root) else {
                            continue;
                        };
                        if !btrfs || !seen.insert(disk) {
                            continue;
                        }
                        let walk = Walk::start();
                        let counted = crate::counting::disk(root, &classes, &swaps, &state, &stop);
                        let walked = walk.end();
                        let spared = match counted {
                            Ok(Some(counted)) => {
                                let spared = counted.subvolumes.saturating_sub(counted.read);
                                if let Err(error) = crate::accounting::keep(&state, counted) {
                                    say!("disk-guard: keeping the disks' account: {error}");
                                }
                                Some(spared)
                            }
                            Ok(None) => None,
                            Err(error) => {
                                say!(
                                    "disk-guard: counting the disk that {} is on: {error}",
                                    root.display()
                                );
                                continue;
                            }
                        };
                        whole &= spared.is_some();
                        lines.push(Line::Walk {
                            at: now,
                            step: "account",
                            seconds: walked.seconds,
                            read: walked.read,
                            spared,
                            cut_short: spared.is_none(),
                        });
                        if !whole {
                            break;
                        }
                    }
                    (lines, whole)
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
