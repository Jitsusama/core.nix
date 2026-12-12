//! What Joel asks cleared now: a folder whose builds, caches and waste he
//! wants gone without waiting for the disk to fill or for them to sit idle.
//! `disk-guard clear` leaves an ask in the guard's state, one file per ask
//! so two asks never race over one file, and the daemon takes each on its
//! next step. An ask stays until its pass ends, and its folder is said
//! as clearing until then: by the guard, which leaves out an ask whose
//! clear it made and whose file it couldn't let go of, and by a
//! command, which marks only what was asked since the guard wrote.

use crate::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The folder the asks sit in, in a guard's state folder.
pub const DIR: &str = "clears";

/// One ask: the folder, and when it was asked, in wall seconds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ask {
    #[serde(with = "crate::state::paths::one")]
    pub path: PathBuf,
    pub at: f64,
}

/// Asks for `path` to be cleared.
pub fn ask(state: &Path, path: &Path, now: f64) -> io::Result<()> {
    let dir = state.join(DIR);
    fs::create_dir_all(&dir)?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let file = dir.join(format!("{nanos}.{}.json", std::process::id()));
    state::save(
        &file,
        &Ask {
            path: path.to_owned(),
            at: now,
        },
    )
}

/// Every ask waiting or under way, oldest first, each with its file. One
/// that won't read is left out, and stays for whoever can read it.
pub fn asked(state: &Path) -> io::Result<Vec<(PathBuf, Ask)>> {
    let entries = match fs::read_dir(state.join(DIR)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut asks = Vec::new();
    for entry in entries {
        let file = entry?.path();
        // A half-written ask is named with a dot, and isn't one yet.
        let named = file.file_name().and_then(|name| name.to_str());
        let json = file
            .extension()
            .is_some_and(|extension| extension == "json");
        if !json || named.is_none_or(|name| name.starts_with('.')) {
            continue;
        }
        if let Ok(Some(ask)) = state::load::<Ask>(&file) {
            asks.push((file, ask));
        }
    }
    asks.sort_by(|(_, a), (_, b)| a.at.total_cmp(&b.at));
    Ok(asks)
}

/// The folders asked cleared, in two: those asked since `written`,
/// when the status file was last written, and those asked before. A
/// guard wrote that status with every ask before it in hand, and only
/// it knows which of them it made and couldn't let go of, so of a
/// folder asked before only the file says whether it clears still. A
/// status that says no time is no word on any ask, and each is one
/// asked since, as one asked the very second it was written is. A
/// guard only starting moves the heartbeat of the status the last one
/// left and marks nothing (`daemon::status::restamp`): until its
/// first step writes its own, a folder whose clear the last guard
/// made and whose file stays reads as clearing no longer, though
/// that step makes the clear again.
pub fn clearing_around(state: &Path, written: Option<f64>) -> (Vec<PathBuf>, Vec<PathBuf>) {
    // Asks that can't be listed mark nothing, and the guard's own step
    // says why as it takes them.
    let asks = asked(state).unwrap_or_default();
    let (since, before): (Vec<_>, Vec<_>) = asks
        .into_iter()
        .map(|(_, ask)| ask)
        .partition(|ask| written.is_none_or(|written| ask.at >= written));
    let folders = |asks: Vec<Ask>| asks.into_iter().map(|ask| ask.path).collect();
    (folders(since), folders(before))
}

/// The folders being cleared but those of the asks in the files
/// `made`, whose clears a guard made and whose files it couldn't let
/// go of: marked, their holders said they clear for as long as the
/// files stood.
pub fn clearing_but(state: &Path, made: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    // Asks that can't be listed mark nothing, and the guard's own step
    // says why as it takes them.
    asked(state)
        .unwrap_or_default()
        .into_iter()
        .filter(|(file, _)| !made.contains(file))
        .map(|(_, ask)| ask.path)
        .collect()
}

/// Ends an ask once its pass has.
pub fn done(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}
