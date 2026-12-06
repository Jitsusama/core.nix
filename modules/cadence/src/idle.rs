//! Waking a session of an orchestrator's that has sat idle, and telling
//! the orchestrator when waking it didn't take. A session that finished
//! its piece and waits to be told its next one does nothing all night
//! unless someone notices. So each one listening, its pi running this
//! boot, that names a next step of its own, or names none on a quest, is
//! asked itself twenty minutes past its last turn, with a question, which
//! starts its turn, unless background work of its own has run for less
//! than an hour of it; and each one still idle two hours past it is named to
//! the orchestrator its presence names, once the question has had twenty
//! minutes to take. A session is asked once for each step and told of
//! once for each idle spell, and once a day only for a step it was asked
//! of or while it is spared its wake, until it is seen naming another
//! step, on another quest or spared no longer, or its turns since add up
//! to more than an answer's: each turn begins a spell, so on 6 December
//! F0BKO3, asked at 16:12 of a step others held, answered at 23:18 that it
//! held none, and its orchestrator was told at 01:22, the old ask cited,
//! that it had sat idle two hours. On 18 November OX4WFV sat idle from
//! 07:52 to
//! 10:11 past a 09:00 due: only its orchestrator was ever to hear, after
//! two hours, and each host restart began its spell again. That evening
//! SEYNT2 sat idle from 20:25 to 23:11 unwoken, naming no step and with
//! two alarm loops running for hours. Everything here is a decision over
//! what was read; tell.rs reads and sends.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::ANSWERS_GO;
use crate::mesh::Presence;

pub mod dated;
mod tell;

pub use tell::wake;

/// Whether a quest's README says it routes: `hears: addressed` is the
/// harness's mark for a quest whose sessions hear in full only what is
/// put to them, as Joel's router does. Its cell is idle by design, waiting
/// on his lines, so it is never woken and no orchestrator hears of it: on
/// 19 November 8GYNJ6, the void, was woken at 03:10 and 05:10 to no end.
#[must_use]
pub fn routes(readme: &str) -> bool {
    let front = crate::axes::plans::front(readme);
    crate::axes::plans::field(front, "hears")
        .is_some_and(|hears| hears.trim_matches(['"', '\'']) == "addressed")
}

/// The sessions a quest's README lists as detached from it, by id, read
/// by revive's parser. The harness keeps one listing a session, set back
/// to active when it attaches again; an older README may list one twice,
/// and then its last listing counts here (revive's judge takes its
/// first). A session's mesh
/// presence keeps naming the quest it had loaded after it puts it down,
/// so on 3 December B35A8B84, B105F9DA and 11983E63, helpers that had
/// unloaded ISXEG8's quest at its word at 07:36, were woken to it again
/// and again; the quest's own record said each was detached.
#[must_use]
pub fn detached(readme: &str) -> BTreeSet<String> {
    let mut last = BTreeMap::new();
    for session in crate::revive::quest(readme).sessions {
        last.insert(session.id, session.status == "detached");
    }
    last.into_iter()
        .filter_map(|(id, detached)| detached.then_some(id))
        .collect()
}

/// The priorities of a quest left to wait its turn by choice: queued,
/// parked on the bench or put off to someday, as the hour's cells measure
/// reads them.
const WAITING: [&str; 3] = ["queued", "bench", "someday"];

/// Whether a quest's README says it rests: its priority waits by choice,
/// as `quest park` and `quest defer` set it. Its cell parked it there, as
/// a wake tells it to when it waits on someone or has nothing left, so it
/// is never woken and no orchestrator hears of it, as for one that routes.
/// By 04:32 on 1 December V48DDA had been woken five times since parking
/// its quest on the bench at 20:32, answering the same each time, a turn
/// each. Its status alone never rests it, so a cell on a quest blocked is
/// still woken to park with a note, and its orchestrator told; and an ended
/// quest keeps the priority it had, so one concluded or retired never
/// rests, its cell woken to park as it ended. A cell whose next step is
/// dated is not left alone once its start comes until it is woken to it
/// (see `step_waits`), and is left alone again after.
#[must_use]
pub fn rests(readme: &str) -> bool {
    let front = crate::axes::plans::front(readme);
    let field = |key| crate::axes::plans::field(front, key).unwrap_or_default();
    resting(field("priority"), field("status"))
}

/// The statuses of a quest ended for good.
const ENDED: [&str; 2] = ["concluded", "retired"];

/// Whether a quest of this `priority` and `status`, as its README writes
/// them, rests (see `rests`).
#[must_use]
pub fn resting(priority: &str, status: &str) -> bool {
    let bare = |word: &str| word.trim().trim_matches(['"', '\'']).to_owned();
    WAITING.contains(&bare(priority).as_str()) && !ENDED.contains(&bare(status).as_str())
}

/// How long a session with a next step may sit idle before it is woken:
/// the hour's cells measure names one idle this long, by its
/// orchestrator's overnight rule of 16 November.
pub const WAKE_AFTER: i64 = 20 * 60;

/// How long a session may sit idle before its orchestrator hears of it.
pub const IDLE_FOR: i64 = 2 * 3600;

/// Whether a resting cell's next step, starting at `starts`, is due at
/// `now` as the hour's idle-cells measure counts it: in the `IDLE_FOR`
/// after its start. A start passed longer ago is read for days by
/// `dated::starts`. The wake goes by `step_waits`, which knows whether
/// the cell was woken to it.
#[must_use]
pub fn step_due(starts: Option<i64>, now: i64) -> bool {
    starts.is_some_and(|start| (0..IDLE_FOR).contains(&(now - start)))
}

/// Whether a resting cell's next step, starting at `starts`, waits on a
/// wake at `now`: from its start until the cell is woken to it (`asked`,
/// see `Woken::asked_of`). So it is woken once its own spell has run
/// `WAKE_AFTER`, however late that falls after the start or however long
/// the machine slept; a wake whose send failed is taken back and tried
/// again; and once woken it rests again, its orchestrator never told.
#[must_use]
pub fn step_waits(starts: Option<i64>, asked: bool, now: i64) -> bool {
    !asked && starts.is_some_and(|start| now >= start)
}

/// How many are woken in one tick. A host's restart brings dozens back at
/// once, and each woken starts a turn, so the longest idle go first and
/// the rest wait a tick: the background host ran out of memory at 03:23
/// on 18 November.
pub const WAKE_AT_MOST: usize = 4;

/// How long background work of its own holds back a session's wake past
/// its last turn. Its end starts a turn, but a loop sleeping until an
/// alarm hides an idle session for as long as it sleeps: on 18 November
/// SEYNT2 held one sleeping from 12:51 until 01:30, and sat idle from
/// 20:25 with nobody asking.
pub const WORKS_AT_MOST: i64 = 3600;

/// How much of a next step a wake quotes back to its session.
const QUOTED: usize = 160;

/// What a wake says of how its answer is read: a session rests by its
/// quest's priority or its own park marker, which the harness's park
/// workflow writes once it is idle (see `rests` and `Quiet::from`); a
/// question it asked, while unanswered, holds its wake (`Quiet::from`'s
/// `unasked`), and one its listing marks detached, or whose quest a live
/// session on another machine carries on a sidequest beneath it, is
/// spared its wake (`detached`, `tell::set_aside`), each still told of at
/// two hours; so a park said only in words rests nothing. On 3 December
/// VJYPRD, its seat moved to another session, answered "parked" in
/// words, its quest still driving with it attached, and was woken again.
const READ_BY: &str = "Cadence rests a session by its quest's priority or by the session's \
                       own park, which the harness makes once it is idle. A question it asked \
                       holds its wake while unanswered, and one its session listing marks \
                       detached, or whose quest a live session on another machine carries \
                       on a sidequest beneath it, is spared a wake, though its orchestrator \
                       still hears of each at two hours. An answer's words change none of \
                       these, so a park said only in words rests nothing.";

/// Who carries a spared seat's quest, by address and by the session the
/// sidequest beneath it lists as attached, and that sidequest, from which
/// the session is detached if it carries nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handed {
    pub by: String,
    pub session: String,
    pub on: String,
}

/// A session, as far as waking it or telling of its idleness needs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a separate fact read of its session"
)]
pub struct Quiet {
    pub address: String,
    pub session: String,
    pub quest: Option<String>,
    pub orchestrated_by: Option<String>,
    /// Waiting for something to do: listening, not working and not parked.
    pub listening: bool,
    /// Whether its pi runs, and ran during this boot.
    pub running: bool,
    /// When its last turn ended, in seconds, as its presence says; none
    /// once the presence's day began again at midnight.
    pub turned: Option<i64>,
    /// Whether a run of it is under way, as its presence's state says.
    pub busy: bool,
    /// When its idle spell began, as far as what was read says: its last
    /// turn's end, else its log's last write, else its pi's start. A
    /// restart begins no spell, since a session resumed idle is as idle as
    /// before.
    pub since: Option<i64>,
    /// When its pi started, in seconds.
    pub started: Option<i64>,
    /// Whether it has taken no turn since its pi started.
    pub unstarted: bool,
    /// The next step it names, the work it would wake to. None while it
    /// waits on an answer it asked for, or while its step names Joel,
    /// which only he can move, as the hour's cells measure has it.
    pub next: Option<String>,
    /// Whether it names no next step at all on a quest it holds, waiting
    /// on no answer: it is woken to the quest itself.
    pub stepless: bool,
    /// Whether background work of its own runs, whose end starts its turn
    /// without a word from anyone.
    pub working: bool,
    /// Whether its quest routes or rests (see `routes` and `rests`), so it
    /// is left alone.
    pub alone: bool,
    /// Whether it is left unwoken while its orchestrator still hears of it
    /// at two hours: a session its quest lists as detached, a helper
    /// naming no step on a quest another session holds a step on, or a
    /// seat whose quest a live session on another machine carries on a
    /// sidequest beneath it (see `tell::set_aside`). Unlike `alone`, a
    /// guess from what others say, so the two-hour line still catches one
    /// guessed wrong.
    pub spared: bool,
    /// Who carries its quest when it is spared as that seat, and where,
    /// so the two-hour line names whom to ask and what they'd detach from.
    pub handed: Option<Handed>,
    /// When its next step says it starts (see `dated`), in seconds: its
    /// spell begins no earlier.
    pub starts: Option<i64>,
}

impl Quiet {
    /// Reads one from a presence, given when its session's log was last
    /// written, the boot running now, whether it is parked, whether its
    /// background work runs and whether its process runs (see
    /// `Presence::runs`). A presence's last turn is gone once its day's
    /// usage starts again at midnight, so the log, written at each turn,
    /// stands in then: on 9 November one was said to have taken no turn
    /// since 22:32 when its last ended at 23:57. Only then, since a host
    /// writes every log it resumes: at 10:18 on 18 November one whose
    /// last turn was at 07:20 had its log written.
    #[must_use]
    pub fn from(
        p: &Presence,
        logged: Option<i64>,
        boot: Option<&str>,
        (parked, working): (bool, bool),
        runs: impl Fn(&Presence) -> bool,
    ) -> Option<Self> {
        let address = p.addresses.first()?.clone();
        let owner = p.owner.as_ref();
        let this_boot = boot.is_some() && owner.and_then(|o| o.boot_id.as_deref()) == boot;
        let started = owner.and_then(|o| o.started_at).map(|ms| ms / 1000);
        let turned = p.last_turn_ended();
        let ended = turned.or(logged);
        let unasked = p.wanting.is_null();
        Some(Self {
            address,
            session: p.session.clone(),
            quest: p.quest.clone(),
            orchestrated_by: p.orchestrated_by.clone(),
            listening: p.state == "listening" && !parked,
            running: this_boot && runs(p),
            turned,
            busy: p.state == "busy",
            since: ended.or(started),
            started,
            unstarted: started.is_some() && ended < started,
            next: p
                .next_step()
                .filter(|next| unasked && !next.contains("Joel"))
                .map(str::to_owned),
            stepless: unasked
                && p.quest.as_deref().is_some_and(|q| !q.is_empty())
                && p.next_step().is_none(),
            working,
            alone: false,
            spared: false,
            handed: None,
            starts: None,
        })
    }

    /// The step it would be woken to at `now`, its spell begun at `since`:
    /// its own next step, or none named on its quest, said as the empty
    /// step. None while background work of its own has run under
    /// `WORKS_AT_MOST` of the spell, since that work's end wakes it, and
    /// while it is spared, so it is told of rather than woken.
    fn step(&self, since: i64, now: i64) -> Option<&str> {
        if self.spared || (self.working && now - since < WORKS_AT_MOST) {
            return None;
        }
        self.named()
    }

    /// The step it names now, the empty step where it names none on its
    /// quest; none while it waits on an answer or on Joel.
    fn named(&self) -> Option<&str> {
        self.next.as_deref().or(self.stepless.then_some(""))
    }

    /// Its orchestrator, when it is one of an orchestrator's, listening
    /// and running.
    fn led(&self) -> Option<&str> {
        let by = self.orchestrated_by.as_deref()?;
        (!by.is_empty()
            && !self.alone
            && !by.eq_ignore_ascii_case(&self.address)
            && self.listening
            && self.running)
            .then_some(by)
    }

    /// How its spell, begun at `since`, began, with `whose` for its own or
    /// its pi's.
    fn how(&self, since: i64, whose: &str, clock: &impl Fn(i64) -> String) -> String {
        if self.starts == Some(since) {
            return format!("{whose} next step said it starts at {}", clock(since));
        }
        match self.started.filter(|s| self.unstarted && *s != since) {
            Some(started) => format!(
                "{whose} last turn ended at {}, before {whose} pi started again at {}, \
                 with none since",
                clock(since),
                clock(started)
            ),
            None if self.unstarted => format!(
                "{whose} pi started at {} and has taken no turn since",
                clock(since)
            ),
            None => format!("{whose} last turn ended at {}", clock(since)),
        }
    }
}

/// A step a session was asked to take up: the spell it was asked in, when,
/// and the step, so it isn't asked of the same step twice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Woken {
    pub since: i64,
    pub at: i64,
    /// The step, or empty when it was woken to its quest, naming none.
    #[serde(default)]
    pub next: String,
    /// When it was last woken to its quest, so one going back and forth
    /// between a step and none is woken to its quest at most once in
    /// `IDLE_FOR`, and its orchestrator hears of it in time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_quest: Option<i64>,
}

impl Woken {
    /// Whether it asked the session of `next`, a step starting at `starts`:
    /// a wake before the step's start, as one before this read starts
    /// gave, didn't ask it of the step.
    #[must_use]
    pub fn asked_of(&self, next: &str, starts: Option<i64>) -> bool {
        self.next == next && starts.is_none_or(|starts| self.at >= starts)
    }
}

/// How long what an orchestrator heard of a session stands, in seconds:
/// a day. Past it the same is told again, so one that worked hours on
/// the step it was heard of and then stalled on it, or one woken to its
/// quest spell after spell, still ends at someone.
pub const HEARD_FOR: i64 = 24 * 3600;

/// How long the ticks may see a session under way after it was heard
/// of, in seconds, and it still have only answered: five minutes, one
/// tick to the next. Past it the session worked, and its next idleness
/// is news whatever step it names. A step's name alone can't show that:
/// one that works hours on the step it was heard of, a spared helper
/// that takes its next piece naming none, and one naming no step that is
/// given a piece would each sit unsaid for the rest of the day.
pub const ANSWERS_WITHIN: i64 = 5 * 60;

/// How far apart two ticks that both see a session under way may be, in
/// seconds, and be one stretch: ten minutes, two ticks, so one tick that
/// never ran breaks none. Past it cadence wasn't looking, and what it
/// saw at either end says nothing of between.
const ONE_STRETCH: i64 = 10 * 60;

/// What a session's orchestrator last heard of it at two hours idle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heard {
    /// The step it was asked of, empty for its quest; none where it was
    /// told of as spared its wake.
    pub step: Option<String>,
    /// Who heard: one that comes under another orchestrator is news to
    /// that one.
    pub by: String,
    /// When, in seconds.
    pub at: i64,
    /// The quest it was on, so idleness on another is news.
    #[serde(default)]
    pub quest: Option<String>,
    /// The stretch the ticks have seen it under way in, the last tick
    /// among them: from the first of them until the last, in seconds;
    /// none once a tick sees it at rest (see `sees`).
    #[serde(default)]
    pub moved: Option<(i64, i64)>,
}

impl Heard {
    /// Notes what the tick at `now` sees of `s`: under way, in a run or
    /// with background work of its own, which lengthens the stretch the
    /// tick before saw it in or begins one; or at rest, which ends it.
    /// So only work a tick finds still under way a tick later counts: a
    /// run that answers and ends between two ticks, however many of them
    /// a day brings, never does. A presence's last turn isn't asked: it
    /// is one model call, seconds long, of however many a run made since
    /// the tick before, and a job is no turn at all.
    fn sees(&mut self, s: &Quiet, now: i64) {
        let under_way = s.running && (s.busy || s.working);
        self.moved = under_way.then(|| match self.moved {
            Some((from, till)) if now - till <= ONE_STRETCH => (from, now),
            _ => (now, now),
        });
    }

    /// Whether it still stands for `s` as it is seen now: on the quest
    /// it was heard of on, seen under way since for no longer than an
    /// answer takes, and spared still, or naming no other step than the
    /// one heard of. One that waits on an answer names none, and keeps
    /// what was heard of it.
    fn stands(&self, s: &Quiet) -> bool {
        let same = match &self.step {
            None => s.spared,
            Some(step) => s.named().is_none_or(|named| named == step),
        };
        let answered = self
            .moved
            .is_none_or(|(from, till)| till - from < ANSWERS_WITHIN);
        same && self.quest == s.quest && answered
    }
}

/// The spells already told and steps already woken to, by session, so
/// each is done once.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Told {
    #[serde(default)]
    pub spells: BTreeMap<String, i64>,
    #[serde(default)]
    pub woken: BTreeMap<String, Woken>,
    /// The end of the last turn each session's presence named, so a spell
    /// read once it names none begins no earlier: on 19 November a host
    /// restart left 04TNWT's presence naming no turn, and the spell it was
    /// woken in the day before, which its turns since had ended, was read
    /// as 16 h 28 min idle.
    #[serde(default)]
    pub turns: BTreeMap<String, i64>,
    /// What each session's orchestrator last heard of it, so a session
    /// that takes turns without moving its step, or stays spared, is told
    /// of once, not at each spell those turns begin. Forgotten once the
    /// session is seen naming another step, on another quest, spared no
    /// longer or having worked (`watch`), and standing a day at most.
    #[serde(default)]
    pub heard: BTreeMap<String, Heard>,
}

impl Told {
    /// Whether `by` has heard already, within `HEARD_FOR` of `now`, what
    /// a line on `s` would say: that it was asked of `step`, or, naming
    /// none to wake it to, that it is spared its wake. One naming no step
    /// and not spared is heard of at each spell, as it always was.
    fn has_heard(&self, s: &Quiet, step: Option<&str>, by: &str, now: i64) -> bool {
        (step.is_some() || s.spared)
            && self.heard.get(&s.session).is_some_and(|heard| {
                heard.step.as_deref() == step
                    && heard.by.eq_ignore_ascii_case(by)
                    && (0..HEARD_FOR).contains(&(now - heard.at))
            })
    }

    /// Counts `by` as having heard it at `now` (see `has_heard`).
    fn hears(&mut self, s: &Quiet, step: Option<&str>, by: &str, now: i64) {
        if step.is_some() || s.spared {
            let heard = Heard {
                step: step.map(str::to_owned),
                by: by.to_owned(),
                at: now,
                quest: s.quest.clone(),
                moved: None,
            };
            self.heard.insert(s.session.clone(), heard);
        }
    }

    /// What a wake says of when `by` hears of `s` idle on `step`: at two
    /// hours, or, having heard of it on this step already, once it has
    /// worked since or a day after it did, so no wake promises a line its
    /// spell won't bring, or denies one work would.
    fn promise(&self, s: &Quiet, step: &str, by: &str, now: i64) -> String {
        if self.has_heard(s, Some(step), by, now) {
            format!(
                "{by} heard of it idle on this, and hears again once it has worked since, or \
                 a day after it did."
            )
        } else {
            format!("{by} hears of it at two hours idle.")
        }
    }
}

/// A line for a session itself, to wake it, or for its orchestrator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tell {
    pub session: String,
    pub to: String,
    pub text: String,
    pub wakes: bool,
}

/// When `s`'s spell began. Its own last turn says so when its presence
/// names one. Without one, its day began again at midnight, or a host
/// wrote its log on resuming it, and neither starts a spell: so the spell
/// already told or woken in stands, unless its last turn seen or what was
/// read began later.
fn spell(s: &Quiet, told: &Told) -> Option<i64> {
    let read = read_spell(s, told)?;
    Some(s.starts.map_or(read, |starts| read.max(starts)))
}

/// When `s`'s spell began as what was read says, before its step's start.
fn read_spell(s: &Quiet, told: &Told) -> Option<i64> {
    let since = s.since?;
    if s.turned.is_some() {
        return Some(since);
    }
    let kept = told
        .spells
        .get(&s.session)
        .copied()
        .into_iter()
        .chain(told.woken.get(&s.session).map(|w| w.since))
        .chain(told.turns.get(&s.session).copied())
        .filter(|kept| *kept <= since)
        .max();
    Some(kept.unwrap_or(since))
}

/// Takes back what `tell` counted said, when it couldn't be sent, so the
/// next tick says it again.
pub fn unsay(told: &mut Told, tell: &Tell) {
    if tell.wakes {
        told.woken.remove(&tell.session);
    } else {
        told.spells.remove(&tell.session);
        told.heard.remove(&tell.session);
    }
}

/// Keeps in `told` each of `sessions`' last turn, forgetting a session no
/// longer seen, since its spell needn't be remembered, so a spell still
/// reads from its true last turn once the presence names none after
/// midnight. What an orchestrator heard of one is forgotten as well once
/// it is seen naming another step, on another quest or spared no longer,
/// or once the ticks, of which this is the one at `now`, have seen it
/// moving longer than an answer takes (`ANSWERS_WITHIN`): its work since
/// makes its next idleness news, where an answer that moved nothing
/// doesn't. It runs under a pause too, which stops only what is sent: a
/// session woken at 17:50 that works until 23:50 under the night's pause
/// is otherwise read at 09:00 as idle since before 18:00.
pub fn watch(sessions: &[Quiet], told: &mut Told, now: i64) {
    let seen = |session: &String| sessions.iter().any(|s| &s.session == session);
    told.spells.retain(|session, _| seen(session));
    told.woken.retain(|session, _| seen(session));
    told.turns.retain(|session, _| seen(session));
    for s in sessions {
        if let Some(heard) = told.heard.get_mut(&s.session) {
            heard.sees(s, now);
        }
    }
    told.heard.retain(|session, heard| {
        sessions
            .iter()
            .any(|s| &s.session == session && heard.stands(s))
    });
    for s in sessions {
        if let Some(turned) = s.turned {
            let last = told.turns.entry(s.session.clone()).or_insert(turned);
            *last = (*last).max(turned);
        }
    }
}

/// What to say at `now`, minding what was said already and counting it
/// said, with `clock` writing a moment for a person. A line that can't be
/// sent is taken back with `unsay` by its caller.
pub fn due(
    sessions: &[Quiet],
    told: &mut Told,
    now: i64,
    clock: impl Fn(i64) -> String,
) -> Vec<Tell> {
    watch(sessions, told, now);
    let mut tells = wakes(sessions, told, now, &clock);
    for s in sessions {
        let (Some(by), Some(since)) = (s.led(), spell(s, told)) else {
            continue;
        };
        if now - since < IDLE_FOR || told.spells.get(&s.session) == Some(&since) {
            continue;
        }
        let step = s.step(since, now);
        // Asked of this step as `wakes` reads it: one woken before its
        // start, its wake held back since, is still to be asked.
        // A spared one names no step to wake it to, so any wake this spell
        // counts, from before it was spared.
        let woken = told
            .woken
            .get(&s.session)
            .filter(|w| match step {
                Some(step) => w.asked_of(step, s.starts),
                None => s.spared && w.since == since,
            })
            .cloned();
        let unwoken = woken.is_none();
        // One with a step to take up is asked first, and its orchestrator
        // hears only once the question has had time to take; one first seen
        // past two hours is asked this tick and told of in twenty minutes.
        if step.is_some() && woken.as_ref().is_none_or(|w| now - w.at < WAKE_AFTER) {
            continue;
        }
        // Each turn begins a spell, so one that answers and sits again with
        // the step it was asked of, or still spared, is heard of once.
        if told.has_heard(s, step, by, now) {
            continue;
        }
        told.hears(s, step, by, now);
        told.spells.insert(s.session.clone(), since);
        let minutes = (now - since) / 60;
        let on = s
            .quest
            .as_deref()
            .map_or_else(String::new, |q| format!(" on {q}"));
        let woken = woken.map_or_else(String::new, |w| {
            let what = if w.next.is_empty() {
                "its quest"
            } else {
                "its next step"
            };
            if w.since == since {
                format!(
                    " It was asked at {} to take up {what}, and has taken no turn since.",
                    clock(w.at)
                )
            } else {
                format!(
                    " It was asked at {} to take up {what}, and the turns since haven't \
                     moved it.",
                    clock(w.at)
                )
            }
        });
        let spared = match (&s.handed, s.spared && unwoken) {
            (
                Some(Handed {
                    by,
                    session: carrier,
                    on,
                }),
                true,
            ) => format!(
                " It wasn't woken, as {by}, on another machine, is attached to {on}, a \
                 sidequest beneath its quest, and so taken to carry it; if {by} doesn't, \
                 detach its session {carrier} from {on} with `quest session-detach`."
            ),
            (None, true) => " It wasn't woken, as its quest's README lists it detached, or \
                             another session on the quest names a step by its presence."
                .to_owned(),
            (_, false) => String::new(),
        };
        tells.push(Tell {
            session: s.session.clone(),
            to: by.to_owned(),
            text: format!(
                "{address}{on} has sat idle {h} h {m:02} min: {how} (session {session}).{woken}\
                 {spared} Give it its next piece, or park it if it has none.",
                address = s.address,
                h = minutes / 60,
                m = minutes % 60,
                how = s.how(since, "its", &clock),
                session = s.session,
            ),
            wakes: false,
        });
    }
    tells
}

/// The sessions to wake now, the longest idle first, at most
/// `WAKE_AT_MOST` of them. A session is asked once of each step: one that
/// answers without moving it is its orchestrator's to hear of, at two
/// hours, rather than asked again every twenty minutes all night.
fn wakes(
    sessions: &[Quiet],
    told: &mut Told,
    now: i64,
    clock: &impl Fn(i64) -> String,
) -> Vec<Tell> {
    let mut idle: Vec<(&Quiet, &str, i64, &str)> = sessions
        .iter()
        .filter_map(|s| {
            let by = s.led()?;
            let since = spell(s, told)?;
            let next = s.step(since, now)?;
            let asked = told.woken.get(&s.session).is_some_and(|w| {
                if next.is_empty() {
                    (w.next.is_empty() && w.since == since)
                        || w.to_quest.is_some_and(|at| now - at < IDLE_FOR)
                } else {
                    w.asked_of(next, s.starts)
                }
            });
            (!asked && now - since >= WAKE_AFTER).then_some((s, by, since, next))
        })
        .collect();
    idle.sort_by_key(|(s, _, since, _)| (*since, s.session.clone()));
    let mut tells = Vec::new();
    for (s, by, since, next) in idle.into_iter().take(WAKE_AT_MOST) {
        let to_quest = if next.is_empty() {
            Some(now)
        } else {
            told.woken.get(&s.session).and_then(|w| w.to_quest)
        };
        told.woken.insert(
            s.session.clone(),
            Woken {
                since,
                at: now,
                next: next.to_owned(),
                to_quest,
            },
        );
        let minutes = (now - since) / 60;
        let (h, m) = (minutes / 60, minutes % 60);
        let hears = told.promise(s, next, by, now);
        // Its work's end would have woken it, so one still running past
        // the hour is said, in case it is what the session waits on.
        let how = if s.working {
            format!(
                "{}, and background work of its own has run all that while, which may be \
                 what it waits on",
                s.how(since, "its", clock)
            )
        } else {
            s.how(since, "its", clock)
        };
        let text = if next.is_empty() {
            format!(
                "{address}: this session has sat idle {h} h {m:02} min on {quest}, naming no \
                 next step: {how}. Take up its next piece now, and focus a plan whose next \
                 item says it, so it can be woken to it. If it waits on someone, ask them \
                 with a question, or run `quest park` with a note saying on whom or on what, \
                 which rests the quest for every session on it; if its work is done, `quest \
                 conclude` it, or `quest park` with a note if closing it is another's; if \
                 its work moved to another session, `quest session-detach` this one. {READ_BY} \
                 Answer this with re, saying which. \
                 {ANSWERS_GO} {hears}",
                address = s.address,
                quest = quoted(s.quest.as_deref().unwrap_or("its quest")),
            )
        } else {
            format!(
                "{address}: this session has sat idle {h} h {m:02} min with a next step of \
                 its own, \"{next}\": {how}. Take it up now. If it waits on someone, ask \
                 them with a question, or run `quest park` with a note saying on whom, which \
                 rests the quest for every session on it; if it waits on work it runs in \
                 the background, say when it ends and leave the quest moving; if it is \
                 another's, hand it to them by name. \
                 {READ_BY} Answer this with re, saying which. \
                 {ANSWERS_GO} {hears}",
                address = s.address,
                next = quoted(next),
            )
        };
        tells.push(Tell {
            session: s.session.clone(),
            to: s.address.clone(),
            text,
            wakes: true,
        });
    }
    tells
}

/// A next step as a wake quotes it: its first `QUOTED` characters, since
/// it is the session's own words, sent back to it under cadence's name.
fn quoted(next: &str) -> String {
    let mut quoted: String = next.chars().take(QUOTED).collect();
    if quoted.len() < next.len() {
        quoted.push_str("...");
    }
    quoted
}

#[cfg(test)]
mod tests;
