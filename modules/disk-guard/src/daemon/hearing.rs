//! Hearing opens: marking build folders for fanotify, taking what it
//! heard, and the roots and holds that say a path is in use.

use super::{Guard, Hearing, Holding};
use crate::clock::Tick;
use crate::config::Source;
use crate::discover;
use crate::disk_reads::Walk;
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

/// The targets under `root` to `depth`, by a walk that goes into only the
/// folders straight under it whose stamp moved since a walk `marks` kept
/// read what they held, and how many it spared. A stop ends the walk, as
/// it ends a survey's: a walk of every cargo root under a loaded disk can
/// take minutes. One it cut short is kept nowhere, and finds nothing. A
/// finished one keeps what each folder it went into held, and what the
/// whole root held, stamped `stamp`, read just before it began, and dated
/// by the oldest walk it reused, so a target made deeper than a spared
/// folder's stamp reads still waits no more than six hours.
fn walk_root(
    marks: &mut crate::marks::Marks,
    home: Option<&Path>,
    (root, depth): (&Path, Option<u32>),
    (stamp, now): (f64, f64),
) -> (Vec<PathBuf>, usize) {
    let below = depth.map(|depth| depth.saturating_sub(1));
    let kept = &marks.trees;
    let mut spared = Vec::new();
    let mut standing = BTreeSet::new();
    let mut walked = Vec::new();
    let mut oldest = now;
    let found = discover::walk_sparing(
        root,
        depth.map(|depth| depth as usize),
        home,
        &crate::commands::stop_waiting,
        &mut |tree| {
            standing.insert(tree.to_owned());
            // Read before the walk goes in, as the root's is.
            let stamp = crate::sizes::stamp(tree);
            if let Some((targets, at)) = kept.fresh_since((tree, below), stamp, now) {
                spared.extend_from_slice(targets);
                oldest = oldest.min(at);
                return true;
            }
            walked.push((tree.to_owned(), stamp));
            false
        },
    );
    let Ok(found) = found else {
        return (Vec::new(), 0);
    };
    let trees = standing.len() - walked.len();
    let mut targets: Vec<PathBuf> = found
        .into_iter()
        .filter(|tree| tree.kind == discover::Kind::Target)
        .map(|tree| tree.path)
        .collect();
    marks.keep_trees(depth, now, &targets, &walked);
    marks.trees.keep_only_under(root, &standing);
    targets.extend(spared);
    marks
        .targets
        .keep_paths((root, depth), (stamp, oldest), targets.clone());
    (targets, trees)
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
                            Seen::Opened(path) => {
                                let heard = scratch.iter().find_map(|root| {
                                    Some((root, crate::scratch::heard_entry(root, &path)?))
                                });
                                if let Some((_, entry)) = &heard {
                                    uses.opened_scratch(entry, now);
                                }
                                // Scratch is dated by its entry alone, so a
                                // busy quest adds no line a file, unless a
                                // build's folder there was marked too. One
                                // deeper than the scratch marks reach came
                                // through a build's, marked or not yet noted.
                                let built = || {
                                    path.parent()
                                        .is_some_and(|dir| uses.heard.contains_key(dir))
                                };
                                let scratch_alone = heard.as_ref().is_some_and(|(root, _)| {
                                    crate::scratch::heard_through_scratch(root, &path)
                                });
                                if !scratch_alone || built() {
                                    uses.opened(&path, now);
                                }
                            }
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
    /// it, by a survey or by this, or that walk is six hours old
    /// ([`crate::marks::WALK_AGAIN_AFTER`]); otherwise the targets that
    /// walk found are marked again without one. Only the walk is spared:
    /// every target is marked, so a mark lost with a folder made anew is
    /// put back hourly, as before. A target made deeper than the stamp
    /// reads, as a crate's own target three levels below a work tree is,
    /// goes unmarked until the next survey or the six-hour walk, which
    /// fails safe: its builds keep the hour, as those in a folder that
    /// couldn't be marked do. A mark that walked no root journals no
    /// walk, so the journal's walk lines count only what read the disk.
    ///
    /// A root whose stamp moved is walked into only where it changed: a
    /// folder straight under it whose own stamp holds since a walk kept
    /// what it held, under six hours ago, gives those targets unread, and
    /// the walk line says how many were spared. A root of work trees moves
    /// whenever one is cut or taken, while most trees in it lie idle.
    pub(super) fn mark(&mut self, tick: &Tick) {
        let Some(watch) = self.opens.clone() else {
            return;
        };
        if !self.listening.load(Ordering::SeqCst) {
            return;
        }
        if self.marks.at.is_some_and(|at| tick.wall - at < MARK_EVERY) {
            return;
        }
        self.marks.at = Some(tick.wall);
        let walk = Walk::start();
        let mut walked = false;
        let mut spared = 0_usize;
        let mut marked = Vec::new();
        let mut unmarked = 0_usize;
        let mut why = None;
        for source in self.config.sources.values() {
            let Source::Cargo { roots, depth, .. } = source else {
                continue;
            };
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
                } else {
                    walked = true;
                    let home = self.home.as_deref();
                    let (targets, trees) =
                        walk_root(&mut self.marks, home, (&root, *depth), (stamp, tick.wall));
                    spared += trees;
                    targets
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
        for dir in gone.iter().chain(&forgot) {
            uses.heard.remove(dir);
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
        if let Some(before) = &self.holding {
            if before.roots.iter().any(|root| !now.roots.contains(root)) {
                self.root_left = true;
            }
            if before
                .processes
                .iter()
                .any(|process| !now.processes.contains(process))
            {
                self.held_ended = true;
                self.collect = true;
            }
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
