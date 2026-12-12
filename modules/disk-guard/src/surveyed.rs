//! The last whole survey a daemon's pass made, kept so `disk-guard plan`
//! shows what a pass would take without walking every source again: on
//! 9 November a plan's own walk ran past 200 seconds on a full machine
//! and printed nothing.
//!
//! It's kept in the folder that lasts until the next boot, where the
//! machine holds one in memory, and beside the daemon's memory where it
//! doesn't. Kept beside the memory everywhere, on 11 December a
//! workstation's was 6.7 MB written to its disk after each of 24 to 208
//! whole surveys a day, for a plan asked a few times a week. After a
//! boot there's none until the first whole survey, unless a guard
//! left one beside its memory, and a plan asked with none kept
//! surveys for itself. The machine's guard keeps none: a plan reads
//! its own account's guard's, and nothing reads the machine's. An
//! account's folder lasts as long
//! as the account has a session or lingers, so one that logs out
//! whole within a boot starts as after a boot.

use crate::plan::Candidate;
use crate::survey::Offer;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::{fs, io};

/// Where in a daemon's state it's kept.
pub const FILE: &str = "survey.json";

/// What a survey offered, and when, in wall seconds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Surveyed {
    #[serde(default = "crate::state::version")]
    pub version: u32,
    pub at: f64,
    pub offered: Vec<Offered>,
}

/// One candidate, and the filesystem it lies on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offered {
    pub device: u64,
    pub candidate: Candidate,
}

impl Surveyed {
    pub fn new(at: f64, offers: &[Offer]) -> Self {
        Self {
            version: crate::state::VERSION,
            at,
            offered: offers
                .iter()
                .map(|offer| Offered {
                    device: offer.device,
                    candidate: offer.candidate.clone(),
                })
                .collect(),
        }
    }
}

pub fn path(folder: &Path) -> PathBuf {
    folder.join(FILE)
}

/// Keeps `surveyed` in `boot`, the folder that lasts until the next
/// boot, and else in `state`. The one an earlier guard kept in `state`
/// goes only once `boot` holds this one. Where `boot` refuses it, it is
/// kept in `state` as it was before any was kept for the boot: left
/// as it stood there, a survey a guard before this one made answered
/// every plan for as long as the folder refused, whatever its age.
///
/// A write is made beside the file it replaces, so a folder with
/// room for one survey and not for two refuses each after its first.
/// The one `boot` took before goes then, a folder with no room left
/// still letting a file go, and the write is made once more: let go
/// only after `state` took this one, the room it freed took the next
/// survey, whose keeping freed none, and a folder short of room was
/// said as refusing and as mended by turns, at every whole survey. A
/// plan asked between the two finds neither, and surveys for itself
/// as after a boot, as does every plan where `state` refuses it too
/// once the one in `boot` went: that is said as none being kept. One
/// left there where `boot` refuses still would answer every plan
/// after a clock set back, being the later.
///
/// # Errors
///
/// When it can't be written to `boot`, kept in `state` or not, or the
/// one in `state` can't be removed: each names its folder and says
/// what became of the survey, in words that stay the same from one
/// survey to the next while the cause does, so a guard says it once.
pub fn save(boot: Option<&Path>, state: &Path, surveyed: &Surveyed) -> io::Result<()> {
    save_by(crate::state::save, boot, state, surveyed)
}

/// `save`, each file written by `write`.
fn save_by(
    mut write: impl FnMut(&Path, &Surveyed) -> io::Result<()>,
    boot: Option<&Path>,
    state: &Path,
    surveyed: &Surveyed,
) -> io::Result<()> {
    let within = |folder: &Path, error: &io::Error| format!("{}: {error}", folder.display());
    let Some(boot) = boot else {
        return write(&path(state), surveyed)
            .map_err(|error| io::Error::other(within(state, &error)));
    };
    let refused = write(&path(boot), surveyed).err().and_then(|refused| {
        // One that won't go is read only where it is the later of
        // the two, as after a clock set back.
        let freed = fs::remove_file(path(boot)).is_ok();
        let again = freed.then(|| write(&path(boot), surveyed));
        again.map_or(Some(refused), Result::err)
    });
    if let Some(refused) = refused {
        let refused = within(boot, &refused);
        let said = match write(&path(state), surveyed) {
            Ok(()) => format!(
                "{refused}; kept in {} instead, written to its disk at each whole survey",
                state.display()
            ),
            Err(error) => {
                let nor = within(state, &error);
                // Said of what a plan finds now, not of what this
                // save meant: the one `boot` held went before either
                // write was known to land.
                if path(boot).exists() || path(state).exists() {
                    format!("{refused}; nor in {nor}; a plan reads the last one kept")
                } else {
                    format!("{refused}; nor in {nor}; none is kept, so a plan surveys for itself")
                }
            }
        };
        return Err(io::Error::other(said));
    }
    match fs::remove_file(path(state)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(io::Error::other(format!(
            "kept in {}, but the one before it in {} won't go: {error}",
            boot.display(),
            state.display()
        ))),
        _ => Ok(()),
    }
}

/// Removes the survey kept in each of `folders`, as a guard that keeps
/// none does of what a guard before it kept there.
pub fn forget<'a>(folders: impl IntoIterator<Item = &'a Path>) {
    for folder in folders {
        // None was kept there, or one that won't go stays as it was:
        // nothing reads it, so it only holds the room it took.
        let _ = fs::remove_file(path(folder));
    }
}

/// The survey kept in `boot`, or the one a guard left in `state`, the
/// later where both hold one: a guard from before any was kept for the
/// boot, run again after a rollback, keeps its own in `state` while the
/// one in `boot` stands. None when neither holds one that can be read,
/// since a plan then only surveys for itself. The two are told apart by
/// the wall time each guard wrote, so a clock set back between them
/// reads the older until the clock passes it or `boot` next takes one.
/// `state` is read first, and once more where neither held one: a
/// guard keeping one writes `boot` before it clears `state`, and
/// where `boot` refuses twice clears `boot` before it writes
/// `state`, so a plan asked between the two finds one of them once
/// `state` is written.
pub fn load(boot: Option<&Path>, state: &Path) -> Option<Surveyed> {
    // One that won't read is as none: the plan surveys for itself.
    load_by(
        |folder| crate::state::load(&path(folder)).ok().flatten(),
        boot,
        state,
    )
}

/// `load`, the survey each folder keeps read by `kept`.
fn load_by(
    mut kept: impl FnMut(&Path) -> Option<Surveyed>,
    boot: Option<&Path>,
    state: &Path,
) -> Option<Surveyed> {
    let beside = kept(state);
    let boot = boot.and_then(&mut kept);
    let state = beside.or_else(|| boot.is_none().then(|| kept(state)).flatten());
    let later = state
        .as_ref()
        .zip(boot.as_ref())
        .is_some_and(|(state, boot)| state.at > boot.at);
    if later { state } else { boot.or(state) }
}

#[cfg(test)]
mod tests;
