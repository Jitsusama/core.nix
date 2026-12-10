//! Hearing opens: marking build folders for fanotify, taking what it
//! heard, and the roots and holds that say a path is in use.

use super::{Guard, Hearing, Holding, held_off};
use crate::clock::Tick;
use crate::config::Source;
use crate::disk_reads::Walk;
use crate::marks::Sparing;
use crate::opens::Seen;
use crate::replaced::Uses;
use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How often the targets are walked for a profile and its `deps` to watch:
/// one built since goes unheard until then, and is dated from when it's
/// first watched.
pub(super) const MARK_EVERY: f64 = 3600.0;

/// How many failed reads of opens in a row end the listening, and how
/// long it waits after each: one that passes, as running short of memory
/// does, costs a few seconds' lost events rather than an hour floor for
/// every build until the guard restarts.
pub const LISTEN_TRIES: u32 = 5;

pub(super) const LISTEN_PAUSE: Duration = Duration::from_secs(1);

/// How long a user daemon's word holds a filesystem's passes for it.
pub(super) const SPOKEN_FOR: std::time::Duration = std::time::Duration::from_secs(60);

/// Whether a user daemon spoke for the filesystem within the minute, so it
/// drives that filesystem's passes.
pub(super) fn spoken_for(hearing: Option<&Hearing>, device: u64) -> bool {
    hearing.is_some_and(|hearing| {
        let spoken = hearing
            .spoken
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        spoken
            .get(&device)
            .is_some_and(|at| at.elapsed() < SPOKEN_FOR)
    })
}

/// How the hourly marks' walk of `root` spares the folders under it: on a
/// disk among `calm`, one that changed waits besides, unless its source
/// is `budgeted`. The marks take nothing, so they never walk as for a
/// disk short of room, which its surveys do.
fn marks_spare(root: &Path, budgeted: bool, calm: &BTreeSet<u64>) -> Sparing {
    let on_calm = crate::pool::pool(root).is_ok_and(|disk| calm.contains(&disk));
    if on_calm && !budgeted {
        Sparing::Calm
    } else {
        Sparing::Unchanged
    }
}

impl Guard {
    /// Hears from `watch` who opens the artifacts of the targets it finds,
    /// on a thread of its own, so a busy build's thousands of opens never
    /// wait on a step. The thread ends with the guard, after
    /// [`LISTEN_TRIES`] failed reads in a row, or on a panic, after which
    /// the guard counts itself deaf.
    pub fn listen(&mut self, watch: Arc<crate::opens::Watch>) {
        let heard = Arc::clone(&watch);
        self.listen_to(watch, move |within| heard.wait(within));
    }

    /// [`Guard::listen`], hearing through `wait` what the watch marks: the
    /// way a test hands it a read that fails or panics.
    pub fn listen_to(
        &mut self,
        watch: Arc<crate::opens::Watch>,
        mut wait: impl FnMut(Duration) -> io::Result<Vec<Seen>> + Send + 'static,
    ) {
        /// Says the guard no longer hears however the thread ends,
        /// unwinding included, and forgets what it heard and watched, so
        /// neither this guard nor the next, reading the saved record,
        /// takes the deaf stretch for heard.
        struct Deafens(Arc<AtomicBool>, std::sync::Weak<Mutex<Uses>>);
        impl Drop for Deafens {
            fn drop(&mut self) {
                if std::thread::panicking() {
                    say!("disk-guard: hearing opens panicked, so builds keep the hour");
                }
                self.0.store(false, Ordering::SeqCst);
                if let Some(uses) = self.1.upgrade() {
                    uses.lock().unwrap_or_else(PoisonError::into_inner).deaf();
                }
            }
        }
        let uses = Arc::downgrade(&self.uses);
        let scratch = self.scratch_roots();
        self.listening.store(true, Ordering::SeqCst);
        let deafens = Deafens(Arc::clone(&self.listening), Arc::downgrade(&self.uses));
        let spawned = std::thread::Builder::new()
            .name("opens".to_owned())
            .spawn(move || {
                let _deafens = deafens;
                let mut failed = 0;
                loop {
                    let seen = wait(Duration::from_secs(1));
                    let Some(uses) = uses.upgrade() else { return };
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map_or(0.0, |since| since.as_secs_f64());
                    let seen = match seen {
                        Ok(seen) => {
                            failed = 0;
                            seen
                        }
                        // A failed read may have lost opens of anything
                        // marked, and may pass, as running short of memory
                        // does, so it counts as lost events and is tried
                        // again a moment later.
                        Err(error) => {
                            failed += 1;
                            uses.lock()
                                .unwrap_or_else(PoisonError::into_inner)
                                .lost(now);
                            if failed >= LISTEN_TRIES {
                                say!(
                                    "disk-guard: stopped hearing opens ({error}), \
                                     so builds keep the hour"
                                );
                                return;
                            }
                            say!("disk-guard: reading opens failed ({error}), trying again");
                            drop(uses);
                            std::thread::sleep(LISTEN_PAUSE);
                            continue;
                        }
                    };
                    if seen.is_empty() {
                        continue;
                    }
                    let mut uses = uses.lock().unwrap_or_else(PoisonError::into_inner);
                    for seen in seen {
                        match seen {
                            Seen::Opened(path) => uses.heard_opened(&scratch, &path, now),
                            Seen::Lost => uses.lost(now),
                        }
                    }
                }
            });
        if spawned.is_ok() {
            self.opens = Some(watch);
        } else {
            self.listening.store(false, Ordering::SeqCst);
        }
    }

    /// Marks every profile and its `deps` in the targets the cargo sources
    /// hold, at first and hourly after, so a build made since is heard too.
    /// A folder that was made anew loses its mark with the old one and gets
    /// one again, heard from then. Each is dated as its mark lands, since
    /// the walk can take minutes in which an unmarked folder hears nothing.
    /// A guard that no longer hears marks nothing, as nothing would come of
    /// it.
    ///
    /// A root is walked only when its stamp moved since the last walk of
    /// it, by a survey or by this, or that walk is a day old
    /// ([`crate::marks::WALK_AGAIN_AFTER`]); otherwise the targets that
    /// walk found are marked again without one. Only the walk is spared:
    /// every target is marked, so a mark lost with a folder made anew is
    /// put back hourly, as before. A target made deeper than the stamp
    /// reads, as a crate's own target three levels below a checkout that
    /// is no subvolume of its own is, where a subvolume's record reads any
    /// depth, goes unmarked until its folder is walked again for its age,
    /// which fails safe: its builds keep the hour, as those in a folder that
    /// couldn't be marked do. A mark that walked no root journals no
    /// walk, so the journal's walk lines count only what read the disk.
    ///
    /// A root whose stamp moved is walked into only where it changed: a
    /// folder straight under it whose own stamp holds since a walk kept
    /// what it held gives those targets unread, and
    /// the walk line says how many were spared. A root of work trees moves
    /// whenever one is cut or taken, while most trees in it lie idle. On
    /// a calm disk a folder that changed waits besides until its walk is
    /// six hours old ([`crate::marks::WALK_AGAIN_CHANGED`]), unless a
    /// budget holds its source: a target made in a folder at work goes
    /// unmarked that long, which fails safe as above.
    pub(super) fn mark(&mut self, tick: &Tick) {
        let Some(watch) = self.opens.clone() else {
            return;
        };
        if !self.listening.load(Ordering::SeqCst) {
            return;
        }
        // A writers' hold keeps the hourly marks from walking, as on 8
        // December two walked 2 GB each inside a call: they mark again
        // what the last walks kept, which reads nothing, and come again
        // to walk as the hold ends. Never a guard's first, without which
        // it hears no build's use.
        let held = self.marks.at.is_some() && held_off(self.writers_held, self.worst_band());
        let hourly = !self.marks.at.is_some_and(|at| tick.wall - at < MARK_EVERY);
        if !hourly && (held || !self.marks.owed) {
            return;
        }
        self.marks.at = Some(tick.wall);
        self.marks.owed = false;
        let walk = Walk::start();
        let mut walked = false;
        let mut spared = 0_usize;
        let mut marked = Vec::new();
        let mut unmarked = 0_usize;
        let mut why = None;
        let (_, calm) = self.short_and_calm(true);
        for source in self.config.sources.values() {
            let Source::Cargo {
                roots,
                depth,
                budget,
            } = source
            else {
                continue;
            };
            let budgeted = crate::survey::budget_bytes(*budget, roots).is_some();
            for root in roots {
                // Keyed as a survey keys its walks, so the two meet.
                let root = crate::survey::resolved(root);
                // Read before the walk, so a root written while it walks
                // is stamped otherwise by the next mark, which walks it.
                let stamp = crate::sizes::stamp(&root);
                let targets = if let Some(targets) =
                    self.marks.targets.fresh((&root, *depth), stamp, tick.wall)
                {
                    targets.to_vec()
                } else if held {
                    self.marks.owed = true;
                    self.marks.targets.kept((&root, *depth)).to_vec()
                } else {
                    walked = true;
                    let sparing = marks_spare(&root, budgeted, &calm);
                    // One a stop cut short or that couldn't read its root
                    // found nothing to mark.
                    let rewalked = self
                        .marks
                        .walk(
                            (&root, *depth),
                            self.home.as_deref(),
                            &crate::commands::stop_waiting,
                            (stamp, tick.wall, sparing),
                        )
                        .unwrap_or_default();
                    spared += rewalked.spared;
                    rewalked.targets()
                };
                for target in targets {
                    for dir in crate::replaced::watched_dirs(&target) {
                        match watch.watch(&dir) {
                            Ok(handle) => {
                                let at = SystemTime::now()
                                    .duration_since(UNIX_EPOCH)
                                    .map_or(0.0, |since| since.as_secs_f64());
                                marked.push((dir, at, handle));
                            }
                            // One gone since the walk found it needs none.
                            Err(error) if dir.is_dir() => {
                                unmarked += 1;
                                why.get_or_insert(error);
                            }
                            Err(_) => {}
                        }
                    }
                }
            }
        }
        self.mark_scratch(&watch);
        // After the walk, so a folder forgotten as it marked is forgotten
        // below before what it marked again is dated.
        let forgot = watch.tidy();
        if walked {
            self.journal_walk(tick.wall, "marks", walk.end(), Some(spared));
        }
        if let Some(why) = why {
            say!(
                "disk-guard: {unmarked} build folders couldn't be marked ({why}, the first), \
                 so their builds keep the hour"
            );
        }
        self.date_marks(&watch, marked, &forgot);
    }

    /// Dates as heard each folder `marked`, by its path, when its mark
    /// landed and its handle, that `watch` still holds a mark on, and
    /// forgets what was heard of those gone and of those the watch
    /// `forgot`.
    fn date_marks(
        &self,
        watch: &crate::opens::Watch,
        marked: Vec<(PathBuf, f64, Vec<u8>)>,
        forgot: &[PathBuf],
    ) {
        // A mark goes with its folder. Which have gone is read before the
        // lock, since a stat on a loaded disk can take seconds, in which
        // the listener would wait and the kernel's queue could overflow.
        let held: Vec<PathBuf> = self
            .uses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .heard
            .keys()
            .cloned()
            .collect();
        let gone: Vec<PathBuf> = held.into_iter().filter(|dir| !dir.is_dir()).collect();
        let mut uses = self.uses.lock().unwrap_or_else(PoisonError::into_inner);
        // A listener that ended while the walk ran forgets what was heard,
        // and these marks must not bring it back. It says it stopped before
        // it takes this lock to forget, so either this sees that, or its
        // forgetting comes after these marks.
        if !self.listening.load(Ordering::SeqCst) {
            return;
        }
        let again = uses.mounted_again(&marked);
        for dir in gone.iter().chain(forgot) {
            uses.heard.remove(dir);
        }
        // What was opened in a forgotten folder until its next mark went
        // unheard, so no build in it counts as watched from before that.
        for dir in forgot {
            uses.watched.remove(dir);
        }
        // One marked in this walk and forgotten after, by the tidy or as
        // another id needed a group, has no mark to hear by, so it isn't
        // dated as heard: the next walk marks it again, and until then its
        // builds keep the hour. One made anew at a forgotten folder's path
        // keeps its own mark and is dated.
        for (dir, at, handle) in marked {
            if !watch.holds(&handle) {
                continue;
            }
            uses.watching(&dir, at);
            uses.marked(&dir, at, handle);
        }
        drop(uses);
        if let Some(again) = again {
            say!("{again}");
        }
    }

    /// The folders the workspaces sources name, under which each quest's
    /// `tmp/` is heard.
    fn scratch_roots(&self) -> Vec<PathBuf> {
        self.config
            .sources
            .values()
            .filter_map(|source| match source {
                Source::Workspaces { path, .. } => Some(path.clone()),
                _ => None,
            })
            .collect()
    }

    /// Marks each quest's `tmp/` and the folders right in it, then each
    /// quest's own folder and the folders right in it, so what a timer or
    /// a lab opens or runs there for seconds a minute dates its entry, as
    /// its writes alone could not. A listing of a few hundred folders, not
    /// a walk, so it journals none. One that can't be marked leaves its
    /// entries dated by their writes, as before.
    ///
    /// Each quest's `tmp/` can be a subvolume of its own, needing a
    /// fanotify group, so scratch claims groups only within half of what
    /// the watch may hold: builds, marked first each walk, keep the rest,
    /// as a build unheard is rebuilt while scratch unheard is only dated
    /// by its writes.
    fn mark_scratch(&self, watch: &crate::opens::Watch) {
        let mut unmarked = 0_usize;
        let mut why = None;
        let share = crate::opens::Watch::most() / 2;
        let roots = self.scratch_roots();
        // Beside tmp/ after it: a quest at work keeps all it left there, so
        // only what an idle quest left needs the date.
        let beside = crate::scratch::heard_beside(&roots);
        for dir in crate::scratch::heard_folders(&roots)
            .into_iter()
            .chain(beside)
        {
            // One gone since it was listed has nothing left to date.
            if let Err(error) = watch.watch_within(&dir, share)
                && dir.is_dir()
            {
                unmarked += 1;
                why.get_or_insert(error);
            }
        }
        if let Some(why) = why {
            say!(
                "disk-guard: {unmarked} scratch folders couldn't be marked ({why}, the first), \
                 so their entries are dated by their writes alone"
            );
        }
    }

    /// Hears user daemons from now on.
    pub fn hear(&mut self, hearing: Hearing) {
        self.hearing = Some(hearing);
    }

    /// Notes what holds the store, and whether anything let go of it since
    /// the last look: a root that left is garbage made, and a process that
    /// ended may have let go of a build nothing else holds.
    pub(super) fn watch_roots(&mut self) {
        if self.store().is_none() {
            return;
        }
        let nix = &self.config.nix;
        let now = Holding::read(&nix.temp_roots, &nix.roots);
        let left = (self.holding.as_ref())
            .is_some_and(|before| before.roots.iter().any(|root| !now.roots.contains(root)));
        if left {
            self.root_left = true;
            self.alive_let_go();
        }
        if let Some(before) = &self.holding
            && (before.processes.iter()).any(|process| !now.processes.contains(process))
        {
            self.held_ended = true;
            self.collect = true;
            self.alive_let_go();
        }
        self.holding = Some(now);
    }

    /// The folders this guard hears now, as a survey would read them.
    pub fn hears(&self) -> Vec<PathBuf> {
        let uses = self.uses_now();
        uses.heard
            .keys()
            .filter(|dir| uses.heard_since(std::slice::from_ref(*dir)).is_some())
            .cloned()
            .collect()
    }

    /// When each build's artifacts were last opened: a copy, so a long
    /// survey never holds up what hears the opens. A listener that ended
    /// forgot what it heard, and a guard with none marks nothing, so the
    /// copy hears nothing then. A guard with none still reads what was
    /// watched, as `plan` reads the daemon's record.
    pub(super) fn uses_now(&self) -> Uses {
        self.uses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// When the last lost events were, as the listener counts them: the
    /// moment from which nothing marked is heard.
    pub fn lost_at(&self) -> f64 {
        self.uses_now().unheard
    }

    /// Whether a listing of Nix's garbage is out, begun and not yet heard.
    /// A listing counts as ending at the step that hears it, so this says
    /// whether that step has come.
    pub fn lists_garbage(&self) -> bool {
        self.listing_out.is_some()
    }

    /// Forgets what earlier guards watched, for a daemon that can't hear
    /// opens: their dates stop where it starts, so an older build would
    /// otherwise look unopened for every hour it ran deaf.
    pub fn hears_nothing(&mut self) {
        self.uses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .deaf();
    }
}
