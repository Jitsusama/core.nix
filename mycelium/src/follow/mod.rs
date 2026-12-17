//! A machine following the builds signed for it.
//!
//! Something outside this machine keeps, a kind of build, one record of
//! the build every machine should run: a JSON line in a folder the
//! machine reads, `mycelium.json` and `harness.json`. `mycelium follow`
//! reads them and asks this machine's own node to take what a record
//! names and the machine lacks, mycelium before the harness, and keeps
//! how each went in a folder of its own, so a later run asks nothing
//! again that ended. A timer runs it, so no session's turn and no
//! person's hand is in a machine's way to a build.
//!
//! A record is believed in nothing but which path it names: its `sha`
//! is its writer's word, kept and printed as said. What the node takes
//! of a path is the node's to judge ([`crate::take`]). A build of
//! mycelium it takes only where its one key signed it and it is no
//! older than the build it runs, so a record written by the wrong hand
//! names at worst a build the node refuses. A harness it takes where
//! any key its nix trusts signed the path and all it needs: whoever
//! writes that record chooses which such path every machine following
//! it takes, an older harness among them.
//!
//! What a run does with a kind, the first of these that holds:
//!
//! 1. No record names one, or its record can't be read: nothing, and
//!    the second fails the run.
//! 2. The node doesn't say which machine this is: the run fails, but
//!    where what is kept says the node restarts on the build (4),
//!    which is nothing, and the run ends there. A run that fails so,
//!    or because what it does can't be kept, still says what it did
//!    with each kind before ([`Ran`]).
//! 3. The node's `taken` fact says how a take of that path ended, no
//!    earlier than what is kept and other than it: that ending is
//!    kept, and nothing is asked. A take asked by hand is followed so,
//!    and is how a path that ended is tried again.
//! 4. An ending is kept already: nothing. The four endings a fact says
//!    ([`ENDINGS`]) are each the last word on a path until its node
//!    says a newer.
//! 5. The node said it restarts on the build, or went before it
//!    answered a take of mycelium, within [`SETTLES_WITHIN`]: nothing,
//!    and the run ends there, since a build on trial may yet be
//!    pointed back.
//! 6. The record names the build of mycelium this machine's node is
//!    started from: nothing.
//! 7. It is a build of mycelium, and this machine's node took another
//!    less than [`TAKES_APART`] ago, by what the follower kept of the
//!    path before or by the node's own `taken` fact, the later:
//!    nothing, and nothing is kept, so the build is asked the run
//!    after that time is up. A node restarts to take a build, so a
//!    machine's sessions meet that once an hour at the most however
//!    often a record moves, and a watch that reads which sessions a
//!    machine holds reads the same list for most of each hour. A take
//!    asked by hand is followed as ever (3), a build its node pointed
//!    back from holds no build after it, and a harness is neither
//!    slowed nor slows. A run told a session of the machine asked
//!    for it ([`follow_asked`]) holds no build so, and holds one by
//!    all else here as ever. Known wrong: a machine is so up to an hour
//!    behind the newest build its record names, and a mend of a build
//!    that took and is bad waits out the hour as any other.
//! 8. It was asked and refused, or not answered, less than a gap ago:
//!    nothing. The gap is a minute after the first ask and doubles
//!    with each to a day ([`gap`]), counted from when the ask began,
//!    so a build a machine can't take costs it a few asks a day and a
//!    cache that was away is asked again soon.
//! 9. Two other machines' `taken` facts say they pointed back from
//!    the path: nothing, kept as a wait that counts as an ask, so the
//!    two are weighed again a gap on and the gap doubles with each
//!    wait. A build that passed its checks and fails where it runs is
//!    so started on by the machines whose turn came first and not by
//!    those after. It is a wait and no ending: once fewer than two
//!    say so the node is asked, and a take asked by hand is followed
//!    as ever (3). Known wrong: a machine says one take, its last, so
//!    one that takes a harness after pointing back says so no more;
//!    and two machines that pointed back for a fault of their own
//!    hold the rest to the build before until a record names another.
//! 10. Otherwise the ask is kept, the node is asked, and its answer
//!     kept. Nothing is asked that couldn't first be kept.
//!
//! What is kept is one path a kind: a record that names another path
//! starts again from nothing, and so does one that names the first
//! again after.

use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::store::folder::Folder;
use crate::take::{Kind, LET_GO, POINTED_BACK, RESTARTING, TOOK, Take, Taken, UNPROVED};

#[cfg(test)]
mod apart;
pub mod asked;
pub mod laid;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod waited;

/// The one version of a record this follower reads.
pub const VERSION: u64 = 1;

/// How an ask the node refused is kept.
pub const REFUSED: &str = "refused";

/// How an ask is kept whose answer never came.
pub const UNANSWERED: &str = "unanswered";

/// How an ask is kept before its node is asked, and stays kept where
/// the run ended before its answer was.
pub const ASKED: &str = "asked";

/// How a path is kept that wasn't asked, since two other machines
/// pointed back from it.
pub const WAITED: &str = "waited";

/// How long the node has to say which machine this is.
pub const ANSWERS_WITHIN: Duration = Duration::from_secs(5);

/// How long the node has to answer a take, past every bound it keeps
/// on one itself: each of nix's commands a quarter hour, and the
/// harness's unit a quarter hour more ([`crate::take`]).
pub const TAKES_WITHIN: Duration = Duration::from_secs(90 * 60);

/// Why nothing is asked of a build its node may be on trial on.
const WAITS: &str = "its node hasn't said how its start on it ended";

/// Why nothing is asked of the build this machine's node runs.
const STARTED_FROM: &str = "this machine's node is started from it";

/// The endings a machine's `taken` fact says, each the last word on a
/// path until its node says a newer: the follower never asks it again.
pub const ENDINGS: [&str; 4] = [TOOK, POINTED_BACK, UNPROVED, LET_GO];

/// How long a node that said it restarts on a build has to say how
/// that ended before the build is asked again: a build on trial has a
/// quarter hour to take clients and five minutes more to link
/// ([`crate::take::started`]).
pub const SETTLES_WITHIN: Duration = Duration::from_secs(30 * 60);

/// How long after a build of mycelium its node took a follower asks
/// that node for no other: a node restarts to take one, so this is
/// how often at the most a machine's sessions meet a restart for a
/// build nobody asked by hand.
pub const TAKES_APART: Duration = Duration::from_secs(60 * 60);

/// The gap after a first ask that didn't end.
const FIRST_GAP: Duration = Duration::from_secs(60);

/// The longest gap between two asks of one path.
const MOST_GAP: Duration = Duration::from_secs(24 * 60 * 60);

/// The build every machine should run, of one kind, as its record
/// names it. A record says more, which this reads past.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Record {
    /// Its version, [`VERSION`].
    pub v: u64,
    /// Which build it is.
    pub kind: Kind,
    /// The commit it was built from.
    pub sha: String,
    /// Its store path.
    pub path: PathBuf,
}

/// What the follower keeps of the path a record names, a kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Followed {
    /// Which build it is.
    pub kind: Kind,
    /// The commit it was built from, as its record said and nothing
    /// checked.
    pub sha: String,
    /// Its store path.
    pub path: PathBuf,
    /// How many times the node was asked to take it, or it waited on
    /// machines that pointed back from it.
    pub asks: u32,
    /// How the last ask ended: one of [`ENDINGS`], or [`RESTARTING`],
    /// [`REFUSED`], [`UNANSWERED`], [`ASKED`] or [`WAITED`], after
    /// which it is asked again.
    pub ended: String,
    /// Why, where it didn't take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// When, to the second.
    pub at: String,
}

/// What a node said of a take asked of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answered {
    /// How it ended, or that the node restarts on the build.
    Taken(Taken),
    /// Why it wasn't taken.
    Refused(String),
}

/// This machine's own node, as the follower asks it.
pub trait Node {
    /// The machine's name and its `taken` fact, where it has one.
    ///
    /// # Errors
    ///
    /// Where the node doesn't answer.
    fn machine(&mut self) -> io::Result<(String, Option<Taken>)>;

    /// Asks `machine`, this one, to take `take`.
    ///
    /// # Errors
    ///
    /// Where no answer came, which says nothing of whether it took.
    fn take(&mut self, machine: &str, take: &Take) -> io::Result<Answered>;

    /// Each machine the node knows that has a `taken` fact, by name,
    /// with the fact: none, of a node that says nothing of others.
    ///
    /// # Errors
    ///
    /// Where the node doesn't answer.
    fn others(&mut self) -> io::Result<Vec<(String, Taken)>> {
        Ok(Vec::new())
    }
}

/// What a run follows with.
#[derive(Debug, Clone)]
pub struct Given {
    /// The folder of records, a kind's named `KIND.json`.
    pub records: PathBuf,
    /// The follower's own folder, where it keeps a kind's as
    /// `KIND.json`.
    pub kept: PathBuf,
    /// The build of mycelium this machine's node is started from, as
    /// its store path: what the node's link names, or with no link the
    /// build this program runs from, where it runs from one.
    pub own: Option<PathBuf>,
    /// The time of the run.
    pub now: jiff::Timestamp,
}

/// What a run did with a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Did {
    /// It asked nothing, for `why`.
    Nothing,
    /// It couldn't read the kind's record.
    Unread,
    /// It kept how the node says a take of the path ended.
    Settled,
    /// It asked the node to take the path.
    Asked,
}

/// What a run did with a kind, as the line it prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    /// Which build it is.
    pub kind: Kind,
    /// What the run did.
    pub did: Did,
    /// The commit the record names, where one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha: Option<String>,
    /// The path the record names, where one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    /// How many times the path has been asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asks: Option<u32>,
    /// How the path's last ask or take ended, where one is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
    /// Why nothing was asked, the record wasn't read or the take
    /// didn't end as taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Whether nothing was asked because its node may be on trial on
    /// the build, which the line prints only as its `why`: a run a
    /// session asked for ends by it, so the ask is kept for the next.
    #[serde(skip)]
    pub waits: bool,
}

impl Line {
    /// Whether the run should end badly for this line: a record
    /// unread, or an ask the node refused or never answered.
    #[must_use]
    pub fn failed(&self) -> bool {
        let ended = self.ended.as_deref();
        self.did == Did::Unread
            || (self.did == Did::Asked && matches!(ended, Some(REFUSED | UNANSWERED)))
    }

    /// A line for `kind` of a run that did `did` with no record read.
    fn bare(kind: Kind, did: Did, why: String) -> Self {
        Self {
            kind,
            did,
            sha: None,
            path: None,
            asks: None,
            ended: None,
            why: Some(why),
            waits: false,
        }
    }

    /// A line of what a run `did` with `followed`.
    fn of(did: Did, followed: &Followed) -> Self {
        Self {
            kind: followed.kind,
            did,
            sha: Some(followed.sha.clone()),
            path: Some(followed.path.clone()),
            asks: Some(followed.asks),
            ended: Some(followed.ended.clone()),
            why: followed.why.clone(),
            waits: false,
        }
    }

    /// A line of a run that asked nothing of `record`'s path, for `why`.
    fn nothing(record: &Record, kept: Option<&Followed>, why: String) -> Self {
        Self {
            kind: record.kind,
            did: Did::Nothing,
            sha: Some(record.sha.clone()),
            path: Some(record.path.clone()),
            asks: kept.map(|kept| kept.asks),
            ended: kept.map(|kept| kept.ended.clone()),
            why: Some(why),
            waits: false,
        }
    }

    /// A line of a run that asked nothing of `record`'s path since
    /// its node may be on trial on it ([`WAITS`]).
    fn waiting(record: &Record, kept: Option<&Followed>) -> Self {
        Self {
            waits: true,
            ..Self::nothing(record, kept, WAITS.to_owned())
        }
    }
}

/// How long after the last of `asks` asks of a path, none of which
/// ended, it is asked again: a minute, doubling with each, to a day.
#[must_use]
pub fn gap(asks: u32) -> Duration {
    let doubled = 1_u32
        .checked_shl(asks.saturating_sub(1))
        .unwrap_or(u32::MAX);
    FIRST_GAP.saturating_mul(doubled).min(MOST_GAP)
}

/// The store path of the build `program` runs from, if it runs from
/// one: the program's own path, with no link left in it.
#[must_use]
pub fn build(program: &Path) -> Option<PathBuf> {
    let store = Path::new("/nix/store");
    let name = program.strip_prefix(store).ok()?.components().next()?;
    Some(store.join(name))
}

/// What a run did: a line for each kind it reached, in their order,
/// and why it stopped before the rest, where it did.
#[derive(Debug)]
#[must_use = "a run that stopped says why only in `stopped`"]
pub struct Ran {
    /// What it did with each kind it reached: of the kind it stopped
    /// on, a line only where its node was asked a take, answered or
    /// not.
    pub lines: Vec<Line>,
    /// Why it stopped: the node didn't say which machine this is and
    /// nothing kept says it restarts, or what the run does couldn't be
    /// read or kept.
    pub stopped: Option<io::Error>,
}

/// Follows each kind's record, mycelium first, asking `node` to take
/// what one names and this machine lacks, and says what it did with
/// each, in that order. A node that restarts on a build, or one that
/// doesn't answer, ends the run before the kinds after.
/// A run that stops says what it did with each kind before, and why
/// it stopped ([`Ran::stopped`]).
pub fn follow(given: &Given, node: &mut dyn Node) -> Ran {
    let mut lines = Vec::new();
    let stopped = reached(given, false, node, &mut lines).err();
    Ran { lines, stopped }
}

/// [`follow`], for a run a session of this machine asked for
/// ([`asked`]): a build of mycelium is held by no take before it
/// ([`TAKES_APART`]), since whoever asked meets the restart it asked
/// for. All else that holds a build holds it as ever.
pub fn follow_asked(given: &Given, node: &mut dyn Node) -> Ran {
    let mut lines = Vec::new();
    let stopped = reached(given, true, node, &mut lines).err();
    Ran { lines, stopped }
}

/// Follows each kind as [`follow`] does, adding what it did with each
/// to `lines` as it goes, so a run that stops leaves those before. A
/// run that was `asked` counts no take before it.
fn reached(
    given: &Given,
    asked: bool,
    node: &mut dyn Node,
    lines: &mut Vec<Line>,
) -> io::Result<()> {
    let mut here = None;
    for kind in [Kind::Mycelium, Kind::Harness] {
        let record = match record(&given.records, kind) {
            Ok(Some(record)) => record,
            Ok(None) => {
                let why = "no record names one".to_owned();
                lines.push(Line::bare(kind, Did::Nothing, why));
                continue;
            }
            Err(why) => {
                lines.push(Line::bare(kind, Did::Unread, why));
                continue;
            }
        };
        let held = held(&given.kept, kind)?;
        let kept = held.as_ref().filter(|held| held.path == record.path);
        // Asked once, and only where a record names a build.
        if here.is_none() {
            match node.machine() {
                Ok(said) => here = Some(said),
                // A node that restarts on this build is down a while.
                Err(_) if on_trial(kept, given.now) => {
                    lines.push(Line::waiting(&record, kept));
                    break;
                }
                Err(error) => return Err(error),
            }
        }
        let Some((machine, taken)) = &here else {
            continue;
        };
        let taken = taken.as_ref();
        let took = if asked {
            None
        } else {
            last_took(held.as_ref(), taken, given.now)
        };
        if !one(given, node, (machine, taken), (&record, kept, took), lines)? {
            break;
        }
    }
    Ok(())
}

/// Whether what is `kept` says the node may be on trial on the build
/// at `now`: it said it restarts on it, or an ask of mycelium was kept
/// and no answer after, less than [`SETTLES_WITHIN`] ago.
fn on_trial(kept: Option<&Followed>, now: jiff::Timestamp) -> bool {
    kept.is_some_and(|kept| {
        let unsettled =
            kept.ended == RESTARTING || (kept.kind == Kind::Mycelium && kept.ended == ASKED);
        unsettled && since(&kept.at, now).is_some_and(|since| since < SETTLES_WITHIN)
    })
}

/// How long before `now` this machine's node last took a build of
/// mycelium: by what the follower `held` of whichever path it last
/// followed, and by the node's own `taken` fact, the later of the
/// two, so a take by hand counts and a follower that kept nothing is
/// held by its node's word. None where neither says a build took, at
/// a time that reads and is past.
fn last_took(
    held: Option<&Followed>,
    taken: Option<&Taken>,
    now: jiff::Timestamp,
) -> Option<Duration> {
    let took = |kind: Kind, ended: &str, at: &str| {
        (kind == Kind::Mycelium && ended == TOOK)
            .then(|| since(at, now))
            .flatten()
    };
    let kept = held.and_then(|held| took(held.kind, &held.ended, &held.at));
    let said = taken.and_then(|said| took(said.kind, &said.ended, &said.at));
    kept.into_iter().chain(said).min()
}

/// Follows `record`, of whose path `kept` is kept, on `machine`, whose
/// node took a build of mycelium `took` ago ([`last_took`]) and whose
/// `taken` fact is the second of the pair: adds what the run did to
/// `lines`, and answers whether it goes on to the next kind. What its
/// node answered is added before it is kept, so a run stopped by an
/// answer it couldn't keep still says the take.
fn one(
    given: &Given,
    node: &mut dyn Node,
    (machine, taken): (&str, Option<&Taken>),
    (record, kept, took): (&Record, Option<&Followed>, Option<Duration>),
    lines: &mut Vec<Line>,
) -> io::Result<bool> {
    if let Some(said) = taken.filter(|said| speaks(said, record, kept)) {
        let followed = Followed {
            asks: kept.map_or(0, |kept| kept.asks),
            ended: said.ended.clone(),
            why: said.why.clone(),
            at: said.at.clone(),
            ..fresh(record)
        };
        keep(&given.kept, &followed)?;
        lines.push(Line::of(Did::Settled, &followed));
        return Ok(true);
    }
    let ended = kept.is_some_and(|kept| ENDINGS.contains(&kept.ended.as_str()));
    if !ended && on_trial(kept, given.now) {
        lines.push(Line::waiting(record, kept));
        return Ok(false);
    }
    let mut nothing = |why: String, on: bool| {
        lines.push(Line::nothing(record, kept, why));
        Ok(on)
    };
    if let Some(kept) = kept.filter(|_| ended) {
        return nothing(format!("it {} here", kept.ended), true);
    }
    if record.kind == Kind::Mycelium && given.own.as_deref() == Some(record.path.as_path()) {
        return nothing(STARTED_FROM.to_owned(), true);
    }
    // A node restarts to take a build of mycelium, so it is asked for
    // one an hour after the last it took at the soonest. Nothing is
    // kept of the build held back: what is kept of the one before is
    // what says when it took.
    if record.kind == Kind::Mycelium
        && let Some(took) = took.filter(|took| *took < TAKES_APART)
    {
        let (ago, apart) = (took.as_secs() / 60, TAKES_APART.as_secs() / 60);
        let why = format!(
            "its node took a build {ago} minutes ago, and takes the next no sooner than {apart} after"
        );
        return nothing(why, true);
    }
    // How long ago the last ask was; an ask whose time can't be read,
    // or is yet to come, was long ago.
    let since = kept.and_then(|kept| since(&kept.at, given.now));
    if let Some(kept) = kept
        && since.is_some_and(|since| since < gap(kept.asks))
    {
        let wait = gap(kept.asks).as_secs() / 60;
        let last = if kept.ended == WAITED { "wait" } else { "ask" };
        let why = format!("it is asked again {wait} minutes after its last {last}");
        return nothing(why, true);
    }
    let now = jiff::Timestamp::from_second(given.now.as_second()).unwrap_or(given.now);
    // Two machines that started on this build and went back to the
    // one before say of it what its checks didn't: this one waits,
    // and weighs them again a gap on.
    if let [first, second, ..] = went_back(node, machine, record).as_slice() {
        let waited = Followed {
            asks: kept.map_or(0, |kept| kept.asks).saturating_add(1),
            ended: WAITED.to_owned(),
            why: Some(format!("{first} and {second} pointed back from it")),
            at: now.to_string(),
            ..fresh(record)
        };
        keep(&given.kept, &waited)?;
        lines.push(Line::of(Did::Nothing, &waited));
        return Ok(true);
    }
    // A record asks for no passing: each machine that follows it asks
    // its own node, so the build is taken by the one machine.
    let take = Take {
        kind: record.kind,
        path: record.path.clone(),
        onward: crate::take::Onward::No,
        named: false,
    };
    // Kept before the node is asked: an ask that can't be kept would be
    // asked again each run, and a run that ends before the answer is
    // kept leaves this to say the build was asked.
    let asked = Followed {
        asks: kept.map_or(0, |kept| kept.asks).saturating_add(1),
        ended: ASKED.to_owned(),
        at: now.to_string(),
        ..fresh(record)
    };
    keep(&given.kept, &asked)?;
    let (ended, why, at, on) = match node.take(machine, &take) {
        Ok(Answered::Taken(taken)) => {
            let on = taken.ended != RESTARTING;
            (taken.ended, taken.why, taken.at, on)
        }
        Ok(Answered::Refused(why)) => (REFUSED.to_owned(), Some(why), now.to_string(), true),
        // A node asked to take mycelium stops itself to start on it,
        // and may go before its answer crosses.
        Err(error) if record.kind == Kind::Mycelium => {
            let why = format!("its node went before it answered: {error}");
            (RESTARTING.to_owned(), Some(why), now.to_string(), false)
        }
        Err(error) => {
            let why = Some(error.to_string());
            (UNANSWERED.to_owned(), why, now.to_string(), false)
        }
    };
    let followed = Followed {
        ended,
        why,
        at,
        ..asked
    };
    lines.push(Line::of(Did::Asked, &followed));
    keep(&given.kept, &followed)?;
    Ok(on)
}

/// The machines other than `here` whose `taken` fact says they pointed
/// back from `record`'s build, by name, each once: none where the
/// node doesn't say, since a node that can't be read of others is
/// still asked for the build.
fn went_back(node: &mut dyn Node, here: &str, record: &Record) -> Vec<String> {
    let others = node.others().unwrap_or_default();
    let back = others.into_iter().filter(|(name, said)| {
        name != here
            && said.kind == record.kind
            && said.path == record.path
            && said.ended == POINTED_BACK
    });
    let mut names: Vec<String> = back.map(|(name, _)| name).collect();
    names.sort();
    names.dedup();
    names
}

/// `record`'s path as nothing has been asked of it yet.
fn fresh(record: &Record) -> Followed {
    Followed {
        kind: record.kind,
        sha: record.sha.clone(),
        path: record.path.clone(),
        asks: 0,
        ended: String::new(),
        why: None,
        at: String::new(),
    }
}

/// Whether `said`, a machine's `taken` fact, is how a take of
/// `record`'s path ended, no earlier than what is `kept` of it and
/// other than it: a fact from before the follower last asked is of
/// another take of the same path, and the ending kept already is said
/// once.
fn speaks(said: &Taken, record: &Record, kept: Option<&Followed>) -> bool {
    let read = |at: &str| at.parse::<jiff::Timestamp>().ok();
    let since_kept = kept
        .and_then(|kept| read(&kept.at))
        .is_none_or(|kept| read(&said.at).is_some_and(|ended| ended >= kept));
    let is_kept = kept.is_some_and(|kept| kept.ended == said.ended && kept.at == said.at);
    said.kind == record.kind
        && said.path == record.path
        && ENDINGS.contains(&said.ended.as_str())
        && since_kept
        && !is_kept
}

/// How long before `now` the time `at` says was; none where it says no
/// time, or one yet to come.
fn since(at: &str, now: jiff::Timestamp) -> Option<Duration> {
    let at = at.parse::<jiff::Timestamp>().ok()?;
    Duration::try_from(now.duration_since(at)).ok()
}

/// The record of `kind` in `folder`, if one is there: why not, where
/// what is there isn't a record this reads.
fn record(folder: &Path, kind: Kind) -> Result<Option<Record>, String> {
    let name = format!("{kind}.json");
    let unread = |why: String| format!("{} isn't read: {why}", folder.join(&name).display());
    let held = Folder::open(folder, &[])
        .and_then(|folder| folder.read(&name))
        .map_err(|error| unread(error.to_string()))?;
    let Some(held) = held else {
        return Ok(None);
    };
    let record: Record =
        serde_json::from_slice(&held).map_err(|error| unread(error.to_string()))?;
    if record.v != VERSION {
        let why = format!("its version is {}, and this reads {VERSION}", record.v);
        return Err(unread(why));
    }
    if record.kind != kind {
        return Err(unread(format!("it names a build of {}", record.kind)));
    }
    Ok(Some(record))
}

/// What is kept of `kind` in `folder`, of whichever path, if anything
/// is: what can't be read as kept is nothing, and the next keeping
/// replaces it. What is kept of another path than a record names is
/// nothing asked of that record's, and says only when its own took.
fn held(folder: &Path, kind: Kind) -> io::Result<Option<Followed>> {
    let name = format!("{kind}.json");
    let held = match Folder::open(folder, &[]) {
        Ok(folder) => folder.read(&name)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    let followed = held.and_then(|held| serde_json::from_slice::<Followed>(&held).ok());
    Ok(followed.filter(|followed| followed.kind == kind))
}

/// Keeps `followed` in `folder` as its kind's, whole, making the
/// folder where it isn't there, as this account's alone.
fn keep(folder: &Path, followed: &Followed) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let mut line = serde_json::to_vec(followed)?;
    line.push(b'\n');
    Folder::open(folder, &[])?.write_whole(&format!("{}.json", followed.kind), &line)
}
