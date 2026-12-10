//! What keeps the Nix store, read where a night's count of the disks
//! ends, on the count's own thread and at its priority: what stands a
//! count down stands this down too, and a night that reads the disks
//! reads the store once.

use super::by_night::{Hears, said};
use crate::journal::Line;
use crate::store_holders::Declared;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// What a reading of the store's holders is asked with: the `nix`
/// whose `nix-store` lists the store, where the store lies, and the
/// kinds of holder the machine declares.
pub(super) struct Asked {
    pub nix: PathBuf,
    pub store: PathBuf,
    pub declared: Declared,
}

/// Reads what keeps the store and keeps it in the state folder `state`
/// for every account to read, and gives the journal's line for the
/// read; nothing where the machine declares no kinds. A read that
/// fails, or is stopped with the count, is said and keeps what the
/// last one kept: the next night's count reads again.
pub(super) fn read(
    asked: &Asked,
    state: &Path,
    stop: &AtomicBool,
    hears: Option<&Hears>,
) -> Option<Line> {
    if asked.declared.holders.is_empty() {
        return None;
    }
    let began = std::time::Instant::now();
    let at = crate::daemon::wall_now();
    let listing = (true, stop);
    let kept = crate::store_kept::read(&asked.nix, &asked.store, &asked.declared, listing, at)
        .and_then(|kept| {
            let unkept = |error| format!("keeping it: {error}");
            crate::store_kept::keep(state, &kept).map_err(unkept)
        });
    if let Err(why) = &kept {
        let unread = format!(
            "disk-guard: what keeps the store wasn't read, so the account says it as it \
             was last read: {why}"
        );
        said(hears, &unread);
    }
    Some(Line::Walk {
        at,
        step: "store",
        seconds: began.elapsed().as_secs_f64(),
        read: None,
        spared: None,
        rested: None,
        cut_short: kept.is_err(),
    })
}
