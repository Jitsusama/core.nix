//! What a commit turned back keeps an update from: itself, and every
//! commit that holds it.
//!
//! A repository that lands many times a day puts an unrelated commit on
//! top of a bad one far more often than its cure, and a follower that
//! took each would swap the fault in again at every landing, with what
//! its person meets restarted twice each time. Nothing here can tell a
//! cure from a commit that merely came after, so neither is taken until
//! an update names one by hand, which is somebody's word that it may
//! be: that takes away each turned-back commit the named one holds.
//!
//! A turn back is made here, for the reading after a swap (swap.rs)
//! and for one asked later (back.rs) alike.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::SystemTime;

use crate::config::Config;
use crate::moves;
use crate::version::{self, Place};

/// Turn `current` back to the link `back`, with `commit`, the one it
/// names, kept as turned back first: a run stopped between the two
/// takes the commit no second time. A link that can't be moved takes
/// the mark away again, since the package stays on the commit, and one
/// marked there would keep every later commit from it.
///
/// # Errors
///
/// Says why the mark couldn't be kept or the link moved, and where the
/// mark then stays.
pub(crate) fn back(
    place: &Place,
    back: &Path,
    commit: &str,
    why: &str,
    now: SystemTime,
) -> Result<(), String> {
    moves::turn_back(place, commit, why, now)
        .map_err(|error| format!("it couldn't be kept as turned back: {error}"))?;
    version::swap(place, back, now).map_err(|error| match moves::take_again(place, commit) {
        Ok(_) => error,
        Err(stays) => format!("{error}; and its mark stays: {stays}"),
    })
}

/// The commits turned back, in order.
fn turned(place: &Place) -> Result<Vec<String>, String> {
    let dir = moves::turned_back_dir(place);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", dir.display())),
    };
    let mut turned: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    turned.sort();
    Ok(turned)
}

fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

/// Why no follower takes `commit`, where one turned back keeps it: it
/// was turned back itself, or it holds one that was. What can't be
/// read, or weighed by git, keeps it too: a commit turned back is not
/// taken again on a failed read's word.
#[must_use]
pub fn keeps(
    config: &Config,
    place: &Place,
    commit: &str,
    env: &[(String, String)],
) -> Option<String> {
    if let Some(why) = moves::turned_back(place, commit) {
        return Some(format!("it was turned back: {why}"));
    }
    let turned = match turned(place) {
        Ok(turned) => turned,
        Err(why) => return Some(format!("what was turned back can't be read: {why}")),
    };
    turned.iter().find_map(|back| {
        let why = moves::turned_back(place, back).unwrap_or_default();
        match version::reaches(config, place, back, commit, env) {
            Ok(false) => None,
            Ok(true) => Some(format!(
                "it holds {}, which was turned back: {why}",
                short(back)
            )),
            Err(error) => Some(format!(
                "it may hold {}, which was turned back ({why}), and git couldn't say: {error}",
                short(back)
            )),
        }
    })
}

/// Take `commit` again, as an update that names it by hand does: it
/// and each commit it holds leave those turned back.
///
/// # Errors
///
/// Says what couldn't be read, weighed or removed.
pub fn take_again(
    config: &Config,
    place: &Place,
    commit: &str,
    env: &[(String, String)],
) -> Result<(), String> {
    moves::take_again(place, commit)?;
    for back in turned(place)? {
        if version::reaches(config, place, &back, commit, env)? {
            moves::take_again(place, &back)?;
        }
    }
    Ok(())
}
