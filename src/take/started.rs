//! A node starting on a build of mycelium it took, proving the build or
//! pointing its link back.
//!
//! A node that starts with a record beside its link ([`pointed::Was`])
//! is the build a take pointed the link at. It counts its start in the
//! record, then asks its own health, within [`PROVEN_WITHIN`] of
//! starting. If its health passes, it lets the record go and the take
//! stands. If its health fails, or doesn't pass in time, it points the
//! link back at what it named before, lets the record go, and asks to be
//! restarted, on the build it ran before.
//!
//! A node that starts with a record already counting a start is that
//! build started a second time before it proved itself: it crashed, or
//! was stopped first. It points the link back at once and ends, so its
//! service manager starts the build it ran before.
//!
//! A node that starts with a record and isn't the build it names was
//! started by something that reads no link, or by a link pointed back
//! with its record left: it points the link back, lets the record go and
//! runs on as the build it is, so its fact never says a build it doesn't
//! run took.
//!
//! Either way how the take ended is kept as the machine's `taken` fact.
//! A build that dies before it reads the record is started again on
//! itself: only what starts it could count that.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{Given, Kind, POINTED_BACK, TOOK, Take, Taken, keep, pointed};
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
    /// It is that build started again before it proved itself, so its
    /// link is pointed back, and it ends for the build it ran before.
    PointedBack(Taken),
}

/// What a node given `given` finds of a take as it starts, counting its
/// start, and pointing its link back where it is started a second time
/// or isn't the build taken.
#[must_use]
pub fn started(given: &Given) -> Started {
    let was = match pointed::read(&given.links) {
        Ok(Some(was)) => was,
        Ok(None) => return Started::Standing,
        Err(why) => {
            eprintln!("mycelium: {why}, so no take is proved or pointed back");
            return Started::Standing;
        }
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
    if was.starts > 0 {
        let why = format!(
            "it was started {} times before its health passed, so it crashed or was stopped first",
            was.starts.saturating_add(1)
        );
        return Started::PointedBack(back(given, &was, why));
    }
    if let Err(error) = pointed::count(&given.links, &was) {
        eprintln!(
            "mycelium: this start on {} isn't counted, so a second isn't told from it: {error}",
            was.path.display()
        );
    }
    Started::Proving(was)
}

/// Proves the build `was` names by `health`, this node's own, answered
/// within [`PROVEN_WITHIN`]: passed, the record is let go and the take
/// stands; failed or unanswered, the link is pointed back. Answers how
/// the take ended, as it is kept.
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
/// link was pointed back.
pub async fn settle(
    given: &Given,
    was: &pointed::Was,
    health: impl Future<Output = Result<(), String>>,
) {
    let taken = prove(given, was, health).await;
    let path = taken.path.display();
    match &taken.why {
        None => eprintln!("mycelium: took {path}, its health passed"),
        Some(why) => {
            eprintln!("mycelium: pointed back from {path} and restarting: {why}");
            (given.restart)();
        }
    }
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

/// Points the link back at what `was` says it named, for `why`, and
/// keeps that as how the take ended.
fn back(given: &Given, was: &pointed::Was, why: String) -> Taken {
    if let Err(error) = pointed::back(&given.links, was) {
        eprintln!(
            "mycelium: the link isn't pointed back from {}: {error}",
            was.path.display()
        );
    }
    let taken = Taken::now(&take_of(was), POINTED_BACK, Some(why));
    keep(&given.kept, &taken);
    taken
}
