//! A node starting on a build of mycelium it took, proving the build or
//! pointing its link back.
//!
//! A node that starts with a record beside its link ([`pointed::Was`])
//! is the build a take pointed the link at, on trial. It asks its own
//! health, within [`PROVEN_WITHIN`] of starting. If its health passes,
//! it lets the record go and the take stands. If its health fails, or
//! doesn't pass in time, it points the link back at what it named
//! before, lets the record go, and asks to be restarted, on the build
//! it ran before.
//!
//! A build started a second time before it proved itself crashed, or
//! was stopped first, and is pointed back at once. Something must count
//! its starts for that. Where a unit's own script starts the node, it
//! counts, and points back itself before it starts anything, so even a
//! build that dies before it reads the record is pointed back: it says
//! so to the node it starts ([`super::START_COUNTED`]), and leaves the
//! build it pointed back from for that node to say. Where nothing says
//! so, the node counts its own start, and one that finds a start
//! counted already points the link back and ends, so its service
//! manager starts the build it ran before. There a build that dies
//! before it reads the record is started again on itself.
//!
//! A node that starts with a record and isn't the build on trial was
//! started by something that reads no link: it points the link back,
//! lets the record go and runs on as the build it is, so its fact never
//! says a build it doesn't run took.
//!
//! Either way how the take ended is kept as the machine's `taken` fact.
//! A link that can't be pointed back is left naming the build taken,
//! and the node runs on, rather than end to be started on that build
//! again: its trial is over, so a later take isn't refused for it, and
//! its fact says the build stands unproved ([`super::UNPROVED`]).

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Given, Kind, POINTED_BACK, TOOK, Take, Taken, UNPROVED, keep, pointed};
use crate::client::Client;
use crate::wire::Request;

/// How long a node started on a build it took has for its health to
/// pass before it points its link back.
pub const PROVEN_WITHIN: Duration = Duration::from_secs(120);

/// What a node finds of a take as it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Started {
    /// No take waits to be proved.
    Standing,
    /// It is the build a take pointed its link at, started the first
    /// time: its health proves it ([`prove`]).
    Proving(pointed::Was),
    /// It is that build started again before it proved itself, and its
    /// link is pointed back, so it ends for the build it ran before.
    PointedBack(Taken),
}

/// Why a build started twice before its health passed is pointed back.
const STARTED_TWICE: &str = "it was started a second time before its health passed, so it \
                             crashed or was stopped first";

/// What a node given `given` finds of a take as it starts: it says a
/// build what started it pointed back from, counts its start where
/// nothing else did, and points its link back where it is started a
/// second time or isn't the build taken.
#[must_use]
pub fn started(given: &Given) -> Started {
    if let Some(trial) = pointed::pointed_back(&given.links) {
        eprintln!(
            "mycelium: pointed back from {} by what starts this node: {STARTED_TWICE}",
            trial.display()
        );
        let take = Take {
            kind: Kind::Mycelium,
            path: trial,
        };
        keep(
            &given.kept,
            &Taken::now(&take, POINTED_BACK, Some(STARTED_TWICE.to_owned())),
        );
    }
    let Some(was) = pointed::read(&given.links) else {
        return Started::Standing;
    };
    if !is_build(&given.runs, &was.path) {
        let why = format!(
            "its node was started as {}, not as the build taken, so what starts it doesn't \
             start what its link names",
            given.runs.display()
        );
        eprintln!("mycelium: pointed back from {}: {why}", was.path.display());
        back(given, &was, why);
        return Started::Standing;
    }
    if given.counted {
        return Started::Proving(was);
    }
    if was.started {
        let taken = back(given, &was, STARTED_TWICE.to_owned());
        return if taken.ended == POINTED_BACK {
            Started::PointedBack(taken)
        } else {
            Started::Standing
        };
    }
    if let Err(error) = pointed::count(&given.links) {
        eprintln!(
            "mycelium: this start on {} isn't counted, so a second isn't told from it: {error}",
            was.path.display()
        );
    }
    Started::Proving(was)
}

/// Proves the build `was` names by `health`, this node's own, answered
/// within [`PROVEN_WITHIN`]: passed, the record is let go and the take
/// stands, unless the link no longer names the build, when it is kept
/// as pointed back; failed or unanswered, the link is pointed back, or
/// the build stands unproved where it can't be. Answers how the take
/// ended, as it is kept.
pub async fn prove(
    given: &Given,
    was: &pointed::Was,
    health: impl Future<Output = Result<(), String>>,
) -> Taken {
    let why = match tokio::time::timeout(PROVEN_WITHIN, health).await {
        Ok(Ok(())) => None,
        Ok(Err(why)) => Some(format!("its health failed: {why}")),
        Err(_) => Some(format!(
            "its health didn't pass within {PROVEN_WITHIN:?} of its start"
        )),
    };
    let Some(why) = why else {
        if pointed::named(&given.links).as_deref() != Some(was.path.as_path()) {
            return away(given, was);
        }
        if let Err(error) = pointed::proven(&given.links) {
            eprintln!(
                "mycelium: the record of the take of {} isn't let go, so its next start \
                 points back: {error}",
                was.path.display()
            );
        }
        let taken = Taken::now(&take_of(was), TOOK, None);
        keep(&given.kept, &taken);
        return taken;
    };
    back(given, was, why)
}

/// Proves the build `was` names as [`prove`] does, saying how it ended
/// in the node's log, and asks for the node to be restarted where its
/// link was pointed back: one whose link still names the build would
/// only start on it again. Answers how it ended.
pub async fn settle(
    given: &Given,
    was: &pointed::Was,
    health: impl Future<Output = Result<(), String>>,
) -> Taken {
    let taken = prove(given, was, health).await;
    let path = taken.path.display();
    let why = taken.why.as_deref().unwrap_or_default();
    match taken.ended.as_str() {
        TOOK => eprintln!("mycelium: took {path}, its health passed"),
        POINTED_BACK => {
            eprintln!("mycelium: pointing back from {path} and restarting: {why}");
            (given.restart)();
        }
        _ => eprintln!("mycelium: {path} stands unproved, and the node runs on as it: {why}"),
    }
    taken
}

/// A node's own health, as `mycelium health` asks it: its `socket`
/// answers what its machines and its sessions are.
///
/// # Errors
///
/// When the node doesn't answer either, or refuses one.
pub async fn answers(socket: PathBuf) -> Result<(), String> {
    let asked = tokio::task::spawn_blocking(move || -> io::Result<()> {
        let mut client = Client::connect_within(&socket, PROVEN_WITHIN)?;
        for request in [Request::Machines, Request::Sessions] {
            client.ask(&request)?.map_err(io::Error::other)?;
        }
        Ok(())
    })
    .await;
    match asked {
        Ok(answered) => answered.map_err(|error| error.to_string()),
        Err(error) => Err(format!("asking it stopped: {error}")),
    }
}

/// Whether the program `runs` is the `build`'s: its `bin/mycelium`,
/// through whatever links name it, or a program within the build that
/// one starts.
fn is_build(runs: &Path, build: &Path) -> bool {
    let Ok(runs) = std::fs::canonicalize(runs) else {
        return false;
    };
    std::fs::canonicalize(build).is_ok_and(|build| runs.starts_with(build))
        || std::fs::canonicalize(build.join("bin/mycelium")).is_ok_and(|program| program == runs)
}

/// The take `was` records.
fn take_of(was: &pointed::Was) -> Take {
    Take {
        kind: Kind::Mycelium,
        path: was.path.clone(),
    }
}

/// Lets go the trial of the build `was` names, whose link something
/// else pointed away from it before its health passed: the link is
/// left as it was pointed, and the take is kept as pointed back, which
/// this answers, since the node runs a build its link doesn't name.
fn away(given: &Given, was: &pointed::Was) -> Taken {
    if let Err(error) = pointed::proven(&given.links) {
        eprintln!(
            "mycelium: the record of the take of {} isn't let go, so no build is taken after \
             it until it is: {error}",
            was.path.display()
        );
    }
    let why = "its link was pointed away from it before its health passed".to_owned();
    let taken = Taken::now(&take_of(was), POINTED_BACK, Some(why));
    keep(&given.kept, &taken);
    taken
}

/// Points the link back at what `was` says it named, for `why`, and
/// keeps that as how the take ended, which it answers. Where the link
/// couldn't be moved it still names the build taken, and no start
/// after would change that: the trial is let go, so a later take isn't
/// refused for it, and the ending kept is that the build stands
/// unproved, and why.
fn back(given: &Given, was: &pointed::Was, why: String) -> Taken {
    let path = was.path.display();
    if let Err(error) = pointed::back(&given.links, was) {
        eprintln!("mycelium: the link isn't pointed back from {path} as it should be: {error}");
    }
    let stays = pointed::named(&given.links).as_deref() == Some(was.path.as_path());
    let taken = if stays {
        if let Err(error) = pointed::proven(&given.links) {
            eprintln!(
                "mycelium: the record of the take of {path} isn't let go, so no build is \
                 taken after it until it is: {error}"
            );
        }
        let why = format!("{why}; its link couldn't be pointed back, and still names it");
        Taken::now(&take_of(was), UNPROVED, Some(why))
    } else {
        Taken::now(&take_of(was), POINTED_BACK, Some(why))
    };
    keep(&given.kept, &taken);
    taken
}
