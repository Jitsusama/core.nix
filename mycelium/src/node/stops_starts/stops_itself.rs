//! How a node asks for its own machine to be stopped: where root
//! armed it for that and its look would stop this machine, it lays
//! one request for root to read, and powers nothing off itself.
//!
//! What arms it lies at [`ARMS_AT`], a file of its own, held and
//! read as the one that arms a node to stop other machines is
//! ([`text_of`]): root's, written by no other, under one name, in a
//! folder held to the same, each opened past no link. It reads
//! [`STOPS_ITSELF`] on its first line and then a machine's name a
//! line, and arms the node only where a line is its own machine's
//! name: one file is laid alike on many machines, so the word alone
//! arms none. One line more at the most names where the word of a
//! machine's keeper lies, by which a node asks with no look
//! ([`super::released`]). No file is off, and anything else is a
//! file not taken, which is off. It is no word of the file that arms a node
//! for other machines, and a node it arms says of itself what it
//! said before: among the nodes that stop other machines it only
//! looks.
//!
//! The node judges at a look, and only where its watch would stop a
//! machine and that machine is its own ([`due`]), whether or not it
//! is the one to act among the nodes that stop others. It asks
//! where nothing is there, by its own record measured then and by
//! what it holds of its machine, weighed as a stop another node
//! asks weighs a machine ([`kept`]): no session living or parked,
//! no program it holds, no heavy run in hand and a count of them
//! said, no leaving declared, no start, run or carry of its own on
//! its way, and no taint that refuses work for good, past which
//! nothing would start the machine again, but for what keeps
//! sessions off a machine that takes runs alone and no run
//! ([`placement::refuses_sessions_alone`]), which such a machine
//! carries always and a start brings back as it was; and where no
//! other
//! machine of the realm went down inside [`ONE_GOES_IN`], so one
//! goes at a time ([`Went`]). It reads nothing more than the
//! realm's balance already does of what a session or another
//! machine's user can write: what runs on the machine beside the
//! node is root's to weigh, as it reads the request.
//!
//! An asking is a line of the day's file and then, once that line
//! is kept, one request ([`REQUEST`], in the folder [`ASKS_IN`] of
//! the node's state, made for its user alone): one line, the word,
//! the machine, the second of the look that decided and why,
//! written beside and put in its place whole. Root takes it away
//! as it reads it, and the node reads nothing root says back. A
//! judging, however it ended, is made again no sooner than
//! [`ASKED_AGAIN_AFTER`], the pace a stop of another machine keeps.
//!
//! What this costs, known: whoever can write the node's state
//! folder can lay a request, so a machine sessions live on is not
//! to be armed so; a machine that went out of reach for one look
//! holds every node that saw it from asking for twenty minutes;
//! two nodes that judge inside one minute see neither go down, and
//! both may ask.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Write as _};
use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;
use rustix::fs::{Mode, OFlags};
use serde::Serialize;
use tokio::time::Instant;

use super::super::demand::names_a_machine;
use super::super::{Shared, rests};
use super::acts::{ASKED_AGAIN_AFTER, Acting, FULL};
use super::armed::text_of;
use super::{Line, keep_as};
use crate::balance::Act;
use crate::declared::{Effect, Taint};
use crate::facts::{self, Readiness};
use crate::placement;
use crate::store::Store;

/// Where the file that arms a node to ask for its own machine's stop
/// lies.
pub(super) const ARMS_AT: &str = "/etc/mycelium/stops-itself";

/// The word root's file reads on its first line, a line of the
/// day's file says as the word it was kept by, and a request opens
/// with.
pub(super) const STOPS_ITSELF: &str = "stops-itself";

/// How long after a machine of the realm went down a node asks for
/// no stop of its own: twenty minutes, the time a watch holds one
/// fewer before it would stop a machine, so the realm is judged
/// anew with that machine gone before another goes.
pub(super) const ONE_GOES_IN: Duration = ASKED_AGAIN_AFTER;

/// The folder of the node's state its request lies in.
pub(super) const ASKS_IN: &str = "stops-itself";

/// The request's file in that folder.
const REQUEST: &str = "request";

/// The file a request is written as before it is put in its place.
const BESIDE: &str = ".request.new";

/// Why the node asks, as its request says it for root's log.
const WHY: &str = "its look would stop it and nothing is on it";

/// What keeps a machine up whose record carries a taint that
/// refuses work for good.
const REFUSES: &str = "refuses";

/// What root's file says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Arms {
    /// No file: the node asks for no stop of its machine.
    Off,
    /// A file that isn't taken, or couldn't be read at this look,
    /// and why: the node asks for none.
    Untaken(String),
    /// A file that names other machines than the node's own, or
    /// none: the node asks for none.
    Other,
    /// A file that names the node's own machine.
    On,
}

/// What the file at `file` says of the machine `own`, taken only
/// where the user `owner` owns it and its folder: root, but for a
/// test, which can lay nothing as root.
pub(super) fn arms_as(file: &Path, owner: u32, own: &str) -> Arms {
    match text_of(file, owner) {
        Ok(None) => Arms::Off,
        Ok(Some(text)) => match named(&text) {
            Ok(said) if said.names.contains(own) => Arms::On,
            Ok(_) => Arms::Other,
            Err(why) => Arms::Untaken(why),
        },
        Err(why) => Arms::Untaken(why),
    }
}

/// What root's file says: the machines it names, where it says the
/// word of a machine's keeper lies, if it says, and the taints it
/// tolerates of a machine its keeper released.
pub(super) struct Named<'a> {
    /// The machines it names.
    pub(super) names: BTreeSet<&'a str>,
    /// The place it names for a keeper's word ([`super::released`]).
    pub(super) place: Option<&'a str>,
    /// The keys of the taints it tolerates
    /// ([`super::released::TOLERATES`]).
    pub(super) tolerates: BTreeSet<&'a str>,
}

/// What `text` says, or why it isn't taken: [`STOPS_ITSELF`] on its
/// first line, then a line a machine, the last line ended or not,
/// each a name that could be a machine's and nothing more; but for
/// one line at the most that reads [`super::released::RELEASED`], a
/// space and a path from the root, which names where the word of a
/// machine's keeper lies, and for each line that reads
/// [`super::released::TOLERATES`], a space and a taint's key, which
/// only a file that names such a place holds. Either word alone on
/// a line is a machine's name as any.
pub(super) fn named(text: &str) -> Result<Named<'_>, String> {
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    if lines.next() != Some(STOPS_ITSELF) {
        return Err(format!(
            "its first line reads another word than {STOPS_ITSELF}"
        ));
    }
    let (mut names, mut place, mut tolerates) = (BTreeSet::new(), None, BTreeSet::new());
    for line in lines {
        match super::released::place_named(line) {
            Some(_) if place.is_some() => {
                return Err("it names more than one place for a keeper's word".to_owned());
            }
            Some(path) => place = Some(path),
            None if names_a_machine(line) => {
                names.insert(line);
            }
            None => match super::released::tolerated(line) {
                Some(key) => {
                    tolerates.insert(key);
                }
                None => return Err("a line of it could be no machine's name".to_owned()),
            },
        }
    }
    if place.is_none() && !tolerates.is_empty() {
        return Err("it names a taint to tolerate and no place for a keeper's word".to_owned());
    }
    Ok(Named {
        names,
        place,
        tolerates,
    })
}

/// What a node keeps of asking for its own machine's stop, in memory
/// alone: what its log was last told of root's file, so it is told
/// once as that changes, and when it last judged.
#[derive(Debug, Default)]
pub(super) struct Asking {
    /// What its log was told: whether the file names its machine,
    /// or why it isn't taken; nothing while no file was there and
    /// nothing was said.
    told: Option<Result<bool, String>>,
    /// The judging under way, and when its last ended.
    judged: Acting,
}

impl Asking {
    /// Takes what root's file says at a look, answering whether it
    /// arms the node, and what its log is told where that differs
    /// from the look before.
    pub(super) fn take(&mut self, read: Arms) -> (bool, Option<String>) {
        let now = match read {
            Arms::Off => None,
            Arms::Untaken(why) => Some(Err(why)),
            Arms::Other => Some(Ok(false)),
            Arms::On => Some(Ok(true)),
        };
        let armed = matches!(now, Some(Ok(true)));
        if now == self.told {
            return (armed, None);
        }
        let said = match &now {
            None => format!(
                "asks for its own machine to be stopped no more: no file at {ARMS_AT} arms it"
            ),
            Some(Err(why)) => format!(
                "asks for its own machine to be stopped at no look, since the file at \
                 {ARMS_AT} isn't taken: {why}"
            ),
            Some(Ok(false)) => format!(
                "asks for its own machine to be stopped at no look: the file at {ARMS_AT} \
                 doesn't name this machine"
            ),
            Some(Ok(true)) => format!(
                "asks for its own machine to be stopped by its looks: root armed it, by the \
                 file at {ARMS_AT}, to ask so where its look would stop this machine and \
                 nothing is on it"
            ),
        };
        self.told = now;
        (armed, Some(said))
    }
}

/// The machines of the realm a node saw taking work at its last
/// look, and the last it saw taking work at one look and not at the
/// next, with when by the node's own steady clock; kept in memory
/// alone.
#[derive(Debug, Default)]
pub(super) struct Went {
    /// Those that took work at the last look, the node's own aside.
    ready: BTreeSet<String>,
    /// The last that went down, and the look it was seen gone at.
    last: Option<(String, Instant)>,
}

impl Went {
    /// Takes in `machines` as a look made at `now` judges them, by
    /// the node on `own`: one that took work at the look before and
    /// doesn't now, or whose record is gone, went down at this
    /// look, the first by name where several did.
    pub(super) fn see(&mut self, own: &str, machines: &[facts::Machine], now: Instant) {
        let ready: BTreeSet<String> = (machines.iter())
            .filter(|one| one.name != own && one.state == Readiness::Ready)
            .map(|one| one.name.clone())
            .collect();
        if let Some(gone) = self.ready.difference(&ready).next() {
            self.last = Some((gone.clone(), now));
        }
        self.ready = ready;
    }

    /// The machine that last went down, where that was inside
    /// [`ONE_GOES_IN`] of `now`.
    pub(super) fn lately(&self, now: Instant) -> Option<&str> {
        let (name, at) = self.last.as_ref()?;
        (now.saturating_duration_since(*at) < ONE_GOES_IN).then_some(name.as_str())
    }
}

/// Whether a look's `line` has its node judge its own machine's
/// stop: its watch would stop a machine, and that machine is the
/// node's own. Whether the node is the one to act counts for
/// nothing here, since it asks of no machine but its own.
pub(super) fn due(line: &Line) -> bool {
    (line.would.as_ref()).is_some_and(|would| {
        would.act == Act::Stop && would.machine.as_deref() == Some(line.machine.as_str())
    })
}

/// What keeps the node's own machine up as of `now`, none where
/// nothing is there: what the node has of it, `seen`, and `own`,
/// its record as the node measures it, weighed as a machine another
/// node would stop is ([`rests::kept`]), by the same names; and
/// [`REFUSES`] where that record carries a taint that refuses work
/// for good, unless all that refuses on it keeps sessions off and
/// no run ([`placement::refuses_sessions_alone`]): what it says a
/// session started there would lack, or its own word that it takes
/// runs alone.
pub(super) fn kept(seen: rests::Seen, own: &facts::Machine, now: Timestamp) -> Vec<String> {
    // Weighed as a worker is: no node is a worker of its own, and
    // one that isn't is kept whatever is on it.
    let seen = rests::Seen {
        worker: true,
        ..seen
    };
    let mut keeps = rests::kept(seen, Some(own), now);
    let refuses = |taint: &Taint| taint.effect == Effect::Never;
    let for_good = placement::taints(own).iter().any(refuses);
    if for_good && !placement::refuses_sessions_alone(own) {
        keeps.push(REFUSES.to_owned());
    }
    keeps
}

/// How a judging of whether to ask for the machine's stop ended, as
/// its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Ended {
    /// The request is laid.
    Asked,
    /// The machine is left up for what is there, or unknown of it,
    /// each by the name [`kept`] weighs it under.
    Kept(Vec<String>),
    /// The machine is left up while the realm is judged anew
    /// without this one, which went down lately.
    Waits(String),
    /// The request couldn't be laid, and why.
    Unlaid(String),
}

impl Ended {
    /// What the node's log is told of the judging.
    fn said(&self) -> String {
        match self {
            Self::Asked => "asked for its own machine to be stopped: its look would stop it, \
                            its own record and what this node holds of it said nothing was \
                            there, no other machine went down inside the last twenty \
                            minutes, and its request is laid for root to read; the node \
                            powers nothing off"
                .to_owned(),
            Self::Kept(keeps) => format!(
                "left its own machine up, which its look would stop; what keeps it up: {}",
                keeps.join(", ")
            ),
            Self::Waits(other) => format!(
                "left its own machine up, which its look would stop: {other} went down \
                 inside the last twenty minutes, and one machine goes at a time"
            ),
            Self::Unlaid(why) => format!(
                "left its own machine up, which its look would stop, since its request to \
                 be stopped couldn't be laid: {why}"
            ),
        }
    }
}

/// How a judging ends before anything is laid, by what `keeps` the
/// machine up and the machine that `went` down lately, if one did:
/// what keeps it is said first.
pub(super) fn judged(keeps: Vec<String>, went: Option<String>) -> Ended {
    match (keeps.is_empty(), went) {
        (false, _) => Ended::Kept(keeps),
        (true, Some(other)) => Ended::Waits(other),
        (true, None) => Ended::Asked,
    }
}

/// A judging's end as a line of the day's file keeps it, beside the
/// lines of the looks.
#[derive(Debug, Serialize)]
struct Kept<'a> {
    /// When the look that judged was made.
    at: &'a str,
    /// The machine whose node judged, and whose stop it is.
    machine: &'a str,
    word: &'static str,
    stops_itself: &'a Ended,
    /// That the machine's keeper released it
    /// ([`super::released`]), said of no judging a look made.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    released: bool,
}

/// Keeps in `folder`, as a line of its day's file, how a judging
/// made `at` on `machine` `ended`, for a look or, `released`, for
/// its keeper's word: that it is kept, or why it isn't.
pub(super) fn keeps(
    folder: &Path,
    (at, machine): (&str, &str),
    ended: &Ended,
    released: bool,
) -> Result<(), String> {
    let line = Kept {
        at,
        machine,
        word: STOPS_ITSELF,
        stops_itself: ended,
        released,
    };
    match keep_as(folder, at, &line) {
        Ok(true) => Ok(()),
        Ok(false) => Err(FULL.to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

/// Does what a judging by the look made `at` on `machine` came to,
/// `judged`, answering how it ended: keeps its line in `looks`, the
/// folder of the node's looks, and where it would ask lays the
/// request, only once that line is kept. A request that can't be
/// laid is a line of its own, where one can be kept.
pub(super) fn done(looks: &Path, at: &str, machine: &str, judged: Ended) -> Ended {
    let keep = |ended: &Ended| keeps(looks, (at, machine), ended, false);
    let kept = keep(&judged);
    if judged != Ended::Asked {
        if let Err(why) = kept {
            said!("how it judged its own machine's stop isn't kept: {why}");
        }
        return judged;
    }
    let laid = kept
        .map_err(|why| format!("the line that says it asks isn't kept: {why}"))
        .and_then(|()| request(looks, machine, at).map_err(|error| error.to_string()));
    match laid {
        Ok(()) => Ended::Asked,
        Err(why) => {
            let ended = Ended::Unlaid(why);
            // The log is told of it whether or not a line is kept.
            drop(keep(&ended));
            ended
        }
    }
}

/// Lays the request of `machine`'s node, decided by the look made
/// `at`, in the folder [`ASKS_IN`] beside `looks`, the folder of
/// its looks: the folder made for the node's user alone where there
/// is none, opened past no link and taken only as this user's that
/// no other may write, and the file written beside and put in its
/// place, over one that stands.
fn request(looks: &Path, machine: &str, at: &str) -> io::Result<()> {
    let state =
        (looks.parent()).ok_or_else(|| io::Error::other("its looks' folder lies in no folder"))?;
    let within = asks_in(state)?;
    request_in(&within, (machine, at), WHY)
}

/// The folder [`ASKS_IN`] of `state`, the node's state folder,
/// opened: made for the node's user alone where there is none,
/// opened past no link and taken only as this user's that no other
/// may write.
pub(super) fn asks_in(state: &Path) -> io::Result<rustix::fd::OwnedFd> {
    let folder = state.join(ASKS_IN);
    match rustix::fs::mkdir(&folder, Mode::from_raw_mode(0o700)) {
        Ok(()) | Err(rustix::io::Errno::EXIST) => {}
        Err(error) => return Err(error.into()),
    }
    let as_folder = OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::RDONLY | OFlags::DIRECTORY;
    let within = rustix::fs::open(&folder, as_folder, Mode::empty())?;
    let held = rustix::fs::fstat(&within)?;
    if held.st_uid != rustix::process::getuid().as_raw() {
        return Err(io::Error::other("another user owns its folder"));
    }
    if held.st_mode & 0o022 != 0 {
        return Err(io::Error::other("its group or anyone may write its folder"));
    }
    Ok(within)
}

/// Lays in `within`, the folder of its requests opened, the request
/// of `machine`'s node decided `at`, for `why`: written beside and
/// put in its place, over one that stands.
pub(super) fn request_in(
    within: &rustix::fd::OwnedFd,
    (machine, at): (&str, &str),
    why: &str,
) -> io::Result<()> {
    let second = (at.parse::<Timestamp>())
        .map_err(io::Error::other)?
        .as_second();
    let anew = OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::WRONLY | OFlags::CREATE | OFlags::TRUNC;
    let opened = rustix::fs::openat(within, BESIDE, anew, Mode::from_raw_mode(0o600))?;
    let mut file = fs::File::from(opened);
    file.write_all(format!("{STOPS_ITSELF} {machine} {second} {why}\n").as_bytes())?;
    file.sync_all()?;
    rustix::fs::renameat(within, BESIDE, within, REQUEST)?;
    Ok(())
}

impl<S: Store> Shared<S> {
    /// What keeps this node's own machine up as of `now`
    /// ([`kept`]): by its record measured now and what the node
    /// holds of it.
    pub(super) fn keeps_itself_up(&self, now: Timestamp) -> Vec<String> {
        let (seen, own) = self.weighs_itself(now);
        kept(seen, &own, now)
    }

    /// What a weighing of this node's own machine goes by as of
    /// `now`: what the node holds of it, and its record measured
    /// now.
    pub(super) fn weighs_itself(&self, now: Timestamp) -> (rests::Seen, facts::Machine) {
        let claimed = self.store.claimed_here();
        let own = BTreeSet::from([self.machine.clone()]);
        let seen = self.seen_on(&own, &claimed, now);
        let seen = seen.get(&self.machine).copied().unwrap_or_default();
        (seen, self.measure())
    }

    /// What one look does of asking for this node's own machine to
    /// be stopped, by its `line`: reads root's file ([`ARMS_AT`]),
    /// tells the log as that changes, and where it arms the node
    /// and the look would stop its machine, judges and asks
    /// ([`Self::stops_itself_as`]). `went` is the machine that went
    /// down lately, if one did, and `looks` the folder of its
    /// looks.
    pub(super) async fn stops_itself_by(
        &self,
        line: &Line,
        went: Option<String>,
        asking: &mut Asking,
        looks: &Path,
    ) {
        let root = (Path::new(ARMS_AT), super::armed::ROOT);
        self.stops_itself_as(root, line, went, asking, looks).await;
    }

    /// One look's asking by the file at `file`, taken as `owner`'s:
    /// root's, but for a test. A judging keeps its line and, where
    /// nothing keeps the machine up and none went down lately, lays
    /// the request ([`done`]); none is made while one is under way
    /// or inside [`ASKED_AGAIN_AFTER`] of the last.
    pub(super) async fn stops_itself_as(
        &self,
        (file, owner): (&Path, u32),
        line: &Line,
        went: Option<String>,
        asking: &mut Asking,
        looks: &Path,
    ) {
        let (file, own) = (file.to_owned(), self.machine.clone());
        let read = tokio::task::spawn_blocking(move || arms_as(&file, owner, &own))
            .await
            .unwrap_or_else(|error| Arms::Untaken(error.to_string()));
        let (armed, said) = asking.take(read);
        if let Some(said) = said {
            said!("{said}");
        }
        if !armed || !due(line) || !asking.judged.begin(&self.machine, Instant::now()) {
            return;
        }
        let judged = judged(self.keeps_itself_up(Timestamp::now()), went);
        let (looks, at, own) = (looks.to_owned(), line.at.clone(), self.machine.clone());
        let ended = tokio::task::spawn_blocking(move || done(&looks, &at, &own, judged))
            .await
            .unwrap_or_else(|error| Ended::Unlaid(error.to_string()));
        asking.judged.end(&self.machine, Instant::now());
        said!("{}", ended.said());
    }
}
