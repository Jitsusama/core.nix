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
//! step, on another quest or spared no longer, or two ticks running find
//! it under way: each turn begins a spell, so on 6 December
//! F0BKO3, asked at 16:12 of a step others held, answered at 23:18 that it
//! held none, and its orchestrator was told at 01:22, the old ask cited,
//! that it had sat idle two hours. One no orchestrator leads is asked
//! itself a day past its last turn, and no one is told of it (see
//! `UNLED_AFTER`); an orchestrator is neither. On 18 November OX4WFV sat idle from
//! 07:52 to 10:11 past a 09:00 due: only its orchestrator was ever to hear, after
//! two hours, and each host restart began its spell again. That evening
//! SEYNT2 sat idle from 20:25 to 23:11 unwoken, naming no step and with
//! two alarm loops running for hours. Everything here is a decision over
//! what was read; tell.rs reads and sends.

use std::collections::{BTreeMap, BTreeSet};

use crate::ANSWERS_GO;
use crate::mesh::Presence;

pub mod dated;
mod tell;
mod told;

pub use tell::wake;
pub use told::{Blind, Told, Woken, Wrote};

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

/// How long a session no orchestrator leads may sit idle before it is
/// asked itself: a day. One Joel drives by hand waits on his next line,
/// often for hours, and a question twenty minutes in would take a turn
/// of it under him; a day on, a quest still marked moving is stale. On
/// 6 December seven listening sessions on driving quests had sat from
/// fifteen to ninety-two hours naming no orchestrator, six of them
/// naming no step, and none was asked or told of, since a wake went
/// only to an orchestrator's session. Its orchestrator's line can't
/// follow, so its wake says that no one else hears of it.
pub const UNLED_AFTER: i64 = crate::DAY;

/// What a wake asks of a session no orchestrator leads, in place of
/// telling it to take its work up: its person may drive it by hand, and
/// no one else would hear what it then did.
const UNLED_ASKS: &str = "No orchestrator is named for this session, so cadence asks it \
                          itself, a day idle: what does its work wait on? If on nothing, \
                          take it up; if on the person who drives this session, say so and \
                          leave it to them.";

/// What that wake says in place of who hears at two hours.
const UNLED_HEARS: &str = "No one else hears of this session idle: what it does with this \
                           is all that moves it.";

/// How long after a wake to its quest a spell may begin and be the
/// wake's answer, in seconds: ten minutes, the two ticks after the
/// wake's own. One whose turns ran on past them was under way at two
/// ticks running, which is work and no answer (`told::ANSWERS_WITHIN`).
/// Held to the wake's whole two hours, one that took its quest up,
/// worked a hundred and ten minutes and stopped was never asked again
/// in that spell, and its orchestrator was told that its turns since
/// the wake had moved nothing.
pub const ANSWER_FOR: i64 = 10 * 60;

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
const RESTS_BY: &str = "Cadence rests a session by its quest's priority or by the session's \
                        own park, which the harness makes once it is idle. A question it asked \
                        holds its wake while unanswered, and one its session listing marks \
                        detached, or whose quest a live session on another machine carries \
                        on a sidequest beneath it, is spared a wake";

/// The same, whole: to one an orchestrator leads (`led`) it adds that the
/// orchestrator still hears of a spared one, which no one does of one
/// no orchestrator leads.
fn read_by(led: bool) -> String {
    let hears = led.then_some(", though its orchestrator still hears of each at two hours");
    let hears = hears.unwrap_or_default();
    format!(
        "{RESTS_BY}{hears}. An answer's words change none of these, so a park said only in \
         words rests nothing."
    )
}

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
    /// Whom it is orchestrated by, as the hour's cells measure reads it:
    /// the one its presence names, else the one orchestration it hears
    /// (see `Presence::orchestrator`). Read from the name alone, on 6
    /// December 1047D864 sat fifteen hours with a step of its own,
    /// hearing its orchestrator's group and naming none, never asked.
    pub orchestrated_by: Option<String>,
    /// Whether it is an orchestrator, hearing an orchestration of its
    /// own (see `Presence::orchestrates`): it names no orchestrator, as
    /// one nobody leads, and is no one's to ask.
    pub orchestrates: bool,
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
    /// The background work of its own that runs, whose end starts its
    /// turn without a word from anyone: each job by its pi's start and
    /// its own id (see `tell::jobs`), so one begun since an orchestrator
    /// heard of it is told from one that ran then.
    pub jobs: BTreeSet<String>,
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
        (parked, jobs): (bool, BTreeSet<String>),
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
            orchestrated_by: p.orchestrator(),
            orchestrates: p.orchestrates(),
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
            jobs,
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
        if self.spared || (self.working() && now - since < WORKS_AT_MOST) {
            return None;
        }
        self.named()
    }

    /// Whether background work of its own runs.
    fn working(&self) -> bool {
        !self.jobs.is_empty()
    }

    /// The step it names now, the empty step where it names none on its
    /// quest; none while it waits on an answer or on Joel.
    fn named(&self) -> Option<&str> {
        self.next.as_deref().or(self.stepless.then_some(""))
    }

    /// Whether a line reaches it and may: it listens, its pi runs, and
    /// its quest neither routes nor rests.
    fn reached(&self) -> bool {
        !self.alone && self.listening && self.running
    }

    /// Its orchestrator, when it is one of an orchestrator's, listening
    /// and running.
    fn led(&self) -> Option<&str> {
        let by = self.orchestrated_by.as_deref()?;
        (!by.is_empty() && !by.eq_ignore_ascii_case(&self.address) && self.reached()).then_some(by)
    }

    /// Whether it is no orchestrator's, listening and running: its
    /// presence names none. An orchestrator, which names itself or none
    /// and hears its own orchestration, is neither this nor `led`.
    fn unled(&self) -> bool {
        let by = self.orchestrated_by.as_deref();
        self.reached() && !self.orchestrates && by.is_none_or(str::is_empty)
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

/// A line for a session itself, to wake it, or for its orchestrator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tell {
    pub session: String,
    pub to: String,
    pub text: String,
    pub wakes: bool,
    /// What saying it did to what its orchestrator had heard, for
    /// `unsay` to put back.
    pub wrote: Wrote,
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
/// next tick says it again. What its orchestrator had heard before is
/// left as it stood: a line that wrote nothing there, as one of a
/// session waiting on an answer does, takes nothing from it, and one
/// written over an earlier hearing puts that back.
pub fn unsay(told: &mut Told, tell: &Tell) {
    if tell.wakes {
        told.woken.remove(&tell.session);
        return;
    }
    told.spells.remove(&tell.session);
    match &tell.wrote {
        Wrote::Nothing => {}
        Wrote::First => {
            told.heard.remove(&tell.session);
        }
        Wrote::Over(before) => {
            told.heard.insert(tell.session.clone(), before.clone());
        }
    }
}

/// Keeps in `told` each of `sessions`' last turn, so a spell still reads
/// from its true last turn once the presence names none after midnight,
/// and forgets a session no presence is read of at two ticks running,
/// or for a day (`Told::gone`), since its spell needn't be remembered.
/// One tick that reads none forgets nothing: a presence being written
/// reads as none, and dropped at that one tick, its session was asked a
/// second time of the step it had been asked of, and told of again in a
/// spell already told. Nor does a tick that couldn't list the presence
/// folder (`Told::blind`), which says nothing of any one session,
/// however many such ticks run and however long: the day begins anew
/// at each. One that lists it and finds no presence there is a look
/// like any other. What an orchestrator heard of one is forgotten as
/// well once it is seen naming another step, on another quest or
/// spared no longer, or once the ticks, of which this is the one at
/// `now`, have seen it moving longer than an answer takes
/// (`ANSWERS_WITHIN`): its work since makes its next idleness news,
/// where an answer that moved nothing doesn't. Each forgetting is noted
/// for the journal with why (see `Heard::watched`). It runs under a
/// pause too, which stops only what is sent: a session woken at 17:50
/// that works until 23:50 under the night's pause is otherwise read at
/// 09:00 as idle since before 18:00.
pub fn watch(sessions: &[Quiet], told: &mut Told, now: i64) {
    let gone = told.gone(sessions, now);
    told.spells.retain(|session, _| !gone.contains_key(session));
    told.woken.retain(|session, _| !gone.contains_key(session));
    told.turns.retain(|session, _| !gone.contains_key(session));
    let mut notes = Vec::new();
    told.heard.retain(|session, heard| {
        let copies: Vec<&Quiet> = sessions.iter().filter(|s| &s.session == session).collect();
        let why = match gone.get(session) {
            Some(why) => Some(*why),
            None if copies.is_empty() => None,
            None => heard.watched(&copies, now),
        };
        let Some(why) = why else {
            return true;
        };
        notes.push(format!(
            "cadence: what {} heard of session {} sitting idle is forgotten: {why}.",
            tell::plain(&heard.by),
            tell::plain(session),
        ));
        false
    });
    told.notes.append(&mut notes);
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
            told.withholds(s, since, by, &clock);
            continue;
        }
        let wrote = told.hears(s, step, by, now);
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
            wrote,
        });
    }
    tells
}

/// The sessions to wake now, the longest idle first, at most
/// `WAKE_AT_MOST` of them: an orchestrator's at `WAKE_AFTER`, and one
/// no orchestrator leads at `UNLED_AFTER`. A session is asked once of each step: one that
/// answers without moving it is its orchestrator's to hear of, at two
/// hours, rather than asked again every twenty minutes all night. One
/// woken to its quest whose answer began the spell it sits in, naming
/// no step still, is left to that line as well: asked again two hours
/// after its wake, a minute before the line fell due, it answered each
/// time, each answer a spell of its own, and its orchestrator never
/// heard (see `answered`).
fn wakes(
    sessions: &[Quiet],
    told: &mut Told,
    now: i64,
    clock: &impl Fn(i64) -> String,
) -> Vec<Tell> {
    let mut idle: Vec<(&Quiet, Option<&str>, i64, &str)> = sessions
        .iter()
        .filter_map(|s| {
            let by = s.led();
            // One no orchestrator leads is left a day, and no line of a
            // lead's follows its answer for it to be left to.
            let after = match by {
                Some(_) => WAKE_AFTER,
                None if s.unled() => UNLED_AFTER,
                None => return None,
            };
            let since = spell(s, told)?;
            let next = s.step(since, now)?;
            let asked = told.woken.get(&s.session).is_some_and(|w| {
                if next.is_empty() {
                    let left =
                        answered(w, since) && by.is_some_and(|by| unheard(s, since, by, told, now));
                    (w.next.is_empty() && (w.since == since || left))
                        || w.to_quest.is_some_and(|at| now - at < IDLE_FOR)
                } else {
                    w.asked_of(next, s.starts)
                }
            });
            (!asked && now - since >= after).then_some((s, by, since, next))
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
        let hears = by.map(|by| told.promise(s, next, by, now));
        // Its work's end would have woken it, so one still running past
        // the hour is said, in case it is what the session waits on.
        let how = if s.working() {
            format!(
                "{}, and background work of its own has run all that while, which may be \
                 what it waits on",
                s.how(since, "its", clock)
            )
        } else {
            s.how(since, "its", clock)
        };
        tells.push(Tell {
            session: s.session.clone(),
            to: s.address.clone(),
            text: wake_words(s, next, (now - since) / 60, &how, hears.as_deref()),
            wakes: true,
            wrote: Wrote::Nothing,
        });
    }
    tells
}

/// What a wake says to `s`, idle so many `minutes` in the way `how`
/// says, of its step `next`, or of its quest where it names none, ending
/// with who `hears` of it next. One no orchestrator leads, with none to
/// hear, is asked what its work waits on (`UNLED_ASKS`).
fn wake_words(s: &Quiet, next: &str, minutes: i64, how: &str, hears: Option<&str>) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    let led = hears.is_some();
    let read_by = read_by(led);
    let hears = hears.unwrap_or(UNLED_HEARS);
    if next.is_empty() {
        let open = if led {
            "Take up its next piece now, and focus".to_owned()
        } else {
            format!("{UNLED_ASKS} Where it has a next piece, focus")
        };
        format!(
            "{address}: this session has sat idle {h} h {m:02} min on {quest}, naming no \
             next step: {how}. {open} a plan whose next \
             item says it, so it can be woken to it. If it waits on someone, ask them \
             with a question, or run `quest park` with a note saying on whom or on what, \
             which rests the quest for every session on it; if its work is done, `quest \
             conclude` it, or `quest park` with a note if closing it is another's; if \
             its work moved to another session, `quest session-detach` this one. {read_by} \
             Answer this with re, saying which. \
             {ANSWERS_GO} {hears}",
            address = s.address,
            quest = quoted(s.quest.as_deref().unwrap_or("its quest")),
        )
    } else {
        let open = if led { "Take it up now." } else { UNLED_ASKS };
        format!(
            "{address}: this session has sat idle {h} h {m:02} min with a next step of \
             its own, \"{next}\": {how}. {open} If it waits on someone, ask \
             them with a question, or run `quest park` with a note saying on whom, which \
             rests the quest for every session on it; if it waits on work it runs in \
             the background, say when it ends and leave the quest moving; if it is \
             another's, hand it to them by name. \
             {read_by} Answer this with re, saying which. \
             {ANSWERS_GO} {hears}",
            address = s.address,
            next = quoted(next),
        )
    }
}

/// Whether the spell begun at `since` is one an answer to `w`, a wake to
/// a session's quest, began: after the wake, and within `ANSWER_FOR`
/// of it. So the wake is this stretch's own, and what followed it an
/// answer: one from the day before, its session at work since, or
/// first seen two hours idle after a night's pause, counts for
/// nothing, and neither does one whose session worked on past an
/// answer's time before it stopped. Each of those is asked as ever,
/// once the wake's two hours are out. It is measured from the wake to
/// the spell's start, never from how long the spell has run: held to
/// two hours of the spell, the tick two hours after the wake, a
/// minute short of them, asked again.
fn answered(w: &Woken, since: i64) -> bool {
    (1..ANSWER_FOR).contains(&(since - w.at))
}

/// Whether `by`'s line on `s`, naming no step in the spell begun at
/// `since`, is still to come at `now`, or was said of this spell, so a
/// session left to it ends at someone. Where `by` heard already of an
/// earlier spell, and so isn't told again inside the day, the session
/// is asked again as it was before: left to a line that won't come, it
/// would be neither asked nor told of.
fn unheard(s: &Quiet, since: i64, by: &str, told: &Told, now: i64) -> bool {
    !told.has_heard(s, Some(""), by, now) || told.spells.get(&s.session) == Some(&since)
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
