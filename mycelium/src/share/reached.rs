//! Whether a shared quest has reached another machine: its node said it
//! holds every file this end holds of the quest's record and its named
//! scratch, at this end's version or newer, so a session started there
//! finds all it needs.
//!
//! What the other end holds is what its link last said, kept in the
//! quest's ledger ([`super::ledger::Ledger::theirs`]). What this end holds
//! is read as its link's next look will say it, from a copy of its ledger
//! that is never kept, so the look still finds and says each change.
//!
//! Long because its tests, nearly two thirds of it, walk each way a link
//! can be slow, lost or behind against the one judgement they prove, and
//! read best beside it.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;

use super::exchange::{
    Carries, Places, beside_carries, home_from_a_reader, is_attachment, spent_for_worker,
    too_large_for_worker,
};
use super::ledger::shared_of;
use super::settle::State;
use super::version::Standing;
use crate::client::Client;
use crate::facts::Readiness;
use crate::guarded::Guarded;
use crate::wire::{Reply, Request, Response};

/// How long a wait gives a link to reach the machine before saying none
/// does: a link looks once a second, so a few seconds is ample.
pub const SAYS_WITHIN: Duration = Duration::from_secs(5);

/// How long a wait gives a linked machine to say it holds the quest
/// before saying it hasn't. Its node takes the share up and answers in
/// its own time, and a Mac at a load of 56 was past five seconds when it
/// had only been slow, so a busy node is given half a minute. A wait
/// told longer than [`WITHIN`] gives it the whole of that instead: a
/// worker's node beside twenty others took minutes to say, and
/// whoever told the wait said how long one may take.
pub const HOLDS_SAID_WITHIN: Duration = Duration::from_secs(30);

/// How long a wait gives the machine to hold the quest unless told.
pub const WITHIN: Duration = Duration::from_secs(120);

/// The most files a wait names as lacking.
const MOST_NAMED: usize = 20;

/// Why a quest hasn't reached a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// It couldn't be shared at all, or not with that machine.
    Refused,
    /// No link reaches the machine.
    NoLink,
    /// This machine's own node didn't answer, so whether a link reaches
    /// the machine isn't known.
    NoNode,
    /// The machine's node hasn't said it shares the quest.
    NotShared,
    /// This machine stopped sharing the quest, which hasn't ended.
    Stopped,
    /// The quest ended, and this machine shares it no longer.
    Ended,
    /// The machine shares it, but lacks some of its files at this end's
    /// versions.
    Behind,
}

/// What a wait for a quest to reach a machine found, as a JSON line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reached {
    /// The quest's id.
    pub quest: String,
    /// The machine it was to reach.
    pub machine: String,
    /// Whether the machine holds every file.
    pub held: bool,
    /// How many files this end holds.
    pub files: usize,
    /// How many of them the machine holds at this end's version or newer.
    pub holding: usize,
    /// The folders of the quest's scratch that are shared.
    pub scratch: Vec<String>,
    /// How long it waited, in seconds.
    pub waited: f64,
    /// Some of the files the machine lacks, by key, at most twenty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lacking: Vec<String>,
    /// Why it isn't held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<Reason>,
    /// The same, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Some of the scratch files the machine, a worker, is never sent for
    /// their size, and so none it was waited for or counted among
    /// `files`, by key, at most twenty, the largest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub withheld: Vec<String>,
    /// How many such files there are that the machine doesn't hold,
    /// where any, `withheld` naming the first of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withheld_in_all: Option<usize>,
    /// The size in bytes past which a scratch file is withheld so,
    /// where any was that the machine doesn't hold: the least that
    /// kept one of those, 16 MiB for a
    /// file no carry going to the machine names, or 256 KiB for one
    /// straight under a folder of the handover that no done file
    /// names, which a folder deeper would cross as any does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub larger_than: Option<u64>,
}

impl Reached {
    /// A wait refused before it began, as `why` says.
    #[must_use]
    pub fn refused(quest: &str, machine: &str, why: String) -> Self {
        Self {
            quest: quest.to_owned(),
            machine: machine.to_owned(),
            held: false,
            files: 0,
            holding: 0,
            scratch: Vec::new(),
            waited: 0.0,
            lacking: Vec::new(),
            reason: Some(Reason::Refused),
            why: Some(why),
            withheld: Vec::new(),
            withheld_in_all: None,
            larger_than: None,
        }
    }
}

/// What a wait looks at beyond the quest's files: whether a link reaches
/// a machine, and the time.
pub trait Watching {
    /// Whether a link reaches `machine` now, or `None` when this
    /// machine's own node couldn't be asked, which says nothing of the
    /// link.
    fn linked(&mut self, machine: &str) -> Option<bool>;
    /// Whether the link withholds the quests above a shared one from
    /// `machine`, as it does from a worker, or from a machine that
    /// declares nothing of itself, so a wait counts none of their READMEs
    /// but those kept as a worker by its way in was given the quest to
    /// write or as a session ([`reach`]).
    /// Where this machine's own node couldn't be asked, what it last
    /// said, and before it has said anything, that it withholds none.
    fn withholds_above(&mut self, machine: &str) -> bool;
    /// Whether this machine's node reached `machine` as a worker, which
    /// its link sends no large scratch file no carry names
    /// ([`too_large_for_worker`]), so a wait counts none, nor what of a
    /// quest it only reads it has no use for ([`home_from_a_reader`]).
    fn worker(&mut self, machine: &str) -> bool;
    /// How long since the wait began.
    fn waited(&self) -> Duration;
    /// Lets a moment pass before the next look.
    fn pause(&mut self);
}

/// Every file this end holds of `quest`, by key, as its link's next look
/// will say it, with the version a change not yet looked at will have.
pub fn holds_here(
    places: &Places,
    quest: &str,
    machine: &str,
) -> io::Result<BTreeMap<String, State>> {
    Ok(here(places, quest, machine, None)?.0)
}

/// A scratch file a worker is never sent for its size.
struct Large {
    /// The file, by key.
    key: String,
    /// The size it is past that keeps it home.
    past: u64,
    /// Its own size.
    len: u64,
}

/// What [`holds_here`] says, and which of those files `worker`, where
/// one is named, is never sent for their size
/// ([`too_large_for_worker`]).
fn here(
    places: &Places,
    quest: &str,
    machine: &str,
    worker: Option<&str>,
) -> io::Result<(BTreeMap<String, State>, Vec<Large>)> {
    // Copied and let go, never kept: a change entered here would be one
    // the link's look finds nothing new in, and so never says.
    let mut ledger = places.ledgers().hold(quest)?.ledger;
    // A record waiting to move aside is one the look never says.
    let shared = places.quest(quest, &ledger).record_waits(ledger.aside);
    ledger.scan(&shared, machine)?;
    let held: BTreeMap<String, State> = ledger
        .files
        .iter()
        .filter(|(key, entry)| {
            entry.hash.is_some() && shared_of(key).is_some_and(|one| shared.carries(&one))
        })
        .map(|(key, entry)| (key.clone(), entry.state()))
        .collect();
    let mut carries = Carries::default();
    let mut too_large = |key: &String| {
        let (past, len) = too_large_for_worker(&shared, &ledger, key, worker?, &mut carries)?;
        let key = key.clone();
        Some(Large { key, past, len })
    };
    let large = held.keys().filter_map(&mut too_large).collect();
    Ok((held, large))
}

/// Every file a wait for `quest` counts, by key: its own, as
/// [`holds_here`], and the README of each quest above it, by that quest's
/// id and its key, as `QEST-.../record/README.md`.
pub fn awaited(
    places: &Places,
    quest: &str,
    (machine, to): (&str, &str),
) -> io::Result<BTreeMap<String, State>> {
    let mut files = holds_here(places, quest, machine)?;
    for parent in above_for(places, quest, to) {
        if let Some(readme) = holds_here(places, &parent, machine)?.remove(README) {
            files.insert(format!("{parent}/{README}"), readme);
        }
    }
    Ok(files)
}

/// The quests above `quest` whose READMEs a wait for `to` may count:
/// those kept as `to` was given the quest to write or as a session
/// ([`Places::above_given`]) that this machine shares still, since
/// the link serves no other, and where none is kept those the
/// READMEs here name ([`Places::above`]). [`reach`] counts either
/// only while the link serves them.
fn above_for(places: &Places, quest: &str, to: &str) -> Vec<String> {
    let kept = places.above_given(to, quest);
    if kept.is_empty() {
        return places.above(quest);
    }
    let ledgers = places.ledgers();
    let shared = kept.into_iter().filter(|above| ledgers.shares(above));
    shared.collect()
}

/// A quest's README, by its key.
const README: &str = "record/README.md";

/// What `to` last said it holds of `quest`, if it said it shares it or,
/// a worker given it, that it holds it ([`super::ledger::Ledger::read`]),
/// and of the READMEs of the quests above it, keyed as [`awaited`] keys
/// them.
fn held_there(
    places: &Places,
    quest: &str,
    to: &str,
    above: bool,
) -> io::Result<Option<BTreeMap<String, State>>> {
    let theirs = |id: &str| -> io::Result<Option<BTreeMap<String, State>>> {
        let mut ledger = places.ledgers().hold(id)?.ledger;
        Ok(ledger.theirs.remove(to).or_else(|| ledger.read.remove(to)))
    };
    let Some(mut files) = theirs(quest)? else {
        return Ok(None);
    };
    if !above {
        return Ok(Some(files));
    }
    for parent in above_for(places, quest, to) {
        if let Some(readme) = theirs(&parent)?.and_then(|mut held| held.remove(README)) {
            files.insert(format!("{parent}/{README}"), readme);
        }
    }
    Ok(Some(files))
}

/// The keys of `here` that `there` doesn't hold at that version or newer.
#[must_use]
pub fn lacking(here: &BTreeMap<String, State>, there: &BTreeMap<String, State>) -> Vec<String> {
    here.iter()
        .filter(|(key, ours)| {
            !there.get(*key).is_some_and(|theirs| {
                matches!(
                    theirs.version.against(&ours.version),
                    Standing::Same | Standing::Newer
                )
            })
        })
        .map(|(key, _)| key.clone())
        .collect()
}

/// Waits, as long as `within`, for `quest`, shared from `machine`, to
/// reach `to`, saying so within [`SAYS_WITHIN`] when no link reaches it,
/// or within [`HOLDS_SAID_WITHIN`] when it doesn't say it took the quest
/// up, unless `within` is longer than [`WITHIN`], which is then waited
/// whole. A look this machine's node doesn't answer says nothing of the
/// link, so the time round it counts toward neither and starts neither
/// over: a node silent for [`HOLDS_SAID_WITHIN`] is said as that, never
/// as no link. A quest this machine shares no longer is said at once,
/// as ended where it did, as stopped where it didn't. The READMEs of
/// the quests above it
/// are waited for only while the link serves them to `to`: a worker
/// given the quest to write or as a session is served those kept as it
/// was given it ([`Places::above_given`]) and waited for them where
/// this machine's node holds it as a worker by its way in
/// ([`Watching::worker`]), and any other worker,
/// served the quest alone, holds it once it holds the quest's own files,
/// but for the scratch files it is never sent for their size, which are
/// named as withheld and not waited for. One given the quest only to
/// read is waited for neither its scratch nor an attachment past
/// [`READER_LARGEST`](super::exchange::READER_LARGEST), unless it was
/// given the quest's attachments whole, which are then waited for.
pub fn reach(
    places: &Places,
    quest: &str,
    (machine, to): (&str, &str),
    within: Duration,
    watching: &mut impl Watching,
) -> io::Result<Reached> {
    let counted = Counted::of(places, quest, (machine, to))?;
    let scratch: Vec<String> = places
        .ledgers()
        .hold(quest)?
        .ledger
        .scratch
        .into_iter()
        .collect();
    let mut seen = Seen::unlooked();
    let kept = !places.above_given(to, quest).is_empty();
    loop {
        let waited = watching.waited();
        // Those kept at its gift are served a worker alone, so of an
        // end this machine's node holds as none a wait counts none.
        let kept = kept && watching.worker(to);
        let above = kept || !watching.withholds_above(to);
        // The link sends a worker no large scratch file no carry names,
        // and of a quest it only reads neither a large attachment nor
        // its scratch, so a wait that counted one would read behind for
        // ever.
        let worker = counted.fewer_for_a_worker() && watching.worker(to);
        let here = counted.by(worker, above);
        let theirs = held_there(places, quest, to, above)?;
        let lacks = lacking(here, theirs.as_ref().unwrap_or(&BTreeMap::new()));
        // Nor is a worker sent what only carries name that
        // neither go to it nor started on it, judged at each look
        // of the wait, since a carry may be made or start while it
        // runs.
        let lacked = lacks.len();
        let handed = lacks.iter().any(|key| beside_carries(key));
        let lacks = if handed && (worker || watching.worker(to)) {
            unspent(places, quest, to, lacks)?
        } else {
            lacks
        };
        let spent = lacked - lacks.len();
        let (withheld, withheld_in_all, larger_than) = withheld(worker, &counted, theirs.as_ref());
        let reached = |reason: Option<Reason>, why: Option<String>| Reached {
            quest: quest.to_owned(),
            machine: to.to_owned(),
            held: reason.is_none(),
            files: here.len() - spent,
            holding: here.len() - spent - lacks.len(),
            scratch: scratch.clone(),
            waited: (waited.as_secs_f64() * 10.0).round() / 10.0,
            lacking: lacks.iter().take(MOST_NAMED).cloned().collect(),
            reason,
            why,
            withheld: withheld.clone(),
            withheld_in_all,
            larger_than,
        };
        if theirs.is_some() && lacks.is_empty() {
            return Ok(reached(None, None));
        }
        // Stopped since the wait began, as a quest that ended is: nothing
        // more of it crosses, so no longer wait would find it held.
        if let Some((reason, why)) = unshared(places, quest, machine) {
            return Ok(reached(Some(reason), Some(why)));
        }
        seen.look(watching.linked(to), waited);
        if let Some((reason, why)) = seen.unreached((machine, to), quest, within) {
            return Ok(reached(Some(reason), Some(why)));
        }
        // A node that has never said it holds the quest, through a link
        // standing half a minute or by the bound, a short one included and
        // its link down then or not, hasn't taken it up, whatever it lacks.
        // A bound told longer than the usual is waited whole.
        if theirs.is_none() {
            let standing = seen.linked;
            let soon = within <= WITHIN;
            if soon && standing.is_some_and(|standing| standing >= HOLDS_SAID_WITHIN) {
                let why = format!(
                    "{to}'s node hasn't said it holds {quest} within {} s of its link: it \
                     may be too old to share one, or too busy to say yet",
                    HOLDS_SAID_WITHIN.as_secs()
                );
                return Ok(reached(Some(Reason::NotShared), Some(why)));
            }
            // At the bound with no link ever shown and this machine's
            // node silent, nothing is known of the link, down or not.
            if let Some(why) = seen.silence(machine, to)
                && waited >= within
                && standing.is_none()
            {
                return Ok(reached(Some(Reason::NoNode), Some(why)));
            }
            if waited >= within {
                let link = standing.map_or_else(
                    || "its link down at the end".to_owned(),
                    |standing| format!("its link standing {} s of it", standing.as_secs()),
                );
                let why = format!(
                    "{to}'s node hasn't said it holds {quest} in the {} s waited, {link}: it \
                     may be too old to share one, too busy to say yet, or not yet reached",
                    waited.as_secs()
                );
                return Ok(reached(Some(Reason::NotShared), Some(why)));
            }
        }
        if waited >= within {
            let first = lacks.first().map_or("nothing", String::as_str);
            let more = match lacks.len() {
                0 | 1 => String::new(),
                n => format!(" and {} more", n - 1),
            };
            let why = format!(
                "{to} holds {} of {quest}'s {} files at {machine}'s versions after {} s; it \
                 lacks {first}{more}",
                here.len() - spent - lacks.len(),
                here.len() - spent,
                waited.as_secs()
            );
            return Ok(reached(Some(Reason::Behind), Some(why)));
        }
        watching.pause();
    }
}

/// What a wait has seen, look by look, of the link to the machine it
/// waits on: for how long each thing has been so. Only the time between
/// two looks answered alike counts, so the time round a look this
/// machine's node didn't answer counts toward nothing and starts
/// nothing over.
struct Seen {
    /// How far into the wait the last look was, and what it answered:
    /// before the first, no link at the wait's start.
    last: (Duration, Option<bool>),
    /// How long no link has reached the machine, from the wait's start
    /// or the link's drop.
    unlinked: Duration,
    /// How long the link standing now has, so a node whose link drops
    /// and comes back is given its whole time again.
    linked: Option<Duration>,
    /// How long this machine's own node hasn't answered a look, kept
    /// apart: its silence is no word of the link.
    silent: Option<Duration>,
}

impl Seen {
    /// Before the first look. No link is known then, so the time
    /// without one counts from where the bound does, however long the
    /// files took to read.
    fn unlooked() -> Self {
        Self {
            last: (Duration::ZERO, Some(false)),
            unlinked: Duration::ZERO,
            linked: None,
            silent: None,
        }
    }

    /// Takes a look's `answer`, made `waited` into the wait. One this
    /// machine's node couldn't answer neither ends a link standing, as a
    /// busy node fails one now and then, nor shows one, nor counts as
    /// time with or without one; nor does it forget the time counted
    /// before it, or a node failing a look every few seconds would have
    /// no machine ever said as out of reach.
    fn look(&mut self, answer: Option<bool>, waited: Duration) {
        let (at, last) = self.last;
        let more = if last == answer {
            waited.saturating_sub(at)
        } else {
            Duration::ZERO
        };
        match answer {
            Some(true) => {
                self.unlinked = Duration::ZERO;
                self.linked = Some(self.linked.map_or(Duration::ZERO, |stood| stood + more));
            }
            Some(false) => {
                self.linked = None;
                self.unlinked += more;
            }
            None => {}
        }
        self.silent = match answer {
            Some(_) => None,
            None => Some(self.silent.map_or(Duration::ZERO, |silent| silent + more)),
        };
        self.last = (waited, answer);
    }

    /// What is said of `machine`'s node where it didn't answer the last
    /// look of a wait on `to`.
    fn silence(&self, machine: &str, to: &str) -> Option<String> {
        let silent = self.silent?;
        let long = match silent.as_secs() {
            0 => "didn't answer the last look".to_owned(),
            secs => format!("hasn't answered in {secs} s"),
        };
        Some(format!(
            "{machine}'s node {long}, so whether a link reaches {to} isn't known"
        ))
    }

    /// Why `quest` can't reach `to` from `machine` as things stand in
    /// a wait of `within`, if it can't: this machine's
    /// node silent for [`HOLDS_SAID_WITHIN`], or no link for
    /// [`SAYS_WITHIN`], each to the wait's own bound where that is
    /// shorter.
    fn unreached(
        &self,
        (machine, to): (&str, &str),
        quest: &str,
        within: Duration,
    ) -> Option<(Reason, String)> {
        let silent = self.silent.unwrap_or_default();
        if let Some(why) = self.silence(machine, to)
            && silent >= HOLDS_SAID_WITHIN.min(within)
        {
            return Some((Reason::NoNode, why));
        }
        // Said only at a look the node answered, as time without a link
        // is only counted at one.
        let unlinked = self.last.1 == Some(false) && self.unlinked >= SAYS_WITHIN.min(within);
        unlinked.then(|| {
            let why = format!("no link reaches {to} from {machine}, so {quest} can't reach it");
            (Reason::NoLink, why)
        })
    }
}

/// `lacks`, the files of `quest` that `to`, a worker, lacks, without
/// those it is not sent as ones of a carry that neither goes to it
/// nor started on it ([`spent_for_worker`]), judged by the
/// quest's ledger
/// as it stands, as the link judges them. Those it lacks are neither
/// waited for nor counted, nor named as withheld, which says a
/// file's size; one it holds is counted as any it holds.
fn unspent(places: &Places, quest: &str, to: &str, lacks: Vec<String>) -> io::Result<Vec<String>> {
    // Looked at, not held: this changes nothing, and a wait looks
    // four times a second.
    let ledger = places.ledgers().look(quest)?;
    let shared = places.quest(quest, &ledger);
    let mut carries = Carries::default();
    let spent = |key: &String| spent_for_worker(&shared, &ledger, key, to, &mut carries);
    let mut spent = spent;
    Ok(lacks.into_iter().filter(|key| !spent(key)).collect())
}

/// Why `quest` no longer crosses from `machine`, where it is shared no
/// longer: it ended, or its sharing was stopped.
fn unshared(places: &Places, quest: &str, machine: &str) -> Option<(Reason, String)> {
    if places.ledgers().shares(quest) {
        return None;
    }
    Some(if places.ended(quest) {
        let why = format!("{quest} ended, and {machine} shares it no longer");
        (Reason::Ended, why)
    } else {
        let why = format!("{machine} stopped sharing {quest}, so nothing more of it crosses");
        (Reason::Stopped, why)
    })
}

/// The files a wait counts, by what the link sends the machine waited
/// for: the quest's own or the READMEs above it as well ([`awaited`]),
/// and each with or without what a worker is never sent: the scratch
/// files past its size, which `large` names, and, of a quest given to it
/// only to read, its scratch and its large attachments
/// ([`home_from_a_reader`]), but those attachments where it was given
/// them whole ([`home_from`]).
struct Counted {
    whole: BTreeMap<String, State>,
    own: BTreeMap<String, State>,
    whole_sent: BTreeMap<String, State>,
    own_sent: BTreeMap<String, State>,
    /// What a worker is never sent for its size, the largest first.
    large: Vec<String>,
    /// The size each of `large` is past that keeps it from a worker.
    past: BTreeMap<String, u64>,
}

impl Counted {
    /// What a wait for `quest`, shared from `machine`, to reach `to`
    /// may count, `large` being what `to` is never sent if a worker.
    fn of(places: &Places, quest: &str, (machine, to): (&str, &str)) -> io::Result<Self> {
        let whole = awaited(places, quest, (machine, to))?;
        let (own, large) = here(places, quest, machine, Some(to))?;
        let home = home_from(places, quest, to, &own)?;
        // Left home for what it is, whatever its size, so not named as
        // withheld for its size.
        let large = large.into_iter().filter(|large| !home.contains(&large.key));
        let mut large: Vec<Large> = large.collect();
        large.sort_by_key(|large| std::cmp::Reverse(large.len));
        let past = large.iter().map(|large| (large.key.clone(), large.past));
        let past = past.collect();
        let large: Vec<String> = large.into_iter().map(|large| large.key).collect();
        let small = |files: &BTreeMap<String, State>| {
            let mut sent = files.clone();
            sent.retain(|key, _| !(large.contains(key) || home.contains(key)));
            sent
        };
        Ok(Self {
            whole_sent: small(&whole),
            own_sent: small(&own),
            whole,
            own,
            large,
            past,
        })
    }

    /// The files counted for a machine that is a `worker` or not, served
    /// the quests `above` or not.
    fn by(&self, worker: bool, above: bool) -> &BTreeMap<String, State> {
        match (worker, above) {
            (true, true) => &self.whole_sent,
            (true, false) => &self.own_sent,
            (false, true) => &self.whole,
            (false, false) => &self.own,
        }
    }

    /// Whether a worker is counted fewer files than another machine, so
    /// a wait need ask whether the machine waited for is one only then.
    fn fewer_for_a_worker(&self) -> bool {
        self.own_sent.len() != self.own.len()
    }
}

/// The keys of `own`, quest `quest`'s files here, that `to`, were it a
/// worker, has no use for, having been given the quest only to read
/// ([`home_from_a_reader`]): none where it was given it to write, and
/// no attachment where it was given those whole.
fn home_from(
    places: &Places,
    quest: &str,
    to: &str,
    own: &BTreeMap<String, State>,
) -> io::Result<Vec<String>> {
    if places.given_to_write(to, quest) {
        return Ok(Vec::new());
    }
    let ledger = places.ledgers().hold(quest)?.ledger;
    let shared = places.quest(quest, &ledger);
    let attached = places.given_attachments(to, quest);
    let home = |key: &&String| {
        home_from_a_reader(&shared, &ledger, key) && !(attached && is_attachment(key))
    };
    Ok(own.keys().filter(home).cloned().collect())
}

/// The first of the large files `counted` left out that a wait for a
/// worker names as withheld, the largest first, with how many there
/// are and the least size that kept one: those it doesn't hold, by
/// what it said it holds, `theirs`, as one it sent here itself is
/// held there already. None is named for another machine.
fn withheld(
    worker: bool,
    counted: &Counted,
    theirs: Option<&BTreeMap<String, State>>,
) -> (Vec<String>, Option<usize>, Option<u64>) {
    if !worker {
        return (Vec::new(), None, None);
    }
    let large = counted.large.iter();
    let large = large.filter_map(|key| Some((key.clone(), counted.own.get(key)?.clone())));
    let lacks = lacking(&large.collect(), theirs.unwrap_or(&BTreeMap::new()));
    let named = counted.large.iter().filter(|key| lacks.contains(key));
    let named = named.take(MOST_NAMED).cloned().collect();
    let past = lacks.iter().filter_map(|key| counted.past.get(key)).min();
    let in_all = Some(lacks.len()).filter(|lacks| *lacks > 0);
    (named, in_all, past.copied())
}

/// [`Watching`] through this machine's node: a link reaches a machine the
/// node holds as ready.
pub struct Node {
    socket: PathBuf,
    begun: Instant,
    /// Whether the node last said the quests above are withheld from
    /// the machine waited on, if it has said.
    withheld: Option<bool>,
    /// Whether the node last said the machine waited on is a worker,
    /// if it has said.
    worker: Option<bool>,
    /// The networks the node guards, by its answer to one ask, put to
    /// it at the first look that judges a machine and kept from then.
    guarded: Option<Guarded>,
}

impl Node {
    /// Watching through the node at `socket`, from now.
    #[must_use]
    pub fn new(socket: PathBuf) -> Self {
        Self {
            socket,
            begun: Instant::now(),
            withheld: None,
            worker: None,
            guarded: None,
        }
    }
}

/// How long a wait lets pass between looks.
const LOOK_EVERY: Duration = Duration::from_millis(250);

/// How long a look waits on this machine's node to answer it. A node
/// that takes the look and says nothing would otherwise hold the wait
/// past every bound; one this slow is as good as silent to a wait.
const ANSWERS_WITHIN: Duration = Duration::from_secs(2);

impl Node {
    /// The machines this machine's node knows, as it answers within
    /// [`ANSWERS_WITHIN`], or why it didn't.
    fn machines(&self) -> io::Result<Reply> {
        Client::connect_within(&self.socket, ANSWERS_WITHIN)
            .and_then(|mut client| client.ask(&Request::Machines))
    }
}

impl Watching for Node {
    fn linked(&mut self, machine: &str) -> Option<bool> {
        let answer = self.machines();
        match answer {
            Ok(Ok(Response::Machines(machines))) => Some(
                machines
                    .iter()
                    .skip(1)
                    .any(|one| one.name == machine && one.state == Readiness::Ready),
            ),
            _ => None,
        }
    }

    fn withholds_above(&mut self, machine: &str) -> bool {
        // A node that doesn't answer says nothing of it, so what it last
        // said stands, and until it has said anything nothing is
        // withheld: a wait then counts the quests above, and never says
        // a machine holds a quest for want of an answer.
        let Ok(Ok(Response::Machines(machines))) = self.machines() else {
            return self.withheld.unwrap_or(false);
        };
        let guarded = self.guarded.get_or_insert_with(|| {
            Guarded::read_by(|request| {
                let mut node = Client::connect_within(&self.socket, ANSWERS_WITHIN).ok()?;
                node.ask(request).ok()?.ok()
            })
        });
        // Unknown, or given a worker's standing by its reach, is withheld.
        let withheld = !machines.iter().skip(1).any(|one| {
            one.name == machine
                && (one.declared.as_ref()).is_some_and(|said| !said.given_as_worker(guarded))
        });
        self.withheld = Some(withheld);
        withheld
    }

    fn worker(&mut self, machine: &str) -> bool {
        // A node that doesn't answer says nothing of it, so what it last
        // said stands, as of what is withheld; until it has said
        // anything the machine counts as no worker, so a wait counts
        // every file and never says one held for want of an answer.
        let Ok(Ok(Response::Machines(machines))) = self.machines() else {
            return self.worker.unwrap_or(false);
        };
        // As the link holds it, which is what its sharing goes by.
        let worker = machines
            .iter()
            .skip(1)
            .any(|one| one.name == machine && one.worker);
        self.worker = Some(worker);
        worker
    }

    fn waited(&self) -> Duration {
        self.begun.elapsed()
    }

    fn pause(&mut self) {
        thread::sleep(LOOK_EVERY);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    mod cut_there;

    const QUEST: &str = "QEST-20261115-5XF89V";

    fn places(dir: &std::path::Path) -> Places {
        Places {
            quests: dir.join("quests"),
            scratch: dir.join("scratch"),
            home: dir.join("home"),
            state: dir.join("state"),
        }
    }

    fn put(at: PathBuf, text: &str) {
        fs::create_dir_all(at.parent().expect("a file has a folder")).expect("made");
        fs::write(at, text).expect("written");
    }

    /// Kestrel, sharing a quest with a README and a handover file.
    fn kestrel(dir: &std::path::Path) -> Places {
        let places = places(dir);
        put(places.record(QUEST).join("README.md"), "# Shared\n");
        put(
            places
                .scratch
                .join(QUEST)
                .join("handover/kestrel/one.done.json"),
            "{}\n",
        );
        places.offer(QUEST, &[]).expect("shared");
        places
    }

    fn says_skiff_holds(places: &Places, files: BTreeMap<String, State>) {
        skiff_holds_of(places, QUEST, files);
    }

    fn skiff_holds_of(places: &Places, quest: &str, files: BTreeMap<String, State>) {
        let mut held = places.ledgers().hold(quest).expect("held");
        held.ledger.theirs.insert("skiff".to_owned(), files);
        held.keep().expect("kept");
    }

    #[test]
    fn a_quest_whose_record_waits_holds_its_scratch_here_and_none_of_its_record() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        put(
            places.record(QUEST).join("plans/PLAN-20261026-IZH11J.md"),
            "mine\n",
        );
        {
            // Shared from another machine, whose copy hasn't come.
            let mut held = places.ledgers().hold(QUEST).expect("held");
            held.ledger.aside = true;
            held.keep().expect("kept");
        }
        assert_eq!(
            holds_here(&places, QUEST, "kestrel")
                .expect("read")
                .keys()
                .collect::<Vec<_>>(),
            ["scratch/handover/kestrel/one.done.json"],
            "its scratch, and nothing of the record waiting to move aside"
        );
    }

    #[test]
    fn a_wait_counts_the_readmes_of_the_quests_above() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = places(dir.path());
        let parent = "QEST-20261013-4UHC5Q";
        put(
            places.record(parent).join("README.md"),
            "---\nparent: null\n---\n# Parent\n",
        );
        put(places.record(parent).join("JOURNEY.md"), "# Journey\n");
        put(
            places.record(QUEST).join("README.md"),
            &format!("---\nparent: {parent}\n---\n# Child\n"),
        );
        places.offer(QUEST, &[]).expect("shared");
        let above = format!("{parent}/record/README.md");
        assert_eq!(
            awaited(&places, QUEST, ("kestrel", "skiff"))
                .expect("read")
                .keys()
                .collect::<Vec<_>>(),
            [&above, "record/README.md"],
            "the quest's files and its parent's README"
        );

        says_skiff_holds(
            &places,
            holds_here(&places, QUEST, "kestrel").expect("read"),
        );
        let within = Duration::from_secs(3);
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            within,
            &mut clock(true),
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::Behind), "{reached:?}");
        assert_eq!(reached.lacking, std::slice::from_ref(&above));
        assert_eq!((reached.files, reached.holding), (2, 1));

        skiff_holds_of(
            &places,
            parent,
            holds_here(&places, parent, "kestrel").expect("read"),
        );
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            within,
            &mut clock(true),
        )
        .expect("waited");
        assert!(
            reached.held,
            "held once its parent's README is: {reached:?}"
        );
    }

    #[test]
    fn a_worker_holds_a_quest_without_the_readmes_above_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = places(dir.path());
        let parent = "QEST-20261013-4UHC5Q";
        // The parent's README is here, so a peer would be waited on for it.
        put(
            places.record(parent).join("README.md"),
            "---\nparent: null\n---\n# Parent\n",
        );
        put(
            places.record(QUEST).join("README.md"),
            &format!("---\nparent: {parent}\n---\n# Child\n"),
        );
        places.offer(QUEST, &[]).expect("shared");
        says_skiff_holds(
            &places,
            holds_here(&places, QUEST, "kestrel").expect("read"),
        );

        let mut worker = Clock {
            worker: true,
            ..clock(true)
        };
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(3),
            &mut worker,
        )
        .expect("waited");
        assert!(
            reached.held,
            "a worker, never served its parent's README, holds the quest: {reached:?}"
        );
        assert_eq!(
            (reached.files, reached.holding),
            (1, 1),
            "only the quest's own file is counted"
        );
    }

    // A session is served the README of each quest kept above its own as
    // it was given it, so a wait counts those, and none a README
    // written since names.
    #[test]
    fn a_wait_for_a_session_counts_the_readmes_kept_above_as_it_was_given() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = places(dir.path());
        let (parent, other) = ("QEST-20261013-4UHC5Q", "QEST-20261026-IZH11J");
        let top = "---\nparent: null\n---\n# Above\n";
        put(places.record(parent).join("README.md"), top);
        put(places.record(other).join("README.md"), top);
        put(
            places.record(QUEST).join("README.md"),
            &format!("---\nparent: {parent}\n---\n# Child\n"),
        );
        places.offer(QUEST, &[]).expect("shared");
        places.give_a_session("skiff", QUEST).expect("a seat given");
        put(
            places.record(QUEST).join("README.md"),
            &format!("---\nparent: {other}\n---\n# Child\n"),
        );
        says_skiff_holds(
            &places,
            holds_here(&places, QUEST, "kestrel").expect("read"),
        );
        let waits = |places: &Places| {
            let mut worker = Clock {
                worker: true,
                ..clock(true)
            };
            let within = Duration::from_secs(3);
            reach(places, QUEST, ("kestrel", "skiff"), within, &mut worker).expect("waited")
        };
        let reached = waits(&places);
        assert_eq!(
            reached.lacking,
            [format!("{parent}/record/README.md")],
            "the README kept above is waited for, and no other: {reached:?}"
        );

        skiff_holds_of(
            &places,
            parent,
            holds_here(&places, parent, "kestrel").expect("read"),
        );
        let reached = waits(&places);
        assert!(reached.held, "held once that README is: {reached:?}");
    }

    /// An end this machine's node holds as no worker, having heard
    /// nothing it declares of itself: withheld the quests above, and
    /// served none kept at a gift.
    struct Undeclared<W: Watching>(W);

    impl<W: Watching> Watching for Undeclared<W> {
        fn linked(&mut self, machine: &str) -> Option<bool> {
            self.0.linked(machine)
        }

        fn withholds_above(&mut self, _machine: &str) -> bool {
            true
        }

        fn worker(&mut self, _machine: &str) -> bool {
            false
        }

        fn waited(&self) -> Duration {
            self.0.waited()
        }

        fn pause(&mut self) {
            self.0.pause();
        }
    }

    // The link serves a kept quest only while this machine shares
    // it, so a wait counts the README of none it shares no longer.
    #[test]
    fn a_wait_for_a_session_counts_no_readme_of_a_quest_above_shared_here_no_longer() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = places(dir.path());
        let parent = "QEST-20261013-4UHC5Q";
        put(
            places.record(parent).join("README.md"),
            "---\nparent: null\n---\n# Above\n",
        );
        put(
            places.record(QUEST).join("README.md"),
            &format!("---\nparent: {parent}\n---\n# Child\n"),
        );
        places.offer(QUEST, &[]).expect("shared");
        places.give_a_session("skiff", QUEST).expect("a seat given");
        places.ledgers().stop(parent).expect("shared no longer");
        says_skiff_holds(
            &places,
            holds_here(&places, QUEST, "kestrel").expect("read"),
        );
        let mut worker = Clock {
            worker: true,
            ..clock(true)
        };
        let within = Duration::from_secs(3);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), within, &mut worker).expect("waited");
        assert!(
            reached.held,
            "held by the quest's own files, the README above served no longer: {reached:?}"
        );
    }

    // The link serves the READMEs kept at a gift to a worker alone, so
    // a wait for an end it holds as none counts none of them.
    #[test]
    fn a_wait_for_a_session_no_link_holds_as_a_worker_counts_no_readme_above() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = places(dir.path());
        let parent = "QEST-20261013-4UHC5Q";
        put(
            places.record(parent).join("README.md"),
            "---\nparent: null\n---\n# Above\n",
        );
        put(
            places.record(QUEST).join("README.md"),
            &format!("---\nparent: {parent}\n---\n# Child\n"),
        );
        places.offer(QUEST, &[]).expect("shared");
        places.give_a_session("skiff", QUEST).expect("a seat given");
        says_skiff_holds(
            &places,
            holds_here(&places, QUEST, "kestrel").expect("read"),
        );
        let mut undeclared = Undeclared(clock(true));
        let within = Duration::from_secs(3);
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            within,
            &mut undeclared,
        )
        .expect("waited");
        assert!(
            reached.held,
            "held by the quest's own files, no README above waited for: {reached:?}"
        );
    }

    /// A clock that moves on `step` at each pause, with a link to skiff
    /// or not, to a worker or not, doing `between` at each pause, while
    /// the link drops for the times in `down`.
    struct Clock<F: FnMut(Duration)> {
        at: Duration,
        step: Duration,
        linked: bool,
        down: std::ops::Range<Duration>,
        /// When this machine's own node fails to answer a look.
        unasked: std::ops::Range<Duration>,
        worker: bool,
        between: F,
    }

    impl<F: FnMut(Duration)> Watching for Clock<F> {
        fn linked(&mut self, machine: &str) -> Option<bool> {
            (!self.unasked.contains(&self.at))
                .then(|| self.linked && !self.down.contains(&self.at) && machine == "skiff")
        }

        fn withholds_above(&mut self, _machine: &str) -> bool {
            self.worker
        }

        fn worker(&mut self, _machine: &str) -> bool {
            self.worker
        }

        fn waited(&self) -> Duration {
            self.at
        }

        fn pause(&mut self) {
            self.at += self.step;
            (self.between)(self.at);
        }
    }

    fn clock(linked: bool) -> Clock<impl FnMut(Duration)> {
        Clock {
            at: Duration::ZERO,
            step: Duration::from_secs(1),
            linked,
            down: Duration::ZERO..Duration::ZERO,
            unasked: Duration::ZERO..Duration::ZERO,
            worker: false,
            between: |_| {},
        }
    }

    // The owner session's ruling of 10 December 2026 (a06137f0): a file
    // of over 256 KiB straight under a folder of the handover that
    // no done file names stays home from a worker, and what stays is
    // said where the cell that waits reads it. The wait counts
    // none such, names each as left out, the largest first, with
    // how many there are and the size they are past; a small one
    // beside them is waited for as any.
    #[test]
    fn a_wait_for_a_worker_names_a_handed_file_past_256_kib_that_no_done_file_names() {
        const TAR: &str = "scratch/handover/run/src.tar";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let run = places.scratch.join(QUEST).join("handover/run");
        put(run.join("BRIEF.md"), "small\n");
        places
            .give_to_write("skiff", QUEST)
            .expect("given to write");
        says_skiff_holds(
            &places,
            holds_here(&places, QUEST, "kestrel").expect("read"),
        );
        for (name, len) in [("src.tar", (256 << 10) + 1), ("zed.tar", 1 << 20)] {
            let tar = fs::File::create(run.join(name)).expect("made");
            tar.set_len(len).expect("sized");
        }
        let waited = || {
            let mut to_worker = clock(true);
            to_worker.worker = true;
            let wait = Duration::from_secs(10);
            reach(&places, QUEST, ("kestrel", "skiff"), wait, &mut to_worker).expect("waited")
        };
        let reached = waited();
        assert!(reached.held, "held without it: {reached:?}");
        let line = serde_json::to_value(&reached).expect("a line");
        assert_eq!(
            (&line["withheld"], &line["withheld_in_all"]),
            (
                &serde_json::json!(["scratch/handover/run/zed.tar", TAR]),
                &serde_json::json!(2)
            ),
            "the files left out are named, the largest first, and counted: {line}"
        );
        assert_eq!(
            line["larger_than"],
            serde_json::json!(256 << 10),
            "with the size it is past: {line}"
        );

        put(run.join("later.md"), "later\n");
        let reached = waited();
        assert_eq!(
            (reached.reason, &*reached.lacking),
            (
                Some(Reason::Behind),
                &["scratch/handover/run/later.md".to_owned()][..]
            ),
            "a small one no done file names is waited for as any: {reached:?}"
        );
    }

    #[test]
    fn a_handover_is_shared_unnamed() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        assert!(
            places
                .ledgers()
                .hold(QUEST)
                .expect("held")
                .ledger
                .scratch
                .contains("handover"),
            "the scratch's handover is shared with no flag"
        );
        let bare = tempfile::tempdir().expect("a temporary folder");
        let without = self::places(bare.path());
        put(without.record(QUEST).join("README.md"), "# Bare\n");
        without
            .offer(QUEST, &[])
            .expect("a quest with no handover shares");
    }

    #[test]
    fn a_quest_has_reached_a_machine_holding_each_file_at_this_ends_version_or_newer() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let here = holds_here(&places, QUEST, "kestrel").expect("read");
        assert_eq!(
            here.keys().collect::<Vec<_>>(),
            ["record/README.md", "scratch/handover/kestrel/one.done.json"],
            "the record and the named scratch"
        );
        let readme = here["record/README.md"].clone();
        let newer = State {
            hash: Some("changed there".to_owned()),
            version: readme.version.changed_on("skiff"),
        };
        let apart = State {
            hash: Some("written apart".to_owned()),
            version: super::super::version::Version::default().changed_on("skiff"),
        };
        let there = BTreeMap::from([("record/README.md".to_owned(), newer)]);
        assert_eq!(
            lacking(&here, &there),
            ["scratch/handover/kestrel/one.done.json"],
            "a newer version holds what this end has; a file not there doesn't"
        );
        let there = BTreeMap::from([("record/README.md".to_owned(), apart)]);
        assert_eq!(
            lacking(&here, &there),
            ["record/README.md", "scratch/handover/kestrel/one.done.json"],
            "one written apart doesn't"
        );

        says_skiff_holds(&places, here);
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            WITHIN,
            &mut clock(true),
        )
        .expect("waited");
        assert_eq!(
            reached,
            Reached {
                quest: QUEST.to_owned(),
                machine: "skiff".to_owned(),
                held: true,
                files: 2,
                holding: 2,
                scratch: vec!["handover".to_owned()],
                waited: 0.0,
                lacking: Vec::new(),
                reason: None,
                why: None,
                withheld: Vec::new(),
                withheld_in_all: None,
                larger_than: None,
            }
        );
    }

    #[test]
    fn a_wait_writes_nothing_and_counts_a_change_at_its_next_version() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let ledger = places.ledgers().hold(QUEST).expect("held").ledger;
        let here = holds_here(&places, QUEST, "kestrel").expect("read");
        assert_eq!(
            places.ledgers().hold(QUEST).expect("held").ledger,
            ledger,
            "the link's look still finds each change, to say it"
        );
        assert_eq!(
            here["record/README.md"].version,
            super::super::version::Version::default().changed_on("kestrel"),
            "a file the look hasn't seen counts as it will"
        );

        // KP0L6A's row on the mend that lets a link's look pass over
        // what it may not read, and a mutant of it that stood: whoever
        // tells what reached a machine must have looked at all of the
        // quest. By hand: with a wait passing over a path as a look
        // does, or failing only at some, this leg fails.
        let own = places.record(QUEST).join("attachments/own.txt");
        put(own.clone(), "its own\n");
        let Some(_shut) = super::super::tree::shut::Shut::at(&own) else {
            return;
        };
        let refused = holds_here(&places, QUEST, "kestrel").expect_err("a path is kept from it");
        assert!(
            refused.kind() == io::ErrorKind::PermissionDenied
                && refused.to_string().contains(&own.display().to_string()),
            "a wait fails naming the path it may not read, and counts nothing: {refused}"
        );
    }

    #[test]
    fn a_machine_catching_up_during_the_wait_holds_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let here = holds_here(&places, QUEST, "kestrel").expect("read");
        says_skiff_holds(&places, BTreeMap::new());
        let mut watching = Clock {
            at: Duration::ZERO,
            step: Duration::from_secs(1),
            linked: true,
            down: Duration::ZERO..Duration::ZERO,
            unasked: Duration::ZERO..Duration::ZERO,
            worker: false,
            between: |at: Duration| {
                if at == Duration::from_secs(3) {
                    says_skiff_holds(&places, here.clone());
                }
            },
        };
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert!(reached.held, "held once skiff says so: {reached:?}");
        assert!((reached.waited - 3.0).abs() < f64::EPSILON, "{reached:?}");
    }

    // KP0L6A (2026-11-23): S99IA2's cloud worker held the quest it was
    // given, yet each wait for it said it may run a mycelium too old.
    #[test]
    fn a_worker_saying_it_holds_a_quest_it_was_given_holds_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let here = holds_here(&places, QUEST, "kestrel").expect("read");
        {
            // Let go before the wait holds the ledger itself.
            let mut held = places.ledgers().hold(QUEST).expect("held");
            held.ledger.read.insert("skiff".to_owned(), here);
            held.keep().expect("kept");
        }
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            WITHIN,
            &mut clock(true),
        )
        .expect("waited");
        assert!(reached.held, "held on the worker's word alone: {reached:?}");
    }

    /// A worker still taking the quest in, holding none of its files as
    /// kestrel does, is waited for as behind, not read as a machine that
    /// never took the quest up at the bound.
    #[test]
    fn a_worker_holding_none_yet_is_waited_for_as_behind() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        {
            let mut held = places.ledgers().hold(QUEST).expect("held");
            assert!(
                held.ledger.read_by("skiff", BTreeMap::new()),
                "the worker is heard"
            );
            held.keep().expect("kept");
        }
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(10),
            &mut clock(true),
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::Behind), "{reached:?}");
        assert!((reached.waited - 10.0).abs() < f64::EPSILON, "{reached:?}");
    }

    /// A worker is sent no file that the done files of a folder of
    /// the handover name only of carries that neither go to it nor
    /// started on it, so a wait for it that counted one would read
    /// behind for as long as it was let. It counts none, judged as
    /// the ledger stands at each look of the wait, since a carry may
    /// be made again or start while it runs, and names none as
    /// withheld, which says a size. A machine that is no worker is
    /// sent each, and waited for.
    #[test]
    fn a_wait_for_a_worker_counts_no_file_only_carries_started_elsewhere_name() {
        const DONE: &str = "scratch/handover/kestrel/away.done.json";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        places
            .give_to_write("skiff", QUEST)
            .expect("given to write");
        says_skiff_holds(
            &places,
            holds_here(&places, QUEST, "kestrel").expect("read"),
        );
        let handover = places.scratch.join(QUEST).join("handover/kestrel");
        let says = r#"{"sessionFile":"away.jsonl","trees":[{"bundle":"away.bundle"}]}"#;
        put(handover.join("away.done.json"), says);
        put(handover.join("away.jsonl"), "a log\n");
        put(handover.join("away.bundle"), "a bundle\n");
        // As a link's look enters what it finds.
        let looked = || {
            let mut held = places.ledgers().hold(QUEST).expect("held");
            let quest = places.quest(QUEST, &held.ledger);
            held.ledger.scan(&quest, "kestrel").expect("scanned");
            held.keep().expect("kept");
        };
        looked();
        // The done file's hash, as the mark of its carry names it.
        let done = || {
            let held = places.ledgers().hold(QUEST).expect("held");
            let done = held.ledger.files.get(DONE);
            done.and_then(|entry| entry.hash.clone())
                .expect("the done file's hash")
        };
        // Its carry goes to skiff.
        put(
            handover.join("away.going"),
            &format!("away\nskiff\n{}\n", done()),
        );
        looked();
        let mut to_worker = clock(true);
        to_worker.worker = true;
        let waited = Duration::from_secs(10);
        let reached = reach(&places, QUEST, ("kestrel", "skiff"), waited, &mut to_worker);
        let reached = reached.expect("waited");
        assert_eq!(
            (reached.reason, reached.lacking.len()),
            (Some(Reason::Behind), 3),
            "a carry going to the worker is waited for: {:?}",
            reached.lacking
        );

        // The carry is made again to another machine, and starts there.
        let done = done();
        for mark in ["away.going", "away.started"] {
            put(handover.join(mark), &format!("away\ngull\n{done}\n"));
        }
        looked();
        let mut to_worker = clock(true);
        to_worker.worker = true;
        let reached = reach(&places, QUEST, ("kestrel", "skiff"), waited, &mut to_worker);
        let reached = reached.expect("waited");
        assert!(reached.held, "held without them: {reached:?}");
        assert_eq!(
            (reached.files, reached.holding),
            (2, 2),
            "none of the carry's is counted: {reached:?}"
        );
        let line = serde_json::to_value(&reached).expect("a line");
        assert!(
            line.get("withheld").is_none() && line.get("larger_than").is_none(),
            "and none is named as withheld for its size: {line}"
        );

        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            waited,
            &mut clock(true),
        );
        let reached = reached.expect("waited");
        assert_eq!(
            (reached.reason, reached.lacking.len()),
            (Some(Reason::Behind), 5),
            "a machine of the person's is sent each, both marks among them: {:?}",
            reached.lacking
        );

        // Behind for a file no carry names: the wait's own sentence
        // counts as its fields do, without the carry's.
        put(handover.join("note.md"), "a note\n");
        looked();
        let mut to_worker = clock(true);
        to_worker.worker = true;
        let reached = reach(&places, QUEST, ("kestrel", "skiff"), waited, &mut to_worker);
        let reached = reached.expect("waited");
        assert_eq!(
            (reached.reason, reached.files, reached.holding),
            (Some(Reason::Behind), 3, 2),
            "behind by the note alone: {reached:?}"
        );
        let why = reached.why.unwrap_or_default();
        assert!(
            why.contains("holds 2 of") && why.contains("'s 3 files"),
            "and says so in the same numbers: {why}"
        );
    }

    /// A worker is never sent a large scratch file no carry names, so a
    /// wait for it that counted one would read behind for as long as it
    /// was let: it counts none, and says which it left out and the size
    /// past which it does. One a carry names is sent and counted, and one
    /// the worker holds already isn't named as left out. A machine that
    /// is no worker is sent it, and waited for.
    #[test]
    fn a_wait_for_a_worker_counts_no_large_file_it_is_never_sent() {
        const LARGE: &str = "scratch/handover/kestrel/dump.tar";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let handover = places.scratch.join(QUEST).join("handover/kestrel");
        put(
            handover.join("one.done.json"),
            r#"{"session":"one","trees":[{"bundle":"one.bundle"}]}"#,
        );
        // As the carry that left them gives it, so its handover crosses.
        places
            .give_to_write("skiff", QUEST)
            .expect("given to write");
        for name in ["one.bundle", "held.tar"] {
            let file = fs::File::create(handover.join(name)).expect("made");
            file.set_len((16 << 20) + 1).expect("sized");
        }
        says_skiff_holds(
            &places,
            holds_here(&places, QUEST, "kestrel").expect("read"),
        );
        // The carry goes to skiff, so what it names is skiff's to be sent.
        let done = r#"{"session":"one","trees":[{"bundle":"one.bundle"}]}"#;
        let done = crate::share::tree::content(done.as_bytes()).hash;
        put(handover.join("one.going"), &format!("one\nskiff\n{done}\n"));
        {
            // As a link's look keeps what it finds, the mark among it.
            let mut held = places.ledgers().hold(QUEST).expect("held");
            let quest = places.quest(QUEST, &held.ledger);
            held.ledger.scan(&quest, "kestrel").expect("scanned");
            held.keep().expect("kept");
        }
        // Of a length with nothing written, past the 16 MiB a worker's is.
        fs::File::create(places.scratch.join(QUEST).join("handover/kestrel/dump.tar"))
            .expect("made")
            .set_len((16 << 20) + 1)
            .expect("sized");
        let mut to_worker = clock(true);
        to_worker.worker = true;
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(10),
            &mut to_worker,
        )
        .expect("waited");
        assert!(reached.held, "held without it: {reached:?}");
        assert_eq!(
            (reached.files, reached.holding),
            (3, 3),
            "the carry's bundle is counted: {reached:?}"
        );
        let line = serde_json::to_value(&reached).expect("a line");
        assert_eq!(
            line["withheld"],
            serde_json::json!([LARGE]),
            "only what it lacks is left out: {line}"
        );
        assert_eq!(line["larger_than"], serde_json::json!(16 << 20), "{line}");

        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(10),
            &mut clock(true),
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::Behind), "{reached:?}");
        assert_eq!(
            reached.lacking,
            [LARGE, "scratch/handover/kestrel/one.going"],
            "a machine of the person's is sent it, and the carry's mark"
        );
        let line = serde_json::to_value(&reached).expect("a line");
        assert!(
            line.get("withheld").is_none(),
            "and nothing is left out: {line}"
        );
    }

    /// A worker given a quest only to read needs its README, its journey,
    /// its documents and the briefs they cite, so a wait for it counts
    /// nothing of the quest's handover and no attachment past 256 KiB:
    /// QEST-20261023-Y2YBTS, shared to a worker so a session on a quest
    /// under it could read its README, had the worker's start wait on
    /// 115 MB of a gallery's images (5 December). One given the quest to
    /// write is waited for whole, as a machine of the person's is.
    #[test]
    fn a_wait_for_a_reader_counts_no_handover_and_no_large_attachment() {
        const GALLERY: &str = "record/attachments/gallery.png";
        const BRIEF: &str = "record/attachments/brief.md";
        const CARRY: &str = "scratch/handover/kestrel/one.done.json";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        put(places.record(QUEST).join("JOURNEY.md"), "# Journey\n");
        let attachments = places.record(QUEST).join("attachments");
        fs::create_dir_all(&attachments).expect("made");
        // Each of a length with nothing written: the brief at the bound,
        // the gallery a byte past it.
        let sized = |name: &str, len: u64| {
            let file = fs::File::create(attachments.join(name)).expect("made");
            file.set_len(len).expect("sized");
        };
        sized("brief.md", 256 << 10);
        sized("gallery.png", (256 << 10) + 1);
        places.give("skiff", QUEST).expect("given to read");
        let mut here = holds_here(&places, QUEST, "kestrel").expect("read");
        let bulk = [here.remove(GALLERY), here.remove(CARRY)];
        assert!(bulk.iter().all(Option::is_some), "kestrel holds both");
        let skiff_holds = |files: BTreeMap<String, State>| {
            let mut held = places.ledgers().hold(QUEST).expect("held");
            held.ledger.read.insert("skiff".to_owned(), files);
            held.keep().expect("kept");
        };
        let brief = here.remove(BRIEF).expect("kestrel holds the brief");
        skiff_holds(here.clone());
        let wait = |worker: bool| {
            let mut watching = clock(true);
            watching.worker = worker;
            let within = Duration::from_secs(10);
            reach(&places, QUEST, ("kestrel", "skiff"), within, &mut watching).expect("waited")
        };

        let reached = wait(true);
        assert_eq!(
            (reached.reason, reached.lacking),
            (Some(Reason::Behind), vec![BRIEF.to_owned()]),
            "an attachment at the bound is waited for"
        );
        here.insert(BRIEF.to_owned(), brief);
        skiff_holds(here);
        let reached = wait(true);
        assert!(reached.held, "held with neither: {reached:?}");
        assert_eq!(
            (reached.files, reached.holding),
            (3, 3),
            "the README, the journey and the brief are counted: {reached:?}"
        );
        let line = serde_json::to_value(&reached).expect("a line");
        assert!(
            line.get("larger_than").is_none(),
            "and neither is said withheld for a worker's size: {line}"
        );

        let both = vec![GALLERY.to_owned(), CARRY.to_owned()];
        let reached = wait(false);
        assert_eq!(
            (reached.reason, reached.lacking),
            (Some(Reason::Behind), both.clone()),
            "a machine of the person's is waited for whole"
        );
        places
            .give_to_write("skiff", QUEST)
            .expect("given to write");
        // As a link's look keeps what it finds: the carry's done file
        // first, which no mark places, and then its mark.
        let looked = || {
            let mut held = places.ledgers().hold(QUEST).expect("held");
            let quest = places.quest(QUEST, &held.ledger);
            held.ledger.scan(&quest, "kestrel").expect("scanned");
            held.keep().expect("kept");
        };
        looked();
        let reached = wait(true);
        assert_eq!(
            (reached.reason, reached.lacking),
            (Some(Reason::Behind), vec![GALLERY.to_owned()]),
            "a worker given it to write is waited for no carry that goes nowhere"
        );
        // The carry goes to skiff.
        let done = crate::share::tree::content(b"{}\n").hash;
        let mark = places
            .scratch
            .join(QUEST)
            .join("handover/kestrel/one.going");
        put(mark, &format!("one\nskiff\n{done}\n"));
        looked();
        let reached = wait(true);
        assert_eq!(
            (reached.reason, reached.lacking),
            (Some(Reason::Behind), both),
            "and is waited for one that goes to it"
        );
    }

    #[test]
    fn a_machine_behind_past_the_bound_says_what_it_lacks() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        says_skiff_holds(&places, BTreeMap::new());
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(10),
            &mut clock(true),
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::Behind));
        assert_eq!(
            reached.lacking,
            ["record/README.md", "scratch/handover/kestrel/one.done.json"]
        );
        assert!((reached.waited - 10.0).abs() < f64::EPSILON, "{reached:?}");
        assert_eq!(
            reached.why.as_deref(),
            Some(
                "skiff holds 0 of QEST-20261115-5XF89V's 2 files at kestrel's versions after \
                 10 s; it lacks record/README.md and 1 more"
            )
        );
    }

    #[test]
    fn no_link_is_said_within_seconds_and_a_quest_not_taken_up_within_half_a_minute() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            WITHIN,
            &mut clock(false),
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::NoLink), "{reached:?}");
        assert!(reached.waited <= SAYS_WITHIN.as_secs_f64(), "{reached:?}");
        assert_eq!(
            reached.why.as_deref(),
            Some("no link reaches skiff from kestrel, so QEST-20261115-5XF89V can't reach it")
        );

        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            WITHIN,
            &mut clock(true),
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::NotShared), "{reached:?}");
        assert!(
            (reached.waited - HOLDS_SAID_WITHIN.as_secs_f64()).abs() < f64::EPSILON,
            "a linked node is given its half minute to say, and no more: {reached:?}"
        );
        assert_eq!(
            reached.why.as_deref(),
            Some(
                "skiff's node hasn't said it holds QEST-20261115-5XF89V within 30 s of its \
                 link: it may be too old to share one, or too busy to say yet"
            )
        );
    }

    // 2FPL2P and PUR3W9 cf621dee, Fri 4 Dec: three sessions on a new
    // worker read "not-shared within 30 s" while its node was only slow to
    // say, whatever `--within` their waits were told. A wait told longer
    // than the usual gives a linked node the whole of it.
    #[test]
    fn a_wait_told_longer_than_the_usual_gives_a_linked_node_the_whole_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let within = WITHIN + Duration::from_secs(180);
        let here = holds_here(&places, QUEST, "kestrel").expect("read");
        let mut watching = Clock {
            at: Duration::ZERO,
            step: Duration::from_secs(1),
            linked: true,
            down: Duration::ZERO..Duration::ZERO,
            unasked: Duration::ZERO..Duration::ZERO,
            worker: false,
            // Skiff's node says it holds the quest four minutes in.
            between: |at: Duration| {
                if at == Duration::from_secs(240) {
                    says_skiff_holds(&places, here.clone());
                }
            },
        };
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), within, &mut watching).expect("waited");
        assert!(
            reached.held,
            "a node slow to say is waited on past its half minute: {reached:?}"
        );
        assert!((reached.waited - 240.0).abs() < f64::EPSILON, "{reached:?}");

        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            within,
            &mut clock(true),
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::NotShared), "{reached:?}");
        assert_eq!(
            reached.why.as_deref(),
            Some(
                "skiff's node hasn't said it holds QEST-20261115-5XF89V in the 300 s waited, \
                 its link standing 300 s of it: it may be too old to share one, too busy to \
                 say yet, or not yet reached"
            ),
            "one that never says is said so at the bound, and no sooner"
        );

        // Our round on it (F3, F6, F19): the step sits just past the
        // usual wait, which keeps its half minute, told or not.
        for (within, said_at) in [(WITHIN + Duration::from_secs(1), 121.0), (WITHIN, 30.0)] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let places = kestrel(dir.path());
            let reached = reach(
                &places,
                QUEST,
                ("kestrel", "skiff"),
                within,
                &mut clock(true),
            )
            .expect("waited");
            assert_eq!(reached.reason, Some(Reason::NotShared), "{reached:?}");
            assert!(
                (reached.waited - said_at).abs() < f64::EPSILON,
                "a wait of {within:?} says so at {said_at} s: {reached:?}"
            );
        }
    }

    #[test]
    fn a_wait_shorter_than_half_a_minute_still_says_a_quest_not_taken_up() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = clock(true);
        // The link first stands a second in, so the bound is reached
        // before the link has stood the whole of it.
        watching.down = Duration::ZERO..Duration::from_secs(1);
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(10),
            &mut watching,
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::NotShared), "{reached:?}");
        assert!((reached.waited - 10.0).abs() < f64::EPSILON, "{reached:?}");
        assert_eq!(
            reached.why.as_deref(),
            Some(
                "skiff's node hasn't said it holds QEST-20261115-5XF89V in the 10 s waited, \
                 its link standing 9 s of it: it may be too old to share one, too busy to say \
                 yet, or not yet reached"
            )
        );
    }

    #[test]
    fn a_link_down_at_the_bound_still_says_a_quest_not_taken_up() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = clock(true);
        // Down for the bound's last two seconds, too few to say no link.
        watching.down = Duration::from_secs(8)..Duration::from_secs(12);
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(10),
            &mut watching,
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::NotShared), "{reached:?}");
        assert!((reached.waited - 10.0).abs() < f64::EPSILON, "{reached:?}");
        assert_eq!(
            reached.why.as_deref(),
            Some(
                "skiff's node hasn't said it holds QEST-20261115-5XF89V in the 10 s waited, \
                 its link down at the end: it may be too old to share one, too busy to say \
                 yet, or not yet reached"
            )
        );
    }

    #[test]
    fn a_slow_node_answering_inside_half_a_minute_holds_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let here = holds_here(&places, QUEST, "kestrel").expect("read");
        let mut watching = Clock {
            at: Duration::ZERO,
            step: Duration::from_secs(1),
            linked: true,
            down: Duration::ZERO..Duration::ZERO,
            unasked: Duration::ZERO..Duration::ZERO,
            worker: false,
            between: |at: Duration| {
                if at == Duration::from_secs(20) {
                    says_skiff_holds(&places, here.clone());
                }
            },
        };
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert!(
            reached.held,
            "a node slow past five seconds holds it: {reached:?}"
        );
        assert!((reached.waited - 20.0).abs() < f64::EPSILON, "{reached:?}");
    }

    #[test]
    fn a_link_that_drops_and_comes_back_is_given_its_half_minute_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = clock(true);
        watching.down = Duration::from_secs(20)..Duration::from_secs(22);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert_eq!(reached.reason, Some(Reason::NotShared), "{reached:?}");
        assert!(
            (reached.waited - 52.0).abs() < f64::EPSILON,
            "half a minute from the link standing now, at 22 s: {reached:?}"
        );
    }

    #[test]
    fn a_short_wait_with_its_link_up_throughout_ends_at_its_bound() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(10),
            &mut clock(true),
        )
        .expect("waited");
        assert_eq!(
            reached.why.as_deref(),
            Some(
                "skiff's node hasn't said it holds QEST-20261115-5XF89V in the 10 s waited, \
                 its link standing 10 s of it: it may be too old to share one, too busy to \
                 say yet, or not yet reached"
            ),
            "a bound under half a minute never claims the link stood half a minute"
        );
    }

    #[test]
    fn a_link_down_long_enough_before_the_bound_says_no_link() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = clock(true);
        watching.down = Duration::from_secs(3)..Duration::from_secs(60);
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(10),
            &mut watching,
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::NoLink), "{reached:?}");
        assert!(
            (reached.waited - 8.0).abs() < f64::EPSILON,
            "five seconds from the drop: {reached:?}"
        );
    }

    #[test]
    fn a_machine_no_link_reached_says_no_link_however_late_its_first_look() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        // Reading the files took past the bound, so the first look is
        // also the last.
        let mut watching = Clock {
            at: Duration::from_secs(2),
            ..clock(false)
        };
        let reached = reach(
            &places,
            QUEST,
            ("kestrel", "skiff"),
            Duration::from_secs(1),
            &mut watching,
        )
        .expect("waited");
        assert_eq!(reached.reason, Some(Reason::NoLink), "{reached:?}");
    }

    #[test]
    fn a_look_this_node_fails_to_answer_keeps_the_link_standing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = clock(true);
        watching.unasked = Duration::from_secs(20)..Duration::from_secs(22);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert_eq!(reached.reason, Some(Reason::NotShared), "{reached:?}");
        assert!(
            (reached.waited - 33.0).abs() < f64::EPSILON,
            "two failed looks neither end the link nor restart its half minute, and the \
             three seconds round them count for nothing of it: {reached:?}"
        );
    }

    /// A clock with a link to skiff, doing `between` at each pause.
    fn doing<F: FnMut(Duration)>(between: F) -> Clock<F> {
        Clock {
            at: Duration::ZERO,
            step: Duration::from_secs(1),
            linked: true,
            down: Duration::ZERO..Duration::ZERO,
            unasked: Duration::ZERO..Duration::ZERO,
            worker: false,
            between,
        }
    }

    /// The reason `reached` isn't held, as its JSON line words it.
    fn reason_said(reached: &Reached) -> String {
        let line = serde_json::to_value(reached).expect("a JSON line");
        line["reason"].as_str().unwrap_or_default().to_owned()
    }

    // PUR3W9 (2026-12-04): waits begun as the home node started again
    // were told `no-link` five seconds in, with every link about to
    // stand. A look this machine's own node can't answer says nothing of
    // any link, so it never counts toward `no-link`; a node silent for
    // half a minute is said as that.
    #[test]
    fn a_node_that_never_answers_is_said_as_that_and_never_as_no_link() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = clock(true);
        watching.unasked = Duration::ZERO..Duration::from_secs(600);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert_eq!(reason_said(&reached), "no-node", "{reached:?}");
        assert!(
            (reached.waited - HOLDS_SAID_WITHIN.as_secs_f64()).abs() < f64::EPSILON,
            "half a minute of silence, not the five seconds of no link: {reached:?}"
        );
        assert!(
            reached
                .why
                .as_deref()
                .is_some_and(|why| why.contains("kestrel's node")),
            "it names the node that didn't answer: {reached:?}"
        );
    }

    #[test]
    fn a_node_slow_to_answer_at_first_is_waited_for() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let here = holds_here(&places, QUEST, "kestrel").expect("read");
        let mut watching = doing(|at: Duration| {
            if at == Duration::from_secs(12) {
                says_skiff_holds(&places, here.clone());
            }
        });
        watching.unasked = Duration::ZERO..Duration::from_secs(10);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert!(
            reached.held,
            "ten seconds of silence ended the wait: {reached:?}"
        );
        assert!((reached.waited - 12.0).abs() < f64::EPSILON, "{reached:?}");
    }

    #[test]
    fn a_node_silent_later_keeps_its_link_and_is_said_only_after_half_a_minute() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        says_skiff_holds(&places, BTreeMap::new());
        let mut watching = clock(true);
        watching.unasked = Duration::from_secs(20)..Duration::from_secs(600);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert_eq!(reason_said(&reached), "no-node", "{reached:?}");
        assert!(
            (reached.waited - 50.0).abs() < f64::EPSILON,
            "half a minute from its last answer: {reached:?}"
        );
    }

    // The council on this change (F3, F19, F27): a silent look that
    // started the time without a link over would let a node failing one
    // every few seconds keep `no-link` from ever being said.
    #[test]
    fn a_silence_neither_counts_as_time_without_a_link_nor_starts_it_over() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = clock(false);
        watching.unasked = Duration::from_secs(3)..Duration::from_secs(13);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert_eq!(reason_said(&reached), "no-link", "{reached:?}");
        assert!(
            (reached.waited - 16.0).abs() < f64::EPSILON,
            "two seconds without a link before the silence and three after: {reached:?}"
        );
    }

    // The council on this change (F4, F12): the silence is counted from
    // the first look and the bound from the wait's start, so a node
    // silent throughout a short wait was said as the far node's fault,
    // "its link down at the end".
    #[test]
    fn a_node_silent_throughout_a_short_wait_is_said_as_that_at_its_bound() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        // Reading the files took a second, so the first look is late.
        let mut watching = Clock {
            at: Duration::from_secs(1),
            ..clock(true)
        };
        watching.unasked = Duration::ZERO..Duration::from_secs(600);
        let within = Duration::from_secs(10);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), within, &mut watching).expect("waited");
        assert_eq!(reason_said(&reached), "no-node", "{reached:?}");
        assert!((reached.waited - 10.0).abs() < f64::EPSILON, "{reached:?}");
    }

    // The council on this change (F5, F28): a node's silence counted
    // toward the half minute its link had stood, so one silent after a
    // single answer had the far node blamed for not taking the quest up.
    #[test]
    fn a_node_silent_after_one_answer_is_said_as_that_and_the_far_node_isnt_blamed() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = clock(true);
        watching.unasked = Duration::from_secs(1)..Duration::from_secs(600);
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert_eq!(reason_said(&reached), "no-node", "{reached:?}");
        assert!((reached.waited - 31.0).abs() < f64::EPSILON, "{reached:?}");
    }

    // The council on this change (F6, F20, F29): a node that takes a
    // look and never answers it held the wait past every bound.
    #[test]
    fn a_node_that_takes_a_look_and_says_nothing_leaves_it_unanswered() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let node = std::os::unix::net::UnixListener::bind(&socket).expect("a socket");
        let (answered, answer) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let _ = answered.send(Node::new(socket).linked("skiff"));
        });
        // Taken and held open, with nothing ever said back.
        let _taken = node.accept().expect("the look comes");
        assert_eq!(
            answer.recv_timeout(Duration::from_secs(30)).ok(),
            Some(None),
            "the look ends unanswered rather than waiting on the node for good"
        );
    }

    // The second round on this change (F1, F9, F14, F20): a node that
    // didn't answer whether the quests above are withheld was read as
    // withholding them, so a wait on a busy node could say `held` of a
    // machine without their READMEs. Its silence says nothing is
    // withheld, so a wait counts them until the node says otherwise.
    #[test]
    fn a_node_that_doesnt_answer_withholds_nothing_by_its_silence() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut unanswered = Node::new(dir.path().join("none.sock"));
        assert!(
            !unanswered.withholds_above("skiff"),
            "with no node to ask, the quests above still count"
        );
    }

    // PUR3W9 (2026-12-04): a wait for a quest that had ended was told
    // `not-shared` half a minute in, as if the far node were too old. A
    // node stops sharing a quest whose README says it ended, so the wait
    // says that, at the look that finds it shared no longer: until then
    // its files still cross, and it is waited for as any quest.
    #[test]
    fn a_quest_that_ended_is_said_as_ended_once_it_is_shared_no_longer() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = doing(|at: Duration| {
            if at == Duration::from_secs(2) {
                put(
                    places.record(QUEST).join("README.md"),
                    "---\nstatus: concluded\n---\n# Shared\n",
                );
            }
            if at == Duration::from_secs(4) {
                places.ledgers().stop(QUEST).expect("stopped");
            }
        });
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert_eq!(reason_said(&reached), "ended", "{reached:?}");
        assert!(
            (reached.waited - 4.0).abs() < f64::EPSILON,
            "as its share stops, not as its README says so: {reached:?}"
        );
    }

    #[test]
    fn a_quest_whose_share_was_stopped_is_said_so_at_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let mut watching = doing(|at: Duration| {
            if at == Duration::from_secs(3) {
                places.ledgers().stop(QUEST).expect("stopped");
            }
        });
        let reached =
            reach(&places, QUEST, ("kestrel", "skiff"), WITHIN, &mut watching).expect("waited");
        assert_eq!(reason_said(&reached), "stopped", "{reached:?}");
        assert!((reached.waited - 3.0).abs() < f64::EPSILON, "{reached:?}");
        assert!(
            reached
                .why
                .as_deref()
                .is_some_and(|why| why.contains("kestrel stopped sharing")),
            "it says this machine stopped sharing it: {reached:?}"
        );
    }

    // A wait counts what the link sends (KP0L6A's ruling 3a85153c), and
    // the link sends a reader marked `attachments` in `given` the
    // quest's attachments whole: counted as for any reader, the wait
    // said the quest held while the link still sent the large ones.
    #[test]
    fn a_wait_for_a_reader_given_the_attachments_counts_the_large_ones() {
        const GALLERY: &str = "record/attachments/gallery.png";
        const CARRY: &str = "scratch/handover/kestrel/one.done.json";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let attachments = places.record(QUEST).join("attachments");
        fs::create_dir_all(&attachments).expect("made");
        let gallery = fs::File::create(attachments.join("gallery.png")).expect("made");
        gallery.set_len((256 << 10) + 1).expect("sized");
        places.give("skiff", QUEST).expect("given to read");
        let mark = places.state.join("given").join("skiff").join(QUEST);
        fs::write(mark, "attachments\n").expect("marked");
        let mut here = holds_here(&places, QUEST, "kestrel").expect("read");
        let large = here.remove(GALLERY).expect("kestrel holds the gallery");
        assert!(here.remove(CARRY).is_some(), "and a carry");
        let skiff_holds = |files: BTreeMap<String, State>| {
            let mut held = places.ledgers().hold(QUEST).expect("held");
            held.ledger.read.insert("skiff".to_owned(), files);
            held.keep().expect("kept");
        };
        skiff_holds(here.clone());
        let wait = || {
            let mut watching = clock(true);
            watching.worker = true;
            let within = Duration::from_secs(10);
            reach(&places, QUEST, ("kestrel", "skiff"), within, &mut watching).expect("waited")
        };

        let reached = wait();
        assert_eq!(
            (reached.reason, reached.lacking),
            (Some(Reason::Behind), vec![GALLERY.to_owned()]),
            "a large attachment is waited for, and nothing of the handover"
        );
        here.insert(GALLERY.to_owned(), large);
        skiff_holds(here);
        let reached = wait();
        assert!(reached.held, "held with it and no carry: {reached:?}");
    }

    // A wait counts what the link sends, and the link sends a worker
    // given a quest only to read nothing of a scratch folder named for
    // the sessions that write it (K205V7's finding 93b5a03a, 5 December):
    // counted one, the wait would read behind for good.
    #[test]
    fn a_wait_for_a_reader_counts_nothing_of_a_named_scratch_folder() {
        const RUN: &str = "scratch/logs/run.log";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let places = kestrel(dir.path());
        let logs = places.scratch.join(QUEST).join("logs");
        put(logs.join("run.log"), "a run\n");
        // Of a length past the 16 MiB a worker's is, with nothing
        // written: left home for what it is, not named for its size.
        let dump = fs::File::create(logs.join("dump.tar")).expect("made");
        dump.set_len((16 << 20) + 1).expect("sized");
        places
            .offer(QUEST, &["logs".to_owned()])
            .expect("shared with the folder named");
        places.give("skiff", QUEST).expect("given to read");
        let mut here = holds_here(&places, QUEST, "kestrel").expect("read");
        assert!(here.contains_key(RUN), "kestrel holds the run's log");
        here.retain(|key, _| key.starts_with("record/"));
        {
            // Held no longer than this, or the wait would wait on it.
            let mut held = places.ledgers().hold(QUEST).expect("held");
            held.ledger.read.insert("skiff".to_owned(), here);
            held.keep().expect("kept");
        }
        let wait = |worker: bool| {
            let mut watching = clock(true);
            watching.worker = worker;
            let within = Duration::from_secs(10);
            reach(&places, QUEST, ("kestrel", "skiff"), within, &mut watching).expect("waited")
        };

        let reached = wait(true);
        assert!(reached.held, "held with the record alone: {reached:?}");
        let line = serde_json::to_value(&reached).expect("a line");
        assert!(
            line.get("larger_than").is_none() && line.get("withheld").is_none(),
            "and none is said withheld for a worker's size: {line}"
        );
        let reached = wait(false);
        assert_eq!(reached.reason, Some(Reason::Behind), "{reached:?}");
        assert!(
            reached.lacking.contains(&RUN.to_owned()),
            "a machine of the person's is waited for whole: {reached:?}"
        );
    }
}
