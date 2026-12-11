//! What keeps the Nix store, read once a night's count of the disks is
//! over, on a thread of its own at the count's priority, after the
//! count's own record is kept: what stands a count down stands this
//! down too, to be read again once the guard may, and a night that
//! reads the disks reads the store once.

use super::by_night::{Hears, said};
use crate::journal::Line;
use crate::store_holders::Declared;
use crate::store_kept::{FILE, STOOD_DOWN};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

/// What a reading of the store's holders is asked with: the `nix`
/// whose `nix-store` lists the store, where the store and Nix's own
/// links to its roots lie, and the kinds of holder the machine
/// declares.
pub(super) struct Asked {
    pub nix: PathBuf,
    pub store: PathBuf,
    pub roots: PathBuf,
    pub declared: Declared,
}

/// A read under way: its thread, which gives the journal's line for it
/// and whether it was stood down, and what stands it down.
type UnderWay = (JoinHandle<(Line, bool)>, Arc<AtomicBool>);

/// The guard's reads of what keeps the store.
#[derive(Default)]
pub(super) struct Reads {
    /// Whether a night's count is over and the store not yet read for
    /// it. Not kept past a guard: one started again reads with the
    /// next night's count.
    owed: bool,
    under_way: Option<UnderWay>,
    /// Whether what an earlier guard kept was looked at, once, to drop
    /// it where the machine no longer declares any kind.
    tidied: bool,
}

impl Reads {
    /// A night's count is over: the store is read once the guard may,
    /// where the machine declares kinds of holder.
    pub fn owe(&mut self, declared: &Declared) {
        self.owed = !declared.holders.is_empty();
    }

    /// A count is due, whose end owes the read anew: one stood down
    /// and not begun again is left to it, so a night reads once.
    pub fn left_to_the_count(&mut self) {
        self.owed = false;
    }

    /// Whether a read is under way, or owed and not begun.
    pub fn busy(&self) -> bool {
        self.owed || self.under_way.is_some()
    }

    /// Whether, asked once a guard, what an earlier one kept of the
    /// store is to be dropped: where the machine declares no kind now,
    /// the account would go on saying a reading nothing renews.
    pub fn drops(&mut self, declared: &Declared) -> bool {
        !std::mem::replace(&mut self.tidied, true) && declared.holders.is_empty()
    }

    /// Moves the read on: stands one under way down for `why`, where
    /// the guard may not go on, saying so once; takes up one that
    /// ended, giving the journal's line for it; and begins one owed
    /// where the guard may, with what `asked` gives. Says besides
    /// whether a read is under way after it.
    pub fn step(
        &mut self,
        why: Option<&str>,
        asked: impl FnOnce() -> (Asked, PathBuf),
        hears: Option<&Hears>,
    ) -> (Option<Line>, bool) {
        let mut line = None;
        if let Some((thread, stop)) = self.under_way.take_if(|(thread, _)| thread.is_finished()) {
            drop(stop);
            if let Ok((walked, stood_down)) = thread.join() {
                self.owed = stood_down;
                line = Some(walked);
            } else {
                self.owed = false;
                let wordless = "disk-guard: the read of what keeps the store ended without \
                                saying what it did";
                said(hears, wordless);
            }
        }
        if let Some((_, stop)) = &self.under_way {
            if let Some(why) = why
                && !stop.swap(true, Ordering::Relaxed)
            {
                let stands_down = format!(
                    "disk-guard: the read of what keeps the store stands down for {why}, to \
                     read it again once it may"
                );
                said(hears, &stands_down);
            }
            return (line, true);
        }
        if !self.owed || why.is_some() {
            return (line, false);
        }
        let (asked, state) = asked();
        let stop = Arc::new(AtomicBool::new(false));
        let (stops, hearing) = (Arc::clone(&stop), hears.cloned());
        let started = std::thread::Builder::new()
            .name("store".to_owned())
            .spawn(move || {
                // At idle priority, as the count before it is.
                crate::commands::idle();
                read(&asked, &state, &stops, hearing.as_ref())
            });
        match started {
            Ok(thread) => self.under_way = Some((thread, stop)),
            Err(error) => {
                self.owed = false;
                let failed = format!("disk-guard: reading what keeps the store: {error}");
                said(hears, &failed);
            }
        }
        (line, self.under_way.is_some())
    }
}

/// Reads what keeps the store and keeps it in the state folder `state`
/// for every account to read, and gives the journal's line for the
/// read, and whether `stop` stood it down. A read that fails is said
/// and keeps what the last one kept, as one stood down does: the next
/// night's count reads again.
fn read(asked: &Asked, state: &Path, stop: &AtomicBool, hears: Option<&Hears>) -> (Line, bool) {
    let began = std::time::Instant::now();
    let at = crate::daemon::wall_now();
    let listing = (true, stop);
    let kept = crate::store_kept::read(&asked.nix, &asked.store, &asked.declared, listing, at)
        .and_then(|kept| {
            let kept = crate::store_kept::Kept {
                gone_links: crate::store_holders::gone(&asked.roots.join("auto")),
                ..kept
            };
            let unkept = |error| format!("keeping it: {error}");
            crate::store_kept::keep(state, &kept).map_err(unkept)
        });
    let stood_down = kept.as_ref().is_err_and(|why| why == STOOD_DOWN);
    if let Err(why) = &kept
        && !stood_down
    {
        let unread = format!(
            "disk-guard: what keeps the store wasn't read, so the account says it as it \
             was last read: {why}"
        );
        said(hears, &unread);
    }
    let line = Line::Walk {
        at,
        step: "store",
        seconds: began.elapsed().as_secs_f64(),
        read: None,
        spared: None,
        rested: None,
        short: None,
        cut_short: kept.is_err(),
    };
    (line, stood_down)
}

/// Drops what was kept of the store's holders in `state`, saying where
/// it stays.
pub fn drop_kept(state: &Path, hears: Option<&Hears>) {
    match std::fs::remove_file(state.join(FILE)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            let stays = format!(
                "disk-guard: dropping what was kept of the store's holders, which this \
                 machine no longer declares: {error}"
            );
            said(hears, &stays);
        }
        _ => {}
    }
}
