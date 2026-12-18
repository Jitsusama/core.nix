//! The sessions here that ended while their quest goes on, a record each,
//! so whoever orchestrates that quest can be told the work stopped.
//!
//! Seven sessions ended with their quests active on 16 Nov, one when pi
//! quit itself, and nothing told anyone: their orchestrator kept writing
//! to them, and the map drew them parked for hours. Only this node can
//! tell one has ended for good, since only it reads the park markers, the
//! boot, the carries it ordered and the turns of sessions coming back,
//! beside its own sessions, so it says so here, and the harness's mesh
//! side, which watches this kind, tells the orchestrator.
//!
//! A session counts once this node has seen it ended, unparked or parked
//! with nothing left to wake it, for [`SETTLED_AFTER`], so a park's marker
//! written a moment after its presence, or a holder back after a restart
//! and waiting its turn, is never told as an end. One carried from here
//! ended for the carry, and one waiting its turn is coming back, so
//! neither counts at all. It counts only while its quest, the one quest
//! the quests' record attaches it to, is active, names an orchestrator and
//! has no session running on it: work going on there goes on. It is kept a
//! day from when the node first saw it ended, and never once its presence
//! was last written over a day ago, so a node started again doesn't tell
//! last week's ends anew. The mesh side tells each end once, by its
//! session and `at`, however often it comes and goes here.
//!
//! The quests' record is a file any process of the person's account can
//! write, and a session's presence is its own word, so the record grants
//! nothing: it is a notice to an address, never an order, and its quest
//! and orchestrator come from the quests' record alone, the orchestrator
//! told only where it reads as a mesh address.
//!
//! Every session ended for good, whatever its quest, is kept apart,
//! past the node's own life ([`every`]), and where sessions run as
//! another account than the node, only of a session in the hold that
//! is its place ([`sessions_held`]).
//!
//! A session another machine ran whose presence a link let go here is
//! listed apart ([`gone`]), which says nothing of whether it ended.
//!
//! A lane that ended with no end asked is told another way, to the
//! cells this node's book says started and own it ([`lost`]): a quest's
//! orchestrator hears only of a quest served here.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{fs, io};

use serde_json::{Value, json};

use crate::carry::kept::{Kept, State as CarryState};
use crate::link::starts::Unsent;
use crate::record::{Session, State};

pub mod asked;
pub mod asked_there;
pub mod confirmed;
mod either_name;
pub mod every;
pub mod finding;
mod goings;
pub mod gone;
pub mod lost;
pub mod relayed;
mod reopened;
pub mod sessions_held;
pub mod signs;

/// The kind of an ended session's records.
pub const KIND: &str = "ended";

/// The fields of an ended session's record that change while it lives:
/// none. Its quest and orchestrator move only as the quests' record does.
pub const LIVE: [&str; 0] = [];

/// How long a session that ended stays told, in milliseconds: a day, so a
/// session ended before a night's sleep is still told in the morning.
pub const KEPT_FOR: i64 = 24 * 60 * 60 * 1000;

/// How long a carry ordered from here stands for its session's end, in
/// milliseconds: an hour, past which a carry that runs nowhere, or a
/// session back from it that ended since, is work stopped. A session has
/// a quarter of an hour to leave for its carry, and its trees and quest
/// cross after, so half an hour would tell a slow carry as an end.
pub const CARRIED_WITHIN: i64 = 60 * 60 * 1000;

/// How long this node sees a session ended before it is told, in
/// milliseconds: ten minutes, past a park's marker following its presence
/// by moments and a machine's holders starting again after a reboot.
pub const SETTLED_AFTER: i64 = 10 * 60 * 1000;

/// The longest an orchestrator's address is told as, which a quest's six
/// letters fit.
const ADDRESS_MOST: usize = 16;

/// Why a session counts as ended: its process ended unparked, or it
/// parked with nothing left to wake it.
const ENDED: &str = "ended";
const PARKED_UNWAKEABLE: &str = "parked-unwakeable";

/// What this node has seen of sessions ending, kept while it runs: when
/// it first saw each ended.
#[derive(Debug, Default)]
pub struct Seen {
    since: HashMap<String, i64>,
}

/// How the node judges the sessions here: how each stands, and which are
/// coming back, carried from here or waiting a turn to resume.
pub struct Judged<'a> {
    /// The machine the node runs on.
    pub machine: &'a str,
    /// How a session stands, as [`super::standing::standing`] says.
    pub standing: &'a dyn Fn(&Session) -> Option<&'static str>,
    /// Sessions whose end here isn't their work stopping.
    pub coming_back: &'a HashSet<String>,
    /// How long an end is seen before it is told, in milliseconds:
    /// [`SETTLED_AFTER`], but where a test says.
    pub settled_after: i64,
    /// When a presence was last written, in milliseconds, where its time
    /// reads as one.
    pub written: &'a dyn Fn(&str) -> Option<i64>,
}

/// Each session of `sessions` here that `seen` has held ended for
/// `judged`'s settling and not past [`KEPT_FOR`] at `now`, written within
/// [`KEPT_FOR`] too, while its quest by `quests` is active, has an
/// orchestrator and nobody running on it: its id, when the node first saw
/// it ended, and its fields. A session elsewhere runs while its own node
/// says it's busy or idle, however long since it last wrote.
pub fn ended(
    sessions: &[Session],
    judged: &Judged,
    quests: &[Value],
    now: i64,
    seen: &mut Seen,
) -> Vec<(String, i64, Value)> {
    let running = |session: &Session| {
        matches!(session.state, State::Busy | State::Idle)
            && (session.machine != judged.machine || (judged.standing)(session) == Some("running"))
    };
    // Each quest any running session is attached to, though others
    // attach it too: work going on anywhere it may be is work going on.
    let worked: HashSet<&str> = sessions
        .iter()
        .filter(|session| running(session))
        .flat_map(|session| {
            quests
                .iter()
                .filter(|quest| attaches(quest, &session.id))
                .filter_map(id)
        })
        .collect();
    let ending: Vec<&Session> = sessions
        .iter()
        .filter(|session| session.machine == judged.machine && session.state == State::Ended)
        .filter(|session| (judged.standing)(session) != Some("parked"))
        .filter(|session| !judged.coming_back.contains(&session.id))
        .collect();
    // A session seen again, or gone from the record, ends afresh next time.
    let still: HashSet<&str> = ending.iter().map(|session| session.id.as_str()).collect();
    seen.since.retain(|id, _| still.contains(id.as_str()));
    let mut told = Vec::new();
    for session in ending {
        let record = quest_of(&session.id, quests);
        if record
            .and_then(id)
            .is_some_and(|quest| worked.contains(quest))
        {
            // Its end counts from when the work stops again.
            seen.since.remove(&session.id);
            continue;
        }
        let since = *seen.since.entry(session.id.clone()).or_insert(now);
        let Some(written) = (judged.written)(&session.at) else {
            continue;
        };
        // A presence written ahead of the clock is as untold as an old one.
        if now - since < judged.settled_after
            || now - since > KEPT_FOR
            || (now - written).abs() > KEPT_FOR
        {
            continue;
        }
        let (Some(record), Some(address)) = (record, address_told(&session.address)) else {
            continue;
        };
        let Some(quest) = id(record) else {
            continue;
        };
        if record.get("status").and_then(Value::as_str) != Some("active") {
            continue;
        }
        let Some(orchestrator) = record
            .get("orchestrator")
            .and_then(Value::as_str)
            .and_then(address_told)
        else {
            continue;
        };
        let parked = session.presence.get("state").and_then(Value::as_str) == Some("parked");
        let fields = json!({
            "session": session.id,
            "address": address,
            "quest": quest,
            "orchestrator": orchestrator,
            "at": session.at,
            "why": if parked { PARKED_UNWAKEABLE } else { ENDED },
        });
        told.push((session.id.clone(), since, fields));
    }
    told
}

/// The one quest whose record among `quests` attaches `session`; none
/// where none or several do, as then whose it is can't be told.
fn quest_of<'a>(session: &str, quests: &'a [Value]) -> Option<&'a Value> {
    let mut attaching = quests.iter().filter(|quest| attaches(quest, session));
    match (attaching.next(), attaching.next()) {
        (Some(quest), None) => Some(quest),
        _ => None,
    }
}

/// Whether `quest`'s record attaches the session `id`.
fn attaches(quest: &Value, id: &str) -> bool {
    quest
        .get("sessions")
        .and_then(Value::as_array)
        .is_some_and(|sessions| sessions.iter().any(|one| one.as_str() == Some(id)))
}

/// A quest record's id.
fn id(quest: &Value) -> Option<&str> {
    quest.get("id").and_then(Value::as_str)
}

/// `said` as a mesh address, in capitals as the node reads addresses:
/// letters and digits, at most [`ADDRESS_MOST`]; else nothing.
fn address_told(said: &str) -> Option<String> {
    let address = said.to_ascii_uppercase();
    let reads = !address.is_empty()
        && address.len() <= ADDRESS_MOST
        && address
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit());
    reads.then_some(address)
}

/// The sessions whose end here is a carry rather than their work
/// stopping: each of `carries` ordered within [`CARRIED_WITHIN`] of `now`
/// that `judge` says neither refused nor came back, nor failed at a
/// step before any start was asked where it went
/// ([`crate::carry::asked_no_start`]): that one's session runs nowhere
/// and nothing brings it back, so it is no longer away, and until 8
/// December 2026 it read as on its way for the hour, which refused its
/// reopening here. One that failed at a later step may run where it
/// went, so it stays away as before. Only those carries are judged, as
/// judging reads their handovers.
pub fn carried(carries: &[Kept], judge: impl Fn(&Kept) -> CarryState, now: i64) -> HashSet<String> {
    carried_by(carries, judge, now)
        .map(|carry| carry.said("session").to_owned())
        .collect()
}

/// Each of `carries` by which its session's end here is a carry, as
/// [`carried`] reads them, for one that asks when each was ordered.
pub fn carried_by(
    carries: &[Kept],
    judge: impl Fn(&Kept) -> CarryState,
    now: i64,
) -> impl Iterator<Item = &Kept> {
    let here_still = |state: &CarryState| match state {
        CarryState::Refused(_) | CarryState::Back => true,
        CarryState::Failed(step) => crate::carry::asked_no_start(step),
        _ => false,
    };
    carries
        .iter()
        .filter(move |carry| now - carry.at.as_millisecond() <= CARRIED_WITHIN)
        .filter(move |carry| !here_still(&judge(carry)))
}

/// The sessions whose end here is a carry or a turn rather than their
/// work stopping: those `carried`, and each of `waiting`.
pub fn coming_back<'a>(
    mut carried: HashSet<String>,
    waiting: impl IntoIterator<Item = &'a str>,
) -> HashSet<String> {
    carried.extend(waiting.into_iter().map(str::to_owned));
    carried
}

/// What a session is told where `machine`, asked by this node to
/// end the hold `held`, answered of another hold: the hold asked
/// alone, since that one may still run and the other is no word of
/// this node's. The log names the hold it answered of
/// ([`lost::Telling::end_answered`]).
pub(in crate::node) fn answered_another(machine: &str, held: &str) -> String {
    format!(
        "{machine} answered the end of {held} as an end of another hold, so {held} may \
         still run there: this node's log names the hold it answered of"
    )
}

/// Why an end this node asked of another machine ended nothing it
/// knows of there, by who said so. A refusal and a link's failure
/// read alike as words, which a machine could write itself, so they
/// are told apart where the link answers
/// ([`crate::link::starts::Asks::end_told`]) and never by what they
/// say.
#[derive(Debug)]
pub(in crate::node) enum Unended {
    /// Its machine refused, in words of its own choosing.
    Refused(String),
    /// Its machine answered, and not with an end.
    NoEnd,
    /// No answer came, by this node's own link, which says why and
    /// whether the end went to the link first.
    Unanswered(Unsent),
}

impl Unended {
    /// What the person is told, who asked that machine by name and
    /// reads its answer as its own: a refusal as it came, and the
    /// link's word as an end always said it.
    pub(in crate::node) fn for_the_person(self, machine: &str, held: &str) -> String {
        match self {
            Self::Refused(why) => why,
            Self::NoEnd => no_end(machine, held),
            Self::Unanswered(unsent) => unsent.of_an_end(),
        }
    }

    /// What a session is told of the hold `held` this node asked
    /// `machine` to end: this node's words of the hold and machine
    /// it asked, saying which of the two spoke. A refusal follows
    /// them as that machine's, plain and bounded as a refusal passed
    /// on is ([`super::stood::plain`]), so it moves no terminal and
    /// is read as no word of this node's. The link's word is this
    /// node's own: that the hold was never asked to end, or, where
    /// the end went to the link, that it may still end there.
    pub(in crate::node) fn to_a_session(&self, machine: &str, held: &str) -> String {
        match self {
            Self::Refused(why) => format!(
                "{held} wasn't ended on {machine}, which refused in its own words: {}",
                super::stood::plain(why)
            ),
            Self::NoEnd => no_end(machine, held),
            Self::Unanswered(Unsent { why, sent: true }) => format!(
                "{held} may still end on {machine}, since the end went to the link to it: {why}"
            ),
            Self::Unanswered(Unsent { why, .. }) => {
                format!("{held} wasn't asked to end on {machine}: {why}")
            }
        }
    }
}

/// What anyone is told where `machine` answered the end of `held`
/// with what is no end: nothing of that answer, which is its own.
fn no_end(machine: &str, held: &str) -> String {
    format!("{machine} answered the end of {held} with no end")
}

/// What this node keeps of a session it saw running here, on a
/// machine whose sessions have no places ([`Ran`]).
#[derive(Debug, Clone)]
struct Sight {
    /// The latest look that saw it running.
    at: jiff::Timestamp,
    /// The leaving a look since then saw of it, beside its newest
    /// carry's order ([`every::Leaving::beside`]).
    went: Option<every::Left>,
    /// The latest look that left unread something that could say
    /// it left ([`every::Leaving::unread`]), where one did.
    unread: Option<jiff::Timestamp>,
    /// The quest its presence here last named, under which it
    /// hands over as it leaves: where to look once that presence
    /// is gone.
    quest: Option<String>,
    /// The latest look that didn't find it standing here before one
    /// that found it standing again, kept until then as having left
    /// ([`Ran::stood_again`]): what its signs are held to.
    back: Option<jiff::Timestamp>,
}

/// When this node last saw each session running here at all, on a
/// machine whose sessions have no seats, and what its looks since
/// saw of that session's leaving. There a hold's end names the
/// session last seen running in it ([`lost::Telling::seen_in`]),
/// and until 8 December 2026 that end was taken as when the session
/// last said anything. A hold may outlive the session it ran: one
/// carried away whose hold ended past its carry's hour was noted
/// ended, where no other machine's word of it reached this node at
/// that look (EBA482F1, 2227881e). The time is this node's clock at
/// the look, never the presence's own word of when it was written.
/// Kept in memory alone, as which session a hold ran is, and taken
/// in at every look ([`saw`](Self::saw)), one that takes in no
/// hold's session among them, so a hold names no session this keeps
/// no time of, or an older one than the node saw: a node started
/// again sees a session in a hold only where it still runs. The
/// time of the latest look stands, whatever one before it said, so
/// a look by a clock that ran ahead or behind stands only until the
/// next that sees the session.
///
/// A session seen running past its carry's hour that then left was
/// still noted ended with a hold that outlived it, once what said
/// it left was cleared away (the security seat's row of 9 December
/// 2026): only the look that judged the end read its leaving. So
/// each look takes what it sees of the leaving of every session
/// kept here ([`took`](Self::took)), as a seat's line keeps it
/// where sessions have seats ([`sessions_held::SessionsHeld::leaves`]), and an end
/// is judged by that too ([`with_left`](Self::with_left)). A
/// session is watched where every look that could have seen it
/// leave read all it needed. What says a session left counts from
/// [`every::LEFT_WITHIN`] before the node last saw it running,
/// since a session writes its done file while it still runs; so
/// the node's first look, its latest look that couldn't read
/// ([`blind`](Self::blind)), came long after the one before it or
/// by a clock that had gone back, and the latest that left that
/// session's own done file or start's mark unread must each be
/// earlier than that. Those times only move on: a clock set back
/// moves none of them earlier. An end
/// judged of one that is says
/// [`every::LEAVING`], and of any other, one this node never saw
/// running among them, does not. The quest its presence last named
/// is kept too ([`works_on`](Self::works_on)), since a session hands
/// over under its quest and its presence may be gone by the look
/// that reads the handover. What is kept of a session is let go
/// once it neither runs here, nor has a presence here, nor is the
/// last a hold here ran.
#[derive(Debug, Default)]
pub struct Ran(Mutex<Memo>);

/// What a look that came late took away ([`Ran::saw`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Late {
    /// How long after the look before it this one came: less than
    /// nothing where the clock went back between the two.
    pub after: jiff::SignedDuration,
    /// How many sessions this node watched until then.
    pub watched: usize,
}

/// How far apart two looks may be and both still watch: a node looks
/// each minute, and one that didn't for longer than this, stalled,
/// starved or asleep with its machine, read nothing meanwhile.
const LOOKS_APART: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

/// What [`Ran`] keeps.
#[derive(Debug, Default)]
struct Memo {
    /// Each session seen running here, and what is kept of it.
    sights: HashMap<String, Sight>,
    /// This node's first look, once it has looked.
    began: Option<jiff::Timestamp>,
    /// Its latest look that couldn't read all it needed
    /// ([`Ran::blind`]), where one couldn't, or that came further
    /// from the look before it than [`LOOKS_APART`], or before it
    /// by a clock that went back: the latest time either look said.
    dark: Option<jiff::Timestamp>,
    /// Its latest look.
    last: Option<jiff::Timestamp>,
    /// Its latest look that read who stands here
    /// ([`Ran::stood_again`]).
    read: Option<jiff::Timestamp>,
}

impl Memo {
    /// Whether the session of `sight` is watched: this node's first
    /// look, its latest that couldn't read and the latest that left
    /// something of that session unread were each more than
    /// [`every::LEFT_WITHIN`] before it last saw the session
    /// running, so every look that could have seen it leave read
    /// all it needed.
    fn watches(&self, sight: &Sight) -> bool {
        let Ok(from) = sight.at.checked_sub(every::LEFT_WITHIN) else {
            return false;
        };
        let read = |dark: Option<jiff::Timestamp>| dark.is_none_or(|dark| dark < from);
        self.began.is_some_and(|began| began < from) && read(self.dark) && read(sight.unread)
    }
}

impl Ran {
    fn lock(&self) -> MutexGuard<'_, Memo> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes in each of `running`, the sessions seen running here
    /// at `now`, and lets none go: what a look does that
    /// can't tell which session each hold last ran, or whose
    /// reading of the presences came up short. A look further
    /// from the one before it than [`LOOKS_APART`] is taken as
    /// one that couldn't read ([`blind`](Self::blind)): what said
    /// a session left may have come and gone in between. So is a
    /// look timed before the one before it, by a clock that went
    /// back, at the later of the two times: how long the node
    /// didn't look can't be told, and a sighting the clock dated
    /// ahead would else outrank every look after it. Such a look
    /// is handed back, with how many sessions it took the watch
    /// from, for the node to say.
    pub fn saw<'a>(
        &self,
        running: impl Iterator<Item = &'a str>,
        now: jiff::Timestamp,
    ) -> Option<Late> {
        let mut kept = self.lock();
        kept.began.get_or_insert(now);
        let mut late = None;
        if let Some(last) = kept.last {
            let after = now.duration_since(last);
            // A node that stopped looking read nothing meanwhile.
            if after.is_negative() || after > LOOKS_APART {
                let watched = (kept.sights.values())
                    .filter(|sight| kept.watches(sight))
                    .count();
                kept.dark = kept.dark.max(Some(last.max(now)));
                late = Some(Late { after, watched });
            }
            // By a clock that went back, what is written from here
            // on may be dated before a look that came ahead of it.
            if after.is_negative() {
                kept.read = None;
                (kept.sights.values_mut()).for_each(|sight| sight.back = None);
            }
        }
        kept.last = Some(now);
        for session in running {
            let fresh = Sight {
                at: now,
                went: None,
                unread: None,
                quest: None,
                back: None,
            };
            kept.sights.entry(session.to_owned()).or_insert(fresh).at = now;
        }
        late
    }

    /// Takes in each of `running` as [`saw`](Self::saw) does, and
    /// lets go each that neither runs so nor is among `kept`: the
    /// sessions the holds here last ran, and those with a presence
    /// here, however it stands.
    pub fn look<'a>(
        &self,
        running: impl Iterator<Item = &'a str> + Clone,
        kept: &HashSet<&str>,
        now: jiff::Timestamp,
    ) -> Option<Late> {
        let late = self.saw(running.clone(), now);
        let runs: HashSet<&str> = running.collect();
        self.lock().sights.retain(|session, _| {
            runs.contains(session.as_str()) || kept.contains(session.as_str())
        });
        late
    }

    /// Marks the look at `now` as one that couldn't read all it
    /// needed: what said a session left may have come and gone
    /// unseen, so no session is watched that this node last saw
    /// running before this look, at it, or within
    /// [`every::LEFT_WITHIN`] after it. The latest such look
    /// stands, whatever a clock that went back says of one since.
    pub fn blind(&self, now: jiff::Timestamp) {
        let mut kept = self.lock();
        kept.began.get_or_insert(now);
        kept.dark = kept.dark.max(Some(now));
    }

    /// Takes in that the look at `now` read who stands here, and
    /// found each of `back` standing that the record of every end
    /// kept as having left. Such a session came back since the
    /// latest look before this one that read who stands here, which
    /// didn't find it standing: nothing written before that look
    /// says it left since, so that look's time is kept for it
    /// ([`back`](Self::back)), and the leaving an earlier look
    /// kept of it is let go. The time is that look's and never
    /// this one's: a session back and ordered away again between
    /// the two, still running at this one, wrote that order after
    /// the earlier. None is kept where no earlier look read who
    /// stands, as of a node started since, or where this look is
    /// timed no later than that one; and a look by a clock that
    /// went back lets each go ([`saw`](Self::saw)), since what is
    /// written after it may be dated before the time kept.
    pub fn stood_again<'a>(&self, back: impl Iterator<Item = &'a str>, now: jiff::Timestamp) {
        let mut kept = self.lock();
        let before = kept.read.replace(now).filter(|before| *before < now);
        for session in back {
            if let (Some(sight), Some(before)) = (kept.sights.get_mut(session), before) {
                sight.back = sight.back.max(Some(before));
                sight.went = None;
            }
        }
    }

    /// The latest look that didn't find `session` standing here
    /// before one that found it back from a leaving
    /// ([`stood_again`](Self::stood_again)), where one is kept.
    #[must_use]
    pub fn back(&self, session: &str) -> Option<jiff::Timestamp> {
        self.lock().sights.get(session)?.back
    }

    /// When this node last saw `session` running here, where a
    /// look did: no word of it here is later than that
    /// ([`every::Gone::spoke`]).
    #[must_use]
    pub fn spoke(&self, session: &str) -> Option<jiff::Timestamp> {
        self.lock().sights.get(session).map(|sight| sight.at)
    }

    /// Takes in the quest each of `working` names in its presence
    /// here, a session and its quest, where that session is kept
    /// here: a session hands over under its quest as it leaves, and
    /// its presence, which names that quest, may be gone by the
    /// look that reads the handover.
    pub fn works_on<'a>(&self, working: impl Iterator<Item = (&'a str, &'a str)>) {
        let mut kept = self.lock();
        for (session, quest) in working {
            if let Some(sight) = kept.sights.get_mut(session) {
                sight.quest = Some(quest.to_owned());
            }
        }
    }

    /// The quest `session` last named in its presence here, where
    /// it is kept here and named one.
    #[must_use]
    pub fn quest(&self, session: &str) -> Option<String> {
        self.lock().sights.get(session)?.quest.clone()
    }

    /// The sessions kept here that are none of `judged`, those a
    /// look judges gone and so reads the leaving of anyway: what is
    /// left for that look to take the leaving of.
    #[must_use]
    pub fn unjudged(&self, judged: &[every::Gone]) -> Vec<String> {
        let judged: HashSet<&str> = judged.iter().map(|one| one.session.as_str()).collect();
        (self.lock().sights.keys())
            .filter(|session| !judged.contains(session.as_str()))
            .cloned()
            .collect()
    }

    /// Keeps what the look at `now` saw of the leaving of `session`,
    /// where it is kept here: what says it left beside its newest
    /// carry's order, where a session leaving by that could still
    /// have been running when this node last saw it so, and no
    /// later than a session leaving at this look could say. One
    /// kept before that still stands is kept as it is, with where
    /// it started once that is marked, as a seat's is
    /// ([`sessions_held::SessionsHeld::leaves`]); one that stands no more, since
    /// the session ran here after it, is let go. Where the look
    /// left unread something that could say it left
    /// ([`every::Leaving::unread`]), that is kept too: the
    /// session is watched no more, until it is seen running long
    /// enough after.
    pub fn took(&self, session: &str, seen: &every::Leaving, now: jiff::Timestamp) {
        use every::{LEFT_WITHIN, Left, by};
        let mut kept = self.lock();
        let Some(sight) = kept.sights.get_mut(session) else {
            return;
        };
        if seen.unread {
            sight.unread = sight.unread.max(Some(now));
        }
        let at = sight.at;
        let was = sight.went.take().filter(|went| went.until >= at);
        let left = (seen.beside.as_ref()).filter(|left| left.until >= at);
        sight.went = match (left, was) {
            (Some(left), Some(went)) => Some(Left {
                until: went.until,
                to: went.to.or_else(|| sessions_held::named(left.to.as_ref())),
            }),
            (Some(left), None) => Some(Left {
                until: left.until.min(by(now, LEFT_WITHIN)),
                to: sessions_held::named(left.to.as_ref()),
            }),
            (None, was) => was,
        };
    }

    /// `seen`, what a look sees of the leaving of `session`, with
    /// what is kept of it here: the later of what says it left and
    /// what an earlier look kept, and whether it is watched, which
    /// one not kept here is not.
    #[must_use]
    pub fn with_left(&self, session: &str, mut seen: every::Leaving) -> every::Leaving {
        let kept = self.lock();
        let Some(sight) = kept.sights.get(session) else {
            return seen;
        };
        seen.watched = kept.watches(sight);
        if let Some(went) = (sight.went.as_ref()).filter(|went| went.until >= sight.at) {
            let said = seen.left.take();
            let until = (said.as_ref()).map_or(went.until, |left| left.until.max(went.until));
            let to = said.and_then(|left| left.to).or_else(|| went.to.clone());
            seen.left = Some(every::Left { until, to });
        }
        seen
    }
}

/// Whether a look that read no file of `session` in `handover`
/// whose name ends in `ending`, its done file's or its start's
/// mark's, left one unread there: something stands at that name,
/// as a folder does or a file this account can't open, or whether
/// anything does can't be told. Nothing there at all is read: no
/// such file.
#[must_use]
pub fn unread_at(handover: &Path, session: &str, ending: &str) -> bool {
    let named = handover.join(format!("{session}{ending}"));
    fs::symlink_metadata(named)
        .map_or_else(|error| error.kind() != io::ErrorKind::NotFound, |_| true)
}

/// The records `ended` makes, by key.
pub fn records(ended: Vec<(String, i64, Value)>) -> BTreeMap<String, Value> {
    ended
        .into_iter()
        .map(|(id, heard, fields)| {
            let record = crate::daemon::record(KIND, &id, heard, fields);
            (crate::daemon::key(KIND, &id), record)
        })
        .collect()
}

#[cfg(test)]
mod tests;
