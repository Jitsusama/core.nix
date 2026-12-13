//! A node starting on a build of mycelium it took, proving the build or
//! pointing its link back.
//!
//! A node that starts with a record beside its link ([`pointed::Was`])
//! is the build a take pointed the link at, on trial. It asks its own
//! health, within [`PROVEN_WITHIN`] of taking clients, which it does once
//! it has read what its store holds: a busy node read its first 50,000
//! messages in 2.9 s to 152 s across 17 starts, so a clock from its start
//! would point a good build back for a slow read. A node that takes no
//! client within [`TAKES_CLIENTS_WITHIN`] of starting is failed for it.
//! If its health passes,
//! it lets the record go and the take stands. If its health fails, or
//! doesn't pass in time, it points the link back at what it named
//! before, lets the record go, and asks to be restarted, on the build
//! it ran before.
//!
//! A node that stood linked with another machine when it took the
//! build has more to prove: one that serves its own socket and links
//! with nothing would leave its machine out of reach of the take that
//! fixes it. So its health passes only once a link with another
//! machine stands again ([`linked_again`]), within [`LINKED_WITHIN`]
//! of starting: a link that stayed up through the restart says so
//! within its next two minutes, and one dialled again comes when its
//! dialler next tries.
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
//! A unit that gives its node a key starts whatever its link names,
//! for as long as it names it, so a build taken would be started over
//! every build the unit comes to hold after; a unit that gives none
//! starts its own build whatever the link names. A unit says its own
//! build to the node it starts ([`OWN_BUILD`]), and a node that runs
//! the build its link names and finds its unit's own says a newer
//! revision takes the link away, with any trial there, and ends, so it
//! is started as its unit's own. A build as new, or one whose revision
//! can't be read, leaves the link, and the node says at each start that
//! it runs the build taken, not its unit's own, and which of the two it
//! was.
//!
//! Either way how the take ended is kept as the machine's `taken` fact.
//! A link that can't be pointed back, or whose build was the build
//! before its trial too, is left naming the build taken, and the node
//! runs on, rather than end to be started on that build
//! again: its trial is over, so a later take isn't refused for it, and
//! its fact says the build stands unproved ([`super::UNPROVED`]), as
//! does a link beside its own until a trial passes, of it or of a
//! build taken after it ([`pointed::unproved`]), whatever is taken
//! meanwhile and pointed back.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{
    Given, Kind, LET_GO, Onward, POINTED_BACK, TOOK, Take, Taken, UNPROVED, keep, pointed, stood,
};
use crate::client::Client;
use crate::store::{self, Changes, Store};
use crate::wire::Request;

/// How long a node started on a build it took has for its health to
/// pass, once it takes clients ([`Given::taking`]), before it
/// points its link back.
pub const PROVEN_WITHIN: Duration = Duration::from_secs(120);

/// How long a node started on a build it took has to take clients, as it
/// does once it has read its store, before it points its link back: well
/// past the slowest read seen, 152 s, so only a read that hangs is
/// failed for it.
pub const TAKES_CLIENTS_WITHIN: Duration = Duration::from_secs(15 * 60);

/// How long it has instead where it stood linked with another machine
/// as it took the build, for a link to stand again.
pub const LINKED_WITHIN: Duration = Duration::from_secs(5 * 60);

/// The variable a unit says its own build of mycelium in, the one it
/// starts where its link names none, as `mycelium node --own-build`
/// says it too.
pub const OWN_BUILD: &str = "MYCELIUM_OWN_BUILD";

/// How long a node that failed its health and was asked to stop has to
/// end before its process is ended for it: what a service manager
/// allows a stop, and so the longest a node asked to stop drains what
/// its machine lends before it is ended.
pub const STOPS_WITHIN: Duration = Duration::from_secs(90);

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
    /// It is the build its link names, and its unit's own is newer: its
    /// link is let go, so it ends for its unit's own build.
    LetGo(Taken),
}

/// Why a build started twice before its health passed is pointed back.
const STARTED_TWICE: &str = "it was started a second time before its health passed, so it \
                             crashed or was stopped first";

/// What a node given `given` finds of a take as it starts: it says a
/// build what started it pointed back from, counts its start where
/// nothing else did, and points its link back where it is started a
/// second time or isn't the build taken. Before either it lets its
/// link go where its unit's own build is the newer.
#[must_use]
pub fn started(given: &Given) -> Started {
    // No take checks a build as its node starts.
    pointed::unfetched(&given.links);
    stood::started(given);
    if let Some(trial) = pointed::pointed_back(&given.links) {
        said!(
            "mycelium: pointed back from {} by what starts this node: {STARTED_TWICE}",
            trial.display()
        );
        stood::went_back(given, &trial, STARTED_TWICE);
        let take = Take {
            kind: Kind::Mycelium,
            path: trial,
            onward: Onward::No,
            named: false,
        };
        keep(
            &given.kept,
            &Taken::now(&take, POINTED_BACK, Some(STARTED_TWICE.to_owned())),
        );
    }
    if let Some(taken) = let_go(given) {
        return Started::LetGo(taken);
    }
    let Some(was) = pointed::read(&given.links) else {
        // What starts the node takes away what says a take waits as
        // it points back, and a node from before the word leaves it.
        pointed::unsaid(&given.links);
        return Started::Standing;
    };
    if !is_build(&given.runs, &was.path) {
        let why = format!(
            "its node was started as {}, not as the build taken, so what starts it doesn't \
             start what its link names",
            given.runs.display()
        );
        said!("mycelium: pointed back from {}: {why}", was.path.display());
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
        said!(
            "mycelium: this start on {} isn't counted, so a second isn't told from it: {error}",
            was.path.display()
        );
    }
    Started::Proving(was)
}

/// Lets the link of a node given `given` go, with any trial there,
/// where the node runs the build it names and its unit's own build
/// says a newer revision: how that is kept, or none where the link
/// stays, as it does where either says none, which the node then says
/// with why ([`stays_said`]).
fn let_go(given: &Given) -> Option<Taken> {
    let own = given.own.as_deref()?;
    let path = pointed::named(&given.links)?;
    if !is_build(&given.runs, &path) {
        return None;
    }
    let (newer, ran) = match (super::revision_of(own), super::revision_of(&path)) {
        (Some(newer), Some(ran)) if newer > ran => (newer, ran),
        revisions => {
            stays_said(&path, own, revisions);
            return None;
        }
    };
    let left = match pointed::let_go(&given.links) {
        Ok(left) => left,
        Err(error) => {
            said!(
                "mycelium: the link to {} isn't let go for its unit's newer build, {}, so the \
                 node runs on as it: {error}",
                path.display(),
                own.display()
            );
            return None;
        }
    };
    stood::forgotten(&given.links);
    // The link is gone, so it is said as let go whatever stays.
    for (file, error) in left {
        said!(
            "mycelium: {} isn't removed with the link let go, and stays until a hand removes \
             it: {error}",
            file.display()
        );
    }
    let why = format!(
        "its unit's own build, {}, is newer, at revision {newer} to its {ran}, so its link is \
         let go",
        own.display()
    );
    let take = Take {
        kind: Kind::Mycelium,
        path,
        onward: Onward::No,
        named: false,
    };
    let taken = Taken::now(&take, LET_GO, Some(why));
    keep(&given.kept, &taken);
    Some(taken)
}

/// Says that this node runs the build at `path`, which its link names,
/// where its unit's own, `own`, is another, and why the link stays, by
/// the `revisions` the unit's own and the taken build say.
///
/// What it gives: one line at each start, so whoever reads the log of a
/// node that runs another build than its unit holds sees which it
/// runs, that a take chose it, and the one reason the unit's own
/// doesn't take its place.
fn stays_said(path: &Path, own: &Path, (newer, ran): (Option<u64>, Option<u64>)) {
    let same = |one: &Path, other: &Path| {
        matches!(
            (std::fs::canonicalize(one), std::fs::canonicalize(other)),
            (Ok(one), Ok(other)) if one == other
        )
    };
    if same(path, own) {
        return;
    }
    let why = match (newer, ran) {
        (None, _) => "its unit's own says no revision, so nothing says it is the newer".to_owned(),
        (_, None) => "the taken build says no revision".to_owned(),
        (Some(newer), Some(ran)) => {
            format!("its unit's own is revision {newer}, no newer than the taken build's {ran}")
        }
    };
    said!(
        "mycelium: this node runs {}, the build a take pointed its link at, not its unit's \
         own, {}: {why}",
        path.display(),
        own.display()
    );
}

/// Proves the build `was` names by `health`, this node's own, answered
/// within [`PROVEN_WITHIN`], or [`LINKED_WITHIN`] where the node stood
/// linked as it took the build, each counted from the node taking clients
/// as `given` hears it, within [`TAKES_CLIENTS_WITHIN`] of its start:
/// passed, the record is let go and the take
/// stands, unless the link no longer names the build, when it is kept
/// as pointed back; failed or unanswered, the link is pointed back, or
/// the build stands unproved where it can't be. Answers how the take
/// ended, as it is kept.
pub async fn prove(
    given: &Given,
    was: &pointed::Was,
    health: impl Future<Output = Result<(), String>>,
) -> Taken {
    let within = if was.linked {
        LINKED_WITHIN
    } else {
        PROVEN_WITHIN
    };
    let taking = tokio::time::timeout(TAKES_CLIENTS_WITHIN, given.taking.notified()).await;
    let answered = match taking {
        Ok(()) => tokio::time::timeout(within, health).await,
        Err(_) => Ok(Err(format!(
            "it took no client within {TAKES_CLIENTS_WITHIN:?} of its start"
        ))),
    };
    let why = match answered {
        Ok(Ok(())) => None,
        Ok(Err(why)) => Some(format!("its health failed: {why}")),
        Err(_) if was.linked => Some(format!(
            "its health didn't pass within {within:?} of its taking clients: a node that stood \
             linked with another machine when it took the build must stand linked again"
        )),
        Err(_) => Some(format!(
            "its health didn't pass within {within:?} of its taking clients"
        )),
    };
    let Some(why) = why else {
        if pointed::named(&given.links).as_deref() != Some(was.path.as_path()) {
            return away(given, was);
        }
        if let Err(error) = pointed::proven(&given.links) {
            said!(
                "mycelium: the record of the take of {} isn't let go, so its next start \
                 points back: {error}",
                was.path.display()
            );
        }
        if let Err(error) = pointed::passed(&given.links) {
            said!(
                "mycelium: mycelium.unproved beside the link of {} isn't let go, so what \
                 it names is tried again each time it is taken, until it is removed: {error}",
                was.path.display()
            );
        }
        let taken = Taken::now(&take_of(was), TOOK, None);
        keep(&given.kept, &taken);
        stood::proved(given, &was.path);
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
        TOOK => {
            said!("mycelium: took {path}, its health passed");
            super::passed::proved(given, &take_of(was), was.stray.as_deref());
        }
        POINTED_BACK => {
            said!("mycelium: pointing back from {path} and restarting: {why}");
            (given.restart)();
        }
        _ => said!("mycelium: {path} stands unproved, and the node runs on as it: {why}"),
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

/// Whether a link of `machine`'s with another machine has stood since
/// `since`, in milliseconds since the epoch, as `store` marks one let
/// in or standing ([`store::last_linked`]).
#[must_use]
pub fn linked_since(store: &impl Store, machine: &str, since: i64) -> bool {
    store.machines().iter().any(|other| {
        other.name != machine
            && store::last_linked(store, &other.name).is_some_and(|at| at >= since)
    })
}

/// Waits until a link `stands`, asked again each time the store whose
/// changes are `told` tells some: a link marks that it stands as its
/// other end's machine says itself, which a store tells.
///
/// # Errors
///
/// When the store stops telling what changes before a link stands.
pub async fn linked_again(mut told: Changes, stands: impl Fn() -> bool) -> Result<(), String> {
    while !stands() {
        if told.gathered().await.is_none() {
            return Err("no link stood again before its store stopped telling what changes".into());
        }
    }
    Ok(())
}

/// Whether the program `runs` is the `build`'s: its `bin/mycelium`,
/// through whatever links name it, or a program within the build that
/// one starts.
pub(super) fn is_build(runs: &Path, build: &Path) -> bool {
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
        onward: was.onward.clone(),
        named: false,
    }
}

/// Lets go the trial of the build `was` names, whose link something
/// else pointed away from it before its health passed: the link is
/// left as it was pointed, and the take is kept as pointed back, which
/// this answers, since the node runs a build its link doesn't name.
fn away(given: &Given, was: &pointed::Was) -> Taken {
    if let Err(error) = pointed::proven(&given.links) {
        said!(
            "mycelium: the record of the take of {} isn't let go, so no build is taken after \
             it until it is: {error}",
            was.path.display()
        );
    }
    let why = "its link was pointed away from it before its health passed".to_owned();
    stood::went_back(given, &was.path, &why);
    let taken = Taken::now(&take_of(was), POINTED_BACK, Some(why));
    keep(&given.kept, &taken);
    taken
}

/// Points the link back at what `was` says it named, for `why`, and
/// keeps that as how the take ended, which it answers. Where the link
/// couldn't be moved, or the build was the one before its trial too
/// and there is none to point back to, the link still names the build
/// taken, and no start after would change that: the trial is let go,
/// so a later take isn't refused for it, and the ending kept is that
/// the build stands unproved, and why, which is said beside the link
/// first ([`pointed::unproved`]). A build tried again whose link
/// another hand pointed away meanwhile is kept as pointed back, its
/// link left as that hand pointed it.
fn back(given: &Given, was: &pointed::Was, why: String) -> Taken {
    let path = was.path.display();
    let again = was.was.as_deref() == Some(was.path.as_path());
    if let Err(error) = pointed::back(&given.links, was) {
        said!("mycelium: the link isn't pointed back from {path} as it should be: {error}");
    }
    let stays = pointed::named(&given.links).as_deref() == Some(was.path.as_path());
    let taken = if stays {
        // Beside the link, since the fact holds one ending and the
        // next take of either kind writes over this one; and before
        // the trial is let go, which is what lets the next take in.
        if let Err(error) = pointed::unproved(&given.links, &was.path) {
            said!(
                "mycelium: that {path} stands unproved is said by its fact alone, so it \
                 answers that it took once another take ends: {error}"
            );
        }
        if let Err(error) = pointed::proven(&given.links) {
            said!(
                "mycelium: the record of the take of {path} isn't let go, so no build is \
                 taken after it until it is: {error}"
            );
        }
        // A build tried again was what its link named before too, and
        // one taken where no link was is what the node ran.
        let stuck = if again {
            "it was the build before this trial too, so there is no build to point back to"
        } else {
            "its link couldn't be pointed back, and still names it"
        };
        Taken::now(&take_of(was), UNPROVED, Some(format!("{why}; {stuck}")))
    } else if again {
        let left = "its link was pointed away from it meanwhile, and is left as it was pointed";
        Taken::now(&take_of(was), POINTED_BACK, Some(format!("{why}; {left}")))
    } else {
        Taken::now(&take_of(was), POINTED_BACK, Some(why))
    };
    if taken.ended == POINTED_BACK {
        stood::went_back(given, &was.path, taken.why.as_deref().unwrap_or_default());
    }
    keep(&given.kept, &taken);
    taken
}
