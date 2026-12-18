//! A package turned back later than its swap's reading: `current` put
//! back on a version still kept, by somebody's word or a program's.
//!
//! A guard's reading after a swap watches for minutes (guard.rs), and
//! what a swap breaks may show hours on: on a machine whose pi hosts
//! hold their own restart until their person has left, a swap of the
//! harness restarts nothing while it is read, and a host that falls
//! when it does restart was, through 18 December 2026, left down with
//! the harness that felled it still installed. Whatever sees such a
//! fall knows which version stood before it, which this can't, so it
//! is told: the version to go back to, by its folder's name, and why.
//!
//! It is the turn back a reading makes (turned.rs): the commit `current`
//! names is kept as turned back, so no update takes it or a commit that
//! holds it until one names it by hand, and then the link is moved,
//! with the line of it kept (moves.rs). It waits for an update under
//! way to end, since one may hold the package through its own reading,
//! and fails toward leaving `current`: a version that is gone, one
//! `current` already names and a name that is no version's turn
//! nothing back, and a link that can't be moved is kept as a swap
//! that was to be turned back and wasn't.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::config::{Config, Package};
use crate::moves::{self, Move, What};
use crate::run;
use crate::turned;
use crate::version::Place;

/// How long a turn back waits for an update that holds the package: a
/// build, a warm and a reading after together take minutes, and what
/// asked for the turn back is most often a unit nothing asks again.
pub const WAITS: Duration = Duration::from_mins(15);

/// A package turned back: the commit `current` left, which is kept from
/// every update, and the one it names again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turned {
    pub left: String,
    pub to: String,
}

/// The commit a version's folder is named for: what comes before the
/// time of a rebuild.
fn commit_of(version: &str) -> &str {
    version
        .split_once('+')
        .map_or(version, |(commit, _)| commit)
}

/// Where `version` is kept, as `current` would name it: among the
/// versions, or in the folder they were kept in before.
fn kept(place: &Place, version: &str) -> Option<PathBuf> {
    ["versions", "releases"]
        .into_iter()
        .map(|folder| Path::new(folder).join(version))
        .find(|link| place.dir.join(link).is_dir())
}

/// Turn `package` back to `version`, the name of a folder among its
/// versions, for `why`, waiting up to `within` for its lock.
///
/// # Errors
///
/// Says why nothing was turned back: a name that is no version's, a
/// package with nothing installed, a version it no longer keeps or
/// `current` already names, a lock another run held throughout, or a
/// mark or a link that couldn't be written, which is kept among the
/// package's lines too.
pub fn turn_back(
    config: &Config,
    package: &Package,
    version: &str,
    why: &str,
    now: SystemTime,
    within: Duration,
) -> Result<Turned, String> {
    let named = Path::new(version);
    // One name and no more, so nothing but a folder among the versions
    // is reached: a build a run left there half made is hidden by a dot.
    if named.file_name().and_then(|name| name.to_str()) != Some(version) || version.starts_with('.')
    {
        return Err(format!("{version:?} is no version's name"));
    }
    let place = Place::of(config, package);
    let Some(_held) = run::hold_within(&place, within)? else {
        return Err(format!(
            "another update or sweep held it for {} s",
            within.as_secs()
        ));
    };
    run::settle(&place)?;
    let Some(left) = place.current_commit() else {
        return Err("nothing is installed, so there is nothing to turn back".to_owned());
    };
    let Some(link) = kept(&place, version) else {
        return Err(format!("it keeps no version {version}"));
    };
    let same = |a: &Path, b: &Path| fs::canonicalize(a).ok() == fs::canonicalize(b).ok();
    if same(&place.dir.join(&link), &place.current()) {
        return Err(format!("current already names {version}"));
    }
    let to = commit_of(version).to_owned();
    let record = |what| Move::of(now, what, Some(&to), &left);
    match turned::back(&place, &link, &left, why, now) {
        Ok(()) => {
            // The link has moved and the commit is marked: a line that
            // can't be kept takes neither back.
            let _ = moves::keep(&place, &record(What::TurnedBack).because(why));
            Ok(Turned { left, to })
        }
        Err(error) => {
            let why = format!("it was to be turned back ({why}), and wasn't: {error}");
            let _ = moves::keep(&place, &record(What::Unread).because(&why));
            Err(why)
        }
    }
}
