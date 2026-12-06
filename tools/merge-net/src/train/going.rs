//! Whether the train goes for the one asking, and its start where it
//! doesn't: what `ready` asks of the user's manager before it tells a
//! change that it rides. The manager is asked, and the unit started,
//! through whichever door answers (`manager.rs`).
//!
//! A user has one train's unit and may have more than one state folder,
//! a fenced shell naming its own beside the one the user's other shells
//! keep. A change boards by a file under its asker's state folder, and a
//! train reads only the folder it was started in, so a train that goes
//! in another folder would leave the change waiting on a ride that never
//! reads it. The unit is started in its train's folder, which the
//! manager shows as its working directory: a train is the asker's only
//! where that folder is the asker's own.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::manager::{Door, Manager};
use super::{DESCRIBED, UNIT, build, folder};

/// What the user's manager is asked of the train's unit: whether it
/// goes, and in which folder.
const SHOWN: [&str; 3] = ["show", UNIT, "--property=ActiveState,WorkingDirectory"];

/// How the train's unit stands for an asker.
#[derive(Debug, PartialEq, Eq)]
enum Goes {
    /// It goes, and rides the asker's own state folder.
    Ours,
    /// It goes, started in the folder named, which isn't the asker's.
    Anothers(String),
    /// It doesn't go.
    Stopped,
}

/// How the unit the manager `shown` stands for an asker whose train's
/// folder is `train`.
fn goes(shown: &str, train: &Path) -> Goes {
    let field = |name: &str| {
        shown
            .lines()
            .find_map(|line| line.trim().strip_prefix(name)?.strip_prefix('='))
    };
    if !matches!(field("ActiveState"), Some("active" | "activating")) {
        return Goes::Stopped;
    }
    let started_in = field("WorkingDirectory").unwrap_or_default();
    if same(Path::new(started_in), train) {
        Goes::Ours
    } else {
        Goes::Anothers(started_in.to_owned())
    }
}

/// Whether `one` and `other` name the same folder: as written, or once
/// each is followed through its links, as a state folder named by a
/// link and by what it leads to is one folder.
fn same(one: &Path, other: &Path) -> bool {
    one == other
        || fs::canonicalize(one)
            .is_ok_and(|one| fs::canonicalize(other).is_ok_and(|other| one == other))
}

/// The folder `named`, whole: from the root, as systemd names a unit's
/// working directory, rather than from wherever the asker stands. One
/// that can't be named so is left as it is, and matches no unit's.
fn whole(named: &Path) -> PathBuf {
    std::path::absolute(named).unwrap_or_else(|_| named.to_owned())
}

/// Whether the train under `root` goes, started if it didn't. Two readies
/// at once may both find it stopped, and the one whose start loses the
/// race to the other's finds it going after all, rather than being sent
/// off the train. Why no train is boarded is said on stderr, so the
/// asker told to run again alone can read what kept it off.
pub(super) fn goes_or_starts(root: &Path) -> bool {
    match goes_or_starts_with(root, &Manager::of_the_user()) {
        Ok(()) => true,
        Err(why) => {
            // Written rather than printed, as the rest of the train's
            // words are: a write that fails loses the line, not `ready`.
            let _ = writeln!(io::stderr(), "merge-net: {why}");
            false
        }
    }
}

/// As `goes_or_starts`, of the manager `manager` reaches. The unit is
/// started through the door that answered the ask.
///
/// # Errors
///
/// Why no train is boarded: no door answered, a train goes that isn't
/// the asker's, or the unit couldn't be started.
fn goes_or_starts_with(root: &Path, manager: &Manager) -> Result<(), String> {
    let train = whole(&folder(root));
    let (door, shown) = manager.reached(&SHOWN).map_err(|refused| {
        format!("the user's manager answered through no door, so no train is boarded: {refused}")
    })?;
    match goes(&shown, &train) {
        Goes::Ours => Ok(()),
        Goes::Anothers(started_in) => Err(anothers(&started_in, &train)),
        Goes::Stopped => {
            if start(root, manager, &door) {
                return Ok(());
            }
            let now = manager.asked(&door, &SHOWN);
            match now.map(|shown| goes(&shown, &train)) {
                Some(Goes::Ours) => Ok(()),
                Some(Goes::Anothers(started_in)) => Err(anothers(&started_in, &train)),
                // A start the manager refused is final: the door that
                // answered the ask is the manager's own, and what it
                // won't start through that door it starts through none.
                Some(Goes::Stopped) | None => Err(format!(
                    "the train's unit, {UNIT}, couldn't be started, so no train is boarded"
                )),
            }
        }
    }
}

/// Why a train that goes, started in `started_in`, boards no change
/// whose asker's train folder is `train`.
fn anothers(started_in: &str, train: &Path) -> String {
    format!(
        "a train goes that was started in {started_in}, not in {}, so no train is boarded: \
         a user has one train's unit, and this one reads another state folder's riders",
        train.display()
    )
}

/// Whether the train under `root` goes, as the user's manager says
/// through the door that answers.
pub(super) fn going(root: &Path) -> bool {
    going_with(root, &Manager::of_the_user())
}

/// As `going`, of the manager `manager` reaches.
fn going_with(root: &Path, manager: &Manager) -> bool {
    manager
        .reached(&SHOWN)
        .is_ok_and(|(_, shown)| goes(&shown, &whole(&folder(root))) == Goes::Ours)
}

/// Start the train's unit through `door`, beside the asker in its slice:
/// whether systemd took it.
fn start(root: &Path, manager: &Manager, door: &Door) -> bool {
    let Some(merge_net) = build(root, std::env::current_exe()) else {
        return false;
    };
    let train = whole(&folder(root));
    if fs::create_dir_all(&train).is_err() {
        return false;
    }
    // Where the asker's slice can't be read the unit goes in the
    // manager's own for what a user starts.
    let cgroup = fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let slice = crate::rerun::slice_of(&cgroup).unwrap_or("app.slice");
    let path = std::env::var("PATH").unwrap_or_default();
    let words = [
        "--quiet".to_owned(),
        "--collect".to_owned(),
        "--no-block".to_owned(),
        format!("--unit={UNIT}"),
        format!("--description={DESCRIBED}"),
        format!("--slice={slice}"),
        format!("--working-directory={}", train.display()),
        format!("--setenv=PATH={path}"),
        "--property=UnsetEnvironment=SSH_AUTH_SOCK".to_owned(),
        format!(
            "--property=StandardOutput=append:{}",
            train.join("train.log").display()
        ),
        "--property=StandardError=inherit".to_owned(),
        merge_net.display().to_string(),
        "ride".to_owned(),
    ];
    manager.started(door, root, &words)
}

#[cfg(test)]
mod tests;
