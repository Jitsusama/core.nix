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
//! where that folder is the asker's own. That holds of a train this
//! build or a later one started, which is told its state folder too: one
//! an earlier build started in a folder it wasn't told reads the
//! manager's own, and is taken for the asker's until it stops. The
//! folder tells trains apart and vouches for none: whoever can reach
//! the user's manager can start a unit of this name anywhere.
//!
//! A manager that answers through no door has said nothing of the
//! train. Each ask is stopped at its bound, so a manager busy beside a
//! run is unheard for a moment, and before the bound it was waited out
//! and read truly. Unheard is kept apart from stopped all the way to
//! the asker: a rider aboard stays aboard, a run's mark stands, and
//! nothing is started, each said. On 26 November a failed ask of GitHub
//! read as a closed pull request and took two riders off (`pulls.rs`).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::manager::{Door, Manager, said_on};
use super::{DESCRIBED, Left, UNIT, alight, build, folder, leave, riders};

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

/// Why no train was found going, or started, for an asker.
#[derive(Debug, PartialEq, Eq)]
enum Kept {
    /// The user's manager answered through no door, so whether a train
    /// goes isn't known: with what is said of it.
    Unheard(String),
    /// The manager answered, and no train of the asker's goes or could
    /// be started: with why.
    Off(String),
}

impl Kept {
    /// What is said of it.
    fn why(&self) -> &str {
        match self {
            Self::Unheard(why) | Self::Off(why) => why,
        }
    }
}

/// How the train stands for a head `ready` asked of.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Rides {
    /// Its train goes, and the head is aboard.
    Goes,
    /// The manager gave no answer, and the head stays aboard as it
    /// was: with what its asker is told.
    Stays(String),
    /// No train of its asker's goes or could be started, or the manager
    /// gave no answer of a head that boarded only now: it is off the
    /// train.
    Off,
}

/// Whether the train under `root` goes for the change at `head`, the
/// train started if it didn't, where the head was `boarded` before this
/// ask or only by it. A head no train goes for is taken off: one that
/// boarded only now waited on no train, so only a rider already aboard
/// keeps its wait. A manager that gave no answer takes no rider off,
/// as it said nothing of the train, and puts none on.
pub(super) fn rides(root: &Path, head: &str, boarded: bool, manager: &Manager) -> Rides {
    match goes_or_starts(root, manager) {
        Ok(()) => Rides::Goes,
        Err(Kept::Unheard(_)) if boarded => Rides::Stays(format!(
            "it stays on the train, {} riders in all, but the user's manager answered through \
             no door, so whether the train goes isn't known: ask again, and push nothing to \
             this branch meanwhile",
            riders(root).len()
        )),
        Err(_) => {
            if boarded {
                leave(root, head, Left::Off);
            } else {
                alight(root, head);
            }
            Rides::Off
        }
    }
}

/// Whether the train under `root` goes, started if it didn't, as the
/// manager `manager` reaches says. Two readies at once may both find it
/// stopped, and the one whose start loses the race to the other's finds
/// it going after all, rather than being sent off the train. Why no
/// train goes is said on stderr, so the asker can read what kept it off
/// or left it waiting.
///
/// # Errors
///
/// Why no train was found going or started.
fn goes_or_starts(root: &Path, manager: &Manager) -> Result<(), Kept> {
    goes_or_starts_with(root, manager).inspect_err(|kept| {
        // Written rather than printed, as the rest of the train's
        // words are: a write that fails loses the line, not `ready`.
        let _ = writeln!(io::stderr(), "merge-net: {}", kept.why());
    })
}

/// As `goes_or_starts`, saying nothing. The unit is started through the
/// door that answered the ask.
///
/// # Errors
///
/// Why no train is boarded: no door answered, a train goes that isn't
/// the asker's, or the unit couldn't be started.
fn goes_or_starts_with(root: &Path, manager: &Manager) -> Result<(), Kept> {
    let train = whole(&folder(root));
    // A stand-in for the red: unheard is taken for off.
    let _ = Kept::Unheard(String::new());
    let (door, shown) = manager.reached(&SHOWN).map_err(|refused| {
        Kept::Off(format!(
            "the user's manager answered through no door, so whether the train goes isn't \
             known and none is started: {refused}"
        ))
    })?;
    let off = match goes(&shown, &train) {
        Goes::Ours => return Ok(()),
        Goes::Anothers(started_in) => anothers(&started_in, &train),
        Goes::Stopped => {
            if start(root, manager, &door) {
                return Ok(());
            }
            let now = manager.asked(&door, &SHOWN);
            match now.map(|shown| goes(&shown, &train)) {
                Some(Goes::Ours) => return Ok(()),
                Some(Goes::Anothers(started_in)) => anothers(&started_in, &train),
                // A start the manager refused is final: the door that
                // answered the ask is the manager's own, and what it
                // won't start through that door it starts through none.
                Some(Goes::Stopped) | None => {
                    format!("the train's unit, {UNIT}, couldn't be started, so no train is boarded")
                }
            }
        }
    };
    Err(Kept::Off(off))
}

/// Why a train that goes, started in `started_in`, boards no change
/// whose asker's train folder is `train`. The folder is another unit's
/// word, whoever started it, so it is said on as any other program's
/// is.
fn anothers(started_in: &str, train: &Path) -> String {
    format!(
        "a train goes that was started in {}, not in {}, so no train is boarded: \
         a user has one train's unit, and this one reads another state folder's riders",
        {
            // A stand-in for the red: said on as written.
            let _ = said_on(started_in);
            started_in
        },
        train.display()
    )
}

/// Whether the train under `root` goes, as the user's manager says
/// through the door that answers.
///
/// # Errors
///
/// Where no door answers, with what the last one asked said: the
/// manager has then said nothing of the train, least of all that it
/// was killed.
pub(super) fn going(root: &Path) -> Result<bool, String> {
    going_with(root, &Manager::of_the_user())
}

/// As `going`, of the manager `manager` reaches.
fn going_with(root: &Path, manager: &Manager) -> Result<bool, String> {
    // A stand-in for the red: unheard is taken for stopped.
    Ok(manager
        .reached(&SHOWN)
        .is_ok_and(|(_, shown)| goes(&shown, &whole(&folder(root))) == Goes::Ours))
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
