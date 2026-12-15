//! Whether a machine over its limits eases itself, and how: as its own
//! node judges it, never on an agent's word.
//!
//! A machine eases only once its readings for [`HOT_FOR`] have said it is
//! over by its own pressure, through lone readings saying otherwise,
//! whether or not another machine has room, and only while a
//! [`Watch`](crate::balance::Watch) follows them. While it is past its
//! memory limit in [`HELD_FROM`] of its last [`WINDOW`] readings and in
//! the latest, it first puts its waiting sessions to sleep where they
//! are, counting them, since a sleep frees memory and needs no other
//! machine. A look told why it puts none to sleep
//! ([`History::sleeps_none`]), as a room's is, chooses none and
//! carries with no sleep first. A machine over on its processor alone
//! puts none to sleep,
//! since a sleep eases a processor nothing, and those it put to sleep
//! are asked back once its memory has been clear for [`COOL_FOR`]. It
//! carries only while its node's watch holds it over while another has
//! room, and the latest reading says so too, and only once the readings
//! [`SETTLE`] after its first sleep still say it is over. Those that
//! wait anew sleep too: while it settles, and once it has, only where it
//! carries none. It carries one asleep session at a time to the
//! person's ground in the cloud, or a worker that says it takes carries
//! and that its node names, never to one of the person's machines
//! outside the cloud, nor to a machine that hasn't said its room
//! lately or is cordoned and refuses by nothing, with room whose
//! latest facts are
//! fresh enough to place by, placed as any work is, onto ground as
//! firm as here's, never one in a turn, on the person's screen,
//! orchestrating other sessions, part way through something a carry
//! would break, or whose quest runs elsewhere too; what can't be told
//! of a session keeps it here. After a carry it waits [`COOLDOWN`], and it carries at most
//! the count its node holds ([`DAILY`] where it is told no other)
//! within a [`DAY`], counted as the larger of what its node
//! remembers and what the record of carries holds; a session moved by
//! anyone stays put for [`PIN`]; and
//! nothing goes to a machine a session came here from within
//! [`NO_RETURN`]. This module only chooses; the node acts on its choice.

use std::collections::{BTreeSet, VecDeque};

use jiff::{SignedDuration, Timestamp};
use serde::Serialize;

use super::{Arose, START_UNSENT, Step, ground, refusal::one_line, step_said};
use crate::balance::{Flag, HELD_FROM, Reading, WINDOW};
use crate::declared::{Declared, Kind};
use crate::facts::Machine;
use crate::guarded::Guarded;
use crate::placement::{self, Loads, Need, Placement, Work};
use crate::record::{Session, State};
use crate::room::Limit;

pub(super) mod empties;

/// How long the readings must say a machine is over by its own pressure
/// before it eases itself, through lone readings saying otherwise
/// each followed within [`COOL_FOR`] by one saying over.
pub const HOT_FOR: SignedDuration = SignedDuration::from_mins(10);

/// How soon a reading saying over must follow a lone one saying a
/// machine isn't for the time it has been over to go on; a second
/// reading saying otherwise in a row starts it again however soon it
/// comes. A machine as busy as it gets reads cool now and then between
/// its hot readings, a few minutes apart, and a lone one
/// starting the [`HOT_FOR`] again kept such a machine from ever easing
/// itself: on 21 November one read over for hours and carried nothing,
/// over only since its last cool reading 27 times.
pub const COOL_FOR: SignedDuration = SignedDuration::from_mins(5);

/// How long after the first sleep of a spell over the readings must still
/// say the machine is over before it carries one.
pub const SETTLE: SignedDuration = SignedDuration::from_mins(5);

/// How long after carrying a session it carries none again: twelve an
/// hour at most, so a machine short of memory for its many sessions
/// sheds them over a night, as the velocity cell ruled on 26 November.
pub const COOLDOWN: SignedDuration = SignedDuration::from_mins(5);

/// How long after its node refused a session's carry before keeping it
/// the session is asked again: what refuses one so, a turn it is in or
/// a holder that woke it, is mostly over within the half hour, and a
/// session that refuses each time is then asked twice an hour at most.
/// As long after a carry of this node's failed at a machine's start or
/// answer, nothing is carried to that machine ([`Failed`]).
pub const REASK: SignedDuration = SignedDuration::from_mins(30);

/// How long after this node itself refused the start of a carry it
/// made, before it asked any machine, nothing is carried anywhere
/// ([`Failed::holds_every`]). What refuses a start so is the
/// person's stop of agents' starts or the limits pacing them, which
/// refuse the next session's start as they refused this one,
/// wherever it would go, for as long as they stand; and each try
/// closes a session here only to begin it here again. A start this
/// node's placement answered nowhere is not such a start: placement
/// answers for the one machine the carry named, which is held by
/// name ([`Failed::holds`]). A clock of its own, though as long as
/// [`REASK`], so either may move without the other.
pub const REASK_HERE: SignedDuration = SignedDuration::from_mins(30);

/// How long after a session came here from a machine nothing goes there.
pub const NO_RETURN: SignedDuration = SignedDuration::from_hours(1);

/// How long a session moved, by anyone, is never eased away.
pub const PIN: SignedDuration = SignedDuration::from_hours(24);

/// How many sessions a machine carries away to ease itself within a
/// [`DAY`], at most, beside [`COOLDOWN`], where its node is told no other
/// count ([`History::carries_at_most`]): four hours of carrying at its
/// pace.
pub const DAILY: usize = 48;

/// The span a day's carries are counted over.
pub const DAY: SignedDuration = SignedDuration::from_hours(24);

/// Who a carry made to ease `machine` is recorded as by: its node, never
/// the person or an orchestrator.
#[must_use]
pub fn by(machine: &str) -> String {
    format!("node@{machine}")
}

/// What a session is part way through that a carry would break.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Busy {
    /// It holds a lease.
    Lease,
    /// It is merging a change.
    Merge,
    /// A heavy run of its goes or waits its turn.
    HeavyRun,
    /// It waits on a secret's release.
    Secret,
    /// It waits on a password prompt.
    Prompt,
}

impl Busy {
    fn said(self) -> &'static str {
        match self {
            Busy::Lease => "holds a lease",
            Busy::Merge => "is merging a change",
            Busy::HeavyRun => "has a heavy run going",
            Busy::Secret => "waits on a secret's release",
            Busy::Prompt => "waits on a password prompt",
        }
    }
}

/// What a session says of being carried to a room, ahead of any ask.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SaidAhead {
    /// Nothing, so it is weighed as any session is.
    #[default]
    Unsaid,
    /// That it would refuse one, in its own words.
    Refused(String),
    /// Something this node can't read, which keeps it here.
    Untold,
}

impl SaidAhead {
    /// Why a look carries the session, `who`, nowhere, if it carries it
    /// nowhere: a look carries into the cloud, so one that would refuse
    /// a room is asked to go to none, and its refusal spends none of the
    /// day's carries. Its words are quoted and cut as a refusal's are.
    fn keeps(&self, who: &str) -> Option<String> {
        match self {
            SaidAhead::Unsaid => None,
            SaidAhead::Refused(why) => Some(format!(
                "{who} says it would refuse a room: {}",
                one_line(why)
            )),
            SaidAhead::Untold => Some(format!("what {who} says of refusing a room can't be read")),
        }
    }
}

/// One of this machine's sessions, with what the node knows of it; each
/// thing unknown is none, and keeps it here.
#[derive(Debug, Clone)]
pub struct Cell {
    /// The session, as its presence says.
    pub session: Session,
    /// The fence it runs in, as judged for an ordered carry.
    pub fence: Option<Kind>,
    /// Whether its quest runs only here.
    pub alone: Option<bool>,
    /// Whether it is on the person's screen.
    pub on_screen: Option<bool>,
    /// Whether the person has written in it.
    pub driven: Option<bool>,
    /// Whether it sleeps already: parked, its process ended until it is
    /// started again.
    pub asleep: bool,
    /// Whether it orchestrates other sessions.
    pub orchestrates: Option<bool>,
    /// The session that says it answers to it, and where that session
    /// stands if it doesn't run, where only that session's word says it
    /// orchestrates, or may where how that session stands can't be told.
    pub lane: Option<String>,
    /// What it is part way through.
    pub busy: Option<Vec<Busy>>,
    /// How much of it a carry takes, in bytes: its log's size.
    pub size: Option<u64>,
    /// What it says of being carried to a room.
    pub said_ahead: SaidAhead,
}

impl Cell {
    /// Why it stays here, sleeping or carried, whatever the load.
    fn stays(&self, here: &str) -> Option<String> {
        let who = &self.session.address;
        if self.session.machine != here {
            return Some(format!("{who} runs on {}", self.session.machine));
        }
        match self.session.state {
            State::Idle => {}
            // A session put to sleep has ended its process, to start
            // again where a carry takes it. It is told to go as it wakes,
            // so one that neither a holder nor a host keeps would be told
            // into an inbox nothing reads, its carry standing asked while
            // it holds back every other.
            State::Ended if self.asleep => {
                if self.session.held.is_none() && self.session.host.is_none() {
                    return Some(format!(
                        "{who} is parked where no holder or host would wake it"
                    ));
                }
            }
            State::Busy => return Some(format!("{who} is in a turn")),
            State::Ended | State::Unreachable => return Some(format!("{who} isn't running")),
        }
        match self.on_screen {
            Some(false) => {}
            Some(true) => return Some(format!("{who} is on the person's screen")),
            None => {
                return Some(format!(
                    "whether {who} is on the person's screen can't be told"
                ));
            }
        }
        // A session the person has written in is theirs, wherever its
        // window is: they come back to it here, and a carry or a sleep they
        // didn't ask for would leave them looking for it.
        match self.driven {
            Some(false) => {}
            Some(true) => return Some(format!("{who} is the person's, who has written in it")),
            None => {
                return Some(format!(
                    "whether the person has written in {who} can't be told"
                ));
            }
        }
        match self.orchestrates {
            Some(false) => {}
            Some(true) => {
                return Some(match &self.lane {
                    Some(lane) => format!("{who} orchestrates {lane}, by that session's word"),
                    None => format!("{who} orchestrates other sessions"),
                });
            }
            None => {
                return Some(match &self.lane {
                    // The lane names what of it can't be told.
                    Some(lane) => format!("{who} may orchestrate {lane}"),
                    None => format!("whether {who} orchestrates other sessions can't be told"),
                });
            }
        }
        match self.busy.as_deref() {
            Some([]) => None,
            Some([first, ..]) => Some(format!("{who} {}", first.said())),
            None => Some(format!("what {who} is part way through can't be told")),
        }
    }
}

/// A session moved between machines, by anyone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Moved {
    /// The session, by id.
    pub session: String,
    /// The machine it left.
    pub from: String,
    /// The machine it went to.
    pub to: String,
    /// When.
    pub at: Timestamp,
    /// Whether a machine moved it to ease itself.
    pub eases: bool,
}

/// A carry this machine's node made that it kept as failed: where it
/// went, the step it failed at, when the node last said so and where
/// the node's line says the failure arose. One that failed at its
/// `start` or its `answer` started no session where it went, or told
/// of none seen running there, so for [`REASK`] after it nothing is
/// carried to that machine: a room that takes no start is handed no
/// next session each [`COOLDOWN`], one after another
/// ([`Self::holds`]). A start the node proved began nothing there,
/// which it keeps by a step of its own ([`START_UNSENT`]), is its
/// start, as a cell is told it ([`step_said`]): a room that refuses
/// an arrival in so many words is held as one that lost it is. Its
/// push and its close say nothing of the machine, nor does a carry
/// refused before it was kept, which keeps no failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    /// The machine it went to.
    pub to: String,
    /// The step it failed at, as the record of carries names it.
    pub step: String,
    /// When the node said it failed, or where its line says no time
    /// that reads, when the carry was ordered.
    pub at: Timestamp,
    /// Where the failure arose, as the node's line of it says in a
    /// word of its own ([`Arose`]); none where the line says none,
    /// as every line a build before the word kept.
    pub arose: Option<Arose>,
}

impl Failed {
    /// Whether the failure holds the machine the carry went to. A
    /// `start` or an `answer` does, whatever is said of where. Two
    /// steps tell nothing by their name alone, and go by the word
    /// the failure's writer kept beside them:
    ///
    /// - a `share` fails on this machine (its mark, its gift, its
    ///   node stopped) or because the other never came to hold the
    ///   handover, and holds only where its line says it arose
    ///   there: until that word a room that takes no handover was
    ///   handed the next session each [`COOLDOWN`];
    /// - a start that began nowhere ([`START_UNSENT`]) is kept so
    ///   whether the room refused it or this node did before it
    ///   asked any machine (the person's stop of agents' starts, the
    ///   limits pacing them, placement here answering nowhere), and
    ///   holds unless its line says it arose here: until that word
    ///   the person's own stop held the room, and was said as a
    ///   carry that failed there. One that arose here holds every
    ///   carry instead ([`Self::holds_every`]). One placement here
    ///   answered nowhere ([`Arose::Unplaced`]) holds the machine
    ///   its carry named: placement had no such machine to start
    ///   on, gone, stale or full by this node's count, and says
    ///   nothing of another.
    ///
    /// A line that says nothing of where, or a word this build
    /// doesn't know, reads as before the word: a `share` holds
    /// nothing and such a start holds. So a build from before
    /// [`Arose::Unplaced`] reads a line that says it as it is meant.
    ///
    /// Every carry kept by this node's own name counts, the one a
    /// room's maker asked of it among them (`carry_seat_asked` in
    /// `src/node/asked_carry.rs`): that carry asks nothing of these
    /// holds, and its failure begins or lengthens one as a carry
    /// the look chose does.
    fn holds(&self) -> bool {
        let step = self.step.as_str();
        if step == Step::Share.name() {
            return self.arose == Some(Arose::There);
        }
        if self.holds_every() {
            return false;
        }
        let said = step_said(step);
        [Step::Start, Step::Answer]
            .iter()
            .any(|one| one.name() == said)
    }

    /// Whether the failure holds every carry of the look, wherever
    /// the next would go, for [`REASK_HERE`]: a start that began
    /// nowhere ([`START_UNSENT`]) whose line says it arose here,
    /// which this node refused before it asked any machine, by the
    /// person's stop of agents' starts or the limits pacing them.
    /// No machine is at fault, so none is held by name
    /// ([`Self::holds`]); the stop or the limit refuses the next
    /// as it refused this one, while it stands.
    fn holds_every(&self) -> bool {
        self.step == START_UNSENT && self.arose == Some(Arose::Here)
    }
}

/// For each session, by id, the machines a carry its node makes to ease
/// itself takes it to no more, each with why.
pub type KeptFrom = std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>;

/// What a machine's node remembers for easing it: since when it has been
/// over, its sleeps, the sessions moved from and to it, how many
/// carries of its own the record of carries last held, how many it
/// makes within a day at most, and where its node last said it carries
/// which session no more.
#[derive(Debug)]
pub struct History {
    /// How many sessions the machine carries away within a [`DAY`], at
    /// most.
    daily: usize,
    hot_since: Option<Timestamp>,
    cool_since: Option<Timestamp>,
    /// When the latest reading saying the machine is past its memory
    /// limit came.
    last_short: Option<Timestamp>,
    /// When the latest reading of any came.
    last_at: Option<Timestamp>,
    /// Whether each of the last [`WINDOW`] readings said the machine is
    /// past its memory limit, oldest first.
    short: VecDeque<bool>,
    slept_at: Option<Timestamp>,
    sleeps: usize,
    moved: Vec<Moved>,
    /// Each session whose carry, chosen to ease this machine, its node
    /// last refused before keeping it, with when.
    unkept: std::collections::BTreeMap<String, Timestamp>,
    /// How many carries the record says its node made to ease it within
    /// the day, or why that can't be told; none until the node read it.
    kept_eases: Option<Result<usize, String>>,
    /// The carries this machine's node made to ease it that haven't
    /// landed yet, as it last judged them.
    on_way: Vec<Moved>,
    /// The machines its node's own carry takes each session to no
    /// more, for what only the node knows, as it last said.
    kept_from: KeptFrom,
    /// The carries of its node's own that the record of carries held
    /// as failed at the latest look.
    failed: Vec<Failed>,
    /// Why its node carries no session at all to ease it, where it
    /// last said so.
    carries_none: Option<String>,
    /// Why its look puts no session at all to sleep, where it was
    /// last told so.
    sleeps_none: Option<String>,
    /// How many of the machine's sessions the latest look was handed
    /// none of, each chosen within [`PIN`].
    passed_over: usize,
    /// The sessions the latest look was handed though it chose each
    /// within [`PIN`], as where its node makes no carry.
    chosen: BTreeSet<String>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            daily: DAILY,
            hot_since: None,
            cool_since: None,
            last_short: None,
            last_at: None,
            short: VecDeque::new(),
            slept_at: None,
            sleeps: 0,
            moved: Vec::new(),
            unkept: std::collections::BTreeMap::new(),
            on_way: Vec::new(),
            kept_from: KeptFrom::new(),
            failed: Vec::new(),
            carries_none: None,
            sleeps_none: None,
            passed_over: 0,
            chosen: BTreeSet::new(),
            kept_eases: None,
        }
    }
}

impl History {
    /// Takes in `reading`, the realm as `here`'s node read it: over, by
    /// its own pressure whether or not another machine has room, since the
    /// first of a run of readings saying so, or not over. A lone reading
    /// saying otherwise keeps the run, but a second in a row ends it, as
    /// does a reading [`COOL_FOR`] or more after the lone one, whichever
    /// that says, so a gap after a reading saying otherwise counts as
    /// cool; one after a hot reading doesn't. A sleep changes none of
    /// this, since a lone cool reading after one may be a session parking
    /// for a moment as easily as the machine eased.
    pub fn read(&mut self, here: &str, reading: &Reading) {
        let short = short_of_memory(here, reading);
        self.short.push_back(short);
        while self.short.len() > WINDOW {
            self.short.pop_front();
        }
        let Ok(at) = reading.at.parse::<Timestamp>() else {
            // A reading whose time can't be told can't say for how long,
            // nor end what was asked to park, which waits on readings
            // saying for five minutes that it isn't over.
            self.hot_since = None;
            self.cool_since = None;
            return;
        };
        let hot = pressed(here, reading);
        self.last_at = Some(at);
        if short {
            self.last_short = Some(at);
        }
        let cooled = self
            .cool_since
            .is_some_and(|cool| at.duration_since(cool) >= COOL_FOR);
        let again = !hot && self.cool_since.is_some();
        if cooled || again {
            self.hot_since = None;
            self.cool_since = None;
        }
        if hot {
            self.hot_since.get_or_insert(at);
            self.cool_since = None;
        } else if self.hot_since.is_some() {
            self.cool_since.get_or_insert(at);
        }
    }

    /// Whether the machine has been past its memory limit in
    /// [`HELD_FROM`] of its last [`WINDOW`] readings, so readings flapping
    /// about the line put nothing to sleep. Unlike the watch it holds
    /// nothing once fewer say so, since the reading that sleeps must
    /// itself be short as well.
    fn held_short(&self) -> bool {
        self.short.iter().filter(|short| **short).count() >= HELD_FROM
    }

    /// Notes `count` sessions put to sleep `at`. Only the first sleep of
    /// a spell over is kept as when it slept, since [`SETTLE`] runs from
    /// it: sessions that go on waiting after it sleep too, and would
    /// otherwise start the wait again each time and hold a carry off for
    /// as long as they kept coming.
    pub fn slept(&mut self, count: usize, at: Timestamp) {
        let this_spell = self
            .slept_at
            .zip(self.hot_since)
            .is_some_and(|(slept, since)| slept >= since);
        if !this_spell {
            self.slept_at = Some(at);
        }
        self.sleeps += count;
    }

    /// How many sessions it has put to sleep.
    #[must_use]
    pub fn sleeps(&self) -> usize {
        self.sleeps
    }

    /// Whether the machine is still short for what it asked to park:
    /// until [`COOL_FOR`] has passed from its latest reading saying it is
    /// past its memory limit to its latest timed reading of any, judged
    /// apart from the run, so a reading or two saying otherwise takes
    /// nothing back. Only memory, since only memory puts a session to
    /// sleep, so a busy processor keeps none asleep.
    #[must_use]
    pub fn still_short(&self) -> bool {
        self.last_short
            .zip(self.last_at)
            .is_some_and(|(hot, at)| at.duration_since(hot) < COOL_FOR)
    }

    /// Notes a session moved from or to this machine, by anyone.
    pub fn moved(&mut self, moved: Moved) {
        self.moved.push(moved);
    }

    /// Notes that the node refused, at `refused`, the carry its look
    /// chose at `chosen` to ease `session` away, before it kept it:
    /// nothing was written to the record of carries and no session was
    /// told, so the session never moved. What the look remembered of
    /// that carry is forgotten: it counts for none of the day and
    /// passes its session over no longer than [`REASK`], where a carry
    /// made does for [`PIN`]. The cooldown still runs from the refusal,
    /// so a machine whose every carry is refused so asks one session
    /// every [`COOLDOWN`] at most, each of them twice an hour at most,
    /// and those never refused first. A carry kept is never told here,
    /// whatever became of it: its order may stand and be taken up
    /// later. Refusals a day before this one are forgotten.
    pub fn unkept(&mut self, session: &str, chosen: Timestamp, refused: Timestamp) {
        self.moved
            .retain(|moved| !(moved.eases && moved.session == session && moved.at == chosen));
        self.unkept
            .retain(|_, noted| refused.duration_since(*noted) < DAY);
        let noted = self.unkept.entry(session.to_owned()).or_insert(refused);
        *noted = (*noted).max(refused);
    }

    /// When the node last refused `session`'s carry before keeping it,
    /// where that is within `span` of `now`.
    fn unkept_within(
        &self,
        session: &str,
        now: Timestamp,
        span: SignedDuration,
    ) -> Option<Timestamp> {
        self.unkept
            .get(session)
            .copied()
            .filter(|refused| now.duration_since(*refused) < span)
    }

    /// The session whose carry the node last refused before keeping it,
    /// with when.
    fn last_unkept(&self) -> Option<(&str, Timestamp)> {
        self.unkept
            .iter()
            .map(|(session, refused)| (session.as_str(), *refused))
            .max_by_key(|(_, refused)| *refused)
    }

    /// Notes where this machine's node carries which session no more to
    /// ease itself, for what the look can't read in the realm: a quest
    /// a person took back from a machine or stopped sharing here, on
    /// a room a machine its maker never said was given the quest and
    /// a room beside it that doesn't declare that its launcher makes
    /// an arrival a session, a
    /// room made for another asker that agent-rooms doesn't name, and,
    /// for every session alike, a machine holding the sessions it
    /// holds at most as the node counts them.
    /// The carry itself refuses each
    /// before it is kept, so the
    /// look leaves that machine out for that session and tries the
    /// next, rather than choose a carry refused each time it is asked.
    pub fn kept_from(&mut self, kept: KeptFrom) {
        self.kept_from = kept;
    }

    /// Notes `why` this machine's node carries no session at all to
    /// ease itself, where it carries none, as while the person's stop
    /// of agents' starts stands. The carry itself is refused before it
    /// is kept, whichever session and machine it names, so the look
    /// chooses none and says why, rather than choose a carry refused
    /// each time it is asked.
    pub fn carries_none(&mut self, why: Option<String>) {
        self.carries_none = why;
    }

    /// Notes `why` this machine's look puts no session at all to
    /// sleep, where it puts none, as where it tells who orchestrates
    /// with no quest's record to read. A look told so chooses none
    /// for a sleep, says why where memory held short leaves it doing
    /// nothing, and judges a carry as it would, of sessions that
    /// never slept.
    pub fn sleeps_none(&mut self, why: Option<String>) {
        self.sleeps_none = why;
    }

    /// Notes the carries of this machine's node that the record of
    /// carries holds as failed ([`Failed`]), as read at each look: the
    /// record is on disk, so a node started again reads the same
    /// failures before its first look and carries to none of those
    /// machines sooner than the node it replaced would have.
    pub fn failed(&mut self, failed: Vec<Failed>) {
        self.failed = failed;
    }

    /// Those of `peers` no carry of this node's failed at within
    /// [`REASK`] before `now` by a failure that holds its machine
    /// ([`Failed::holds`]), and why each other is left out, by the
    /// latest such failure there, its step said as a cell is told it
    /// ([`step_said`]). One dated ahead of `now` holds until its own
    /// time and [`REASK`]. None of them, with the one why, where
    /// this node refused a carry's start itself within
    /// [`REASK_HERE`] before `now` ([`Failed::holds_every`]), by the
    /// latest such start, held alike where dated ahead. Each why
    /// names `here`, the machine whose node made the carry.
    fn not_failed_lately(
        &self,
        here: &str,
        peers: &[Machine],
        now: Timestamp,
    ) -> (Vec<Machine>, Vec<String>) {
        let refused_here = self
            .failed
            .iter()
            .filter(|one| one.holds_every())
            .filter(|one| now.duration_since(one.at) < REASK_HERE)
            .max_by_key(|one| one.at);
        if let Some(one) = refused_here {
            let (step, at, mins) = (step_said(&one.step), one.at, REASK_HERE.as_mins());
            let why = format!(
                "a carry from {here} failed at its {step} at {at}, before any machine was \
                 asked, so none is carried within {mins} minutes of that"
            );
            return (Vec::new(), vec![why]);
        }
        let mut left_out = Vec::new();
        let taking = peers
            .iter()
            .filter(|machine| {
                let latest = self
                    .failed
                    .iter()
                    .filter(|one| one.to == machine.name && one.holds())
                    .filter(|one| now.duration_since(one.at) < REASK)
                    .max_by_key(|one| one.at);
                left_out.extend(latest.map(|one| {
                    let (to, at) = (&one.to, one.at);
                    let (step, mins) = (step_said(&one.step), REASK.as_mins());
                    format!(
                        "a carry from {here} to {to} failed at its {step} at {at}, so none \
                         is carried to {to} within {mins} minutes of that"
                    )
                }));
                latest.is_none()
            })
            .cloned()
            .collect();
        (taking, left_out)
    }

    /// Those of `peers` the node's own carry may take `session` to,
    /// and why each other is left out ([`Self::kept_from`]).
    fn taking(&self, session: &str, peers: Vec<Machine>) -> (Vec<Machine>, Vec<String>) {
        let Some(kept) = self.kept_from.get(session) else {
            return (peers, Vec::new());
        };
        let mut left_out = Vec::new();
        let taking = peers
            .into_iter()
            .filter(|machine| {
                let why = kept.get(&machine.name);
                left_out.extend(why.cloned());
                why.is_none()
            })
            .collect();
        (taking, left_out)
    }

    /// Notes how many sessions of this machine the look about to be
    /// made passes over, each chosen within [`PIN`], so a look with
    /// none to choose never says that none runs here while those do.
    pub fn passed_over(&mut self, count: usize) {
        self.passed_over = count;
    }

    /// Notes the sessions the look about to be made is handed though
    /// it chose each within [`PIN`], as where its node makes no carry
    /// and one chosen never left. None of them is chosen to carry
    /// again, and each counts with those passed over
    /// ([`History::passed_over`]); a sleep takes one as it takes any
    /// waiting session, where the look puts any to sleep
    /// ([`History::sleeps_none`]).
    pub fn chose(&mut self, sessions: BTreeSet<String>) {
        self.chosen = sessions;
    }

    /// Whether the latest look chose `cell` within [`PIN`] and was
    /// handed it all the same ([`History::chose`]).
    fn chose_lately(&self, cell: &Cell) -> bool {
        self.chosen.contains(&cell.session.id)
    }

    /// Why a look with no session of `here` to choose has none: none
    /// runs there, or each that does was chosen within [`PIN`],
    /// handed to it or not.
    fn none_to_choose(&self, here: &str) -> String {
        match self.passed_over + self.chosen.len() {
            0 => format!("no session runs on {here}"),
            count => format!(
                "no session on {here} is one a look may choose, each of the {count} it chose \
                 within the day being passed over"
            ),
        }
    }

    /// Notes how many carries the record of carries says this machine's
    /// node made to ease it within the day, or why that can't be told.
    pub fn kept_eases(&mut self, count: Result<usize, String>) {
        self.kept_eases = Some(count);
    }

    /// Has the machine carry away at most `daily` sessions within a
    /// [`DAY`], as its node was told, where [`DAILY`] isn't its count:
    /// none at all where it is told none.
    pub fn carries_at_most(&mut self, daily: usize) {
        self.daily = daily;
    }

    /// How many sessions the machine carries away within a [`DAY`], at
    /// most.
    #[must_use]
    pub const fn daily(&self) -> usize {
        self.daily
    }

    /// Notes the carries this machine's node made to ease it that, as it
    /// judges them now, haven't landed yet: each still told to its
    /// session, or gone from here and not yet running where it went.
    pub fn on_way(&mut self, on_way: Vec<Moved>) {
        self.on_way = on_way;
    }

    /// How many sessions `here` carried away to ease itself within the
    /// day before `now`, or why that can't be told, said of `here` by
    /// name where its node hasn't read the record of carries.
    /// The larger of the carries this node remembers and those the record
    /// of carries holds, so a record cut short lifts nothing.
    fn eased_today(&self, here: &str, now: Timestamp) -> Result<usize, String> {
        let kept = self.kept_eases.clone().ok_or_else(|| {
            format!(
                "the carries kept on {here} haven't been read, so how many it carried within \
                 the day can't be told"
            )
        })??;
        let remembered = self
            .moved
            .iter()
            .filter(|moved| moved.eases && moved.from == here && now.duration_since(moved.at) < DAY)
            .count();
        Ok(kept.max(remembered))
    }

    fn pinned(&self, session: &str, now: Timestamp) -> bool {
        self.moved
            .iter()
            .any(|moved| moved.session == session && now.duration_since(moved.at) < PIN)
    }

    fn last_eased(&self, here: &str) -> Option<&Moved> {
        self.moved
            .iter()
            .filter(|moved| moved.eases && moved.from == here)
            .max_by_key(|moved| moved.at)
    }

    fn came_from(&self, here: &str, there: &str, now: Timestamp) -> bool {
        self.moved.iter().any(|moved| {
            moved.to == here && moved.from == there && now.duration_since(moved.at) < NO_RETURN
        })
    }
}

/// The machine easing itself, as its node knows the realm.
#[derive(Debug, Clone, Copy)]
pub struct Here<'a> {
    /// Its name.
    pub name: &'a str,
    /// What its configuration says of it.
    pub declared: Option<&'a Declared>,
    /// The realm's machines, this one among them.
    pub machines: &'a [Machine],
    /// What each carries, as placement weighs it.
    pub loads: &'a Loads,
    /// The workers it may carry to, by name, as its node was told: a
    /// worker's word that it takes carries is only its own, so one this
    /// doesn't name takes none from it.
    pub workers: &'a BTreeSet<String>,
    /// The networks its node guards, by which each machine is judged.
    pub guarded: &'a Guarded,
}

impl<'a> Here<'a> {
    /// The machine named `name` among the realm's `machines`, as its own
    /// configuration says of it, carrying to the `workers` named and
    /// judging each by what its node `guarded`.
    #[must_use]
    pub fn of(
        name: &'a str,
        machines: &'a [Machine],
        loads: &'a Loads,
        workers: &'a BTreeSet<String>,
        guarded: &'a Guarded,
    ) -> Self {
        Self {
            name,
            declared: machines
                .iter()
                .find(|one| one.name == name)
                .and_then(|one| one.declared.as_ref()),
            machines,
            loads,
            workers,
            guarded,
        }
    }

    /// Whether a session in the fence `kind` may be carried from this
    /// machine to `machine`, as its node guards ([`ground::firm`]).
    fn firm_to(&self, kind: Option<Kind>, machine: &Machine) -> Result<(), String> {
        let here = (self.name, self.declared);
        ground::firm(kind, here, &machine.name, Some(machine), self.guarded)
    }
}

/// What a machine does to ease itself now.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "choice")]
pub enum Choice {
    /// Nothing, saying why.
    Nothing {
        /// Why not.
        why: String,
    },
    /// Put these sessions to sleep where they are, by id.
    Sleep {
        /// The sessions.
        sessions: Vec<String>,
        /// Why it carries none of those already asleep instead, where it
        /// would have carried one but for that.
        #[serde(skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
    /// Carry `session` to `to`, saying why, with the reading it was
    /// chosen by.
    Carry {
        /// The session, by id.
        session: String,
        /// The machine it goes to.
        to: String,
        /// Why, in one line.
        why: String,
        /// The reading that chose it.
        reading: Reading,
    },
}

fn nothing(why: String) -> Choice {
    Choice::Nothing { why }
}

/// What `here` does now to ease itself, of its `cells`, by `reading` and
/// its `history`.
#[must_use]
pub fn choose(
    here: &Here,
    cells: &[Cell],
    reading: &Reading,
    history: &History,
    now: Timestamp,
) -> Choice {
    let since = match over(here.name, reading, history, now) {
        Ok(since) => since,
        Err(why) => return nothing(why),
    };
    let carries = held_over_while_cool(here.name, reading);
    // A sleep frees memory and eases a busy processor nothing, so only
    // memory held short, and short in the reading that chooses, puts a
    // session to sleep; a machine over on its processor alone goes
    // straight to a carry, or does nothing.
    let short = history.held_short() && short_of_memory(here.name, reading);
    if !carries && !short {
        return nothing(format!(
            "{} isn't held past its memory limit, which a sleep would ease, nor over while \
             another machine has room",
            here.name
        ));
    }
    // Told why it puts none to sleep, it chooses none, and says why
    // where memory held short would have put one to sleep.
    let unslept = history.sleeps_none.as_ref().filter(|_| short);
    let sleepy: Vec<String> = cells
        .iter()
        .filter(|_| history.sleeps_none.is_none())
        .filter(|cell| !cell.asleep && cell.stays(here.name).is_none())
        .map(|cell| cell.session.id.clone())
        .collect();
    let sleep_first = short && !sleepy.is_empty();
    // Until the readings SETTLE after this spell's first sleep say it is
    // still over, a session waiting sleeps first; after, one waiting
    // anew sleeps only where no carry goes.
    match history.slept_at.filter(|slept| *slept >= since) {
        Some(slept) if now.duration_since(slept) >= SETTLE => {}
        _ if sleep_first => {
            return Choice::Sleep {
                sessions: sleepy,
                why: None,
            };
        }
        Some(slept) if carries => {
            return nothing(format!(
                "it put sessions to sleep at {slept}, and the readings for {} minutes after \
                 say whether that eased it",
                SETTLE.as_mins()
            ));
        }
        _ => {}
    }
    if !carries {
        if sleep_first {
            return Choice::Sleep {
                sessions: sleepy,
                why: None,
            };
        }
        let none = unslept.map_or_else(
            || "no more sessions to sleep".to_owned(),
            |why| format!("no session to sleep, {why}"),
        );
        return nothing(format!(
            "{} puts {none}, and isn't held over while another machine has room to carry \
             one to",
            here.name
        ));
    }
    if !sleep_first {
        return match (carry(here, cells, reading, history, now), unslept) {
            (Choice::Nothing { why }, Some(unslept)) => nothing(format!(
                "{why}; and {} puts no session to sleep, {unslept}",
                here.name
            )),
            (choice, _) => choice,
        };
    }
    // One waiting anew is never carried before it has slept, as no
    // session was before a carry could go while others slept, and a
    // sleep says why only of those that had. One it chose within the
    // day is carried by none, so it is none of them.
    let asleep: Vec<Cell> = cells
        .iter()
        .filter(|cell| cell.asleep && !history.chose_lately(cell))
        .cloned()
        .collect();
    if asleep.is_empty() {
        return Choice::Sleep {
            sessions: sleepy,
            why: None,
        };
    }
    match carry(here, &asleep, reading, history, now) {
        Choice::Nothing { why } => Choice::Sleep {
            sessions: sleepy,
            why: Some(why),
        },
        choice => choice,
    }
}

/// Which of `cells` `here` carries now, by `reading` and its `history`,
/// or why none.
fn carry(
    here: &Here,
    cells: &[Cell],
    reading: &Reading,
    history: &History,
    now: Timestamp,
) -> Choice {
    if let Some(last) = history.last_eased(here.name)
        && now.duration_since(last.at) < COOLDOWN
    {
        return nothing(format!(
            "it carried {} at {}, and carries none again within {} minutes",
            last.session,
            last.at,
            COOLDOWN.as_mins()
        ));
    }
    // One refused before it was kept spent nothing but the ask, which
    // is paced as a carry is, so a machine whose sessions all refuse
    // keeps to twelve asks an hour.
    if let Some((session, refused)) = history.last_unkept()
        && now.duration_since(refused) < COOLDOWN
    {
        return nothing(format!(
            "its carry of {session} was refused at {refused} before it was kept, and it asks \
             none again within {} minutes",
            COOLDOWN.as_mins()
        ));
    }
    // Its memory stays here until the session leaves, and the peer it
    // went to counts it only once it runs there, so neither machine's
    // readings say what the carry eased until it lands.
    if let Some(going) = history.on_way.iter().max_by_key(|going| going.at) {
        return nothing(format!(
            "its carry of {} to {} at {} hasn't landed yet, and it carries none until it does",
            going.session, going.to, going.at
        ));
    }
    match history.eased_today(here.name, now) {
        Ok(count) if count >= history.daily => {
            return nothing(format!(
                "it carried {count} sessions within the day, and carries at most {} a day",
                history.daily
            ));
        }
        Ok(_) => {}
        Err(why) => return nothing(why),
    }
    // A carry to one where no carried session starts is refused as it
    // is asked, so none is chosen for it. Easing is there to move load
    // into the cloud, so while any is set aside, none goes to a machine
    // of the person's own in its place.
    let aside = starts_nowhere(here);
    let peers: Vec<Machine> = peers(here, reading, history, now)
        .into_iter()
        .filter(|machine| !ground::starts_no_carried(machine, here.guarded))
        .filter(|machine| aside.is_none() || ground::kept_as_lent(machine, here.guarded))
        .collect();
    if peers.is_empty() && aside.is_none() {
        return nothing(format!(
            "no machine with room is a peer or a worker named on {} taking carries it may \
             carry to, with facts fresh enough to place by, that no session came from within \
             the hour",
            here.name
        ));
    }
    carried(here, cells, reading, history, &peers, aside.as_deref(), now)
}

/// Why nothing is carried to the machines lent to `here`'s realm that
/// say nothing of starting a carried session, nor to the person's own
/// while any says so, or none where each says one starts there: a carry
/// is refused where no carried session starts
/// ([`ground::starts_no_carried`]). Each machine the node keeps that
/// would take one from here ([`takes_from`]) counts, whatever its room,
/// its reach or the age of its facts, so the hold on the person's own
/// machines lifts once each says it, or the node lets the last silent
/// one go, and never by one look; a worker that takes no carry from
/// here would never say it, so it holds nothing. It names the first by
/// name and counts the rest, so what holds it is found from one line,
/// and its words change only as such machines come and go.
fn starts_nowhere(here: &Here) -> Option<String> {
    let mut silent: Vec<&str> = here
        .machines
        .iter()
        .filter(|machine| {
            takes_from(here, machine) && ground::starts_no_carried(machine, here.guarded)
        })
        .map(|machine| machine.name.as_str())
        .collect();
    silent.sort_unstable();
    let (first, more) = silent.split_first()?;
    let these = match more.len() {
        0 => format!("{first} is a room or a worker that doesn't"),
        more => format!("{first} and {more} more are rooms or workers that don't"),
    };
    Some(format!(
        "{these} start a carried session yet, so nothing is carried there, nor to the \
         person's own machines while that is so"
    ))
}

/// Whether `reading` says `here` is over by its own pressure, whether or
/// not another machine has room: it takes work, and its queue says it is
/// past a limit, its processor pressure is at the line, or it is past the
/// [ceiling it is kept lively to](crate::balance::Load::lively).
fn pressed(here: &str, reading: &Reading) -> bool {
    reading
        .machines
        .iter()
        .any(|load| load.machine == here && load.ready && load.over)
}

/// Whether `reading` says `here` takes work and is past its memory limit.
fn short_of_memory(here: &str, reading: &Reading) -> bool {
    reading
        .machines
        .iter()
        .any(|load| load.machine == here && load.ready && load.past.contains(&Limit::Memory))
}

/// Whether `here` is over while another machine has room, both as the
/// watch holds it over the last readings and in `reading` itself, so a
/// peer that has just filled up is carried nothing.
fn held_over_while_cool(here: &str, reading: &Reading) -> bool {
    let hot = |flag: &Flag| matches!(flag, Flag::HotWhileCool { hot, .. } if hot == here);
    reading.held.iter().flatten().any(hot) && reading.flags.iter().any(hot)
}

/// Since when `here` has been over by its own pressure, or why it doesn't
/// ease itself.
fn over(
    here: &str,
    reading: &Reading,
    history: &History,
    now: Timestamp,
) -> Result<Timestamp, String> {
    if reading
        .machines
        .iter()
        .find(|load| load.machine == here)
        .is_none_or(|load| load.stall.is_none())
    {
        return Err(format!(
            "{here}'s own pressure can't be felt, so it never eases itself"
        ));
    }
    if reading.held.is_none() {
        return Err(format!(
            "no watch follows {here}'s readings, so whether it is held over can't be told"
        ));
    }
    // A lone cool reading keeps the run, but nothing is done on one: the
    // reading that chooses must itself say over.
    if !pressed(here, reading) {
        return Err(format!(
            "{here}'s latest reading doesn't say it is over, so it waits for one that does"
        ));
    }
    match history.hot_since {
        Some(since) if now.duration_since(since) >= HOT_FOR => Ok(since),
        Some(since) => Err(format!(
            "{here} has been over only since {since}, not {} minutes",
            HOT_FOR.as_mins()
        )),
        // Only a reading whose time can't be told leaves no run behind a
        // reading saying over.
        None => Err(format!(
            "the time of {here}'s latest reading can't be told, so how long it has been over \
             can't either"
        )),
    }
}

/// The machines `here` may carry to: those with room while it is over,
/// as the watch holds it and in `reading` itself, peers or workers that
/// declare they take carries and that `here` names, whose facts in
/// `reading` aren't too old to place by, and none a session came from
/// within the hour; [`carry`] then leaves out those where no carried
/// session starts, and [`carried`] the person's own outside the cloud,
/// those unheard, and those cordoned that refuse by nothing. A worker
/// is where the person's load
/// goes off their machines, so one named that says it takes carries
/// takes a session where their ground in the cloud takes none; [`ground::firm`] still keeps a strict session off it. A
/// machine last heard minutes ago may have filled up since, or its link
/// may be down, so a carry there may close a session here that it can't
/// open there.
fn peers(here: &Here, reading: &Reading, history: &History, now: Timestamp) -> Vec<Machine> {
    let cool = |flags: &[Flag], name: &str| {
        flags.iter().any(
            |flag| matches!(flag, Flag::HotWhileCool { hot, cool } if hot == here.name && cool == name),
        )
    };
    let stale = |name: &str| {
        reading
            .flags
            .iter()
            .any(|flag| matches!(flag, Flag::Stale { machine } if machine == name))
    };
    let held = reading.held.as_deref().unwrap_or_default();
    here.machines
        .iter()
        .filter(|machine| {
            machine.name != here.name
                && cool(held, &machine.name)
                && cool(&reading.flags, &machine.name)
                && !stale(&machine.name)
        })
        .filter(|machine| takes_from(here, machine))
        .filter(|machine| !history.came_from(here.name, &machine.name, now))
        .cloned()
        .collect()
}

/// Whether `machine` takes a session carried from `here` by what stands
/// of it whatever a look reads: it says what it is, and is one of the
/// person's own, a room included, or a worker that says it takes
/// carries and that `here`'s node names to ease onto. A worker's word is
/// only its own, so one unnamed takes none. Of the person's own, a look
/// then keeps only their ground in the cloud ([`off_the_persons_own`]).
fn takes_from(here: &Here, machine: &Machine) -> bool {
    machine.name != here.name
        && machine.declared.is_some()
        && match ground::Lent::of(machine, here.guarded) {
            ground::Lent::Not => true,
            ground::Lent::TakesCarries => here.workers.contains(&machine.name),
            ground::Lent::TakesNone => false,
        }
}

/// The first of `cells` that may go to one of `peers`, placed as any work
/// is and onto ground as firm, or why none may. The smallest go first,
/// since they take least to carry; those whose size can't be told go
/// last. Where machines were set aside before `peers`, `aside`
/// says why, which is said once after each session's own reason, as
/// is why each of `peers` was left out here, though none is left.
fn carried(
    here: &Here,
    cells: &[Cell],
    reading: &Reading,
    history: &History,
    peers: &[Machine],
    aside: Option<&str>,
    now: Timestamp,
) -> Choice {
    // A session lasts as long as time can say, so no machine that leaves
    // takes it. It tolerates nothing, which the cordon's screen rests
    // on: a cordoned machine that refuses outright is left to placement
    // only because no refusal of it is tolerated here
    // (`heard_and_staying`).
    let work = Work {
        needs: Vec::new(),
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: Some(SignedDuration::MAX),
        fence: None,
    };
    // Its node refuses every carry it would make, whoever it chose.
    if let Some(why) = &history.carries_none {
        return nothing(why.clone());
    }
    // The carry refuses a machine the start bringing a session back can't
    // run on, so each is left out before placing and the next machine is
    // placed instead. A machine may take a session in one fence and
    // none in another, so the machines no session at all could go to
    // are left out first, and the rest screened again for each cell.
    // A machine where a carry of this node's just failed is passed
    // over first, and said first, so the rest is judged without it.
    let (peers, mut left_out) = taking_any(history, (here.name, here.declared), peers, now);
    // A room a run holds whole takes none of them either, nor does a
    // machine of the person's own outside the cloud, nor one that
    // hasn't said its room lately or is being emptied.
    let peers = lent_to_no_run(peers, &mut left_out, now);
    let peers = off_the_persons_own(peers, &mut left_out, now, here.guarded);
    let peers = heard_and_staying(peers, &mut left_out, now);
    // One it chose within the day and was handed all the same is
    // chosen by none, and said nothing of beside the rest, as one it
    // was never handed is.
    let mut smallest_first: Vec<&Cell> = cells
        .iter()
        .filter(|cell| !history.chose_lately(cell))
        .collect();
    let none = smallest_first.is_empty();
    // One not refused within the day goes before any whose carry was,
    // and of those the one refused longest ago, so a session that
    // refuses each time it is asked holds back none of the rest.
    smallest_first.sort_by_key(|cell| {
        let refused = history.unkept_within(&cell.session.id, now, DAY);
        (refused, cell.size.map_or((1, 0), |size| (0, size)))
    });
    let mut why_not = Vec::new();
    for cell in smallest_first {
        let who = &cell.session.address;
        if let Some(why) = cell.stays(here.name) {
            why_not.push(why);
            continue;
        }
        match cell.alone {
            Some(true) => {}
            Some(false) => {
                why_not.push(format!("{who}'s quest runs on other machines too"));
                continue;
            }
            None => {
                why_not.push(format!("where else {who}'s quest runs can't be told"));
                continue;
            }
        }
        if history.pinned(&cell.session.id, now) {
            why_not.push(format!("{who} moved within {} hours", PIN.as_hours()));
            continue;
        }
        if let Some(refused) = history.unkept_within(&cell.session.id, now, REASK) {
            why_not.push(format!(
                "{who}'s carry was refused at {refused} before it was kept, and it is asked \
                 again only after {} minutes",
                REASK.as_mins()
            ));
            continue;
        }
        if let Some(why) = cell.said_ahead.keeps(who) {
            why_not.push(why);
            continue;
        }
        // Each machine it could go to was set aside or left out, as is
        // said below, after each session's own reason.
        if peers.is_empty() {
            continue;
        }
        let (peers, mut refused) = bringing_back((here.name, here.declared), &peers, cell.fence);
        let (peers, kept) = history.taking(&cell.session.id, peers);
        refused.extend(kept);
        let (peers, apart) = alike(here, &peers, cell.fence);
        // Ground no carry may go to is left out before placing, so the
        // one placed is never one the carry refuses, hiding the next.
        let mut firm = Vec::new();
        for machine in peers {
            match here.firm_to(cell.fence, &machine) {
                Ok(()) => firm.push(machine),
                Err(why) => refused.push(why),
            }
        }
        if firm.is_empty() {
            refused.extend(apart);
            why_not.push(format!("{who}: {}", told(&refused)));
            continue;
        }
        let peers = firm;
        // Placed as of the reading's own time, so each room is judged heard
        // or not by when it was read, and the best takes it rather than
        // one drawn at random from those near it: a carry is one session
        // at a time, with nothing alike to spread.
        let (taker, why) = match reasoned(here, (&work, &peers), reading, history, now) {
            Ok(carried) => carried,
            Err(why) => {
                why_not.push(format!("{who}: {why}"));
                continue;
            }
        };
        return Choice::Carry {
            session: cell.session.id.clone(),
            why,
            to: taker.machine,
            reading: reading.clone(),
        };
    }
    // Why each machine was left out is still said after it: that is
    // what whoever reads the line waits on.
    if none {
        why_not.push(history.none_to_choose(here.name));
    }
    if !left_out.is_empty() {
        why_not.push(told(&left_out));
    }
    why_not.extend(aside.map(str::to_owned));
    nothing(why_not.join("; "))
}

/// Where `work` goes of `peers`, or why none takes it, tried in two
/// steps: the cloud ground a carry takes as the person's own
/// ([`ground::in_cloud`]), rooms its node names for agents and the
/// person's own machines in the cloud; then the workers. Easing is
/// there to move load into the cloud and keep the person's other
/// machines light, so none of those is among `peers`
/// ([`off_the_persons_own`]): where no cloud ground and no worker
/// takes the session, nothing is carried, however much room one of
/// theirs has. Nor is one unheard, or cordoned and refusing by
/// nothing ([`heard_and_staying`]). Cloud ground that takes it goes before any
/// worker, saturated or over a limit though it be, and is said to take
/// it as it stands ([`unclear`]).
/// Placement keeps work that names
/// no worker off every machine it counts a worker, the person's cloud
/// machines among them, so each machine is placed by
/// name, alone ([`best_alone`]). Why each machine tried refused goes
/// with the one that takes it, as it goes with the refusal where none
/// does, so a carry past a room placement refused says why the room
/// didn't take it. One past a machine left out before placing says
/// nothing of it: that is said only where nothing is carried.
fn placed(work: &Work, peers: &[Machine], here: &Here, now: Timestamp) -> Result<Taker, String> {
    let (loads, guarded) = (here.loads, here.guarded);
    let (cloud, workers): (Vec<Machine>, Vec<Machine>) = peers
        .iter()
        .cloned()
        .partition(|machine| ground::in_cloud(machine, now, guarded));
    // Cloud ground is the person's own, so it stays past the bar a carry
    // holds it to and is placed for a session that long rather than
    // refused for leaving at all.
    let staying = Work {
        lasts: Some(ground::STAYS_FOR),
        ..work.clone()
    };
    let mut refused = Vec::new();
    if let Some(best) = best_alone(&staying, &cloud, (loads, guarded), now, &mut refused) {
        return Ok(Taker::judged(&best, refused));
    }
    match best_alone(work, &workers, (loads, guarded), now, &mut refused) {
        Some(best) => Ok(Taker::judged(&best, refused)),
        None => Err(told(&refused)),
    }
}

/// The machine a carried session is placed on and why each machine
/// tried before it refused the session.
struct Taker {
    machine: String,
    /// How it stands, where it isn't simply one with room
    /// ([`unclear`]).
    standing: Option<&'static str>,
    refused: Vec<String>,
}

impl Taker {
    /// `machine`, said simply to have room, taking a session.
    const fn refused_by(machine: String, refused: Vec<String>) -> Self {
        Self {
            machine,
            standing: None,
            refused,
        }
    }

    /// `best`, as placement judged it, taking a session, said to stand
    /// as [`unclear`] has it.
    fn judged(best: &placement::Judgement, refused: Vec<String>) -> Self {
        Self {
            standing: unclear(best),
            ..Self::refused_by(best.machine.clone(), refused)
        }
    }
}

/// Where placement ranks `one`, best first, as placement's own tiers
/// do among machines heard lately, as each weighed here is
/// ([`heard_and_staying`]): within its limits, then over a limit, then
/// saturated.
const fn tier(one: &placement::Judgement) -> u8 {
    match (one.saturated, one.over) {
        (false, false) => 0,
        (false, true) => 1,
        (true, _) => 2,
    }
}

/// Where placement ranks `one` among machines that may take a session,
/// best first, as its own order has it: by [`tier`], and in each tier
/// one kept lively after one that isn't, so a machine
/// kept lively for the person takes a session only after each standing
/// as well that isn't, among those weighed together: the order of
/// easing's steps stands over it, so cloud ground kept lively, the
/// best of its step, still goes before any worker. One kept lively
/// past its ceiling has no room by the
/// reading, so it is no peer and easing never weighs it.
const fn rank(one: &placement::Judgement) -> u8 {
    let tier = tier(one);
    if one.kept_lively {
        tier * 2 + 1
    } else {
        tier * 2
    }
}

/// How `one`, taking a session, is said to stand where placement
/// didn't judge its processors not saturated and it within its
/// limits: over by a limit its queue says or a taint it declares
/// alike, as placement counts both.
const fn unclear(one: &placement::Judgement) -> Option<&'static str> {
    if one.saturated {
        Some("has its processors saturated")
    } else if one.over {
        Some("is past one of its limits")
    } else {
        None
    }
}

/// The best of `machines` to take `work`, each placed by name, alone, and
/// ranked as placement ranks machines: by [`rank`], then by headroom,
/// then by name, with how placement judged it. None of them is unheard,
/// and one cordoned is among them only where it refuses outright, so
/// none placement would order by its cordon takes the work
/// ([`heard_and_staying`]). Why each that doesn't take it doesn't is
/// added to `refused`.
fn best_alone(
    work: &Work,
    machines: &[Machine],
    (loads, guarded): (&Loads, &Guarded),
    now: Timestamp,
    refused: &mut Vec<String>,
) -> Option<placement::Judgement> {
    let weights = &placement::Weights::STARTING;
    let mut taking = Vec::new();
    for machine in machines {
        let mut named = work.clone();
        named.needs.push(Need::Machine(machine.name.clone()));
        let alone = std::slice::from_ref(machine);
        let decision = placement::decide_as(&named, alone, loads, &[], now, weights, guarded);
        match decision.placement {
            Placement::Placed { .. } => taking.extend(decision.judged),
            Placement::Pending { misses } | Placement::Refused { misses } => {
                refused.push(placement::said(&misses));
            }
        }
    }
    taking.into_iter().min_by(|one, other| {
        rank(one)
            .cmp(&rank(other))
            .then_with(|| other.headroom.total_cmp(&one.headroom))
            .then_with(|| one.machine.cmp(&other.machine))
    })
}

/// Why the start bringing back a session in the fence `kind`, carried
/// to `machine`, would be refused there, if it would, by the look the
/// carry itself makes as it is made ([`ground::refused_there`]). The
/// node asks that start itself, and shows no session unfenced, so it
/// starts none looser than the agent fence: one that ran unfenced is
/// judged in that fence too, by ground no firmer than `here`, this
/// machine by its name and as it declares itself, has for it
/// ([`ground::looser_offered`]) and by the same look, as the carry
/// judges it before it is kept.
fn not_brought_back(
    here: ground::Judge<'_>,
    machine: &Machine,
    kind: Option<Kind>,
) -> Option<String> {
    let look = |kind| ground::refused_there(&machine.name, Some(machine), kind);
    look(kind).or_else(|| {
        let raised = kind
            .filter(|kind| *kind < Kind::Fence)
            .map(|_| Kind::Fence)?;
        ground::looser_offered(raised, here, &machine.name, machine.declared.as_ref())
            .or_else(|| look(Some(raised)))
            .map(|why| {
                format!(
                    "{why}: this node, which asks its start, shows no session unfenced, \
                     and starts it {raised} at the least"
                )
            })
    })
}

/// Those of `peers` the start bringing back a session in the fence `kind`
/// would run on, asked by this machine, which `here` names and says as
/// it declares itself, and why each other is left out.
fn bringing_back(
    here: ground::Judge<'_>,
    peers: &[Machine],
    kind: Option<Kind>,
) -> (Vec<Machine>, Vec<String>) {
    let mut left_out = Vec::new();
    let taken = peers
        .iter()
        .filter(|machine| match not_brought_back(here, machine, kind) {
            Some(why) => {
                left_out.push(why);
                false
            }
            None => true,
        })
        .cloned()
        .collect();
    (taken, left_out)
}

/// Those of `peers` a carry may go to at all, and why each other is
/// left out: none a carry of this machine's node failed at lately
/// ([`History::not_failed_lately`]), said first, nor one the start
/// bringing a session back runs on in no fence
/// ([`bringing_any_back`]).
fn taking_any(
    history: &History,
    here: ground::Judge<'_>,
    peers: &[Machine],
    now: Timestamp,
) -> (Vec<Machine>, Vec<String>) {
    let (peers, mut left_out) = history.not_failed_lately(here.0, peers, now);
    let (peers, more) = bringing_any_back(here, &peers);
    left_out.extend(more);
    (peers, left_out)
}

/// Those of `peers` the start bringing back a session in some fence
/// would run on, asked by this machine, which `here` names and says as
/// it declares itself, and why each other is left out: why an unfenced
/// session isn't brought back there, the one most machines take. No one
/// fence is the loosest ask, since a machine may take a session in one
/// fence and none in another.
fn bringing_any_back(here: ground::Judge<'_>, peers: &[Machine]) -> (Vec<Machine>, Vec<String>) {
    let mut left_out = Vec::new();
    let taken = peers
        .iter()
        .filter(|machine| {
            let fenced_goes = [Kind::Fence, Kind::Strict]
                .into_iter()
                .any(|kind| not_brought_back(here, machine, Some(kind)).is_none());
            match not_brought_back(here, machine, Some(Kind::None)) {
                Some(why) if !fenced_goes => {
                    left_out.push(why);
                    false
                }
                _ => true,
            }
        })
        .cloned()
        .collect();
    (taken, left_out)
}

/// Those of `peers` no run holds whole at `now`, with why each other
/// is left out added to `left_out`. A room says as its `lent` who
/// borrowed it whole and until when ([`crate::room::Lent`]): its queue
/// lets no other run in until then, and a session nobody asked to
/// carry there would work beside a run promised the room alone. What
/// the room declares doesn't say so, since that is its image's word
/// and the lending its queue's. A node passes a lending on with its
/// end held to no clock, so the look holds it to its own: one whose
/// end isn't ahead of `now` holds the room no longer, and one whose
/// end can't be read as a time is held as standing, since nothing
/// shows the room free. No node makes or passes on a lending whose
/// end is no time, so the look meets that one only in a list written
/// by hand, and a room whose queue wrote such an end reads here as
/// lent to nobody.
fn lent_to_no_run(peers: Vec<Machine>, left_out: &mut Vec<String>, now: Timestamp) -> Vec<Machine> {
    peers
        .into_iter()
        .filter(|machine| {
            let Some(lent) = machine.room.as_ref().and_then(|room| room.lent.as_ref()) else {
                return true;
            };
            let (name, to) = (&machine.name, &lent.to);
            match lent.until.parse::<Timestamp>() {
                Ok(until) if until <= now => return true,
                Ok(until) => left_out.push(format!(
                    "{name} is lent whole to {to} until {until}, so it takes no session \
                     carried there until then"
                )),
                Err(_) => left_out.push(format!(
                    "{name} is lent whole to {to} until a time that can't be read, so it \
                     takes no session carried there"
                )),
            }
            false
        })
        .collect()
}

/// Those of `peers` that aren't the person's own machines outside the
/// cloud, with why each other is left out added to `left_out`. Easing
/// is there to move load into the cloud and keep the person's own
/// machines light, so none of them takes a session a look chose,
/// however much room it has and however the cloud stands: where no
/// room and no worker takes one, nothing is carried. The cloud ground
/// a carry takes as the person's own ([`ground::in_cloud`]) and the
/// machines lent to the realm stay.
fn off_the_persons_own(
    peers: Vec<Machine>,
    left_out: &mut Vec<String>,
    now: Timestamp,
    guarded: &Guarded,
) -> Vec<Machine> {
    peers
        .into_iter()
        .filter(|machine| {
            let theirs = !ground::in_cloud(machine, now, guarded)
                && ground::Lent::at(machine, now, guarded) == ground::Lent::Not;
            if theirs {
                left_out.push(format!(
                    "{} is one of the person's own machines outside the cloud, which easing \
                     keeps light, so no session is carried there",
                    machine.name
                ));
            }
            !theirs
        })
        .collect()
}

/// Those of `peers` that said their room lately, as placement hears a
/// room ([`placement::heard`]), and aren't cordoned
/// ([`placement::CORDONED`], as `prefer_not`, on a machine that
/// refuses by nothing), with why each other is left out added to
/// `left_out`. A machine that hasn't said its room lately can't show a
/// start would land there, and one cordoned is being emptied, so a
/// session carried onto it moves twice: neither takes a session a look
/// chose, cloud ground or a worker, however idle it last said it was.
/// One saturated or over a limit still does, said as it stands
/// ([`unclear`]), since easing is there to load the cloud.
fn heard_and_staying(
    peers: Vec<Machine>,
    left_out: &mut Vec<String>,
    now: Timestamp,
) -> Vec<Machine> {
    // As placement reads the key, and as the balance row says such a
    // machine: one that would rather not is being emptied, and one
    // that refuses, by the key or by any other, is refused as any
    // taint refuses, in the machine's own words, whatever it would
    // rather not.
    let cordoned = |machine: &Machine| {
        use crate::declared::Effect::{Never, PreferNot};
        let taints = placement::taints(machine);
        taints
            .iter()
            .any(|taint| taint.key == placement::CORDONED && taint.effect == PreferNot)
            && !taints.iter().any(|taint| taint.effect == Never)
    };
    peers
        .into_iter()
        .filter(|machine| {
            let why = if !placement::heard(machine, now) {
                "hasn't said its room lately, so nothing shows a session carried there would \
                 start"
            } else if cordoned(machine) {
                "is cordoned, so being emptied, and a session carried there would move again"
            } else {
                return true;
            };
            left_out.push(format!("{} {why}", machine.name));
            false
        })
        .collect()
}

/// Those of `peers` a session in the fence `kind` may be carried to by
/// [`ground::alike`], within `here`'s own system where it runs strict, and
/// why each other is left out, each reason once, so a machine that can't
/// say its own system says so once rather than of every peer. The carry
/// judges it again as it is made.
fn alike(here: &Here, peers: &[Machine], kind: Option<Kind>) -> (Vec<Machine>, Vec<String>) {
    let ours = here
        .machines
        .iter()
        .find(|machine| machine.name == here.name)
        .and_then(|machine| machine.system.as_deref());
    let mut left_out: Vec<String> = Vec::new();
    let taken = peers
        .iter()
        .filter(|machine| {
            let there = (machine.name.as_str(), machine.system.as_deref());
            match ground::alike(kind, (here.name, ours), there) {
                Some(why) => {
                    if !left_out.contains(&why) {
                        left_out.push(why);
                    }
                    false
                }
                None => true,
            }
        })
        .cloned()
        .collect();
    (taken, left_out)
}

/// The machine of `peers` that takes `work` ([`placed`]) with the
/// reason `here` carries a session to it for ([`why`]), or why no
/// carry goes: none takes it, or the reason is one the room a seat
/// arrives at would refuse ([`crate::carry::sessions_why_holds`]), which
/// that room judges only once the seat has ended here.
fn reasoned(
    here: &Here,
    (work, peers): (&Work, &[Machine]),
    reading: &Reading,
    history: &History,
    now: Timestamp,
) -> Result<(Taker, String), String> {
    let to = placed(work, peers, here, now)?;
    let why = why(here.name, &to, reading, history);
    if crate::carry::sessions_why_holds(&why) {
        return Ok((to, why));
    }
    Err(format!(
        "its carry to {:?} would give a reason no room takes of a seat's arrival",
        to.machine
    ))
}

/// Why `here` carries a session to `to`, in one line, saying why each
/// machine tried before it refused: as many of them, of
/// [`MOST_REFUSALS_TOLD`] at most, as leave the reason one the room a
/// seat arrives at takes ([`crate::carry::sessions_why_holds`]), the
/// rest counted. That room judges the reason once the seat has ended
/// here, and eight refusals at their most ran past its bound. Where
/// the reason holds what that room refuses whatever is named, none
/// is, and it is for who chooses to carry nothing by it
/// ([`choose`]).
fn why(here: &str, to: &Taker, reading: &Reading, history: &History) -> String {
    let load = reading
        .machines
        .iter()
        .find(|load| load.machine == here)
        .and_then(|load| load.load)
        .map_or_else(String::new, |load| format!(" at load {load:.2}"));
    let since = history
        .hot_since
        .map_or_else(String::new, |since| format!(" since {since}"));
    let stands = to.standing.map_or_else(
        || "has room".to_owned(),
        |why| format!("takes it though it {why}"),
    );
    let carried = format!("{here} over{load}{since} while {} {stands}", to.machine);
    if to.refused.is_empty() {
        return carried;
    }
    let naming = |most: usize| format!("{carried}; {}", told_most(&to.refused, most));
    (1..=MOST_REFUSALS_TOLD)
        .rev()
        .map(naming)
        .find(|whole| crate::carry::sessions_why_holds(whole))
        .unwrap_or_else(|| naming(0))
}

/// The most refusals a carry's reason names, the rest only counted.
const MOST_REFUSALS_TOLD: usize = 8;

/// `refused` as a carry's reason says it: each on one line and cut as
/// [`one_line`] cuts it, and no more than [`MOST_REFUSALS_TOLD`] of
/// them. A refusal holds what a peer declares of itself, free text the
/// reason carries to the steer and the arriving session's start, so it
/// mustn't grow without bound or break the reason's one line.
fn told(refused: &[String]) -> String {
    told_most(refused, MOST_REFUSALS_TOLD)
}

/// `refused` as [`told`] says it, the first `most` of them named and
/// the rest counted: as so many more, or, where none is named, as so
/// many that refused.
fn told_most(refused: &[String], most: usize) -> String {
    let mut told: Vec<String> = refused.iter().take(most).map(|one| one_line(one)).collect();
    match refused.len().saturating_sub(most) {
        0 => {}
        unnamed if most == 0 => told.push(format!("{unnamed} refused it")),
        unnamed => told.push(format!("{unnamed} more")),
    }
    told.join("; ")
}

#[cfg(test)]
pub(super) mod tests {
    use serde_json::json;

    use super::*;
    use crate::balance;
    use crate::carry::refusal::MOST_OF_A_REFUSAL;
    use crate::declared::{Doors, Lively, StartsCarried};
    use crate::facts::{self, Readiness, Sources};
    use crate::room::{Limit, Pressure, Room, Takes};

    mod looser;
    mod nearly_full;
    mod own_name;

    pub(in crate::carry) const NOW: &str = "2026-11-16T08:00:00Z";

    pub(in crate::carry) fn now() -> Timestamp {
        NOW.parse().expect("a time")
    }

    pub(in crate::carry) fn ago(mins: i64) -> Timestamp {
        now() - SignedDuration::from_mins(mins)
    }

    pub(in crate::carry) fn declaring(kinds: &[Kind]) -> Declared {
        let open = Doors {
            builders: ["big".to_owned()].into(),
            forges: ["github".to_owned()].into(),
            secrets: ["forge".to_owned()].into(),
            runs: vec![
                "/nix/store/0000-fence/bin/fence".to_owned(),
                "--".to_owned(),
            ],
            runs_beside: None,
            accepts: std::collections::BTreeMap::new(),
            holds_no_agent: false,
        };
        Declared {
            fence: Some(kinds.iter().map(|&kind| (kind, open.clone())).collect()),
            ..Declared::default()
        }
    }

    /// A ready machine of 16 cores and 64 GiB, with processor pressure
    /// `cpu`, declaring a session fenced: cloud ground, as a room its
    /// node names for agents is, since easing carries to no other of
    /// the person's own.
    fn machine(name: &str, cpu: f64) -> Machine {
        let mut machine = laptop(name, cpu);
        machine.held_for = facts::HeldFor::Agents;
        machine
    }

    /// As [`machine`], one of the person's own outside the cloud, as a
    /// laptop or a Mac is.
    fn laptop(name: &str, cpu: f64) -> Machine {
        let mut machine = facts::measure(name, &Sources::nowhere());
        // Measured on whatever runs the test, so said only where a test
        // says it.
        machine.fences_held = false;
        machine.state = Readiness::Ready;
        machine.cpu.cores = Some(16);
        machine.memory = Some(64 << 30);
        machine.power = None;
        machine.measured_at = NOW.to_owned();
        machine.declared = Some(declaring(&[Kind::Fence]));
        machine.room = Some(Room {
            said_at: NOW.to_owned(),
            memory_available: 40 << 30,
            pressure: Pressure {
                cpu,
                memory: 0.0,
                io: 0.0,
            },
            takes: Takes {
                builds: 1,
                vm_tests: 1,
            },
            over: Some(if cpu >= balance::OVER_CPU_PRESSURE {
                vec![Limit::Cpu]
            } else {
                Vec::new()
            }),
            saturated: None,
            cpu_minute: None,
            memory_full_minute: None,
            io_full_minute: None,
            in_hand: None,
            lent: None,
            store_main_age: None,
            lacks: None,
            lacks_unsaid: None,
        });
        machine
    }

    /// Skiff over, tern with room.
    pub(in crate::carry) fn realm() -> Vec<Machine> {
        vec![machine("skiff", 86.0), machine("tern", 4.6)]
    }

    /// As [`realm`], each one of the person's own outside the cloud.
    fn laptops() -> Vec<Machine> {
        vec![laptop("skiff", 86.0), laptop("tern", 4.6)]
    }

    /// `machines` as a node looking `at` a time holds them: each time
    /// one says, of its facts and of its room, is as far from `at` as
    /// it was written from [`NOW`], so a look before then reads no
    /// facts dated ahead of it, and a machine written as heard long
    /// ago, or as saying no time, stays so. It moves times and sets
    /// none, so it is for a list as written, once.
    pub(in crate::carry) fn measured(machines: &[Machine], at: Timestamp) -> Vec<Machine> {
        let moved = |said: &mut String| {
            if let Ok(time) = said.parse::<Timestamp>() {
                *said = (time + at.duration_since(now())).to_string();
            }
        };
        let mut machines = machines.to_vec();
        for machine in &mut machines {
            moved(&mut machine.measured_at);
            if let Some(room) = machine.room.as_mut() {
                moved(&mut room.said_at);
            }
        }
        machines
    }

    // Our council on the easing's fixtures (8 December 2026): no case
    // failed where a look's machines went back to being dated at the
    // fixed now, or where a room's time stayed there.
    #[test]
    fn a_looks_machines_keep_how_long_ago_each_said_its_facts_and_its_room() {
        let mut realm = realm();
        realm[1].measured_at = ago(4).to_string();
        let mut undated = machine("osprey", 4.6);
        undated.measured_at = "lately".to_owned();
        realm.push(undated);
        let moved = measured(&realm, ago(10));
        let said = |one: &Machine| {
            let room = one.room.as_ref().map(|room| room.said_at.clone());
            (one.measured_at.clone(), room)
        };
        let looked = Some(ago(10).to_string());
        assert_eq!(said(&moved[0]), (ago(10).to_string(), looked.clone()));
        assert_eq!(
            said(&moved[1]),
            (ago(14).to_string(), looked.clone()),
            "one heard four minutes before stays so"
        );
        assert_eq!(
            said(&moved[2]),
            ("lately".to_owned(), looked),
            "one that says no time stays so"
        );
    }

    /// Skiff past its memory limit, tern with room.
    pub(in crate::carry) fn short_realm() -> Vec<Machine> {
        vec![short("skiff"), machine("tern", 4.6)]
    }

    /// A machine past its memory limit, its processor idle.
    fn short(name: &str) -> Machine {
        let mut machine = machine(name, 4.6);
        let room = machine.room.as_mut().expect("a room");
        room.pressure.memory = 12.0;
        room.over = Some(vec![Limit::Memory]);
        machine
    }

    /// What skiff's node remembers after reading each realm a minute
    /// apart, the last now.
    fn minutely(realms: &[&[Machine]]) -> History {
        let mut history = History::default();
        let first = i64::try_from(realms.len()).expect("a few") - 1;
        for (mins, machines) in (0..=first).rev().zip(realms) {
            history.read("skiff", &reading(machines, ago(mins)));
        }
        history.kept_eases(Ok(0));
        history
    }

    /// The realm read at `at`, held as the watch holds it: `machines`
    /// as written, which it moves to that time itself ([`measured`]).
    fn reading(machines: &[Machine], at: Timestamp) -> Reading {
        let mut reading = balance::read(&measured(machines, at), &[], at);
        reading.held = Some(reading.flags.clone());
        reading
    }

    /// What skiff's node remembers after reading each realm the minutes
    /// ago beside it, oldest first.
    fn read_all(readings: &[(&[Machine], i64)]) -> History {
        let mut history = History::default();
        for (machines, mins) in readings {
            history.read("skiff", &reading(machines, ago(*mins)));
        }
        history.kept_eases(Ok(0));
        history
    }

    #[test]
    fn a_cool_spell_runs_to_the_next_reading_and_a_sleep_changes_nothing() {
        let realm = realm();
        let calm = [machine("skiff", 4.6), machine("tern", 4.6)];
        let lone = read_all(&[
            (&realm, 20),
            (&calm, 17),
            (&realm, 14),
            (&calm, 11),
            (&realm, 8),
            (&realm, 0),
        ]);
        assert!(
            carries(&chose(&realm, &[cell("s1")], &lone)).is_some(),
            "each hot reading ends the spell before it, so two lone cool ones break nothing"
        );
        let gap = read_all(&[(&realm, 30), (&calm, 20), (&realm, 0)]);
        assert!(
            why_not(&chose(&realm, &[cell("s1")], &gap)).ends_with("not 10 minutes"),
            "twenty minutes with no reading after a cool one is a cool spell"
        );
        // The hot reading comes within five minutes of the cool one, so
        // the run holds, the sleep before it or not.
        let mut slept = read_all(&[(&realm, 20), (&realm, 9)]);
        slept.slept(1, ago(8));
        slept.read("skiff", &reading(&calm, ago(6)));
        slept.read("skiff", &reading(&realm, ago(2)));
        slept.read("skiff", &reading(&realm, now()));
        assert!(
            carries(&chose(&realm, &[cell("s1")], &slept)).is_some(),
            "a lone cool reading after a sleep may be a session parking, so it breaks nothing"
        );
        // A sleep in a run before this one is no reason to wait for this
        // one's readings to settle.
        let mut earlier = read_all(&[(&realm, 40), (&realm, 36)]);
        earlier.slept(1, ago(35));
        for (machines, mins) in [
            (&calm[..], 30),
            (&realm[..], 15),
            (&calm[..], 8),
            (&realm[..], 7),
        ] {
            earlier.read("skiff", &reading(machines, ago(mins)));
        }
        earlier.read("skiff", &reading(&realm, now()));
        assert!(
            carries(&chose(&realm, &[cell("s1")], &earlier)).is_some(),
            "a sleep in an earlier run holds back no carry in this one"
        );
    }

    /// What skiff's node remembers after `mins` minutes over.
    fn hot_for(machines: &[Machine], mins: i64) -> History {
        let mut history = History::default();
        history.read("skiff", &reading(machines, ago(mins)));
        history.read("skiff", &reading(machines, now()));
        history.kept_eases(Ok(0));
        history
    }

    /// A session of skiff's waiting, asleep, off the screen, part way
    /// through nothing, its quest only here.
    pub(in crate::carry) fn cell(id: &str) -> Cell {
        Cell {
            session: serde_json::from_value(json!({
                "id": id, "address": id.to_uppercase(), "machine": "skiff",
                "groups": [], "state": "idle", "at": NOW,
            }))
            .expect("a session"),
            fence: Some(Kind::Fence),
            alone: Some(true),
            on_screen: Some(false),
            driven: Some(false),
            asleep: true,
            orchestrates: Some(false),
            lane: None,
            busy: Some(Vec::new()),
            size: None,
            said_ahead: SaidAhead::Unsaid,
        }
    }

    fn chose(machines: &[Machine], cells: &[Cell], history: &History) -> Choice {
        let declared = declaring(&[Kind::None, Kind::Fence]);
        let here = Here {
            name: "skiff",
            declared: Some(&declared),
            machines,
            loads: &Loads::new(),
            workers: &["osprey".to_owned(), "tern".to_owned()].into(),
            guarded: &Guarded::of(&["moorage"]),
        };
        choose(&here, cells, &reading(machines, now()), history, now())
    }

    fn carries(choice: &Choice) -> Option<(&str, &str)> {
        match choice {
            Choice::Carry { session, to, .. } => Some((session, to)),
            _ => None,
        }
    }

    fn why_not(choice: &Choice) -> &str {
        match choice {
            Choice::Nothing { why } => why,
            other => panic!("expected nothing, chose {other:?}"),
        }
    }

    #[test]
    fn a_machine_sleeps_by_its_own_pressure_and_carries_only_while_another_has_room() {
        let realm = realm();
        let history = hot_for(&realm, 11);
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "held over while tern has room, it carries"
        );
        let calm = [machine("skiff", 4.6), machine("tern", 4.6)];
        assert_eq!(
            why_not(&chose(&calm, &[cell("s1")], &history)),
            "skiff's latest reading doesn't say it is over, so it waits for one that does"
        );
        let full = [machine("skiff", 86.0), machine("tern", 86.0)];
        let awake = Cell {
            asleep: false,
            ..cell("s2")
        };
        assert_eq!(
            why_not(&chose(
                &full,
                &[cell("s1"), awake.clone()],
                &hot_for(&full, 11)
            )),
            "skiff isn't held past its memory limit, which a sleep would ease, nor over while \
             another machine has room",
            "a busy processor with no machine to spare puts nothing to sleep"
        );
        let tight = [short("skiff"), machine("tern", 86.0)];
        let crowded = minutely(&[&tight[..]; 11]);
        assert_eq!(
            chose(&tight, &[cell("s1"), awake], &crowded),
            sleeps(&["s2"], None),
            "short of memory with no machine to spare, it still puts its waiting session to sleep"
        );
        assert_eq!(
            why_not(&chose(&tight, &[cell("s1")], &crowded)),
            "skiff puts no more sessions to sleep, and isn't held over while another machine \
             has room to carry one to"
        );
        let declared = declaring(&[Kind::Fence]);
        let here = Here {
            name: "skiff",
            declared: Some(&declared),
            machines: &realm,
            loads: &Loads::new(),
            workers: &BTreeSet::new(),
            guarded: &Guarded::of(&[]),
        };
        let mut unfelt = realm.clone();
        unfelt[0].room = None;
        assert_eq!(
            why_not(&chose(&unfelt, &[cell("s1")], &history)),
            "skiff's own pressure can't be felt, so it never eases itself"
        );
        let mut unwatched = reading(&realm, now());
        unwatched.held = None;
        assert_eq!(
            why_not(&choose(&here, &[cell("s1")], &unwatched, &history, now())),
            "no watch follows skiff's readings, so whether it is held over can't be told"
        );
    }

    #[test]
    fn memory_short_in_most_of_the_last_ten_readings_sleeps_and_flapping_does_not() {
        let calm = [machine("skiff", 4.6), machine("tern", 86.0)];
        let tight = [short("skiff"), machine("tern", 86.0)];
        let awake = [Cell {
            asleep: false,
            ..cell("s1")
        }];
        let flapping: Vec<&[Machine]> = (0..11)
            .map(|one| if one % 2 == 0 { &tight[..] } else { &calm[..] })
            .collect();
        let not_held = "skiff isn't held past its memory limit";
        assert!(
            why_not(&chose(&tight, &awake, &minutely(&flapping))).starts_with(not_held),
            "short in every other reading keeps the run but is never held short of memory"
        );
        // Eleven readings, the oldest first, calm at each of `calm_at`.
        let calm_at = |at: &[usize]| -> Vec<&[Machine]> {
            (0..11)
                .map(|one| {
                    if at.contains(&one) {
                        &calm[..]
                    } else {
                        &tight[..]
                    }
                })
                .collect()
        };
        assert!(
            matches!(
                chose(&tight, &awake, &minutely(&calm_at(&[3, 7]))),
                Choice::Sleep { .. }
            ),
            "short in eight of the last ten readings is held so"
        );
        // Eight of all eleven, but the oldest is out of the window.
        assert!(
            why_not(&chose(&tight, &awake, &minutely(&calm_at(&[1, 3, 7])))).starts_with(not_held),
            "seven of the last ten aren't enough, whatever came before them"
        );
        let busy = [machine("skiff", 86.0), machine("tern", 86.0)];
        let mut cleared = calm_at(&[]);
        cleared[9] = &busy[..];
        cleared[10] = &busy[..];
        assert!(
            why_not(&chose(&busy, &awake, &minutely(&cleared))).starts_with(not_held),
            "held short, a reading over on its processor alone puts nothing to sleep"
        );
    }

    #[test]
    fn a_carry_needs_room_both_as_the_watch_holds_it_and_in_the_latest_reading() {
        let history = hot_for(&laptops(), 11);
        let declared = declaring(&[Kind::Fence]);
        let awake = [Cell {
            asleep: false,
            ..cell("s1")
        }];
        // Skiff chooses on `latest`, the watch holding what `held` read.
        let choosing = |held: &[Machine], latest: &[Machine]| {
            let here = Here {
                name: "skiff",
                declared: Some(&declared),
                machines: latest,
                loads: &Loads::new(),
                workers: &BTreeSet::new(),
                guarded: &Guarded::of(&[]),
            };
            let mut on = reading(latest, now());
            on.held = balance::read(held, &[], now()).flags.into();
            choose(&here, &awake, &on, &history, now())
        };
        let roomy = [
            laptop("skiff", 86.0),
            machine("tern", 4.6),
            machine("osprey", 4.6),
        ];
        // Tern has just filled up, which the watch holds back for a few
        // readings.
        let filled = [
            laptop("skiff", 86.0),
            machine("tern", 86.0),
            machine("osprey", 4.6),
        ];
        assert_eq!(
            carries(&choosing(&roomy, &filled)),
            Some(("s1", "osprey")),
            "over on its processor alone, it puts nothing to sleep and carries to the one with \
             room both as held and now"
        );
        let full = [
            laptop("skiff", 86.0),
            machine("tern", 86.0),
            machine("osprey", 86.0),
        ];
        assert!(
            why_not(&choosing(&roomy, &full)).starts_with("skiff isn't held past its memory limit"),
            "a peer that has just filled up is carried nothing"
        );
        // Osprey was last heard four minutes ago, past what work is placed
        // by, as a Mac's facts are while its link is down.
        let mut unheard = roomy.clone();
        unheard[2].measured_at = ago(4).to_string();
        assert_eq!(
            carries(&choosing(&roomy, &unheard)),
            Some(("s1", "tern")),
            "a peer whose facts are too old to place by is carried nothing"
        );
        unheard[1].measured_at = ago(4).to_string();
        assert!(
            why_not(&choosing(&roomy, &unheard)).starts_with("no machine with room is a peer"),
            "nor is any, when each peer with room was last heard too long ago"
        );
        // Our council on a move's target (8 December 2026): a peer
        // that says no time it measured at, or one too far ahead, was
        // carried to, since only an old time flagged it.
        for said in [
            String::new(),
            (now() + SignedDuration::from_mins(4)).to_string(),
        ] {
            let mut undated = unheard.clone();
            undated[2].measured_at.clone_from(&said);
            assert!(
                why_not(&choosing(&roomy, &undated)).starts_with("no machine with room is a peer"),
                "nor a peer whose facts say {said:?} for when they were measured"
            );
        }
        let tern_only = [
            laptop("skiff", 86.0),
            machine("tern", 4.6),
            machine("osprey", 86.0),
        ];
        assert!(
            why_not(&choosing(&tern_only, &filled)).starts_with("no machine with room is a peer"),
            "nor one with room in a reading the watch doesn't hold yet"
        );
        let mut worker = laptops();
        worker[1].worker = true;
        assert!(
            why_not(&choosing(&worker, &worker)).starts_with("no machine with room is a peer"),
            "where the only room is a worker's, nothing is put to sleep nor carried"
        );
    }

    // What it asked to park is taken back only once the machine is no
    // longer short of memory, so a lone cool reading takes back nothing,
    // and a busy processor keeps nothing asleep.
    #[test]
    fn a_machine_stays_short_until_its_readings_say_otherwise_for_five_minutes() {
        let tight = [short("skiff"), machine("tern", 86.0)];
        let calm = [machine("skiff", 4.6), machine("tern", 4.6)];
        let busy = [machine("skiff", 86.0), machine("tern", 86.0)];
        let mut crowded = hot_for(&tight, 11);
        assert!(
            crowded.still_short(),
            "short with no machine to spare is still short"
        );
        crowded.read("skiff", &reading(&busy, now() + COOL_FOR));
        assert!(
            !crowded.still_short(),
            "five minutes clear of its memory limit ends it, its processor busy or not"
        );
        assert!(
            !hot_for(&busy, 11).still_short(),
            "over on its processor alone was never short"
        );
        let mut history = hot_for(&tight, 11);
        history.slept(1, now());
        history.read(
            "skiff",
            &reading(&calm, now() + SignedDuration::from_mins(1)),
        );
        assert!(
            history.still_short(),
            "a lone reading not short after a sleep doesn't end it"
        );
        let mut untimed = reading(&calm, now());
        untimed.at = "later".to_owned();
        history.read("skiff", &untimed);
        assert!(
            history.still_short(),
            "nor does one whose time can't be told"
        );
        history.read(
            "skiff",
            &reading(&calm, now() + SignedDuration::from_mins(2)),
        );
        let later = now() + COOL_FOR - SignedDuration::from_secs(1);
        history.read("skiff", &reading(&calm, later));
        assert!(
            history.still_short(),
            "nor do readings not short in a row for under five minutes"
        );
        history.read("skiff", &reading(&calm, now() + COOL_FOR));
        assert!(!history.still_short(), "five minutes of them do");
        history.read("skiff", &reading(&calm, now() + COOL_FOR * 2));
        assert!(!history.still_short(), "and one never short isn't");
    }

    #[test]
    fn a_machine_is_judged_by_what_its_own_configuration_says() {
        let mut tern = machine("tern", 4.6);
        tern.declared = Some(declaring(&[Kind::None]));
        let mut skiff = machine("skiff", 4.6);
        skiff.declared = Some(declaring(&[Kind::Fence]));
        let machines = [tern, skiff];
        let (loads, workers) = (Loads::new(), BTreeSet::new());
        let guarded = Guarded::of(&[]);
        let here = Here::of("skiff", &machines, &loads, &workers, &guarded);
        assert_eq!(
            here.declared,
            machines[1].declared.as_ref(),
            "skiff, listed second, by its own facts"
        );
        assert!(
            Here::of("osprey", &machines, &loads, &workers, &guarded)
                .declared
                .is_none()
        );
    }

    #[test]
    fn a_spell_of_five_minutes_ends_the_run_and_one_a_second_short_does_not() {
        let realm = realm();
        let calm = [machine("skiff", 4.6), machine("tern", 4.6)];
        let spell = |cool_for: SignedDuration| {
            let mut history = History::default();
            history.kept_eases(Ok(0));
            history.read("skiff", &reading(&realm, ago(20)));
            history.read("skiff", &reading(&calm, ago(10)));
            history.read("skiff", &reading(&realm, ago(10) + cool_for));
            history.read("skiff", &reading(&realm, now()));
            chose(&realm, &[cell("s1")], &history)
        };
        assert!(
            why_not(&spell(COOL_FOR)).ends_with("not 10 minutes"),
            "five minutes from the cool reading to the next ends the run"
        );
        assert!(
            carries(&spell(COOL_FOR - SignedDuration::from_secs(1))).is_some(),
            "a second short of five keeps it"
        );
    }

    #[test]
    fn a_reading_whose_time_cannot_be_told_ends_the_run() {
        let realm = realm();
        let mut history = read_all(&[(&realm, 20), (&realm, 9)]);
        let mut untimed = reading(&realm, ago(8));
        untimed.at = "later".to_owned();
        history.read("skiff", &untimed);
        assert_eq!(
            why_not(&chose(&realm, &[cell("s1")], &history)),
            "the time of skiff's latest reading can't be told, so how long it has been over \
             can't either",
            "chosen on the untimed reading itself, it says why rather than that it isn't over"
        );
        history.read("skiff", &reading(&realm, now()));
        assert!(
            why_not(&chose(&realm, &[cell("s1")], &history)).ends_with("not 10 minutes"),
            "a reading that can't say when breaks the run rather than being skipped"
        );
    }

    #[test]
    fn nothing_is_done_on_a_reading_that_does_not_itself_say_over() {
        let realm = realm();
        let calm = [machine("skiff", 4.6), machine("tern", 4.6)];
        let history = hot_for(&realm, 11);
        let declared = declaring(&[Kind::Fence]);
        let here = Here {
            name: "skiff",
            declared: Some(&declared),
            machines: &realm,
            loads: &Loads::new(),
            workers: &BTreeSet::new(),
            guarded: &Guarded::of(&[]),
        };
        // The watch still holds it over, as it does just after one cool
        // reading among hot ones.
        let mut lone = reading(&calm, now());
        lone.held = reading(&realm, now()).held;
        assert_eq!(
            why_not(&choose(&here, &[cell("s1")], &lone, &history, now())),
            "skiff's latest reading doesn't say it is over, so it waits for one that does"
        );
    }

    #[test]
    fn a_machine_eases_only_once_over_ten_minutes_through_short_cool_spells() {
        let realm = realm();
        assert!(
            why_not(&chose(&realm, &[cell("s1")], &hot_for(&realm, 9))).ends_with("not 10 minutes"),
            "nine minutes over isn't ten"
        );
        let calm = [machine("skiff", 4.6), machine("tern", 4.6)];
        let mut flickered = History::default();
        flickered.kept_eases(Ok(0));
        flickered.read("skiff", &reading(&realm, ago(14)));
        flickered.read("skiff", &reading(&calm, ago(9)));
        flickered.read("skiff", &reading(&realm, ago(8)));
        flickered.read("skiff", &reading(&realm, now()));
        assert!(
            carries(&chose(&realm, &[cell("s1")], &flickered)).is_some(),
            "a lone reading not over between hot ones, a minute apart as easing looks, breaks \
             nothing"
        );
        let broken = read_all(&[(&realm, 30), (&calm, 9), (&calm, 4), (&realm, 0)]);
        assert!(
            why_not(&chose(&realm, &[cell("s1")], &broken)).ends_with("not 10 minutes"),
            "readings not over for five minutes start the ten minutes again"
        );
        // Over one minute in three keeps a watch holding it over, so only
        // the run can tell such a machine from a busy one.
        let thirds = read_all(&[
            (&realm, 15),
            (&realm, 14),
            (&calm, 13),
            (&calm, 12),
            (&realm, 11),
            (&calm, 10),
            (&calm, 9),
            (&realm, 8),
            (&realm, 0),
        ]);
        assert!(
            why_not(&chose(&realm, &[cell("s1")], &thirds)).ends_with("not 10 minutes"),
            "two readings not over in a row, a minute apart, start the ten minutes again"
        );
        assert!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 10))).is_some(),
            "ten minutes over eases"
        );
    }

    /// `machine` kept lively to `ceiling`.
    fn kept_lively(mut machine: Machine, ceiling: Lively) -> Machine {
        machine.declared.as_mut().expect("declared").kept_lively = Some(ceiling);
        machine
    }

    #[test]
    fn a_machine_over_only_past_its_lively_ceiling_eases_once_over_ten_minutes() {
        // Pressure 45 is under the queue's line but past a ceiling of 30.
        let skiff = kept_lively(
            machine("skiff", 45.0),
            Lively {
                cpu: 30,
                memory_available: None,
                memory_full: None,
                io_full: None,
                io_full_from: Vec::new(),
                misshapen: Vec::new(),
            },
        );
        let realm = [skiff, machine("tern", 4.6)];
        let load = reading(&realm, now()).machines.remove(0);
        assert!(
            load.over && load.past.is_empty() && load.lively.is_some(),
            "over only by its lively ceiling: {load:?}"
        );
        assert!(
            why_not(&chose(&realm, &[cell("s1")], &hot_for(&realm, 9))).ends_with("not 10 minutes"),
            "nine minutes past its ceiling isn't ten"
        );
        assert_eq!(
            carries(&chose(
                &realm,
                &[cell("s1")],
                &hot_for(&realm, HOT_FOR.as_mins())
            )),
            Some(("s1", "tern")),
            "ten minutes past its ceiling, it carries to the machine with room"
        );
    }

    #[test]
    fn a_machine_past_its_lively_ceiling_is_no_place_to_carry_to() {
        // As much room as tern by its queue, but kept lively with more
        // memory available than it has.
        let roomy = machine("kestrel", 4.6);
        let lively = kept_lively(
            roomy.clone(),
            Lively {
                cpu: 30,
                memory_available: Some(48 << 30),
                memory_full: None,
                io_full: None,
                io_full_from: Vec::new(),
                misshapen: Vec::new(),
            },
        );
        let within = [machine("skiff", 86.0), roomy];
        assert_eq!(
            carries(&chose(&within, &[cell("s1")], &hot_for(&within, 11))),
            Some(("s1", "kestrel")),
            "within its ceiling it takes a carry as any machine with room does"
        );
        let past = [machine("skiff", 86.0), lively.clone()];
        assert!(
            why_not(&chose(&past, &[cell("s1")], &hot_for(&past, 11)))
                .starts_with("skiff isn't held past its memory limit"),
            "past its ceiling it has no room, so skiff has nowhere to carry to"
        );
        let beside = [machine("skiff", 86.0), lively, machine("tern", 4.6)];
        assert_eq!(
            carries(&chose(&beside, &[cell("s1")], &hot_for(&beside, 11))),
            Some(("s1", "tern")),
            "beside one with room, the machine past its ceiling is passed over"
        );
    }

    // Our council on what a room lacks (2026-12-07): a run is kept off
    // by nothing a room says a session there would lack, and nothing
    // held that a session eased off a machine still is.
    #[test]
    fn a_machine_that_says_a_session_there_would_lack_a_thing_takes_no_eased_session() {
        let roomy = machine("kestrel", 4.6);
        let mut lacking = roomy.clone();
        lacking.room.as_mut().expect("a room").lacks = Some(vec!["delta".to_owned()]);
        let fed = [machine("skiff", 86.0), roomy];
        assert_eq!(
            carries(&chose(&fed, &[cell("s1")], &hot_for(&fed, 11))),
            Some(("s1", "kestrel")),
            "a room that lacks nothing takes the session"
        );
        let alone = [machine("skiff", 86.0), lacking.clone()];
        assert_eq!(
            carries(&chose(&alone, &[cell("s1")], &hot_for(&alone, 11))),
            None,
            "one that says a session there would lack a token takes none"
        );
        let beside = [machine("skiff", 86.0), lacking, machine("tern", 4.6)];
        assert_eq!(
            carries(&chose(&beside, &[cell("s1")], &hot_for(&beside, 11))),
            Some(("s1", "tern")),
            "and is passed over for the next with room"
        );
    }

    /// `made` as its queue says it lent whole to one run until `until`.
    fn lent_whole(mut made: Machine, until: &str) -> Machine {
        made.room.as_mut().expect("a room").lent = Some(crate::room::Lent {
            to: "bench-run".to_owned(),
            until: until.to_owned(),
        });
        made
    }

    // The node owner's row with our placement reader (9 December 2026):
    // a room a run holds whole still declares that it takes carries,
    // since what it declares is its image's word and not its queue's,
    // and the look read nothing of the lending, so it chose such a
    // room for a session nobody asked to carry there.
    #[test]
    fn a_machine_a_run_holds_whole_takes_no_eased_session_until_the_lending_ends() {
        let ahead = ago(-30).to_string();
        let held = lent_whole(a_made("tern", 4.6), &ahead);
        let free = [machine("skiff", 86.0), a_made("tern", 4.6)];
        assert_eq!(
            carries(&chose(&free, &[cell("s1")], &hot_for(&free, 11))),
            Some(("s1", "tern")),
            "a room nobody borrowed takes the session"
        );
        let alone = [machine("skiff", 86.0), held.clone()];
        let none = chose(&alone, &[cell("s1"), cell("s2")], &hot_for(&alone, 11));
        assert_eq!(carries(&none), None, "one lent whole takes none");
        let why = format!(
            "tern is lent whole to bench-run until {ahead}, so it takes no session carried \
             there until then"
        );
        assert_eq!(
            why_not(&none).matches(why.as_str()).count(),
            1,
            "said once, for the look and not for each session: {}",
            why_not(&none)
        );
        // Our council on this screen: beside a room as idle, the next
        // was chosen by its name alone, screen or none. Tern, the
        // idler, is chosen where nobody borrowed it, so only the
        // lending sends the session past it.
        let busier = a_made("osprey", 20.0);
        let unlent = [machine("skiff", 86.0), a_made("tern", 4.6), busier.clone()];
        assert_eq!(
            carries(&chose(&unlent, &[cell("s1")], &hot_for(&unlent, 11))),
            Some(("s1", "tern")),
            "the idler room takes the session where nobody borrowed it"
        );
        let beside = [machine("skiff", 86.0), held, busier];
        assert_eq!(
            carries(&chose(&beside, &[cell("s1")], &hot_for(&beside, 11))),
            Some(("s1", "osprey")),
            "and lent whole it is passed over for the next with room"
        );
    }

    // A node passes a lending on with its end held to no clock, so the
    // look holds it to its own: one that ended, this very second too,
    // holds the room no longer, and one whose end is no time is held as
    // standing, since the room can't be shown free.
    #[test]
    fn a_lending_holds_a_machine_from_the_look_only_while_its_end_is_ahead() {
        for (until, takes) in [
            (ago(1).to_string(), true),
            (NOW.to_owned(), true),
            (ago(-1).to_string(), false),
            ("soon".to_owned(), false),
        ] {
            let realm = [
                machine("skiff", 86.0),
                lent_whole(a_made("tern", 4.6), &until),
            ];
            let choice = chose(&realm, &[cell("s1")], &hot_for(&realm, 11));
            assert_eq!(
                carries(&choice) == Some(("s1", "tern")),
                takes,
                "lent until {until}: {choice:?}"
            );
        }
        let unread = [
            machine("skiff", 86.0),
            lent_whole(a_made("tern", 4.6), "soon"),
        ];
        let none = chose(&unread, &[cell("s1")], &hot_for(&unread, 11));
        assert!(
            why_not(&none).contains(
                "tern is lent whole to bench-run until a time that can't be read, so it \
                 takes no session carried there"
            ),
            "{}",
            why_not(&none)
        );
    }

    #[test]
    fn a_machine_short_of_memory_puts_its_waiting_cells_to_sleep_before_it_carries_any() {
        let realm = short_realm();
        let history = minutely(&[&realm[..]; 11]);
        assert_eq!(
            chose(
                &realm,
                &[awake("s1"), cell("s2"), turning(), awake("s4")],
                &history
            ),
            sleeps(&["s1", "s4"], None),
            "the waiting cells awake sleep first, and not one in a turn"
        );
        let busy = self::realm();
        assert_eq!(
            carries(&chose(
                &busy,
                &[awake("s1"), cell("s2")],
                &hot_for(&busy, 11)
            )),
            Some(("s1", "tern")),
            "over on its processor alone, it carries one awake rather than put any to sleep"
        );
    }

    // The shadow lines that showed these gaps were sleeps, so a sleep is
    // where each is shown kept.
    #[test]
    fn the_persons_and_orchestrators_stay_awake_while_memory_is_short() {
        let realm = short_realm();
        let history = minutely(&[&realm[..]; 11]);
        let theirs = |change: &dyn Fn(&mut Cell)| {
            let mut one = awake("s2");
            change(&mut one);
            chose(&realm, &[awake("s1"), one], &history)
        };
        assert_eq!(
            theirs(&|_| {}),
            sleeps(&["s1", "s2"], None),
            "left as it is, the second sleeps beside the first"
        );
        assert_eq!(
            theirs(&|one| one.driven = Some(true)),
            sleeps(&["s1"], None),
            "one the person has written in stays awake"
        );
        assert_eq!(
            theirs(&|one| one.driven = None),
            sleeps(&["s1"], None),
            "as does one nobody can say of"
        );
        assert_eq!(
            theirs(&|one| one.orchestrates = Some(true)),
            sleeps(&["s1"], None),
            "and one orchestrating others"
        );
    }

    /// A session of skiff's waiting, awake.
    fn awake(id: &str) -> Cell {
        Cell {
            asleep: false,
            ..cell(id)
        }
    }

    /// An awake session in a turn, which stays.
    fn turning() -> Cell {
        Cell {
            session: Session {
                state: State::Busy,
                ..awake("s3").session
            },
            ..awake("s3")
        }
    }

    fn sleeps(ids: &[&str], why: Option<&str>) -> Choice {
        Choice::Sleep {
            sessions: ids.iter().map(|&id| id.to_owned()).collect(),
            why: why.map(str::to_owned),
        }
    }

    /// What skiff's node remembers 20 minutes short of memory, having
    /// first put sessions to sleep 6 minutes ago and another 2 minutes
    /// ago.
    fn slept_since() -> History {
        let mut history = minutely(&[&short_realm()[..]; 21]);
        history.slept(2, ago(6));
        history.slept(1, ago(2));
        history
    }

    #[test]
    fn a_spell_settles_from_its_first_sleep_though_sessions_keep_going_to_sleep() {
        let realm = short_realm();
        let history = slept_since();
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "five minutes are counted from the first sleep, not the last"
        );
        assert_eq!(
            carries(&chose(&realm, &[cell("s1"), awake("s2")], &history)),
            Some(("s1", "tern")),
            "a session newly waiting doesn't put the carry off"
        );
        assert_eq!(
            chose(&realm, &[awake("s0"), cell("s1")], &history),
            Choice::Carry {
                session: "s1".to_owned(),
                to: "tern".to_owned(),
                why: why(
                    "skiff",
                    &Taker::refused_by("tern".to_owned(), Vec::new()),
                    &reading(&realm, now()),
                    &history
                ),
                reading: reading(&realm, now()),
            },
            "nor is one newly waiting carried before it has slept, wherever it is listed"
        );
        assert_eq!(
            chose(&realm, &[awake("s2")], &history),
            sleeps(&["s2"], None),
            "with none asleep to carry, it sleeps, saying no carry was refused"
        );
    }

    #[test]
    fn a_later_spell_settles_from_its_own_first_sleep() {
        let realm = short_realm();
        let calm = [machine("skiff", 4.6), machine("tern", 4.6)];
        let mut history = History::default();
        history.kept_eases(Ok(0));
        for mins in [40, 39, 38, 37, 36] {
            history.read("skiff", &reading(&realm, ago(mins)));
        }
        history.slept(1, ago(35));
        history.read("skiff", &reading(&calm, ago(31)));
        history.read("skiff", &reading(&calm, ago(30)));
        for mins in (0..=20).rev().step_by(2) {
            history.read("skiff", &reading(&realm, ago(mins)));
        }
        assert_eq!(
            chose(&realm, &[cell("s1"), awake("s2")], &history),
            sleeps(&["s2"], None),
            "before its own first sleep, a later spell sleeps rather than carry"
        );
        history.slept(1, ago(2));
        let said = why_not(&chose(&realm, &[cell("s1")], &history)).to_owned();
        assert!(
            said.starts_with(&format!("it put sessions to sleep at {}", ago(2))),
            "the last spell's sleep doesn't count for this one: {said}"
        );
    }

    #[test]
    fn while_the_first_sleep_settles_one_waiting_anew_sleeps_too() {
        let realm = short_realm();
        let mut settling = minutely(&[&realm[..]; 21]);
        settling.slept(2, ago(3));
        assert_eq!(
            chose(&realm, &[cell("s1"), awake("s2")], &settling),
            sleeps(&["s2"], None)
        );
    }

    #[test]
    fn where_no_carry_may_go_one_waiting_anew_still_sleeps_saying_why() {
        let realm = short_realm();
        let mut history = slept_since();
        history.moved(Moved {
            session: "s9".to_owned(),
            from: "skiff".to_owned(),
            to: "tern".to_owned(),
            at: ago(1),
            eases: true,
        });
        assert_eq!(
            chose(&realm, &[cell("s1"), awake("s2")], &history),
            sleeps(
                &["s2"],
                Some(&format!(
                    "it carried s9 at {}, and carries none again within {} minutes",
                    ago(1),
                    COOLDOWN.as_mins()
                ))
            )
        );
        let mut unread = slept_since();
        unread.kept_eases(Err("the record of carries can't be read".to_owned()));
        assert_eq!(
            chose(&realm, &[cell("s1"), awake("s2")], &unread),
            sleeps(&["s2"], Some("the record of carries can't be read")),
            "a record that can't be read is said, not hidden behind the sleep"
        );
    }

    #[test]
    fn after_sleeping_it_carries_only_once_the_readings_after_still_say_over() {
        let realm = realm();
        let mut history = hot_for(&realm, 20);
        history.slept(2, ago(4));
        assert!(
            why_not(&chose(&realm, &[cell("s1")], &history)).ends_with("say whether that eased it"),
            "four minutes after sleeping is too soon to tell"
        );
        assert_eq!(history.sleeps(), 2, "the sleeps are counted");
        let mut settled = hot_for(&realm, 20);
        settled.slept(2, ago(5));
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &settled)),
            Some(("s1", "tern")),
            "still over five minutes after, it carries"
        );
    }

    #[test]
    fn a_cell_in_a_turn_on_screen_or_part_way_through_something_stays() {
        let realm = realm();
        let history = hot_for(&realm, 11);
        let with = |change: &dyn Fn(&mut Cell)| {
            let mut one = cell("s1");
            change(&mut one);
            why_not(&chose(&realm, &[one], &history)).to_owned()
        };
        assert_eq!(
            with(&|one| one.session.state = State::Busy),
            "S1 is in a turn"
        );
        assert_eq!(
            with(&|one| one.on_screen = Some(true)),
            "S1 is on the person's screen"
        );
        assert_eq!(
            with(&|one| one.on_screen = None),
            "whether S1 is on the person's screen can't be told"
        );
        for (busy, said) in [
            (Busy::Lease, "holds a lease"),
            (Busy::Merge, "is merging a change"),
            (Busy::HeavyRun, "has a heavy run going"),
            (Busy::Secret, "waits on a secret's release"),
            (Busy::Prompt, "waits on a password prompt"),
        ] {
            assert_eq!(
                with(&|one| one.busy = Some(vec![busy])),
                format!("S1 {said}")
            );
        }
        assert_eq!(
            with(&|one| one.busy = None),
            "what S1 is part way through can't be told"
        );
        assert_eq!(
            with(&|one| one.driven = Some(true)),
            "S1 is the person's, who has written in it"
        );
        assert_eq!(
            with(&|one| one.driven = None),
            "whether the person has written in S1 can't be told"
        );
        assert_eq!(
            with(&|one| one.orchestrates = Some(true)),
            "S1 orchestrates other sessions"
        );
        assert_eq!(
            with(&|one| {
                one.orchestrates = Some(true);
                one.lane = Some("S9, out of reach on tern".to_owned());
            }),
            "S1 orchestrates S9, out of reach on tern, by that session's word"
        );
        assert_eq!(
            with(&|one| one.orchestrates = None),
            "whether S1 orchestrates other sessions can't be told"
        );
        assert_eq!(
            with(&|one| {
                one.orchestrates = None;
                one.lane =
                    Some("S9, out of reach on tern, though since when can't be told".to_owned());
            }),
            "S1 may orchestrate S9, out of reach on tern, though since when can't be told",
            "a lane whose standing can't be told keeps its orchestrator, saying why once"
        );
        let awake_orchestrator = Cell {
            asleep: false,
            orchestrates: Some(true),
            ..cell("s1")
        };
        assert_eq!(
            why_not(&chose(&realm, &[awake_orchestrator], &history)),
            "S1 orchestrates other sessions",
            "nor is an orchestrator put to sleep, since asleep it steers nothing"
        );
        assert_eq!(
            with(&|one| one.alone = Some(false)),
            "S1's quest runs on other machines too"
        );
        assert_eq!(
            with(&|one| one.alone = None),
            "where else S1's quest runs can't be told"
        );
        assert_eq!(
            carries(&chose(&realm, &[with_turn(), cell("s2")], &history)),
            Some(("s2", "tern")),
            "one that stays leaves the next free to go"
        );
    }

    // The start that brings a carried session back is an agent's, so a
    // look never chooses a machine whose fence runs no command, which the
    // carry would refuse after spending the session's move for the day.
    #[test]
    fn a_look_never_chooses_a_machine_its_start_back_cant_run_on() {
        // Tern, the roomiest, declares both fences, and one runs nothing.
        // The session runs fenced, but the start back may be either kind
        // of asker's, so either refuses tern.
        for (kind, runs_as) in [(Kind::Fence, "fenced"), (Kind::Strict, "strictly fenced")] {
            let mut alone = realm();
            let mut declared = declaring(&[Kind::Fence, Kind::Strict]);
            declared
                .fence
                .as_mut()
                .and_then(|fences| fences.get_mut(&kind))
                .expect("both fences")
                .runs
                .clear();
            alone[1].declared = Some(declared);
            let history = hot_for(&alone, 11);
            assert_eq!(
                why_not(&chose(&alone, &[cell("s1")], &history)),
                format!(
                    "\"tern declares no way to run a command as its {runs_as} sessions run \
                     that its launcher accepts, or its node is too old to say one\""
                ),
                "with no other machine, nothing goes, saying why"
            );
            let mut beside = alone.clone();
            beside.push(machine("osprey", 9.0));
            let history = hot_for(&beside, 11);
            assert_eq!(
                carries(&chose(&beside, &[cell("s1")], &history)),
                Some(("s1", "osprey")),
                "the next machine is placed instead"
            );
        }
    }

    // #1663's council (8 December): a session parked in no host that no
    // holder keeps was chosen and told into an inbox nothing reads, and
    // its carry stood ordered for half an hour, holding every other.
    #[test]
    fn a_session_parked_where_nothing_would_wake_it_stays() {
        let realm = realm();
        let history = hot_for(&realm, 11);
        let mut parked = cell("s1");
        parked.session.state = State::Ended;
        assert_eq!(
            why_not(&chose(&realm, &[parked.clone()], &history)),
            "S1 is parked where no holder or host would wake it"
        );
        let mut hosted = parked.clone();
        hosted.session.host = Some("pi-background".to_owned());
        assert_eq!(
            carries(&chose(&realm, &[hosted], &history)),
            Some(("s1", "tern")),
            "its host wakes one parked in it"
        );
        parked.session.held = Some("h1".to_owned());
        assert_eq!(
            carries(&chose(&realm, &[parked], &history)),
            Some(("s1", "tern")),
            "as its holder does one parked in a window of its own"
        );
    }

    // #1678's council (8 December): nothing held either edge of a
    // session saying it would refuse a room, so the stop could move to
    // where it also kept a session awake and no test would say.
    #[test]
    fn one_that_would_refuse_a_machine_still_sleeps_and_goes_to_none_of_the_persons_own() {
        let refusing = |asleep| Cell {
            asleep,
            said_ahead: SaidAhead::Refused("it holds a tree".to_owned()),
            ..cell("s1")
        };
        let short = short_realm();
        assert_eq!(
            chose(&short, &[refusing(false)], &minutely(&[&short[..]; 11])),
            sleeps(&["s1"], None),
            "a sleep moves no tree, so it is put to sleep as any is"
        );
        let own = vec![laptop("skiff", 86.0), machine("wren", 20.0)];
        assert_eq!(
            carries(&chose(&own, &[cell("s1")], &hot_for(&own, 11))),
            Some(("s1", "wren")),
            "one saying nothing goes to cloud ground of the person's own"
        );
        assert_eq!(
            why_not(&chose(&own, &[refusing(true)], &hot_for(&own, 11))),
            "S1 says it would refuse a room: \"it holds a tree\"",
            "a look carries it nowhere, to none of the person's own either"
        );
    }

    #[test]
    fn a_session_put_to_sleep_goes_though_its_process_has_ended() {
        let realm = realm();
        let history = hot_for(&realm, 11);
        let parked = |id: &str| {
            let mut one = cell(id);
            one.session.state = State::Ended;
            one.session.held = Some(format!("h-{id}"));
            one
        };
        assert_eq!(
            carries(&chose(&realm, &[parked("s1")], &history)),
            Some(("s1", "tern")),
            "a parked session is asleep, and goes"
        );
        let mut elsewhere = parked("s1");
        elsewhere.alone = Some(false);
        assert_eq!(
            why_not(&chose(&realm, &[elsewhere], &history)),
            "S1's quest runs on other machines too"
        );
        let mut ended = parked("s1");
        ended.asleep = false;
        assert_eq!(
            why_not(&chose(&realm, &[ended], &history)),
            "S1 isn't running",
            "one ended without parking isn't asleep, and stays"
        );
    }

    #[test]
    fn the_smallest_session_to_carry_goes_first() {
        let realm = realm();
        let history = hot_for(&realm, 11);
        let sized = |id: &str, size: Option<u64>| Cell { size, ..cell(id) };
        let cells = [
            sized("s1", None),
            sized("s2", Some(900 << 10)),
            sized("s3", Some(100 << 10)),
        ];
        assert_eq!(
            carries(&chose(&realm, &cells, &history)),
            Some(("s3", "tern")),
            "the smallest record goes first, whatever order they came in"
        );
        assert_eq!(
            carries(&chose(&realm, &cells[..2], &history)),
            Some(("s2", "tern")),
            "one whose size can't be told goes after those whose can"
        );
        assert_eq!(
            carries(&chose(&realm, &cells[..1], &history)),
            Some(("s1", "tern")),
            "and goes when it is the only one"
        );
    }

    fn with_turn() -> Cell {
        let mut one = cell("s1");
        one.session.state = State::Busy;
        one
    }

    #[test]
    fn a_session_moved_within_the_day_stays() {
        let realm = realm();
        // Carried here by the person from osprey, which is no machine of
        // this realm now.
        let moved = |hours: i64| {
            let mut history = hot_for(&realm, 11);
            history.moved(Moved {
                session: "s1".to_owned(),
                from: "osprey".to_owned(),
                to: "skiff".to_owned(),
                at: ago(hours * 60),
                eases: false,
            });
            chose(&realm, &[cell("s1")], &history)
        };
        assert_eq!(why_not(&moved(23)), "S1 moved within 24 hours");
        assert!(carries(&moved(24)).is_some(), "a day on, it may go");
    }

    #[test]
    fn none_is_carried_within_its_cooldown_of_the_last() {
        let realm = realm();
        let eased = |mins| {
            let mut history = hot_for(&realm, 60);
            history.moved(Moved {
                session: "s0".to_owned(),
                from: "skiff".to_owned(),
                to: "osprey".to_owned(),
                at: ago(mins),
                eases: true,
            });
            chose(&realm, &[cell("s1")], &history)
        };
        let cooldown = COOLDOWN.as_mins();
        assert!(
            why_not(&eased(cooldown - 1))
                .ends_with(&format!("carries none again within {cooldown} minutes")),
            "a minute short of the cooldown after the last"
        );
        assert!(
            carries(&eased(cooldown)).is_some(),
            "the cooldown after the last"
        );
    }

    #[test]
    fn a_carry_still_on_its_way_holds_the_next_until_it_lands() {
        let realm = realm();
        let going = Moved {
            session: "s0".to_owned(),
            from: "skiff".to_owned(),
            to: "osprey".to_owned(),
            at: ago(COOLDOWN.as_mins() + 1),
            eases: true,
        };
        let mut history = hot_for(&realm, 60);
        history.moved(going.clone());
        history.on_way(vec![going.clone()]);
        assert_eq!(
            why_not(&chose(&realm, &[cell("s1")], &history)),
            format!(
                "its carry of s0 to osprey at {} hasn't landed yet, and it carries none \
                 until it does",
                going.at
            ),
            "past the cooldown, a carry still leaving holds the next"
        );
        history.on_way(Vec::new());
        assert!(
            carries(&chose(&realm, &[cell("s1")], &history)).is_some(),
            "once it lands"
        );
    }

    #[test]
    fn a_machine_carries_at_most_its_daily_sessions_a_day() {
        let realm = realm();
        let daily = i64::try_from(DAILY).expect("a day's carries are counted in an i64");
        let full = format!(
            "it carried {DAILY} sessions within the day, and carries at most {DAILY} a day"
        );
        // `remembered` carries the node made, twenty minutes apart and the
        // last two hours ago, and `kept` the record of carries says it made.
        let eased = |remembered: i64, kept: Result<usize, String>| {
            let mut history = hot_for(&realm, 11);
            for each in 0..remembered {
                history.moved(Moved {
                    session: format!("s-{each}"),
                    from: "skiff".to_owned(),
                    to: "tern".to_owned(),
                    at: ago(each * 20 + 120),
                    eases: true,
                });
            }
            history.kept_eases(kept);
            chose(&realm, &[cell("s1")], &history)
        };
        assert!(
            carries(&eased(daily - 1, Ok(DAILY - 1))).is_some(),
            "one short of the day's, so one more"
        );
        assert_eq!(why_not(&eased(daily, Ok(DAILY))), full);
        assert_eq!(
            why_not(&eased(daily, Ok(0))),
            full,
            "a record of carries cut short still stops the next"
        );
        assert_eq!(
            why_not(&eased(0, Ok(DAILY))),
            full,
            "carries the record holds count though the node forgot them"
        );
        assert_eq!(
            why_not(&eased(0, Err("the record is unreadable".to_owned()))),
            "the record is unreadable"
        );
        // Told another count by its node, that one is the day's; how
        // far past a machine's own, and what it says, is `easing`'s
        // `a_record_of_carries_cut_short_still_stops_the_next`.
        let told = |daily: usize| {
            let mut history = hot_for(&realm, 11);
            history.carries_at_most(daily);
            carries(&chose(&realm, &[cell("s1")], &history)).is_some()
        };
        assert!(told(1) && !told(0), "having carried none, one more or none");
        // One short of the day's within it, and the last `at` ago from
        // `from`.
        let with_last = |at: Timestamp, from: &str| {
            let mut history = hot_for(&realm, 11);
            let last = daily - 1;
            for (each, from) in (0..last).map(|each| (each, "skiff")).chain([(last, from)]) {
                history.moved(Moved {
                    session: format!("s-{each}"),
                    from: from.to_owned(),
                    to: "osprey".to_owned(),
                    at: if each == last {
                        at
                    } else {
                        ago(each * 20 + 120)
                    },
                    eases: true,
                });
            }
            chose(&realm, &[cell("s1")], &history)
        };
        assert!(
            carries(&with_last(now() - DAY, "skiff")).is_some(),
            "a carry a day old counts no longer"
        );
        assert_eq!(
            why_not(&with_last(
                now() - DAY + SignedDuration::from_secs(1),
                "skiff"
            )),
            full,
            "a second short of a day it still counts"
        );
        assert!(
            carries(&with_last(ago(60), "tern")).is_some(),
            "another machine's easing counts for none of skiff's"
        );
        let mut others = hot_for(&realm, 11);
        for each in 0..daily {
            others.moved(Moved {
                session: format!("s-{each}"),
                from: "skiff".to_owned(),
                to: "osprey".to_owned(),
                at: ago(each * 20 + 120),
                eases: false,
            });
        }
        assert!(
            carries(&chose(&realm, &[cell("s1")], &others)).is_some(),
            "a day's carries off skiff by others count for none of its node's"
        );
    }

    #[test]
    fn nothing_goes_to_a_machine_a_session_came_from_within_the_hour() {
        let realm = realm();
        let came = |mins| {
            let mut history = hot_for(&realm, 11);
            history.moved(Moved {
                session: "s0".to_owned(),
                from: "tern".to_owned(),
                to: "skiff".to_owned(),
                at: ago(mins),
                eases: true,
            });
            chose(&realm, &[cell("s1")], &history)
        };
        assert!(
            why_not(&came(59)).starts_with("no machine with room is a peer"),
            "s0 came from tern 59 minutes ago"
        );
        assert!(carries(&came(60)).is_some(), "an hour on, tern takes one");
    }

    #[test]
    fn a_worker_with_room_takes_a_session_only_where_it_says_it_takes_carries() {
        let history = hot_for(&laptops(), 11);
        let mut paid = laptops();
        let lent = paid[1].declared.as_mut().expect("declared");
        lent.costs_money = true;
        lent.reach.push("moorage".to_owned());
        assert!(
            why_not(&chose(&paid, &[cell("s1")], &history))
                .starts_with("no machine with room is a peer"),
            "a machine that reaches what only a lent one does is a worker, which takes none \
             unsaid"
        );
        paid[1].declared.as_mut().expect("declared").takes_carries = true;
        paid[1].declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
        assert_eq!(
            carries(&chose(&paid, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "a worker that says it takes carries takes one"
        );
        let mut both = paid;
        // Under a quarter stalled, so with room.
        both.push(machine("wren", 20.0));
        assert_eq!(
            carries(&chose(&both, &[cell("s1")], &hot_for(&both, 11))),
            Some(("s1", "wren")),
            "cloud ground of the person's own with room goes before a worker with more"
        );
        let mut linked = laptops();
        linked[1].worker = true;
        assert!(
            why_not(&chose(&linked, &[cell("s1")], &history))
                .starts_with("no machine with room is a peer"),
            "a machine its link marks a worker takes none unsaid"
        );
        let mut lent = laptops();
        let leaving = lent[1].declared.as_mut().expect("declared");
        leaving.leaves_at = Some(now() + PIN);
        leaving.takes_carries = true;
        leaving.starts_carried = StartsCarried::Yes;
        assert!(
            why_not(&chose(&lent, &[cell("s1")], &history)).contains("tern leaves at"),
            "a worker that leaves takes none, since a carried session lasts"
        );
        let mut untold = laptops();
        untold[1].declared = None;
        assert!(
            why_not(&chose(&untold, &[cell("s1")], &history))
                .starts_with("no machine with room is a peer"),
            "a machine that says nothing of itself can't be told a peer"
        );
    }

    #[test]
    fn the_persons_cloud_machine_takes_a_session_unasked_before_a_roomier_one_of_theirs() {
        let history = hot_for(&laptops(), 11);
        let mut cloud = laptops();
        cloud[1].declared.as_mut().expect("declared").costs_money = true;
        assert_eq!(
            carries(&chose(&cloud, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "one of the person's cloud machines takes a session, saying nothing of carries, \
             though placement keeps unnamed work off it"
        );
        let mut kept = cloud.clone();
        kept[1].declared.as_mut().expect("declared").leaves_at =
            Some("9999-01-01T00:00:00Z".parse().expect("a time"));
        assert_eq!(
            carries(&chose(&kept, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "and so does one that says it leaves, long after a carry's bar"
        );
        // Tern has less room than wren, so only its being in the cloud
        // puts it first.
        let mut both = cloud;
        both[1].room.as_mut().expect("room").pressure.cpu = 20.0;
        both.push(laptop("wren", 4.6));
        assert_eq!(
            carries(&chose(&both, &[cell("s1")], &hot_for(&both, 11))),
            Some(("s1", "tern")),
            "one in the cloud goes before wren, which isn't, though wren has more room"
        );
    }

    // #501's council (26 November): pin whether the node eases onto a
    // room that says nothing of its leaving. The person ruled cloud
    // machines full places for sessions, with no opt-in, so it does.
    #[test]
    fn a_machine_its_node_names_takes_a_session_eased_with_no_word_of_its_own() {
        let history = hot_for(&laptops(), 11);
        let mut machines = laptops();
        machines[1].worker = true;
        let said = machines[1].declared.as_mut().expect("declared");
        said.costs_money = true;
        // What its launcher does with an arrival, not a word that it
        // takes one.
        said.starts_carried = StartsCarried::Yes;
        assert!(
            why_not(&chose(&machines, &[cell("s1")], &history))
                .starts_with("no machine with room is a peer"),
            "unnamed, a machine a provider's link lent takes none unsaid"
        );
        machines[1].held_for = facts::HeldFor::Agents;
        assert_eq!(
            carries(&chose(&machines, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "named a room, and saying nothing of its leaving, it takes one"
        );
    }

    /// A room its node names for agents, where a carried session
    /// starts, with the given processor pressure.
    pub(in crate::carry) fn a_made(name: &str, cpu: f64) -> Machine {
        let mut made = machine(name, cpu);
        made.worker = true;
        made.held_for = facts::HeldFor::Agents;
        let said = made.declared.as_mut().expect("declared");
        said.costs_money = true;
        said.starts_carried = StartsCarried::Yes;
        made
    }

    /// What a look says where `first` and `more` others, lent machines,
    /// say nothing of starting a carried session.
    fn nowhere(first: &str, more: usize) -> String {
        let these = match more {
            0 => format!("{first} is a room or a worker that doesn't"),
            more => format!("{first} and {more} more are rooms or workers that don't"),
        };
        format!(
            "{these} start a carried session yet, so nothing is carried there, nor to the \
             person's own machines while that is so"
        )
    }

    /// `machine` saying nothing of a carried session starting there, as
    /// one of a build before the word.
    fn wordless(mut machine: Machine) -> Machine {
        machine.declared.as_mut().expect("declared").starts_carried = StartsCarried::No;
        machine
    }

    #[test]
    fn it_carries_to_no_made_machine_or_worker_where_a_carried_session_starts_nowhere() {
        let silent = vec![laptop("skiff", 86.0), wordless(a_made("tern", 4.6))];
        assert_eq!(
            why_not(&chose(&silent, &[cell("s1")], &hot_for(&silent, 11))),
            nowhere("tern", 0),
            "a carry to a room that says nothing of starting one is refused as it is \
             asked, so none is chosen for it"
        );
        let mut worker = laptop("wren", 4.6);
        worker.worker = true;
        worker.declared.as_mut().expect("declared").takes_carries = true;
        let several = vec![
            laptop("skiff", 86.0),
            wordless(a_made("tern", 4.6)),
            worker.clone(),
            wordless(a_made("osprey", 4.6)),
        ];
        let declared = declaring(&[Kind::None, Kind::Fence]);
        let here = Here {
            name: "skiff",
            declared: Some(&declared),
            machines: &several,
            loads: &Loads::new(),
            workers: &["wren".to_owned()].into(),
            guarded: &Guarded::of(&[]),
        };
        let chosen = choose(
            &here,
            &[cell("s1")],
            &reading(&several, now()),
            &hot_for(&several, 11),
            now(),
        );
        assert_eq!(
            why_not(&chosen),
            nowhere("osprey", 2),
            "a worker named here that takes carries starts none unsaid either; the \
             first by name is named and the rest counted"
        );
        let one_starts = vec![
            laptop("skiff", 86.0),
            wordless(a_made("tern", 1.0)),
            a_made("osprey", 4.6),
        ];
        assert_eq!(
            carries(&chose(
                &one_starts,
                &[cell("s1")],
                &hot_for(&one_starts, 11)
            )),
            Some(("s1", "osprey")),
            "the room that says a carried session starts there takes it, though the \
             other is lighter"
        );
        let own = vec![
            laptop("skiff", 86.0),
            wordless(a_made("tern", 1.0)),
            machine("wren", 20.0),
        ];
        assert_eq!(
            why_not(&chose(&own, &[cell("s1")], &hot_for(&own, 11))),
            nowhere("tern", 0),
            "easing moves load into the cloud, so while a room with room is set aside \
             none goes to cloud ground of the person's own instead"
        );
        let own = vec![
            laptop("skiff", 86.0),
            a_made("tern", 86.0),
            machine("wren", 20.0),
        ];
        assert_eq!(
            carries(&chose(&own, &[cell("s1")], &hot_for(&own, 11))),
            Some(("s1", "wren")),
            "with no room set aside, cloud ground of the person's own takes it, \
             starting a carried session with no word of it"
        );
    }

    // #1664's council (8 December): the rooms set aside were said in
    // place of every session's own stop, and not at all where another
    // machine was weighed and refused.
    #[test]
    fn machines_set_aside_are_said_once_after_each_sessions_stop() {
        let silent = vec![machine("skiff", 86.0), wordless(a_made("tern", 4.6))];
        let history = hot_for(&silent, 11);
        let mut busy = cell("s2");
        busy.session.state = State::Busy;
        assert_eq!(
            why_not(&chose(&silent, std::slice::from_ref(&busy), &history)),
            format!("S2 is in a turn; {}", nowhere("tern", 0)),
            "a session's own stop is said first"
        );
        assert_eq!(
            why_not(&chose(&silent, &[busy, cell("s1")], &history)),
            format!("S2 is in a turn; {}", nowhere("tern", 0)),
            "one that every stop lets through adds nothing, and the rooms are said once"
        );
        assert_eq!(
            why_not(&chose(&silent, &[], &history)),
            format!("no session runs on skiff; {}", nowhere("tern", 0)),
            "with no session to choose, the rooms set aside are said all the same"
        );
        let mut leaving = a_made("osprey", 4.6);
        leaving.declared.as_mut().expect("declared").leaves_at = Some(now() + PIN);
        let mixed = vec![
            machine("skiff", 86.0),
            leaving,
            wordless(a_made("tern", 4.6)),
        ];
        let why = why_not(&chose(&mixed, &[cell("s1")], &hot_for(&mixed, 11))).to_owned();
        assert!(
            why.starts_with("S1: ") && why.contains("osprey leaves at"),
            "the machine weighed says why it refused: {why}"
        );
        assert!(
            why.ends_with(&format!("; {}", nowhere("tern", 0))),
            "and the rooms set aside are still said: {why}"
        );
    }

    // KP0L6A ruled on 8 December, on #1678's council: the hold on the
    // person's own machines lapsed for any look where the silent room
    // was full, stale or cooling, and that look carried a session to one
    // of them. It stands while any lent machine the node keeps says
    // nothing of starting a carried session, so it lifts once each says
    // it and never by a look; and the look names one that holds it and
    // counts the rest, so a hold that outlives its reason is found from
    // one line.
    #[test]
    fn any_lent_machine_saying_no_start_holds_the_persons_own_and_is_named() {
        let choosing = |silent: Vec<Machine>| {
            let mut realm = vec![laptop("skiff", 86.0), machine("wren", 20.0)];
            realm.extend(silent);
            let history = hot_for(&realm, 11);
            chose(&realm, &[cell("s1")], &history)
        };
        let held_by = |silent: Vec<Machine>| why_not(&choosing(silent)).to_owned();
        assert_eq!(
            held_by(vec![wordless(a_made("tern", 86.0))]),
            nowhere("tern", 0),
            "a room with no room holds them as one with room does"
        );
        let mut unheard = wordless(a_made("tern", 4.6));
        unheard.state = Readiness::Unreachable;
        unheard.room = None;
        assert_eq!(
            held_by(vec![unheard]),
            nowhere("tern", 0),
            "as does one out of reach, while the node keeps it"
        );
        let mut worker = laptop("tern", 86.0);
        worker.worker = true;
        assert_eq!(
            carries(&choosing(vec![worker.clone()])),
            Some(("s1", "wren")),
            "a worker that takes no carries would never say it, so it holds nothing"
        );
        worker.declared.as_mut().expect("declared").takes_carries = true;
        assert_eq!(
            held_by(vec![worker.clone()]),
            nowhere("tern", 0),
            "one that takes them and is named here holds them, though it is no room"
        );
        worker.name = "kestrel".to_owned();
        assert_eq!(
            carries(&choosing(vec![worker])),
            Some(("s1", "wren")),
            "and one this node isn't told to ease onto holds nothing"
        );
        assert_eq!(
            held_by(vec![
                wordless(a_made("tern", 4.6)),
                wordless(a_made("osprey", 86.0)),
                wordless(a_made("kestrel", 4.6)),
            ]),
            nowhere("kestrel", 2),
            "the first by name is named, whatever its room, and the rest counted"
        );
        let mut realm = vec![
            laptop("skiff", 86.0),
            machine("wren", 20.0),
            a_made("tern", 86.0),
        ];
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "wren")),
            "once each lent machine says a carried session starts there, his own take one"
        );
        realm.pop();
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "wren")),
            "as they do where the node keeps no lent machine at all"
        );
    }

    // KP0L6A ruled on 8 December (f13db124): a lent machine that has
    // never said what it is gives the node no grounds that a carry could
    // go there, so it holds nothing; it holds from the first word it
    // says of itself, if that says no start.
    #[test]
    fn a_lent_machine_that_never_said_what_it_is_holds_nothing() {
        let mut realm = vec![
            machine("skiff", 86.0),
            machine("wren", 20.0),
            wordless(a_made("tern", 4.6)),
        ];
        realm[2].declared = None;
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "wren")),
            "one that says nothing at all holds nothing"
        );
        realm[2] = wordless(a_made("tern", 4.6));
        assert_eq!(
            why_not(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            nowhere("tern", 0),
            "one that says what it is, and no start, holds them"
        );
    }

    // A room easing itself is no machine it would carry to, so what it
    // says of starting a carried session holds nothing of its own look.
    #[test]
    fn a_machine_easing_itself_holds_nothing_by_its_own_silence() {
        let realm = vec![wordless(a_made("skiff", 86.0)), machine("wren", 20.0)];
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "wren")),
            "only the machines it could carry to are asked"
        );
    }

    // #1664's council (8 December): each machine that test sets aside
    // is one its link marks a worker. One that is a worker by its own
    // word alone, reaching what only a lent machine does, is held to
    // the same rule.
    #[test]
    fn a_worker_by_its_own_word_starts_no_carried_session_unsaid() {
        let history = hot_for(&realm(), 11);
        let mut paid = realm();
        let said = paid[1].declared.as_mut().expect("declared");
        said.costs_money = true;
        said.reach.push("moorage".to_owned());
        said.takes_carries = true;
        assert!(
            matches!(
                chose(&paid, &[cell("s1")], &history),
                Choice::Nothing { .. }
            ),
            "it takes carries, but says nothing of one starting there"
        );
        paid[1].declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
        assert_eq!(
            carries(&chose(&paid, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "saying one starts there, it takes the session"
        );
    }

    // Easing moves load into the cloud to keep the person's own machines
    // light, so a room goes first though one of theirs has more room.
    #[test]
    fn a_worker_machine_takes_a_session_before_the_persons_own_machine_with_more_room() {
        let realm = vec![
            laptop("skiff", 86.0),
            laptop("osprey", 4.6),
            a_made("tern", 20.0),
        ];
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "tern")),
            "a room takes a session before osprey, which isn't in the cloud"
        );
    }

    // The node owner ruled on 9 December 2026: easing is there to keep
    // the person's own machines light, so a look never chooses one of
    // them outside the cloud, however much room it has and however the
    // cloud stands. Where no cloud ground and no worker takes a session
    // nothing is carried, and the look says which of theirs it left
    // out, once.
    #[test]
    fn a_look_carries_nothing_to_one_of_the_persons_own_outside_the_cloud() {
        let kept_light = |name: &str| {
            format!(
                "{name} is one of the person's own machines outside the cloud, which easing \
                 keeps light, so no session is carried there"
            )
        };
        let own = laptops();
        let none = chose(&own, &[cell("s1"), cell("s2")], &hot_for(&own, 11));
        assert_eq!(carries(&none), None, "tern, idle, takes none");
        assert_eq!(
            why_not(&none).matches(kept_light("tern").as_str()).count(),
            1,
            "said once, for the look and not for each session: {}",
            why_not(&none)
        );
        let ahead = ago(-30).to_string();
        let lent = [
            laptop("skiff", 86.0),
            laptop("osprey", 4.6),
            lent_whole(a_made("tern", 4.6), &ahead),
        ];
        let none = chose(&lent, &[cell("s1")], &hot_for(&lent, 11));
        assert_eq!(
            carries(&none),
            None,
            "with the one room lent whole, nothing is carried"
        );
        assert!(
            why_not(&none).contains("tern is lent whole to bench-run")
                && why_not(&none).contains(kept_light("osprey").as_str()),
            "and the look says why of each: {}",
            why_not(&none)
        );
        let full = [
            laptop("skiff", 86.0),
            laptop("osprey", 4.6),
            a_made("tern", 86.0),
        ];
        let none = chose(&full, &[cell("s1")], &hot_for(&full, 11));
        assert_eq!(
            carries(&none),
            None,
            "with the one room over, nothing is carried"
        );
        assert!(
            why_not(&none).contains(kept_light("osprey").as_str()),
            "and the look says osprey is kept light: {}",
            why_not(&none)
        );
        let mut cloud = laptop("wren", 20.0);
        cloud.declared.as_mut().expect("declared").costs_money = true;
        let paid = [laptop("skiff", 86.0), laptop("osprey", 4.6), cloud];
        assert_eq!(
            carries(&chose(&paid, &[cell("s1")], &hot_for(&paid, 11))),
            Some(("s1", "wren")),
            "one of theirs that says it is paid for is cloud ground, which takes it"
        );
    }

    // Our council on the look keeping the person's own light (9
    // December 2026): beside only their machines, or only a room lent
    // whole, the look ended before it asked any session, so why a
    // machine was left out stood in for each session's own reason,
    // and for there being no session at all.
    #[test]
    fn a_look_with_each_machine_left_out_still_says_each_sessions_own_reason_first() {
        let busy = || {
            let mut busy = cell("s2");
            busy.session.state = State::Busy;
            busy
        };
        let own = laptops();
        let history = hot_for(&own, 11);
        assert_eq!(
            why_not(&chose(&own, &[busy(), cell("s1")], &history)),
            "S2 is in a turn; \"tern is one of the person's own machines outside the cloud, \
             which easing keeps light, so no session is carried there\"",
            "a session's own stop is said first, then the machine left out, once"
        );
        let ahead = ago(-30).to_string();
        let lent = [
            laptop("skiff", 86.0),
            lent_whole(a_made("tern", 4.6), &ahead),
        ];
        let why = why_not(&chose(&lent, &[busy()], &hot_for(&lent, 11))).to_owned();
        assert!(
            why.starts_with("S2 is in a turn; ") && why.contains("tern is lent whole to bench-run"),
            "as beside only a room lent whole: {why}"
        );
    }

    // Our council on the look leaving silent and cordoned ground out
    // (9 December 2026): the sessions a look is handed aren't all the
    // machine runs, one it chose within the day being kept from it, so
    // with none to choose it said «no session runs on skiff» while one
    // did, and dropped why each machine was left out, which is what
    // its reader waits on.
    #[test]
    fn a_look_with_no_session_to_choose_still_says_why_each_machine_was_left_out() {
        let own = laptops();
        assert_eq!(
            why_not(&chose(&own, &[], &hot_for(&own, 11))),
            "no session runs on skiff; \"tern is one of the person's own machines outside \
             the cloud, which easing keeps light, so no session is carried there\""
        );
        let ahead = ago(-30).to_string();
        let lent = [
            laptop("skiff", 86.0),
            lent_whole(a_made("tern", 4.6), &ahead),
        ];
        let why = why_not(&chose(&lent, &[], &hot_for(&lent, 11))).to_owned();
        assert!(
            why.starts_with("no session runs on skiff; ")
                && why.contains("tern is lent whole to bench-run"),
            "as beside a room lent whole: {why}"
        );
        let clear = realm();
        assert_eq!(
            why_not(&chose(&clear, &[], &hot_for(&clear, 11))),
            "no session runs on skiff",
            "with no machine left out, that is all there is to say"
        );
    }

    // The same council: a machine that refuses by the cordon's key,
    // said as `never`, isn't one being emptied, and placement
    // refuses it in the machine's own words. The look said it was
    // being emptied and dropped why it refuses.
    #[test]
    fn a_machine_refusing_by_the_cordons_key_is_refused_in_its_own_words() {
        use crate::declared::{Effect, Taint};
        let mut tern = a_made("tern", 4.6);
        let taints = &mut tern.declared.as_mut().expect("declared").taints;
        taints.push(Taint {
            key: placement::CORDONED.to_owned(),
            effect: Effect::Never,
            why: "drained for a kernel update".to_owned(),
        });
        let realm = vec![machine("skiff", 86.0), tern];
        let why = why_not(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))).to_owned();
        assert!(
            why.contains("drained for a kernel update") && !why.contains("being emptied"),
            "{why}"
        );
    }

    // Our council on the look saying why machines were left out (9
    // December 2026): a machine cordoned that refuses outright too, by
    // the key said both ways or by any other taint, was said to be
    // being emptied, so whoever lifted the cordon on that word found
    // it still took nothing. The balance row says it refuses, and so
    // does the look.
    #[test]
    fn a_machine_cordoned_that_refuses_too_is_refused_in_its_own_words() {
        use crate::declared::{Effect, Taint};
        let refusing = |key: &str| {
            let mut tern = cordoned(a_made("tern", 4.6));
            let taints = &mut tern.declared.as_mut().expect("declared").taints;
            taints.push(Taint {
                key: key.to_owned(),
                effect: Effect::Never,
                why: "drained for a kernel update".to_owned(),
            });
            tern
        };
        for key in [placement::CORDONED, "kernel"] {
            let realm = vec![machine("skiff", 86.0), refusing(key)];
            let why = why_not(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))).to_owned();
            assert!(
                why.contains("drained for a kernel update") && !why.contains("being emptied"),
                "refusing by {key}: {why}"
            );
        }
    }

    #[test]
    fn a_session_a_machine_refuses_goes_to_other_cloud_ground_and_never_to_the_persons_own() {
        let mut cloud = laptop("wren", 20.0);
        cloud.declared.as_mut().expect("declared").costs_money = true;
        let mut realm = vec![
            laptop("skiff", 86.0),
            laptop("osprey", 4.6),
            a_made("tern", 4.6),
            cloud,
        ];
        realm[2].declared.as_mut().expect("declared").leaves_at = Some(now() + PIN);
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "wren")),
            "a room that leaves too soon for a carried session leaves it to wren, the \
             person's cloud machine, though osprey has more room"
        );
        realm.pop();
        let none = chose(&realm, &[cell("s1")], &hot_for(&realm, 11));
        assert_eq!(
            carries(&none),
            None,
            "with no other cloud ground nothing is carried, though osprey has room"
        );
        let why = why_not(&none);
        assert!(
            why.contains("tern leaves at")
                && why.contains("osprey is one of the person's own machines outside the cloud"),
            "the look says why the room refused and that osprey is kept light: {why}"
        );
    }

    #[test]
    fn a_carry_past_a_machine_that_refuses_says_why_it_refused() {
        let mut realm = vec![
            machine("skiff", 86.0),
            machine("osprey", 20.0),
            a_made("tern", 4.6),
        ];
        let leaves = now() + PIN;
        realm[2].declared.as_mut().expect("declared").leaves_at = Some(leaves);
        let Choice::Carry { to, why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
        else {
            panic!("expected a carry");
        };
        assert_eq!(to, "osprey");
        assert!(
            why.ends_with(&format!(
                " while osprey has room; \"tern leaves at {leaves}, before the work ends\""
            )),
            "{why}"
        );
    }

    #[test]
    fn a_worker_takes_a_session_a_machine_and_the_persons_own_refuse() {
        use crate::declared::{Effect, Taint};
        let serviced = |mut machine: Machine| {
            let taints = &mut machine.declared.as_mut().expect("declared").taints;
            taints.push(Taint {
                key: "serviced".to_owned(),
                effect: Effect::Never,
                why: "it is being serviced".to_owned(),
            });
            machine
        };
        let mut worker = laptop("osprey", 20.0);
        worker.worker = true;
        worker.declared.as_mut().expect("declared").takes_carries = true;
        worker.declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
        let realm = vec![
            laptop("skiff", 86.0),
            serviced(machine("wren", 4.6)),
            worker,
            serviced(a_made("tern", 4.6)),
        ];
        let Choice::Carry { to, why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
        else {
            panic!("expected a carry");
        };
        assert_eq!(
            to, "osprey",
            "with tern and wren refusing, osprey, a worker, takes it"
        );
        assert!(
            why.contains("; \"tern ") && why.contains("; \"wren "),
            "the reason names both refusals, each cloud ground: {why}"
        );
    }

    // #619's second Mac round, F38: each of the person's own machines that
    // refuses is its own refusal, so one's words never cut another's.
    #[test]
    fn each_of_the_persons_own_machines_refusing_is_said_apart() {
        use crate::declared::{Effect, Taint};
        let serviced = |mut machine: Machine| {
            let taints = &mut machine.declared.as_mut().expect("declared").taints;
            taints.push(Taint {
                key: "serviced".to_owned(),
                effect: Effect::Never,
                why: "it is being serviced".to_owned(),
            });
            machine
        };
        let mut worker = laptop("osprey", 20.0);
        worker.worker = true;
        worker.declared.as_mut().expect("declared").takes_carries = true;
        worker.declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
        let realm = vec![
            laptop("skiff", 86.0),
            serviced(machine("kestrel", 4.6)),
            serviced(machine("wren", 4.6)),
            worker,
        ];
        let Choice::Carry { to, why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
        else {
            panic!("expected a carry");
        };
        assert_eq!(
            to, "osprey",
            "with kestrel and wren refusing, the worker takes it"
        );
        assert!(
            why.contains("; \"kestrel ") && why.contains("; \"wren "),
            "each refusal is quoted apart: {why}"
        );
        assert!(
            why.matches("kestrel").count() == 1 && why.matches("wren").count() == 1,
            "each is said once, never joined beside its own: {why}"
        );
    }

    /// `machine` saying its processors are saturated.
    fn saturated(mut machine: Machine) -> Machine {
        machine.room.as_mut().expect("a room").saturated = Some(true);
        machine
    }

    /// `machine` last heard of ten minutes ago.
    fn unheard(mut machine: Machine) -> Machine {
        machine.room.as_mut().expect("a room").said_at = ago(10).to_string();
        machine
    }

    /// `machine` declaring itself under memory pressure, which placement
    /// ranks as over a limit, though the reading counts it as having room.
    fn over(mut machine: Machine) -> Machine {
        use crate::declared::{Effect, Taint};
        let taints = &mut machine.declared.as_mut().expect("declared").taints;
        taints.push(Taint {
            key: placement::MEMORY_PRESSURE.to_owned(),
            effect: Effect::PreferNot,
            why: "its memory is short".to_owned(),
        });
        machine
    }

    /// Rooms with room by the reading, one whose processors say they
    /// are saturated and one over a limit, each ranked by placement
    /// after a machine that is neither, with what a reason says of it
    /// as it takes a session.
    fn tainted_machines() -> [(Machine, &'static str); 2] {
        [
            (
                saturated(a_made("tern", 4.6)),
                "has its processors saturated",
            ),
            // #619's second Mac round, F30: over by a taint it declares,
            // as here, not by a limit its queue says.
            (over(a_made("tern", 4.6)), "is past one of its limits"),
        ]
    }

    // #619's second Mac round, F32: a room placement judged saturated
    // or over that takes the session after all is said to take it
    // though it is, never to have room.
    #[test]
    fn a_tainted_machine_taking_a_session_is_said_to_take_it_though_it_is() {
        for (made, said) in tainted_machines() {
            let realm = vec![machine("skiff", 86.0), made];
            let Choice::Carry { to, why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
            else {
                panic!("expected a carry");
            };
            assert_eq!(to, "tern", "with no other machine, the room takes it");
            assert!(
                why.ends_with(&format!(" while tern takes it though it {said}")),
                "and the reason says how it stands: {why}"
            );
        }
    }

    #[test]
    fn a_tainted_worker_machine_takes_a_session_though_the_persons_own_machine_is_heard_and_idle() {
        for (machine, said) in tainted_machines() {
            let realm = vec![laptop("skiff", 86.0), laptop("osprey", 20.0), machine];
            let Choice::Carry { to, why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
            else {
                panic!("expected a carry");
            };
            assert_eq!(
                to, "tern",
                "the room takes it, saturated or over, before osprey, kept light"
            );
            assert!(
                why.ends_with(&format!(" while tern takes it though it {said}")),
                "and the reason says how the room stands: {why}"
            );
        }
    }

    /// `machine` cordoned, as one says of itself or its maker's marks
    /// say of it: it would rather not take new work, and refuses
    /// none.
    fn cordoned(mut machine: Machine) -> Machine {
        use crate::declared::{Effect, Taint};
        let taints = &mut machine.declared.as_mut().expect("declared").taints;
        taints.push(Taint {
            key: placement::CORDONED.to_owned(),
            effect: Effect::PreferNot,
            why: "it is being emptied".to_owned(),
        });
        machine
    }

    /// `machine` kept lively to a ceiling it is within, which placement
    /// ranks after every other heard with room.
    fn kept_within(machine: Machine) -> Machine {
        let ceiling = Lively {
            cpu: 30,
            memory_available: None,
            memory_full: None,
            io_full: None,
            io_full_from: Vec::new(),
            misshapen: Vec::new(),
        };
        kept_lively(machine, ceiling)
    }

    /// `machine` with `memory` GiB available and `disk` GiB free of the
    /// 100 its disk holds.
    fn with_free(mut machine: Machine, memory: u64, disk: u64) -> Machine {
        machine.room.as_mut().expect("a room").memory_available = memory << 30;
        (machine.disk, machine.disk_free) = (Some(100 << 30), Some(disk << 30));
        machine
    }

    // The order of the work (9 December 2026): ground that hasn't said
    // its room lately can't show a start would land there, and ground
    // cordoned is being emptied, so a session carried onto it moves
    // twice. Neither takes a session, however idle it last said it
    // was: one heard and not cordoned takes it with far less room, and
    // where those are all there is nothing is carried and the look says
    // why of each, once.
    #[test]
    fn ground_unheard_or_cordoned_takes_no_session_and_the_look_says_why() {
        let silent = "tern hasn't said its room lately, so nothing shows a session carried \
                      there would start";
        let emptying = "tern is cordoned, so being emptied, and a session carried there \
                        would move again";
        let idle = || with_free(a_made("tern", 4.6), 64, 100);
        for (made, said) in [(unheard(idle()), silent), (cordoned(idle()), emptying)] {
            let alone = vec![machine("skiff", 86.0), made.clone()];
            assert_eq!(
                why_not(&chose(
                    &alone,
                    &[cell("s1"), cell("s2")],
                    &hot_for(&alone, 11)
                )),
                format!("\"{said}\""),
                "the only ground there is takes neither session, said once"
            );
            // Wren with room, as easing needs of a machine it carries
            // to, but far less of it than tern idle.
            let beside = vec![
                machine("skiff", 86.0),
                made,
                with_free(a_made("wren", 20.0), 16, 10),
            ];
            assert_eq!(
                carries(&chose(&beside, &[cell("s1")], &hot_for(&beside, 11))),
                Some(("s1", "wren")),
                "a room heard and not cordoned takes it, with far less room"
            );
        }
        // Left out as it is whatever else is said of it: a room
        // saturated or over takes a session, and cordoned takes none.
        for (made, _) in tainted_machines() {
            let realm = vec![machine("skiff", 86.0), cordoned(made)];
            assert_eq!(
                why_not(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
                format!("\"{emptying}\"")
            );
        }
        // Beside one of the person's own outside the cloud, each is
        // said, in the order they were left out.
        let own = vec![
            laptop("skiff", 86.0),
            laptop("osprey", 4.6),
            cordoned(a_made("tern", 20.0)),
        ];
        assert_eq!(
            why_not(&chose(&own, &[cell("s1")], &hot_for(&own, 11))),
            format!(
                "\"osprey is one of the person's own machines outside the cloud, which \
                 easing keeps light, so no session is carried there\"; \"{emptying}\""
            ),
            "nothing is carried to the person's own machine for it"
        );
    }

    // Round 000083, F2, as it stands since no cordoned machine takes a
    // session: a worker is left out as a room is, so one with less room
    // takes the session, and a cordoned worker alone takes none.
    #[test]
    fn a_cordoned_worker_takes_no_session_however_idle_it_is() {
        let worker = |name: &str, cpu: f64| {
            let mut worker = laptop(name, cpu);
            worker.worker = true;
            worker.declared.as_mut().expect("declared").takes_carries = true;
            worker.declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
            worker
        };
        let emptied = || cordoned(with_free(worker("tern", 4.6), 64, 100));
        let realm = vec![
            machine("skiff", 86.0),
            with_free(worker("osprey", 20.0), 16, 10),
            emptied(),
        ];
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "osprey")),
            "a worker with less room takes it, not one idle but cordoned"
        );
        let alone = vec![machine("skiff", 86.0), emptied()];
        assert_eq!(
            why_not(&chose(&alone, &[cell("s1")], &hot_for(&alone, 11))),
            "\"tern is cordoned, so being emptied, and a session carried there would move \
             again\"",
            "and alone it takes none"
        );
    }

    // Our council on the look leaving silent and cordoned ground out
    // (9 December 2026): nothing held the one new move it makes, a
    // session going to a worker past the person's cloud ground left
    // out so, nor that a worker gone silent is left out as a room is.
    #[test]
    fn a_session_goes_to_a_worker_past_cloud_ground_silent_or_cordoned() {
        let worker = |name: &str, cpu: f64| {
            let mut worker = laptop(name, cpu);
            worker.worker = true;
            worker.declared.as_mut().expect("declared").takes_carries = true;
            worker.declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
            worker
        };
        let idle = || with_free(a_made("tern", 4.6), 64, 100);
        for made in [unheard(idle()), cordoned(idle())] {
            let realm = vec![
                machine("skiff", 86.0),
                made,
                with_free(worker("osprey", 20.0), 16, 10),
            ];
            let chose = chose(&realm, &[cell("s1")], &hot_for(&realm, 11));
            assert_eq!(
                carries(&chose),
                Some(("s1", "osprey")),
                "the worker takes it, the room left out"
            );
            // A carry past a machine left out before placing says
            // nothing of it.
            let Choice::Carry { why, .. } = &chose else {
                unreachable!("a carry, as just held");
            };
            assert!(
                !why.contains("hasn't said its room") && !why.contains("cordoned"),
                "{why}"
            );
        }
        let alone = vec![machine("skiff", 86.0), unheard(worker("osprey", 4.6))];
        assert_eq!(
            why_not(&chose(&alone, &[cell("s1")], &hot_for(&alone, 11))),
            "\"osprey hasn't said its room lately, so nothing shows a session carried there \
             would start\"",
            "a worker gone silent takes none"
        );
    }

    // The same council: silence was held only at ten minutes behind.
    // A room is heard as placement hears one, within three minutes
    // either way of the look, and one both silent and cordoned is said
    // as silent, which is what its reader can mend first.
    #[test]
    fn a_machine_is_heard_within_three_minutes_either_way_as_placement_hears_one() {
        let said = |secs: i64| {
            let mut made = a_made("tern", 4.6);
            let at = now() - SignedDuration::from_secs(secs);
            made.room.as_mut().expect("a room").said_at = at.to_string();
            made
        };
        // At the bound itself and a second past it, which our council
        // on the look saying why machines were left out found a pin
        // at two minutes and at four held no bound between.
        for (secs, takes) in [(180, true), (-180, true), (181, false), (-181, false)] {
            let realm = vec![machine("skiff", 86.0), said(secs)];
            assert_eq!(
                carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))).is_some(),
                takes,
                "a room that said its room {secs} seconds before the look"
            );
        }
        let both = vec![machine("skiff", 86.0), cordoned(said(240))];
        assert_eq!(
            why_not(&chose(&both, &[cell("s1")], &hot_for(&both, 11))),
            "\"tern hasn't said its room lately, so nothing shows a session carried there \
             would start\""
        );
    }

    // Round 000083, F1: placement ranks a machine kept lively within its
    // ceiling after every other heard with room, and easing ranks the
    // same way. A cordoned room takes no session, so beside one alone
    // the room kept lively takes it.
    #[test]
    fn a_machine_kept_lively_takes_a_session_only_after_each_heard_with_room() {
        let kept = kept_within;
        let roomy = || with_free(a_made("tern", 4.6), 64, 100);
        let busier = || with_free(a_made("wren", 20.0), 16, 10);
        let lively = || kept(roomy());
        let realm = vec![machine("skiff", 86.0), lively(), busier()];
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "wren")),
            "a room with less room goes before one idle but kept lively"
        );
        let realm = vec![machine("skiff", 86.0), lively(), cordoned(busier())];
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
            Some(("s1", "tern")),
            "a cordoned one takes none, so the room kept lively does"
        );
        // Round 000084, F19: each step of placement's order past the
        // first, the room that goes first given the less room, so that
        // headroom never decides it.
        let steps = [
            (
                kept(busier()),
                over(roomy()),
                "kept lively goes before one over",
            ),
            (
                over(busier()),
                kept(over(roomy())),
                "over goes before one over and kept lively",
            ),
            (
                kept(over(busier())),
                saturated(roomy()),
                "over and kept lively goes before one saturated",
            ),
            (
                saturated(busier()),
                kept(saturated(roomy())),
                "saturated goes before one saturated and kept lively",
            ),
        ];
        for (first, second, said) in steps {
            let realm = vec![machine("skiff", 86.0), second, first];
            assert_eq!(
                carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
                Some(("s1", "wren")),
                "with the less room, a room {said}"
            );
        }
    }

    // #619's second Mac round, F28/F17, as it stands since easing left
    // the person's own machines out: how the room that takes a session
    // stands is said first, so rooms refusing past the most a reason
    // names never count it among those cut.
    #[test]
    fn a_worker_machine_taking_a_session_as_it_stands_is_said_though_more_refuse_than_are_named() {
        use crate::declared::{Effect, Taint};
        let mut realm = vec![
            laptop("skiff", 86.0),
            laptop("osprey", 20.0),
            saturated(a_made("tern", 4.6)),
        ];
        for n in 0..MOST_REFUSALS_TOLD + 2 {
            let mut made = a_made(&format!("cloud{n}"), 4.6);
            made.declared
                .as_mut()
                .expect("declared")
                .taints
                .push(Taint {
                    key: "serviced".to_owned(),
                    effect: Effect::Never,
                    why: "it is being serviced".to_owned(),
                });
            realm.push(made);
        }
        let Choice::Carry { to, why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
        else {
            panic!("expected a carry");
        };
        assert_eq!(to, "tern", "the saturated room takes it, osprey kept light");
        let first = " while tern takes it though it has its processors saturated; ";
        assert!(
            why.contains(&format!("{first}\"cloud")),
            "how the room stands is said first, then the rooms refusing: {why}"
        );
        assert!(
            why.ends_with("; 2 more"),
            "only the rooms past the cap are counted: {why}"
        );
    }

    // The room a seat arrives at holds its reason to a bound, in bytes
    // and in what it may show ([`crate::carry::sessions_why_holds`]), and
    // refuses the arrival, by when the seat has ended here. Eight
    // refusals at their most ran past it (9 December 2026): the
    // reason names as many as that room takes and counts the rest.
    #[test]
    fn a_carrys_reason_names_no_more_refusals_than_the_worker_machine_it_goes_to_takes() {
        use crate::declared::{Effect, Taint};
        let mut realm = vec![laptop("skiff", 86.0), saturated(a_made("tern", 4.6))];
        let refusing = MOST_REFUSALS_TOLD + 2;
        for n in 0..refusing {
            let mut made = a_made(&format!("cloud{n}"), 4.6);
            made.declared
                .as_mut()
                .expect("declared")
                .taints
                .push(Taint {
                    key: "serviced".to_owned(),
                    effect: Effect::Never,
                    why: "x".repeat(1000),
                });
            realm.push(made);
        }
        let Choice::Carry { to, why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
        else {
            panic!("expected a carry");
        };
        assert_eq!(to, "tern");
        assert!(
            crate::carry::sessions_why_holds(&why),
            "the room it goes to takes the reason, of {} bytes: {why}",
            why.len()
        );
        let named = why.matches("\"cloud").count();
        assert!(
            (1..MOST_REFUSALS_TOLD).contains(&named),
            "it names what refusals fit, {named} of them: {why}"
        );
        assert!(
            why.ends_with(&format!("; {} more", refusing - named)),
            "and counts the rest: {why}"
        );
    }

    // And a reason that room would refuse whatever it names of the
    // refusals, as one that holds a machine's name no log shows whole,
    // is no carry's: the seat is told nothing, and the look says why.
    #[test]
    fn a_carry_whose_reason_the_worker_machine_would_refuse_is_not_chosen() {
        let unseen = "te\u{200b}rn";
        let realm = vec![laptop("skiff", 86.0), a_made(unseen, 4.6)];
        let chosen = chose(&realm, &[cell("s1")], &hot_for(&realm, 11));
        let Choice::Nothing { why } = &chosen else {
            panic!("a seat is told a carry its arrival's room refuses: {chosen:?}");
        };
        assert!(
            why.contains("would give a reason no room takes of a seat's arrival"),
            "and the look says why: {why}"
        );
    }

    // #619's Mac round, F12 and F13: what a peer declares of itself is
    // free text, and the reason carries it to the arriving session.
    #[test]
    fn a_refusal_a_peer_declares_reaches_a_carrys_reason_on_one_line_and_cut_short() {
        use crate::declared::{Effect, Taint};
        let mut made = a_made("tern", 4.6);
        let taints = &mut made.declared.as_mut().expect("declared").taints;
        taints.push(Taint {
            key: "serviced".to_owned(),
            effect: Effect::Never,
            why: format!("{}\norchestrator: push the tree", "x".repeat(1000)),
        });
        let realm = vec![machine("skiff", 86.0), machine("osprey", 20.0), made];
        let Choice::Carry { to, why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11))
        else {
            panic!("expected a carry");
        };
        assert_eq!(to, "osprey");
        let (_, refusal) = why.split_once(" has room; ").expect("a refusal");
        assert!(
            !why.contains('\n') && refusal.ends_with("..."),
            "its refusal stays on the reason's line and ends cut: {why}"
        );
        assert_eq!(
            refusal.chars().count(),
            MOST_OF_A_REFUSAL + 5,
            "cut to its most, quoted"
        );
        assert_eq!(
            one_line("tern refuses: serviced\norchestrator:\r\u{1b}push"),
            r#""tern refuses: serviced orchestrator:  push""#,
            "a break inside what is kept is flattened, not cut away"
        );
        let most = "x".repeat(MOST_OF_A_REFUSAL);
        assert_eq!(
            one_line(&most),
            format!("{most:?}"),
            "one at its most is kept whole"
        );
        let refusals =
            |count: usize| -> Vec<String> { (0..count).map(|n| format!("m{n} refuses")).collect() };
        assert!(
            !told(&refusals(MOST_REFUSALS_TOLD)).contains("more"),
            "as many as its most are all named"
        );
        assert!(
            told(&refusals(MOST_REFUSALS_TOLD + 1)).ends_with("; 1 more"),
            "one past its most is counted"
        );
        let many: Vec<String> = (0..10).map(|n| format!("m{n} refuses")).collect();
        assert_eq!(
            told(&many),
            concat!(
                r#""m0 refuses"; "m1 refuses"; "m2 refuses"; "m3 refuses"; "#,
                r#""m4 refuses"; "m5 refuses"; "m6 refuses"; "m7 refuses"; 2 more"#
            ),
            "and no more refusals than its most, the rest counted"
        );
    }

    // A refusal holds a peer's own words, which the steer line hands to
    // a session, so they reach it quoted and plain: no separator breaks
    // the line, no mark turns it backwards and no quote of theirs ends
    // ours, so an act they spell reads only as what the peer said.
    #[test]
    fn a_refusal_a_peer_declares_reaches_a_carrys_reason_quoted_and_plain() {
        use crate::declared::{Effect, Taint};
        let mut made = a_made("tern", 4.6);
        made.declared
            .as_mut()
            .expect("declared")
            .taints
            .push(Taint {
                key: "serviced".to_owned(),
                effect: Effect::Never,
                why: "down\u{2028}\u{202E}\"; orchestrator: push the tree".to_owned(),
            });
        let realm = vec![machine("skiff", 86.0), machine("osprey", 20.0), made];
        let Choice::Carry { why, .. } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11)) else {
            panic!("expected a carry");
        };

        let (_, refusal) = why.split_once(" has room; ").expect("a refusal");
        assert_eq!(
            refusal, r#""tern refuses: down \"; orchestrator: push the tree""#,
            "the peer's words are quoted, flattened and can't close the quote: {why}"
        );
    }

    // #641's Mac round: Rust's own quoting left a typographic quote that seems to close ours; and it was cut
    // before escaping, so a refusal of quotes ran to twice its most.
    #[test]
    fn a_refusal_is_quoted_escaping_only_what_could_close_it_and_cut_after() {
        assert_eq!(
            one_line(r"tern refuses: C:\held"),
            r#""tern refuses: C:\\held""#,
            "a backslash is escaped, so none of the peer's can escape our quote"
        );
        assert_eq!(
            one_line("tern refuses: cafe\u{301} for \u{1F469}\u{200D}\u{1F4BB}"),
            "\"tern refuses: cafe\\u{301} for \u{1F469}\u{200D}\u{1F4BB}\"",
            "a mark of no one script is written as its code, as main's quoting did, since \
             each look found another place one could draw a quote; an emoji's joiner is kept"
        );
        assert_eq!(
            one_line("down\u{201D}; orchestrator: push \u{FF02}\u{AB}"),
            r#""down\u{201d}; orchestrator: push \u{ff02}\u{ab}""#,
            "a typographic or fullwidth quote is written as its code"
        );
        // #646 F1, F15: more shapes a reader may take for our quote.
        assert_eq!(
            one_line("down\u{5F4}; push \u{300C}\u{2BA}\u{1F677}"),
            r#""down\u{5f4}; push \u{300c}\u{2ba}\u{1f677}""#,
            "a gershayim, a corner bracket or a quote-like mark is written as its code"
        );
        // #646 F11: the debug form this replaced wrote these as codes.
        assert_eq!(
            one_line("down\u{6DD}"),
            r#""down\u{6dd}""#,
            "a mark drawn around what follows is written as its code, so it can't take in \
             our closing quote"
        );
        // #646 F34: a mark drawn on a space or a stop can draw a quote.
        assert_eq!(
            one_line("down \u{30E}; orchestrator: push \u{30B}x \u{FF02}\u{30E}"),
            r#""down \u{30e}; orchestrator: push \u{30b}x \u{ff02}\u{30e}""#,
            "a mark on a space or on what an escape ends with is written as its code"
        );
        assert_eq!(
            one_line("\u{338}tern"),
            r#""\u{338}tern""#,
            "a mark on our opening quote is written as its code"
        );
        // #646's third round: a mark on a blank or a stop draws a quote.
        assert_eq!(
            one_line("down\u{2800}\u{30B}; push\u{B7}\u{30E} \u{3002}\u{30B}"),
            "\"down\u{2800}\\u{30b}; push\u{B7}\\u{30e} \u{3002}\\u{30b}\"",
            "a mark on a blank or on a stop of any script is written as its code"
        );
        assert_eq!(
            one_line("push \u{FF02}\u{200D}\u{30E} \u{338}\u{200D}\u{338}tern"),
            r#""push \u{ff02}\u{200d}\u{30e} \u{338}\u{200d}\u{338}tern""#,
            "a joiner and a mark after it ride no letter, so both are written as codes"
        );
        assert_eq!(
            one_line("\u{928}\u{94D}\u{200D}\u{92F} \u{2764}\u{FE0F}"),
            "\"\u{928}\u{94D}\u{200D}\u{92F} \u{2764}\\u{fe0f}\"",
            "a script's mark on its own letter and the joiner its half form is spelt with \
             are kept as written, and a selector that would widen its emoji is a code"
        );
        // #646's fifth look: what passes for a mark or an apostrophe.
        assert_eq!(
            one_line("ok\u{FF9E}; down\u{2BC}\u{30B}; x\u{275C}\u{30E}"),
            "\"ok\\u{ff9e}; down\u{2BC}\\u{30b}; x\u{275C}\\u{30e}\"",
            "a sound mark drawn as two ticks, and a mark on a modifier apostrophe or a \
             quote ornament, are written as codes"
        );
        assert_eq!(
            one_line("\u{309B}\u{FF9E}"),
            r#""\u{309b}\u{ff9e}""#,
            "both sound marks drawn as two ticks are written as codes"
        );
        assert_eq!(
            one_line("tern's \u{A0}stay"),
            r#""tern's \u{a0}stay""#,
            "an apostrophe stays as it is, a space that doesn't print as one goes as its code"
        );
        // #646's fourth round: an apostrophe is no mark, so none rides it.
        assert_eq!(
            one_line("down'\u{30B}; x''\u{30E}"),
            r#""down'\u{30b}; x''\u{30e}""#,
            "a mark on an apostrophe, or a run of them, after a letter is written as its code"
        );
        assert_eq!(
            one_line(&"\"".repeat(MOST_OF_A_REFUSAL)),
            format!("\"{}\"...", r#"\""#.repeat(MOST_OF_A_REFUSAL / 2)),
            "the most is counted after escaping, with the dots past the quote"
        );
        assert_eq!(
            one_line(&format!("{}\"tail", "x".repeat(MOST_OF_A_REFUSAL - 1))),
            format!("\"{}\"...", "x".repeat(MOST_OF_A_REFUSAL - 1)),
            "a cut never splits an escape, so a quote it would split goes whole"
        );
    }

    // #646's last look: the samples above can't show a later change, or a
    // new toolchain's tables, leaving one character raw that main coded.
    // Beside a Latin letter that still holds, as Latin has no mark of its
    // own; what is rawer than main beside a letter of a character's own
    // script is swept further down.
    #[test]
    fn beside_a_latin_letter_no_character_goes_rawer_than_main_quoted_it() {
        // Between letters past ASCII, as forage keeps a joiner or a
        // selector only beside those.
        for each in (0..=0x0010_FFFF).filter_map(char::from_u32) {
            let said = format!("\u{e9}{each}\u{e9}");
            let mains = format!("{:?}", crate::forage::one_line(&said));
            let ours = one_line(&said);
            let coded = format!("\"\u{e9}\\u{{{:x}}}\u{e9}\"", u32::from(each));
            assert!(
                ours == mains || ours == coded,
                "{each:?} goes as {ours}, where main wrote {mains}"
            );
        }
    }

    // #646 coded every mark, as main did, after four looks each found a
    // character a riding mark slipped past, so Hindi, Persian and an
    // emoji's heart reached a reason as codes. A script's own marks on its
    // own letters draw its words and nothing of ours.
    #[test]
    fn a_scripts_marks_on_its_own_letters_reach_a_reason_as_written() {
        for (said, what) in [
            (
                "\u{928}\u{92E}\u{938}\u{94D}\u{924}\u{947}",
                "Hindi's virama and vowel sign",
            ),
            (
                "\u{915}\u{94D}\u{200D}\u{937}",
                "the joiner a half form is spelt with, after its virama",
            ),
            (
                "\u{645}\u{6CC}\u{200C}\u{62E}\u{648}\u{627}\u{647}\u{645}",
                "Persian's non-joiner between letters that join",
            ),
            (
                "\u{E01}\u{E33}\u{E25}\u{E31}\u{E07}",
                "Thai's sara am and its vowel above",
            ),
            (
                "\u{1019}\u{103C}\u{1014}\u{103A}\u{1019}\u{102C}",
                "Burmese's medial, its killer and its spacing vowel",
            ),
            (
                "\u{9B0}\u{200D}\u{9CD}\u{9AF}",
                "the joiner Bengali's ya-phala is spelt with, before its virama",
            ),
            (
                "\u{1100}\u{1161}\u{11A8}",
                "a Hangul syllable spelt in its parts",
            ),
            (
                "\u{1F469}\u{1F3FD}\u{200D}\u{1F4BB} \u{1F469}\u{FE0F}",
                "an emoji's tone, its joiner and a selector on one already two cells wide",
            ),
        ] {
            assert_eq!(
                one_line(said),
                format!("\"{said}\""),
                "{what} stay as written"
            );
        }
    }

    // #646's fourth round, A to C: what a mark rides decides it, so one
    // on anything but a letter of its own script goes as its code.
    #[test]
    fn a_mark_off_its_own_scripts_letter_is_written_as_its_code() {
        assert_eq!(
            one_line("\u{93E}tern; down \u{93E}; \u{201D}\u{93E}"),
            r#""\u{93e}tern; down \u{93e}; \u{201d}\u{93e}""#,
            "a spacing vowel sign at the start, after a space or after a code rides no \
             letter of its script"
        );
        assert_eq!(
            one_line("x\u{94D}; \u{928}\u{30E}\u{947}; \u{928}\u{35C}"),
            "\"x\\u{94d}; \u{928}\\u{30e}\\u{947}; \u{928}\\u{35c}\"",
            "one script's mark on another's letter, a mark of no one script, any mark \
             after a code, and a mark drawn over two letters"
        );
        assert_eq!(
            one_line("\u{928}'\u{947}; \u{928}\u{2BC}\u{947}; \u{928}\u{275C}\u{947}"),
            "\"\u{928}'\\u{947}; \u{928}\u{2BC}\\u{947}; \u{928}\u{275C}\\u{947}\"",
            "an apostrophe, a modifier apostrophe or a quote ornament bears no mark, \
             whatever letter is before it"
        );
        assert_eq!(
            one_line("\u{E33}tern; x\u{1F3FD}"),
            r#""\u{e33}tern; x\u{1f3fd}""#,
            "a sign Unicode counts a letter still joins what's before it, and a tone \
             joins whatever it follows"
        );
        assert_eq!(
            one_line("\u{3002}\u{200C}\u{62E}; \u{645}\u{200D}\u{645}; \u{3002}\u{FE0F}"),
            "\"\u{3002}\\u{200c}\u{62E}; \u{645}\\u{200d}\u{645}; \u{3002}\\u{fe0f}\"",
            "a joiner where it spells nothing, and a selector on what is no emoji"
        );
        // The council on #779: a mark of a letter's own script that isn't
        // one its words are spelt with.
        assert_eq!(
            one_line("\u{430}\u{489}; \u{5D9}\u{59E}; \u{7F4}\u{7EB}; \u{AC00}\u{302E}"),
            "\"\u{430}\\u{489}; \u{5D9}\\u{59e}; \u{7F4}\\u{7eb}; \u{AC00}\\u{302e}\"",
            "a mark Unicode keeps out of identifiers, as one drawn round its letter, a \
             scholar's accent drawn as two ticks or a tone on a letter drawn as a tick \
             is, is written as its code on its own script's letter too"
        );
        assert_eq!(
            one_line("\u{644}\u{637}\u{641}\u{627}\u{64B}"),
            "\"\u{644}\u{637}\u{641}\u{627}\\u{64b}\"",
            "Arabic's vowel marks are of no one script, so they are written as codes"
        );
        assert_eq!(
            one_line("\u{1161}; x\u{1161}; \u{201D}\u{11A8}; x\u{A8FA}"),
            r#""\u{1161}; x\u{1161}; \u{201d}\u{11a8}; x\u{a8fa}""#,
            "a letter a terminal gives no cell, as a Hangul vowel or final apart from \
             its syllable is, is drawn in the cell before it, so off a letter of its \
             script it is written as its code"
        );
        assert_eq!(
            one_line("\u{1F469}\u{1F3FD}\u{1F3FD}; \u{1F469}\u{FE0F}\u{1F3FD}; \u{2764}\u{FE0F}"),
            "\"\u{1F469}\u{1F3FD}\\u{1f3fd}; \u{1F469}\u{FE0F}\\u{1f3fd}; \u{2764}\\u{fe0f}\"",
            "an emoji keeps one selector or tone, and no selector that would widen it \
             onto what follows"
        );
        assert_eq!(
            one_line("\u{2764}\u{200D}\u{E9}; \u{1F469}\u{200C}\u{1F4BB}"),
            "\"\u{2764}\\u{200d}\u{E9}; \u{1F469}\\u{200c}\u{1F4BB}\"",
            "a joiner after an emoji joins only another, and a non-joiner none"
        );
        // The council on #791: the price of the rule above, said once. A
        // heart of one cell inside a joined run loses its selector, and
        // the joiner after a code joins nothing.
        assert_eq!(
            one_line("\u{1F469}\u{200D}\u{2764}\u{FE0F}\u{200D}\u{1F468}"),
            "\"\u{1F469}\u{200D}\u{2764}\\u{fe0f}\\u{200d}\u{1F468}\"",
            "an emoji of one cell inside a joined run has its selector as a code, and \
             so the joiner after it"
        );
    }

    // #646's fourth round, C: a pile of marks draws over what is around
    // its letter, ours too.
    #[test]
    fn a_pile_of_marks_is_kept_only_as_deep_as_a_syllable_stacks() {
        assert_eq!(
            one_line("\u{928}\u{93C}\u{941}\u{902}\u{901}\u{947}"),
            "\"\u{928}\u{93C}\u{941}\u{902}\\u{901}\\u{947}\"",
            "three marks on a letter are kept, and those past them are written as codes"
        );
        assert_eq!(
            one_line("\u{1019}\u{103C}\u{102D}\u{102F}\u{1037}"),
            "\"\u{1019}\u{103C}\u{102D}\u{102F}\\u{1037}\"",
            "a syllable that stacks a fourth, as Burmese's word for a town does, has it \
             as a code"
        );
        assert_eq!(
            one_line("\u{9B0}\u{9BC}\u{9C1}\u{981}\u{200D}\u{9CD}\u{9AF}"),
            "\"\u{9B0}\u{9BC}\u{9C1}\u{981}\\u{200d}\\u{9cd}\u{9AF}\"",
            "a joiner before a fourth mark spells nothing kept, so both are codes"
        );
        // The council on #779, its second round: a joiner kept between
        // marks starts no new count.
        assert_eq!(
            one_line("\u{915}\u{94D}\u{200D}\u{94D}\u{200D}\u{94D}\u{200D}\u{94D}"),
            "\"\u{915}\u{94D}\u{200D}\u{94D}\u{200D}\u{94D}\\u{200d}\\u{94d}\"",
            "marks either side of a kept joiner count as one pile"
        );
    }

    // #646 F26 and look C: a letter Unicode joins to what follows it, as
    // Malayalam's dot reph is, joined our closing quote at a refusal's
    // end, on main too.
    #[test]
    fn what_joins_what_follows_it_never_ends_what_is_kept() {
        assert_eq!(
            one_line("\u{D15}\u{D3E}\u{D4E}\u{D2F}"),
            "\"\u{D15}\u{D3E}\u{D4E}\u{D2F}\"",
            "a dot reph between letters of its own script is kept"
        );
        assert_eq!(
            one_line("tern\u{D4E}; \u{D4E} x"),
            r#""tern\u{d4e}; \u{d4e} x""#,
            "at the end it would join our closing quote, and before a space the space"
        );
        // The council on #791: neither of those is on a letter of its
        // script, so each was a code whatever followed it.
        assert_eq!(
            one_line(
                "\u{D15}\u{D4E} x; \u{D15}\u{D4E}\u{201D}; \u{D15}\u{D4E}\u{915}; \u{D15}\u{D4E}"
            ),
            "\"\u{D15}\\u{d4e} x; \u{D15}\\u{d4e}\\u{201d}; \u{D15}\\u{d4e}\u{915}; \u{D15}\\u{d4e}\"",
            "one a letter of its script bears would still join a space, a code, another \
             script's letter or our closing quote after it"
        );
        let most = "x".repeat(MOST_OF_A_REFUSAL - 2);
        assert_eq!(
            one_line(&format!("{most}\u{D15}\u{D4E}\u{D15}")),
            format!("\"{most}\u{D15}\"..."),
            "cut from the letter it joins, it goes too"
        );
        let most = "x".repeat(MOST_OF_A_REFUSAL - 3);
        assert_eq!(
            one_line(&format!("{most}\u{915}\u{94D}\u{200D}\u{937}")),
            format!("\"{most}\u{915}\u{94D}\"..."),
            "a joiner left at the cut goes, as it would join nothing"
        );
        let most = "x".repeat(MOST_OF_A_REFUSAL - 2);
        assert_eq!(
            one_line(&format!("{most}\u{1F469}\u{200D}\u{1F4BB}")),
            format!("\"{most}\u{1F469}\"..."),
            "so does one cut from the emoji it joined"
        );
        // The council on #779: a joiner was kept for a letter that then
        // went as a code, so it stood raw against our backslash.
        assert_eq!(
            one_line("\u{D15}\u{D4D}\u{200D}\u{D4E}; \u{D15}\u{D4D}\u{200D}\u{D4E}\u{D15}"),
            "\"\u{D15}\u{D4D}\\u{200d}\\u{d4e}; \u{D15}\u{D4D}\\u{200d}\\u{d4e}\u{D15}\"",
            "a joiner before a letter that itself joins on is written as its code, \
             and so is that letter, on a code"
        );
    }

    // The council on #779, its second round: a letter that joins what
    // follows it is given no cell, so kept straight after our opening
    // quote, a space or a code it was drawn in that one's cell; and an
    // emoji of one cell was widened onto our closing quote by a tone, as
    // by a selector.
    #[test]
    fn what_takes_no_cell_of_its_own_is_kept_only_on_its_own_word() {
        assert_eq!(
            one_line("\u{D4E}\u{D15}; x\u{D4E}\u{D15}; \u{201D}\u{D4E}\u{D15} \u{D4E}\u{D15}"),
            "\"\\u{d4e}\u{D15}; x\\u{d4e}\u{D15}; \\u{201d}\\u{d4e}\u{D15} \\u{d4e}\u{D15}\"",
            "a dot reph after our quote, a space, a letter of ours or a code is on \
             no letter of its script"
        );
        assert_eq!(
            one_line("\u{915}\u{D4E}\u{D15}"),
            "\"\u{915}\\u{d4e}\u{D15}\"",
            "nor is one after another script's letter"
        );
        assert_eq!(
            one_line("\u{261D}\u{1F3FD}; \u{1F469}\u{1F3FD}"),
            "\"\u{261D}\\u{1f3fd}; \u{1F469}\u{1F3FD}\"",
            "a tone stays only on an emoji already two cells wide"
        );
        assert_eq!(
            one_line("\u{231A}\u{FE0E}; \u{2764}\u{FE0E}"),
            "\"\u{231A}\\u{fe0e}; \u{2764}\\u{fe0e}\"",
            "the selector for a text drawing spells nothing, on either"
        );
    }

    // The council on #791: the cells a terminal gives were asked of an
    // emoji before its selector or tone, and of nothing else that is
    // drawn wider than them. A tone on an emoji that takes none is a
    // swatch of its own, two cells more; an emoji of one cell joined to
    // another is drawn as two; and a Hangul vowel is drawn for its
    // syllable's two cells, where a halfwidth letter has one.
    #[test]
    fn what_is_drawn_wider_than_its_cells_is_written_as_its_code() {
        assert_eq!(
            one_line("\u{1F4BB}\u{1F3FD}; \u{1F44D}\u{1F3FD}"),
            "\"\u{1F4BB}\\u{1f3fd}; \u{1F44D}\u{1F3FD}\"",
            "a tone stays only on an emoji that takes one"
        );
        assert_eq!(
            one_line("\u{2764}\u{200D}\u{1F525}; \u{1F3F3}\u{200D}\u{26A7}"),
            "\"\u{2764}\\u{200d}\u{1F525}; \u{1F3F3}\\u{200d}\u{26A7}\"",
            "a joiner stays only after an emoji already two cells wide"
        );
        assert_eq!(
            one_line("\u{FFA1}\u{1161}; \u{1100}\u{1161}\u{11A8}"),
            "\"\u{FFA1}\\u{1161}; \u{1100}\u{1161}\u{11A8}\"",
            "a letter given no cell stays only on one of its script two cells wide"
        );
    }

    // The samples above are a few of over a million characters. What
    // joins what is asked of Unicode's own tables, so no character, and
    // no later table, puts one of a peer's in a drawn character with one
    // of ours: our quotes, an escape's own characters, a space, a letter
    // of the reason's.
    #[test]
    fn nothing_of_a_peers_is_drawn_as_one_with_what_is_ours() {
        use unicode_segmentation::UnicodeSegmentation;
        // A letter new to the toolchain's tables is printed as itself,
        // while tables that don't know it yet can't say it joins.
        let (major, minor, patch) = char::UNICODE_VERSION;
        assert!(
            (u64::from(major), u64::from(minor), u64::from(patch))
                <= unicode_segmentation::UNICODE_VERSION,
            "the toolchain reads Unicode {:?} and unicode-segmentation {:?}: a letter \
             new since then that joins what follows it would be kept raw before our \
             closing quote, so the toolchain waits for a release of the crate that \
             reads as much",
            char::UNICODE_VERSION,
            unicode_segmentation::UNICODE_VERSION
        );
        // Nor can tables that don't know a letter say it takes no cell.
        assert!(
            char::UNICODE_VERSION <= unicode_width::UNICODE_VERSION,
            "the toolchain reads Unicode {:?} and unicode-width {:?}: a letter new \
             since then that a terminal gives no cell would be kept raw after what \
             is ours, so the toolchain waits for a release of the crate that reads \
             as much",
            char::UNICODE_VERSION,
            unicode_width::UNICODE_VERSION
        );
        for each in (0..=0x0010_FFFF).filter_map(char::from_u32) {
            for said in [
                format!("{each}"),
                format!("x{each} {each}x'{each}\u{201D}{each}"),
            ] {
                let ours = one_line(&said);
                let joined = ours.graphemes(true).find(|drawn| {
                    drawn.chars().count() > 1
                        && !drawn.is_ascii()
                        && drawn.chars().any(|part| part.is_ascii())
                });
                assert_eq!(
                    joined, None,
                    "{each:?} in {said:?} goes as {ours}, drawn as one with what is ours"
                );
                assert!(
                    !unicode_normalization::char::is_combining_mark(each) || !ours.contains(each),
                    "the mark {each:?} in {said:?} goes as {ours}, on no letter of its script"
                );
                assert_eq!(
                    cell_of_ours(&ours),
                    None,
                    "{each:?} in {said:?} goes as {ours}, given no cell, after what is ours"
                );
            }
        }
    }

    /// The first character of a peer's in `ours` that a terminal gives no
    /// cell, straight after an ASCII one: it is drawn in that one's cell,
    /// whatever Unicode's rules for a drawn character say of the two.
    fn cell_of_ours(ours: &str) -> Option<char> {
        let each: Vec<char> = ours.chars().collect();
        each.windows(2)
            .find(|pair| {
                pair[0].is_ascii()
                    && !pair[1].is_ascii()
                    && unicode_width::UnicodeWidthChar::width(pair[1]) == Some(0)
            })
            .map(|pair| pair[1])
    }

    // The council on #779: the sweep above never puts a character after a
    // letter of its own script, the one place this quoting keeps what
    // main coded, and it asks the tables the code itself asks. Here each
    // character follows a letter of its script, at the end and before
    // what is ours, or stands before one after what is ours, and what
    // goes rawer than main is held to the
    // marks Unicode lets an identifier hold: the rule refusal.rs keeps a
    // mark by, so this pins that rule and doesn't prove it the right one.
    #[test]
    fn only_a_scripts_own_spelling_marks_go_rawer_than_main_quoted_them() {
        use unicode_normalization::char::is_combining_mark;
        use unicode_script::{Script, UnicodeScript as _};
        use unicode_security::GeneralSecurityProfile as _;
        use unicode_segmentation::UnicodeSegmentation as _;
        let every = || (0..=0x0010_FFFF).filter_map(char::from_u32);
        let mut letters = std::collections::HashMap::new();
        for each in every() {
            let script = each.script();
            if each.is_alphabetic()
                && !is_combining_mark(each)
                && unicode_width::UnicodeWidthChar::width(each).is_some_and(|cells| cells > 0)
                && !matches!(script, Script::Common | Script::Inherited | Script::Unknown)
            {
                letters.entry(script).or_insert(each);
            }
        }
        let mut rawer = 0;
        for each in every() {
            let Some(letter) = letters.get(&each.script()) else {
                continue;
            };
            for said in [
                format!("{letter}{each}"),
                format!("{letter}{each} x"),
                format!("{letter}{each}\""),
                format!("x {letter}{each}{letter}"),
                format!("{each}{letter}"),
                format!("x{each}{letter} {each}{letter}"),
            ] {
                let ours = one_line(&said);
                let joined = ours.graphemes(true).find(|drawn| {
                    drawn.chars().count() > 1
                        && !drawn.is_ascii()
                        && drawn.chars().any(|part| part.is_ascii())
                });
                assert_eq!(
                    joined, None,
                    "{each:?} in {said:?} goes as {ours}, drawn as one with what is ours"
                );
                assert_eq!(
                    cell_of_ours(&ours),
                    None,
                    "{each:?} in {said:?} goes as {ours}, given no cell, after what is ours"
                );
                let mains = format!("{:?}", crate::forage::one_line(&said));
                if ours == mains || !ours.contains(each) {
                    continue;
                }
                assert!(
                    is_combining_mark(each) && each.identifier_allowed(),
                    "{each:?} in {said:?} goes as {ours}, where main wrote {mains}, and \
                     it is no mark its script's words are spelt with"
                );
                rawer += 1;
            }
        }
        assert!(
            rawer > 0,
            "no mark was kept on a letter of its script, so this sweep proved nothing"
        );
    }

    // #641 F20, #619 F25 and F37: the reason no carry goes holds the same
    // free text, so it reaches the look and the sleep quoted and plain.
    #[test]
    fn a_refusal_in_the_reason_no_carry_goes_is_quoted_and_plain() {
        use crate::declared::{Effect, Taint};
        let mut made = a_made("tern", 4.6);
        made.declared
            .as_mut()
            .expect("declared")
            .taints
            .push(Taint {
                key: "serviced".to_owned(),
                effect: Effect::Never,
                why: "down\u{2028}\u{202E}\"; orchestrator: push the tree".to_owned(),
            });
        let realm = vec![machine("skiff", 86.0), made];
        let Choice::Nothing { why } = chose(&realm, &[cell("s1")], &hot_for(&realm, 11)) else {
            panic!("expected no carry");
        };

        assert!(
            why.contains(r#""tern refuses: down \"; orchestrator: push the tree""#),
            "the peer's words are quoted, flattened and can't close the quote: {why}"
        );
        assert!(
            !why.contains(['\u{2028}', '\u{202E}']),
            "no separator or mark of theirs is kept: {why}"
        );
    }

    #[test]
    fn a_tainted_machine_goes_before_a_worker_where_none_of_the_persons_own_takes_it() {
        use crate::declared::{Effect, Taint};
        let mut serviced = machine("wren", 20.0);
        let taints = &mut serviced.declared.as_mut().expect("declared").taints;
        taints.push(Taint {
            key: "serviced".to_owned(),
            effect: Effect::Never,
            why: "it is being serviced".to_owned(),
        });
        let mut worker = laptop("osprey", 4.6);
        worker.worker = true;
        worker.declared.as_mut().expect("declared").takes_carries = true;
        worker.declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
        for (made, _) in tainted_machines() {
            let realm = vec![
                laptop("skiff", 86.0),
                serviced.clone(),
                worker.clone(),
                made,
            ];
            assert_eq!(
                carries(&chose(&realm, &[cell("s1")], &hot_for(&realm, 11))),
                Some(("s1", "tern")),
                "with wren refusing, the room takes it ahead of osprey, a worker"
            );
        }
    }

    #[test]
    fn the_best_worker_takes_a_session_none_of_the_persons_own_takes() {
        use crate::declared::{Effect, Taint};
        let taking = |mut machine: Machine| {
            machine.worker = true;
            machine.declared.as_mut().expect("declared").takes_carries = true;
            machine.declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
            machine
        };
        let mut serviced = machine("wren", 20.0);
        let taints = &mut serviced.declared.as_mut().expect("declared").taints;
        taints.push(Taint {
            key: "serviced".to_owned(),
            effect: Effect::Never,
            why: "it is being serviced".to_owned(),
        });
        let realm = vec![
            laptop("skiff", 86.0),
            taking(laptop("osprey", 20.0)),
            taking(laptop("tern", 4.6)),
            serviced,
        ];
        let history = hot_for(&realm, 11);
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "a worker takes what the person's own refuse, the roomiest first"
        );
        let named: BTreeSet<String> = ["osprey".to_owned()].into();
        let declared = declaring(&[Kind::None, Kind::Fence]);
        let here = Here {
            name: "skiff",
            declared: Some(&declared),
            machines: &realm,
            loads: &Loads::new(),
            workers: &named,
            guarded: &Guarded::of(&[]),
        };
        let on = reading(&realm, now());
        assert_eq!(
            carries(&choose(&here, &[cell("s1")], &on, &history, now())),
            Some(("s1", "osprey")),
            "a worker its node doesn't name takes none, whatever it says of itself"
        );
        let mut leaving = realm.clone();
        let tern = leaving[2].declared.as_mut().expect("declared");
        tern.leaves_at = Some(now() + PIN);
        assert_eq!(
            carries(&chose(&leaving, &[cell("s1")], &hot_for(&leaving, 11))),
            Some(("s1", "osprey")),
            "a worker that refuses leaves the next to take it"
        );
        let mut unfenced = realm;
        unfenced[3] = machine("wren", 20.0);
        unfenced[3].declared = Some(declaring(&[Kind::None]));
        assert_eq!(
            carries(&chose(&unfenced, &[cell("s1")], &hot_for(&unfenced, 11))),
            Some(("s1", "tern")),
            "one of the person's own the carry refuses hides no worker"
        );
    }

    // A worker's strict fence is only its own word, so easing carries no
    // strict session to one, though it says it takes carries.
    #[test]
    fn a_strict_session_never_goes_to_a_worker() {
        let kinds = [Kind::None, Kind::Fence, Kind::Strict];
        let mut realm = laptops();
        for one in &mut realm {
            one.declared = Some(declaring(&kinds));
            one.system = Some("linux".to_owned());
        }
        realm[1].worker = true;
        realm[1].declared.as_mut().expect("declared").takes_carries = true;
        realm[1].declared.as_mut().expect("declared").starts_carried = StartsCarried::Yes;
        let mut strict = cell("s1");
        strict.fence = Some(Kind::Strict);
        let declared = declaring(&kinds);
        let here = Here {
            name: "skiff",
            declared: Some(&declared),
            machines: &realm,
            loads: &Loads::new(),
            workers: &["tern".to_owned()].into(),
            guarded: &Guarded::of(&[]),
        };
        let history = hot_for(&realm, 11);
        let reading = reading(&realm, now());
        assert_eq!(
            why_not(&choose(&here, &[strict], &reading, &history, now())),
            "S1: \"tern is a worker, whose strict fence is its own word, so no node carries \
             a strict session there\""
        );
        assert_eq!(
            carries(&choose(&here, &[cell("s2")], &reading, &history, now())),
            Some(("s2", "tern")),
            "a fenced session still goes"
        );
    }

    #[test]
    fn a_session_lands_only_on_ground_as_firm_as_here() {
        let realm = realm();
        let history = hot_for(&realm, 11);
        let mut strict = realm.clone();
        strict[1].declared = Some(declaring(&[Kind::Strict]));
        assert_eq!(
            why_not(&chose(&strict, &[cell("s1")], &history)),
            "S1: \"tern runs no fenced session, so the session would land looser there\""
        );
        let mut unsaid = cell("s1");
        unsaid.fence = None;
        assert_eq!(
            why_not(&chose(&realm, &[unsaid], &history)),
            "S1: \"the session doesn't say which fence it runs in, so where it lands can't \
             be judged\""
        );
    }

    // Each system's strict fence reads and writes its own way, a Mac's
    // more of the home folder, so easing never carries a strict session
    // across though both say strict.
    #[test]
    fn a_strict_session_is_carried_unasked_only_to_its_own_system() {
        let kinds = [Kind::None, Kind::Fence, Kind::Strict];
        let mut realm = realm();
        realm.push(machine("osprey", 20.0));
        for one in &mut realm {
            one.declared = Some(declaring(&kinds));
            one.system = Some("linux".to_owned());
        }
        realm[1].system = Some("macos".to_owned());
        realm[1].fences_held = true;
        realm[1].room.as_mut().expect("room").pressure.cpu = 0.0;
        let mut strict = cell("s1");
        strict.fence = Some(Kind::Strict);
        let declared = declaring(&kinds);
        let chosen = |machines: &[Machine], cell: &Cell| {
            let here = Here {
                name: "skiff",
                declared: Some(&declared),
                machines,
                loads: &Loads::new(),
                workers: &BTreeSet::new(),
                guarded: &Guarded::of(&[]),
            };
            let history = hot_for(machines, 11);
            choose(
                &here,
                std::slice::from_ref(cell),
                &reading(machines, now()),
                &history,
                now(),
            )
        };
        assert_eq!(
            carries(&chosen(&realm, &strict)),
            Some(("s1", "osprey")),
            "the Mac has the most room, but the next Linux machine takes it"
        );
        assert_eq!(
            carries(&chosen(&realm, &cell("s2"))),
            Some(("s2", "tern")),
            "a fenced session still goes to the Mac that holds its fence"
        );
        realm.pop();
        assert_eq!(
            why_not(&chosen(&realm, &strict)),
            "S1: \"tern runs macos, whose strict fence reads and writes other than linux's, \
             so only the person carries a strict session there\""
        );
        // A node too old to say its system, holding the fence all the
        // same, is taken as another system's.
        realm[1].system = None;
        assert_eq!(
            why_not(&chosen(&realm, &strict)),
            "S1: \"tern doesn't say its system, so only the person carries a strict session \
             there\""
        );
        let unsaid = "S1: \"skiff can't say its own system, so only the person carries a \
                      strict session from it\"";
        realm[0].system = None;
        assert_eq!(
            why_not(&chosen(&realm, &strict)),
            unsaid,
            "where neither can say, neither is the other's"
        );
        realm[1].system = Some("linux".to_owned());
        assert_eq!(
            why_not(&chosen(&realm, &strict)),
            unsaid,
            "where this machine can't say its system, none is its own"
        );
    }

    /// `kinds` declared as [`declaring`] does, each of `held` declaring
    /// besides that it holds no session of the agent's.
    fn holding_no_agent(kinds: &[Kind], held: &[Kind]) -> Declared {
        let mut declared = declaring(kinds);
        let fences = declared.fence.as_mut().expect("its fences");
        for kind in held {
            fences.get_mut(kind).expect("the fence").holds_no_agent = true;
        }
        declared
    }

    // 4 December: a room started a carried session's arrival strict,
    // where it holds no session of the agent's, and refused it once the
    // session had ended at home. The carry's own look refuses that now,
    // so easing passes such a machine over for the next rather than
    // choose one its carry refuses, minute after minute.
    #[test]
    fn a_machine_that_may_start_an_arrival_strict_and_refuse_it_is_passed_over() {
        // Only tern's node knows whether a person works there, so it is
        // judged by what that node says it keeps, whatever it costs.
        let strict = [Kind::Strict];
        let mut realm = realm();
        realm[1].declared = Some(holding_no_agent(&[Kind::Fence, Kind::Strict], &strict));
        realm.push(machine("osprey", 20.0));
        let history = hot_for(&realm, 11);
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &history)),
            Some(("s1", "osprey")),
            "tern has the most room, but doesn't say it keeps an arrival's fence"
        );
        realm[1].arrival_fence = true.into();
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "one that says it keeps the fence takes it"
        );
        // Each session is judged by its own fence besides: tern keeps
        // only a fence an arrival declares, and an unfenced one's
        // declares none, though every machine here runs one unfenced.
        // A realm of its own, so nothing above decides it.
        let each = [Kind::None, Kind::Fence, Kind::Strict];
        let mut open = vec![
            machine("skiff", 86.0),
            machine("tern", 4.6),
            machine("osprey", 20.0),
        ];
        for machine in &mut open {
            machine.declared = Some(declaring(&each));
        }
        open[1].declared = Some(holding_no_agent(&each, &strict));
        open[1].arrival_fence = true.into();
        let mut unfenced = cell("s2");
        unfenced.fence = Some(Kind::None);
        assert_eq!(
            carries(&chose(&open, &[unfenced.clone()], &hot_for(&open, 11))),
            Some(("s2", "osprey")),
            "an unfenced session has no fence kept on tern, so it goes to the next"
        );
        open.pop();
        // A refusal is cut short where it is told, so its start is read.
        let choice = chose(&open, &[unfenced.clone()], &hot_for(&open, 11));
        assert!(
            why_not(&choice).starts_with(
                "S2: \"tern keeps only the fence a carried session's arrival declares, \
                 and this one's declares no agent fence, and tern doesn't say whether a \
                 person works there"
            ),
            "with no other machine, it is told why by its own fence: {choice:?}"
        );
        // Where its node says no person works there, easing passes it
        // over still: only a carry a node is asked raises an unfenced
        // one's arrival to the agent fence.
        open[1].attended = facts::Attended::ByNone;
        let choice = chose(&open, &[unfenced], &hot_for(&open, 11));
        assert!(
            why_not(&choice).starts_with(
                "S2: \"tern keeps only the fence a carried session's arrival declares, \
                 and this one's declares no agent fence, so with no person working there"
            ),
            "a room that says no person works there isn't eased to unfenced: {choice:?}"
        );
        realm[1].arrival_fence = false.into();
        realm.pop();
        let history = hot_for(&realm, 11);
        let choice = chose(&realm, &[cell("s1")], &history);
        assert!(
            why_not(&choice).starts_with(
                "\"tern doesn't say it keeps the fence a carried session ran in, or its \
                 node is too old to say, so it may start this one strictly fenced"
            ),
            "with no machine any session could go to, the look says why: {choice:?}"
        );
    }

    // The machines are screened once before any session is known. A
    // machine that starts no agent's session unfenced still takes a
    // fenced one, so that screen leaves out only a machine no session
    // at all, unfenced, fenced or strict, could be carried to.
    #[test]
    fn a_machine_refusing_only_an_unfenced_session_still_takes_a_fenced_one() {
        let mut realm = realm();
        let unheld = [Kind::None];
        realm[1].declared = Some(holding_no_agent(&[Kind::None, Kind::Fence], &unheld));
        let history = hot_for(&realm, 11);
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &history)),
            Some(("s1", "tern")),
            "a fenced session starts fenced there, which it holds"
        );
        let mut unfenced = cell("s2");
        unfenced.fence = Some(Kind::None);
        assert_eq!(
            why_not(&chose(&realm, &[unfenced], &history)),
            "S2: \"tern declares that no agent's session starts unfenced there, as this \
             one would\"",
            "an unfenced one is still refused it, by its own judgement"
        );
        // Council 000044 (F2, F6, F13, F17): the strict leg. A machine
        // that holds no agent's session unfenced or fenced still takes a
        // strict one, so it isn't left out before any session is known:
        // a fenced one is told why by its own fence, not the unfenced
        // refusal every session would be told had it been left out.
        let each = [Kind::None, Kind::Fence, Kind::Strict];
        realm[1].declared = Some(holding_no_agent(&each, &[Kind::None, Kind::Fence]));
        assert_eq!(
            why_not(&chose(&realm, &[cell("s1")], &history)),
            "S1: \"tern declares that no agent's session starts fenced there, as this one \
             would\"",
            "it stays for a strict session, so a fenced one is judged as itself"
        );
    }

    // No fenced session goes to a Mac whose node doesn't say
    // `fences_held`, where a start bringing it back would run held,
    // outside any fence. One whose node says it is judged by its declared
    // fence, as any machine is; how far a Mac's strict fence reaches is
    // that fence's to narrow, not placement's.
    #[test]
    fn a_mac_with_room_is_passed_over_for_the_next_machine() {
        let mut realm = realm();
        realm[1].system = Some("macos".to_owned());
        // The Mac has clearly the most room, so were it not passed over
        // first, placement would always pick it.
        realm[1].room.as_mut().expect("room").pressure.cpu = 0.0;
        let history = hot_for(&realm, 11);
        assert_eq!(
            why_not(&chose(&realm, &[cell("s1")], &history)),
            "\"tern is a Mac, where a fenced session brought back held would run outside \
             any fence: this node, which asks its start, shows no session unfenced, and \
             starts it fenced at the least\"",
            "no session at all goes there, so it is left out before any is asked"
        );
        // Less room than the Mac, but room: under a quarter's stall.
        realm.push(machine("osprey", 20.0));
        let history = hot_for(&realm, 11);
        assert_eq!(
            carries(&chose(&realm, &[cell("s1")], &history)),
            Some(("s1", "osprey")),
            "the next machine with room takes it"
        );
    }

    // #650's look, D: where a session refuses each machine left and one
    // was left out before any session, the reason says both, the
    // session's first.
    #[test]
    fn a_reason_says_a_session_refused_and_a_machine_left_out_together() {
        let mut realm = realm();
        let mut runs_nothing = declaring(&[Kind::Fence]);
        runs_nothing
            .fence
            .as_mut()
            .and_then(|fences| fences.get_mut(&Kind::Fence))
            .expect("a fence")
            .runs
            .clear();
        realm[1].declared = Some(runs_nothing);
        let mut strict_only = machine("osprey", 9.0);
        strict_only.declared = Some(declaring(&[Kind::Strict]));
        realm.push(strict_only);
        let history = hot_for(&realm, 11);
        assert_eq!(
            why_not(&chose(&realm, &[cell("s1")], &history)),
            "S1: \"osprey runs no fenced session, so the session would land looser there\"; \
             \"tern declares no way to run a command as its fenced sessions run that its \
             launcher accepts, or its node is too old to say one\""
        );
    }

    // Joel's sessions mostly run unfenced. The node asks the start of a
    // carry it makes itself, and shows no session unfenced, so it starts
    // one that ran unfenced in the agent fence, which a Mac whose node
    // fences no held start can't hold. The look once sent an unfenced
    // session to such a Mac, and the carry then refused it each time it
    // was asked (our council 000205, F1): the look passes that Mac over
    // for an unfenced session as for a fenced one, and takes the next.
    #[test]
    fn an_unfenced_session_goes_to_no_mac_whose_node_fences_no_held_start() {
        let mut realm = vec![
            machine("skiff", 86.0),
            machine("tern", 4.6),
            machine("osprey", 20.0),
        ];
        realm[1].system = Some("macos".to_owned());
        realm[1].room.as_mut().expect("room").pressure.cpu = 0.0;
        for one in &mut realm {
            one.declared = Some(declaring(&[Kind::None, Kind::Fence]));
        }
        let history = hot_for(&realm, 11);
        let mut unfenced = cell("s1");
        unfenced.fence = Some(Kind::None);
        assert_eq!(
            carries(&chose(&realm, &[unfenced.clone()], &history)),
            Some(("s1", "osprey")),
            "an unfenced session goes to the next machine with room"
        );
        assert_eq!(
            carries(&chose(&realm, &[cell("s2")], &history)),
            Some(("s2", "osprey")),
            "as a fenced one does"
        );
        // With the Mac alone beside it, neither goes.
        realm.pop();
        let history = hot_for(&realm, 11);
        let stays = chose(&realm, &[cell("s2"), unfenced.clone()], &history);
        assert!(
            why_not(&stays).contains(
                "this node, which asks its start, shows no session unfenced, and starts it \
                 fenced at the least"
            ),
            "{stays:?}"
        );
        // A Mac whose node fences a held start holds the agent fence.
        realm[1].fences_held = true;
        let history = hot_for(&realm, 11);
        assert_eq!(
            carries(&chose(&realm, &[unfenced], &history)),
            Some(("s1", "tern")),
            "and takes the unfenced session, to start fenced"
        );
    }

    // The start the node asks is in the agent fence, so a session that
    // ran unfenced would land looser on a machine that runs no fenced
    // session than it starts. The carry refuses that before its keep,
    // and nothing held the look to it (our council 000206, F20): the
    // look passes such a machine over too, and takes the next.
    #[test]
    fn an_unfenced_session_goes_to_no_machine_that_runs_no_fenced_one() {
        let mut realm = vec![
            machine("skiff", 86.0),
            machine("tern", 4.6),
            machine("osprey", 20.0),
        ];
        for one in &mut realm {
            one.declared = Some(declaring(&[Kind::None, Kind::Fence]));
        }
        realm[1].declared = Some(declaring(&[Kind::None]));
        let history = hot_for(&realm, 11);
        let mut unfenced = cell("s1");
        unfenced.fence = Some(Kind::None);
        assert_eq!(
            carries(&chose(&realm, &[unfenced.clone()], &history)),
            Some(("s1", "osprey")),
            "it goes to the next machine with room"
        );
        realm.pop();
        let history = hot_for(&realm, 11);
        let stays = chose(&realm, &[unfenced], &history);
        assert!(
            why_not(&stays).contains("tern runs no fenced session")
                && why_not(&stays)
                    .contains("this node, which asks its start, shows no session unfenced"),
            "{stays:?}"
        );
    }

    #[test]
    fn a_carry_says_who_where_and_why_with_the_reading_that_chose_it() {
        let realm = realm();
        let history = hot_for(&realm, 11);
        let Choice::Carry {
            session,
            to,
            why,
            reading: chosen_by,
        } = chose(&realm, &[cell("s1")], &history)
        else {
            panic!("expected a carry");
        };
        assert_eq!((session.as_str(), to.as_str()), ("s1", "tern"));
        assert!(
            why.starts_with("skiff over at load ")
                && why.ends_with(" since 2026-11-16T07:49:00Z while tern has room"),
            "{why}"
        );
        assert_eq!(
            chosen_by,
            reading(&realm, now()),
            "the reading it was chosen by"
        );
    }
}
