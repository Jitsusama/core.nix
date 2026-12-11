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
//! boot there's none until the first whole survey, and a plan asked
//! before then surveys for itself. An account's folder lasts as long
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
/// goes only once `boot` holds this one, so a plan is never left with
/// neither by a write that failed. Where `boot` refuses it, it is
/// kept in `state` as it was before any was kept for the boot: left
/// as it stood there, a survey a guard before this one made answered
/// every plan for as long as the folder refused, whatever its age.
///
/// # Errors
///
/// When it can't be written to `boot`, kept in `state` or not, or the
/// one in `state` can't be removed.
pub fn save(boot: Option<&Path>, state: &Path, surveyed: &Surveyed) -> io::Result<()> {
    let Some(boot) = boot else {
        return crate::state::save(&path(state), surveyed);
    };
    if let Err(refused) = crate::state::save(&path(boot), surveyed) {
        crate::state::save(&path(state), surveyed)?;
        return Err(refused);
    }
    match fs::remove_file(path(state)) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// The survey kept in `boot`, or the one a guard left in `state`, the
/// later where both hold one: a guard from before any was kept for the
/// boot, run again after a rollback, keeps its own in `state` while the
/// one in `boot` stands, and so does a guard whose `boot` refused the
/// write. None when neither holds one that can be read, since a plan
/// then only surveys for itself. The two are told apart by the wall
/// time each guard wrote, so a clock set back between them reads the
/// older until the next whole survey.
pub fn load(boot: Option<&Path>, state: &Path) -> Option<Surveyed> {
    // One that won't read is as none: the plan surveys for itself.
    let kept =
        |folder: &Path| -> Option<Surveyed> { crate::state::load(&path(folder)).ok().flatten() };
    let (boot, state) = (boot.and_then(kept), kept(state));
    let later = state
        .as_ref()
        .zip(boot.as_ref())
        .is_some_and(|(state, boot)| state.at > boot.at);
    if later { state } else { boot.or(state) }
}
