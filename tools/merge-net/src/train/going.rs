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
//! A manager that gives no answer has said nothing of the train. Each
//! ask and each start is stopped at its bound, so a manager busy beside
//! a run is unheard for a moment, and before the bound it was waited
//! out and read truly. Unheard is kept apart from stopped all the way
//! to the asker, at the first ask and at each after it: a rider aboard
//! stays aboard, a run's mark stands, a head that would merge alone
//! beside the train neither merges nor boards, and nothing more is
//! started, each said. A start stopped at its bound is unheard too, as
//! the manager may take it yet. On 26 November a failed ask of GitHub
//! read as a closed pull request and took two riders off (`pulls.rs`).
//!
//! A shell every door refuses has learned no more of the train than
//! one a slow manager kept waiting, so its rider stays and its change
//! beside the train is held the same. But asking again from it never
//! ends the wait, so it is told what does, to ask from a shell that
//! reaches the manager, and never that the manager gave no answer.
//!
//! A unit still stopping is there, and no train. systemd takes no
//! start of a unit while one of its name is there, and a train's unit
//! stops for as long as its gate's ender takes, ten seconds and more
//! (`manager.rs`). Read as a train that couldn't be started, a
//! `ready` in that window took a rider off its train and let a change
//! merge alone beside the right of way. It passes by itself, so it is
//! kept with the unheard: nothing is started, the rider stays, the
//! change beside the right of way is held, and each is told to ask
//! again. A change beside a run's mark alone, no right of way held,
//! isn't: the ride heeds no signal, so a unit that stops has no ride
//! left to land anything, and its mark is a killed train's, void as
//! it is a moment on when the unit has gone (`going_with`).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::manager::{Door, Failed, Manager, said_on};
use super::{DESCRIBED, Left, UNIT, alight, build, folder, leave, rider_at, riders, rides_said};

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
    /// It is still stopping, whichever folder it went in: no train,
    /// and no start of one is taken until it has gone.
    Stopping,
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
    match field("ActiveState") {
        Some("active" | "activating") => {}
        Some("deactivating") => return Goes::Stopping,
        _ => return Goes::Stopped,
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
    /// Whether a train goes for the asker isn't known: with what kept
    /// it so, the manager's silence, every door's refusal or a unit
    /// still stopping.
    Unheard(Failed),
    /// The manager answered, and no train of the asker's goes or could
    /// be started: with why.
    Off(String),
}

impl Kept {
    /// What is said of it.
    fn why(&self) -> String {
        match self {
            Self::Unheard(unheard) => format!(
                "{}, so whether the train goes isn't known and nothing more is started: \
                 {unheard}",
                unheard.of_the_manager()
            ),
            Self::Off(why) => why.clone(),
        }
    }
}

/// How the train stands for a head `ready` asked of.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Rides {
    /// Its train goes, and the head is aboard.
    Goes,
    /// Whether its train goes isn't known, and the head stays aboard
    /// as it was: with what its asker is told.
    Stays(String),
    /// Whether a train goes isn't known for a head that boarded only
    /// now: it is off the train, with what kept that unknown, a
    /// silence, a refusal or a unit still stopping. What that means
    /// is its asker's to say: a head that would have merged alone
    /// beside the train may not, and one behind main isn't sent to
    /// rebase for it.
    Unheard(Failed),
    /// The manager answered, and no train of its asker's goes or could
    /// be started: it is off the train.
    Off,
}

/// Whether the train under `root` goes for the change at `head`, the
/// train started if it didn't, where the head was `boarded` before this
/// ask or only by it. A head no train goes for is taken off: one that
/// boarded only now waited on no train, so only a rider already aboard
/// keeps its wait. A manager that gave no answer takes no rider off,
/// as it said nothing of the train, and puts none on, which is told
/// apart from a train that doesn't go.
pub(super) fn rides(root: &Path, head: &str, boarded: bool, manager: &Manager) -> Rides {
    match goes_or_starts(root, manager) {
        Ok(()) => Rides::Goes,
        // A rider whose asker no door reaches stays too, told its own
        // step: taken off, it lost its place on a train that may well
        // go, by the word of a shell that couldn't ask.
        Err(Kept::Unheard(unheard)) if boarded => Rides::Stays(stays_said(root, &unheard)),
        Err(Kept::Unheard(unheard)) => {
            alight(root, head);
            Rides::Unheard(unheard)
        }
        Err(Kept::Off(_)) => {
            if boarded {
                leave(root, head, Left::Off);
            } else {
                alight(root, head);
            }
            Rides::Off
        }
    }
}

/// What `ready` says of the change at `head` while it rides the train
/// under `root`, the train started again through `manager` if it
/// stopped; nothing when it doesn't ride, and the manager is then
/// asked nothing.
pub(super) fn riding_with(root: &Path, head: &str, manager: &Manager) -> Option<String> {
    rider_at(root, head)?;
    told(root, rides(root, head, true, manager))
}

/// What a rider that `rode` so, on the train under `root`, is told;
/// nothing where it is off the train, which `ready` then judges
/// alone.
fn told(root: &Path, rode: Rides) -> Option<String> {
    match rode {
        Rides::Goes => Some(rides_said(root)),
        Rides::Stays(said) => Some(said),
        // `rides` answers so of no rider aboard before its ask. Were
        // it ever to, the rider is kept as one that stays: told
        // nothing, it was judged as one that never rode, and what
        // wasn't known took its place away.
        Rides::Unheard(unheard) => Some(stays_said(root, &unheard)),
        Rides::Off => None,
    }
}

/// What a rider that stays on the train under `root` is told, where
/// `unheard` kept whether its train goes unknown: with its own
/// words, as a head that boards is told them, since a rider that
/// reads only its step can't tell a slow manager from a program
/// that never ran.
fn stays_said(root: &Path, unheard: &Failed) -> String {
    format!(
        "it stays on the train, {} riders in all, but {} ({unheard}), so whether the train \
         goes isn't known: {}, and push nothing to this branch meanwhile",
        riders(root).len(),
        unheard.of_the_manager(),
        unheard.step()
    )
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
/// Why no train is boarded: the manager gave no answer, the unit is
/// still stopping, a train goes that isn't the asker's, or the unit
/// couldn't be started.
fn goes_or_starts_with(root: &Path, manager: &Manager) -> Result<(), Kept> {
    let train = whole(&folder(root));
    let (door, shown) = manager.reached(&SHOWN).map_err(Kept::Unheard)?;
    let off = match goes(&shown, &train) {
        Goes::Ours => return Ok(()),
        Goes::Anothers(started_in) => anothers(&started_in, &train),
        // No start is tried over a unit still stopping, as it would
        // only be refused.
        Goes::Stopping => return Err(stopping()),
        Goes::Stopped => {
            let Err(failed) = start(root, manager, &door) else {
                return Ok(());
            };
            let now = manager.asked(&door, &SHOWN);
            match (now.map(|shown| goes(&shown, &train)), failed) {
                (Some(Goes::Ours), _) => return Ok(()),
                (Some(Goes::Anothers(started_in)), _) => anothers(&started_in, &train),
                // A unit found stopping only now was started and
                // stopped by another since the first ask, and its
                // name is why the start was refused.
                (Some(Goes::Stopping), _) => return Err(stopping()),
                // A start the manager refused is final: the door that
                // answered the ask is the manager's own, and what it
                // won't start through that door it starts through none.
                (Some(Goes::Stopped), Failed::Refused(_)) => {
                    format!("the train's unit, {UNIT}, couldn't be started, so no train is boarded")
                }
                // A start stopped at its bound was refused nothing,
                // and the manager may take it yet: the train may come
                // up a moment on, and must find its riders aboard. A
                // start says of no unit that it is stopping, and one
                // that came to would be no refusal either.
                (Some(Goes::Stopped), Failed::Silent(said) | Failed::Stopping(said)) => {
                    return Err(Kept::Unheard(Failed::Silent(format!(
                        "the start of {UNIT} may yet be taken, as {said}"
                    ))));
                }
                // No answer after a start that didn't end well says
                // nothing of the train either.
                (None, failed) => {
                    return Err(Kept::Unheard(Failed::Silent(format!(
                        "the ask after a start of {UNIT} that didn't end well gave no answer \
                         ({failed})"
                    ))));
                }
            }
        }
    };
    Err(Kept::Off(off))
}

/// Why nothing is known of a train for an asker whose train's unit
/// the manager showed still stopping.
fn stopping() -> Kept {
    Kept::Unheard(Failed::Stopping(format!(
        "{UNIT} reads deactivating, and systemd takes a start of it only once it has stopped"
    )))
}

/// Why a train that goes, started in `started_in`, boards no change
/// whose asker's train folder is `train`. The folder is another unit's
/// word, whoever started it, so it is said on as any other program's
/// is.
fn anothers(started_in: &str, train: &Path) -> String {
    format!(
        "a train goes that was started in {}, not in {}, so no train is boarded: \
         a user has one train's unit, and this one reads another state folder's riders",
        said_on(started_in),
        train.display()
    )
}

/// Whether the train under `root` goes, as the user's manager says
/// through the door `manager` reaches it by.
///
/// # Errors
///
/// Where no door answers, with how the last one asked failed: the
/// manager has then said nothing of the train, least of all that it
/// was killed. A unit it shows still stopping is one it did say was
/// killed, or that ended: no ride is left in it, so it doesn't go.
pub(super) fn going_with(root: &Path, manager: &Manager) -> Result<bool, Failed> {
    let (_, shown) = manager.reached(&SHOWN)?;
    Ok(goes(&shown, &whole(&folder(root))) == Goes::Ours)
}

/// Start the train's unit through `door`, beside the asker in its
/// slice.
///
/// # Errors
///
/// Where systemd didn't take it, or nothing was there to start.
fn start(root: &Path, manager: &Manager, door: &Door) -> Result<(), Failed> {
    let Some(merge_net) = build(root, std::env::current_exe()) else {
        return Err(Failed::Refused(
            "no build of merge-net was there to run it".to_owned(),
        ));
    };
    let train = whole(&folder(root));
    if let Err(why) = fs::create_dir_all(&train) {
        return Err(Failed::Refused(format!(
            "its folder couldn't be made: {why}"
        )));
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
