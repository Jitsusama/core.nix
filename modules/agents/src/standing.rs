//! How a pi session stands, and what that lets Joel do with it, said once
//! for every place the launcher shows a session (Joel, 2026-10-28: "we
//! need to not have different versions of these sort of elements. they
//! need to be treated the same everywhere").
//!
//! [`Standing`] is the one judgement of how a cell stands that the
//! mycelium's places share: its rows, counts, strips and lenses read
//! [`stood`] and nothing else, so no two of them can say a cell stands
//! two ways (Joel, 2026-12-14, of Agents: "brings my attention to the
//! wrong things when i go into it"). It rules nothing the node rules. What
//! is out of reach is the node's word alone, and moving, quiet and
//! dormant are read from the presence as the node reads them. What is
//! stuck is the node's word first, a `stuck` object with its reason on
//! a session's record or its presence; behind it stand two facts a
//! session's record and the node's carries already say, until the node
//! says the rest ([`Stuck`]). Over that it lays only what this desk knows and a node can't:
//! which want is Joel's to answer now, as For You judges it, and that he
//! put one off for its hour.
//!
//! Long because it holds two rules for now: [`Stands`], with its acts
//! and marks, stays the old rows' until the shell draws the new places,
//! and goes with them.

use serde_json::Value;

use crate::clock;
use crate::joels::JoelCan;
use crate::said::Said;
use crate::session::{Lives, Session};

/// How a session can stand, in the one order every list of sessions
/// keeps: what only Joel can move first, then what's under way, then
/// what waits for work, then what he put down, then what gave its memory
/// back until it's wanted (the harness's park-workflow), and last one
/// with no presence at all. One idle is listening, never waiting, which
/// is only ever said of something waiting on Joel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stands {
    Needs,
    Working,
    InLine,
    Listening,
    Paused,
    Parked,
    Off,
}

/// Every way a running session stands, in their order.
pub const RUNNING: [Stands; 6] = [
    Stands::Needs,
    Stands::Working,
    Stands::InLine,
    Stands::Listening,
    Stands::Paused,
    Stands::Parked,
];

impl Stands {
    /// Its id, as the launcher and the vocabulary name it.
    pub fn id(self) -> &'static str {
        match self {
            Self::Needs => "needs",
            Self::Working => "working",
            Self::InLine => "inLine",
            Self::Listening => "listening",
            Self::Paused => "paused",
            Self::Parked => "parked",
            Self::Off => "off",
        }
    }

    /// Whether it only waits, so an orchestration may fold it away.
    pub fn waits(self) -> bool {
        self >= Self::Listening
    }
}

/// How a session stands, from its presence, whether its want is Joel's
/// (`asks`) and whether it waits in the queue (`queued`). A want not his
/// reads as what it does; one parked stays parked, its want For You's,
/// since Wake is its only act.
pub fn state(presence: Option<&Value>, asks: bool, queued: bool) -> Stands {
    let Some(presence) = presence.filter(|presence| !presence.is_null()) else {
        return Stands::Off;
    };
    let said = presence.get("state").and_then(Value::as_str).unwrap_or("");
    if said == "parked" {
        Stands::Parked
    } else if asks {
        Stands::Needs
    } else if said == "paused" {
        Stands::Paused
    } else if queued {
        Stands::InLine
    } else if truthy(presence.get("busy")) || said == "busy" {
        Stands::Working
    } else {
        Stands::Listening
    }
}

/// Whether a value is set, as the harness's JavaScript reads one.
fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(set)) => *set,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|n| n != 0.0),
        Some(Value::String(text)) => !text.is_empty(),
        Some(_) => true,
    }
}

/// The acts a running session offers, by their vocabulary's ids, in the
/// order every kind keeps (docs/design.md, the order of actions): what
/// leaves it as it is before what changes it, and what ends it last.
/// Every session on the mesh reads its steer inbox, so each can be talked
/// to, paused, resumed and stopped; one with no window offers no Go To,
/// and only one under way can be stopped. One parked has no process to
/// pause or stop and no window known to go to: it can be woken, or talked
/// to, which wakes it too. Only one here can be closed, last, since the
/// harness ends a session on a close Joel steers it from this machine and
/// drops one a node relays (harness #1023). Where the daemon was told of
/// the realm's map (`mapped`), each can be opened on it, live or parked,
/// after Talk: it leaves the session as it is, and with no map told there
/// is none to open, so none is offered (Joel, 2026-12-05: "go from it to
/// the web or a terminal (most likely a terminal) easily").
pub fn acts(stands: Stands, windowed: bool, here: bool, mapped: bool) -> Vec<&'static str> {
    let map = mapped.then_some("map");
    if stands == Stands::Parked {
        return ["wake", "talk"].into_iter().chain(map).collect();
    }
    let mut ids = Vec::with_capacity(6);
    if windowed {
        ids.push("switch");
    }
    ids.push("talk");
    ids.extend(map);
    ids.push(if stands == Stands::Paused {
        "resume"
    } else {
        "pause"
    });
    if matches!(stands, Stands::Working | Stands::InLine) {
        ids.push("stop");
    }
    if here {
        ids.push("close");
    }
    ids
}

/// The acts the row of a session this machine only hears of offers
/// (wants/relayed.rs): Go To, where the node gives the words that open
/// its window from here, and its place on the map where one is told.
/// None that steers it. The node passes on to such a session only a
/// pick of a choice an ask shows, so Talk was a field whose every word
/// went nowhere, and Pause, Resume, Stop, Wake and Close each a press
/// spent on a refusal (DM2UB0's ruling, 2026-12-18: the person's words
/// are never lost, and a press that can only be refused is not
/// offered). Its row says the machine it lives on, where each is done.
pub fn acts_afar(windowed: bool, mapped: bool) -> Vec<&'static str> {
    let go = windowed.then_some("switch");
    go.into_iter().chain(mapped.then_some("map")).collect()
}

/// The act Return does on such a row, one of `acts` ([`acts_afar`]):
/// its first, which is Go To where it has a window to go to, and none
/// where it offers none, never an act it doesn't offer.
pub fn returns_afar(acts: &[&'static str]) -> &'static str {
    acts.first().copied().unwrap_or("")
}

/// `ids`, a session's acts, with the carry that brings its quest home
/// among them: after what leaves it as it is or holds it, since a carry
/// ends it there and starts it here, and before what ends its turn or
/// ends it for good, so last where nothing does. Only one on another
/// machine is offered it (row.rs's `carries_home`), told apart there, not
/// by one more flag here.
pub fn with_carry(mut ids: Vec<&'static str>) -> Vec<&'static str> {
    let at = ids
        .iter()
        .position(|id| matches!(*id, "stop" | "close"))
        .unwrap_or(ids.len());
    ids.insert(at, "carry");
    ids
}

/// The act Return does, one of `acts`: the one its state makes harmless
/// (VKCF3Z, 2026-11-06). Go To one at work or waiting on Joel, Talk to
/// one listening, Resume one paused and Wake one parked; one with no
/// window to go to is talked to. Stop and Close end it, so they are never
/// Return's.
pub fn returns(stands: Stands, windowed: bool) -> &'static str {
    match stands {
        Stands::Parked => "wake",
        Stands::Paused => "resume",
        Stands::Listening => "talk",
        _ if windowed => "switch",
        _ => "talk",
    }
}

/// The theme's role its glyph is drawn in: a program's, as a live one
/// is, and muted for one paused, parked or closed, which never looks live
/// (#2052; VKCF3Z, 2026-11-07). A live one with a tier 2 figure is nearing
/// a limit, in the warning's role, as a budget near its allowance is. One
/// waiting on Joel is in the alert's, "something that needs Joel", ahead
/// of a nearing limit, since how it stands is why he'd look at it now.
pub fn hue(stands: Stands, warns: bool) -> &'static str {
    match stands {
        Stands::Needs => "alert",
        Stands::Paused | Stands::Parked | Stands::Off => "muted",
        _ if warns => "warning",
        _ => "program",
    }
}

/// The hue its row would wear if it didn't wait on Joel, the program's or,
/// as its limit nears, the warning's: what For You keeps, since every row
/// there waits (row.rs `mark_hue`).
pub fn unwaited_hue(stands: Stands, warns: bool) -> &'static str {
    if stands == Stands::Needs {
        hue(Stands::Listening, warns)
    } else {
        hue(stands, warns)
    }
}

/// The mark its row wears: the agent's, or the shape an orchestrator's
/// network is drawn by (`shape`), and for one waiting on Joel his own,
/// the person with a clock that For You's to-dos wear, over either. The
/// word at a row's right is the first thing a narrow row cuts, so the
/// mark alone has to say it waits on him (Joel, 2026-11-20: "no clue how
/// to see from that view that a thing is waiting").
pub fn glyph(stands: Stands, shape: Option<&'static str>) -> &'static str {
    if stands == Stands::Needs {
        return "waitsOnJoel";
    }
    shape.unwrap_or("agent")
}

/// What Close's ask says stays, so ending a session never reads as losing
/// its work (VKCF3Z, 2026-11-06: "Close 8IDU4E? Its worktree and 1 to-do
/// stay."): its worktree, or its folder where it works outside one, and
/// its quest's to-dos, by their count.
pub fn leaves(in_tree: bool, needs: usize, said: &Said) -> String {
    let place = said.word(if in_tree { "tree" } else { "folder" });
    if needs == 0 {
        return said.fill("stays", &[("kept", place)]);
    }
    let count = needs.to_string();
    let items = said.fill(
        if needs == 1 { "toDo" } else { "toDos" },
        &[("count", &count)],
    );
    let kept = format!("{place} {} {items}", said.word("and"));
    said.fill("stay", &[("kept", &kept)])
}

/// Whether closing a session standing as `state` (its id) costs enough
/// to ask first: only while a turn is under way, at work, in line for
/// the machine or waiting on Joel mid-turn, since closing cuts what it
/// runs. One listening, paused or parked loses nothing, since :reopen
/// brings it back and its tree and to-dos stay, so Close does it at once
/// (Joel, 2026-11-13: "we should only require confirmation if it is
/// really a dangerous action or an action of significant consequence").
pub fn closing_costs(state: &str) -> bool {
    [Stands::Needs, Stands::Working, Stands::InLine]
        .iter()
        .any(|stands| stands.id() == state)
}

/// How a cell stands, in the one order every list of cells keeps: what
/// only Joel can move first, then what can't move by itself, then what
/// he holds, then what's under way, then those at rest, the nearest to
/// work first, and last one that has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Standing {
    Needs,
    Stuck,
    Paused,
    Moving,
    Quiet,
    Dormant,
    Unreachable,
    Ended,
}

/// Every standing, in their order.
pub const STANDINGS: [Standing; 8] = [
    Standing::Needs,
    Standing::Stuck,
    Standing::Paused,
    Standing::Moving,
    Standing::Quiet,
    Standing::Dormant,
    Standing::Unreachable,
    Standing::Ended,
];

impl Standing {
    /// Its id, as a row holds it and a lens is named by it.
    pub fn id(self) -> &'static str {
        match self {
            Self::Needs => "needs",
            Self::Stuck => "stuck",
            Self::Paused => "paused",
            Self::Moving => "moving",
            Self::Quiet => "quiet",
            Self::Dormant => "dormant",
            Self::Unreachable => "unreachable",
            Self::Ended => "ended",
        }
    }

    /// The standing an id names, or none.
    pub fn of_id(id: &str) -> Option<Self> {
        STANDINGS.into_iter().find(|standing| standing.id() == id)
    }

    /// The role it's said in, or none: colour only where something is
    /// wrong, the alert's for what needs Joel, the warning's for what's
    /// stuck, and muted for what isn't live.
    pub fn hue(self) -> Option<&'static str> {
        match self {
            Self::Needs => Some("alert"),
            Self::Stuck => Some("warning"),
            Self::Moving | Self::Quiet => None,
            Self::Paused | Self::Dormant | Self::Unreachable | Self::Ended => Some("muted"),
        }
    }

    /// How high a strip draws a cell standing so, the most urgent the
    /// tallest; none for one ended, which no strip draws.
    pub fn strip(self) -> Option<f64> {
        match self {
            Self::Needs => Some(1.0),
            Self::Stuck => Some(0.85),
            Self::Moving => Some(0.6),
            Self::Paused => Some(0.3),
            Self::Quiet => Some(0.2),
            Self::Dormant => Some(0.05),
            Self::Unreachable => Some(0.02),
            Self::Ended => None,
        }
    }

    /// Whether it's live: any but one ended, as a count of cells counts.
    pub fn lives(self) -> bool {
        self != Self::Ended
    }

    /// Whether it's at rest, so a list of cells may fold it away: nothing
    /// is under way in it and nothing waits on Joel or on a mend.
    pub fn rests(self) -> bool {
        self >= Self::Quiet
    }
}

/// How long past its time a job a session waits on may run before the
/// session is stuck on it. A time limit ends its command a little after
/// it, and this fires on nothing healthy: of the 130 waits a living
/// realm said, one was past its time, by 78 seconds (B3QV1X,
/// 2026-12-14).
const LATE_AFTER_MS: i64 = 5 * 60 * 1000;

/// What the rule reads beside a session's own record: the moment it's
/// judged at, and the node's carries that failed ([`failed`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct Beside<'a> {
    pub now_ms: i64,
    pub failed: &'a [&'a Value],
}

/// Why a cell is stuck: the node's own word for it, or one of the two
/// facts that stand behind that word until the node says the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stuck<'a> {
    /// What the node says holds it: an object with its reason, on the
    /// session's record or its presence.
    Said(&'a Value),
    /// A job it waits on is past its time: the wait as its presence
    /// says it, and when its time ended, in milliseconds.
    Late(&'a Value, i64),
    /// Its carry stands unfinished: the node's record of it.
    Carry(&'a Value),
}

impl Stuck<'_> {
    /// Since when, in milliseconds, where what holds it says a time:
    /// the node's `since`, when the job's time ended, or when the carry
    /// was ordered.
    pub fn since(&self) -> Option<i64> {
        match self {
            Self::Said(said) => said.get("since").and_then(clock::ms_of),
            Self::Late(_, until) => Some(*until),
            Self::Carry(carry) => carry.get("at").and_then(clock::ms_of),
        }
    }
}

/// The node's carries that failed, of all it keeps (`carries`): each
/// session's newest where that stands unfinished, on its way and never
/// answered, which the node's record calls stuck. A session carried
/// again since is judged by that carry. One refused holds no cell: it
/// never left and may be working where it is, so the refusal is the
/// carry's fault, said by Health's Carried and on Carried's own row.
pub fn failed<'a>(carries: impl Iterator<Item = &'a Value>) -> Vec<&'a Value> {
    let mut newest: Vec<&Value> = Vec::new();
    for carry in carries {
        let at = |carry: &Value| carry.get("at").and_then(clock::ms_of);
        match newest
            .iter_mut()
            .find(|kept| kept["session"] == carry["session"])
        {
            Some(kept) if at(kept) < at(carry) => *kept = carry,
            Some(_) => {}
            None => newest.push(carry),
        }
    }
    newest.retain(|carry| carry["state"] == "stuck");
    newest
}

/// The reasons only a node can know of a session, as its record keys
/// them (mycelium's `record/stuck.rs`).
const THE_NODES: [&str; 3] = ["gone", "carry-stuck", "not-presenting"];

/// What the node says holds a cell stuck, or none: its record's own word
/// first, which only the node knows (its process gone, its start
/// refused), then its presence's, which its harness knows. A session
/// writes its own presence, so one saying there a reason only a node
/// can know says nothing, and is passed over.
fn said_stuck(session: Session<'_>) -> Option<&Value> {
    let of_presence = session
        .presence()
        .and_then(|presence| presence.get("stuck"))
        .filter(|stuck| !THE_NODES.iter().any(|why| stuck["why"] == *why));
    [session.0.get("stuck"), of_presence]
        .into_iter()
        .flatten()
        .find(|stuck| stuck.is_object())
}

/// The job a session waits on that is the longest past its time, with
/// when that ended, where one is more than [`LATE_AFTER_MS`] past it. A
/// wait that says no `until` has no time to be past, and is never
/// judged.
fn late(session: Session<'_>, now_ms: i64) -> Option<(&Value, i64)> {
    let waits = session.presence()?.get("waits")?.as_array()?;
    waits
        .iter()
        .filter_map(|wait| Some((wait, wait.get("until").and_then(clock::ms_of)?)))
        .filter(|(_, until)| now_ms.saturating_sub(*until) > LATE_AFTER_MS)
        .min_by_key(|(_, until)| *until)
}

/// The failed carry that is `session`'s: of the session itself, or of
/// an address it goes by, since one carried runs on under another id.
fn carried<'a>(session: Session<'_>, failed: &[&'a Value]) -> Option<&'a Value> {
    let its = |carry: &Value| {
        let id = carry["session"].as_str().filter(|id| !id.is_empty());
        let address = carry["address"].as_str().filter(|one| !one.is_empty());
        id.is_some_and(|id| id == session.id())
            || address.is_some_and(|address| {
                (session.addresses()).any(|own| own.eq_ignore_ascii_case(address))
            })
    };
    failed.iter().copied().find(|carry| its(carry))
}

/// What holds a cell stuck, or none: the node's own word first, then a
/// job past its time, then a carry that failed. Where the node's word
/// is that its carry is stuck and that carry is among those that
/// failed, the carry is what holds it, and where its session's word is
/// that a job is late and that job is past its time here, the job is:
/// its row then notes what the carry's or the job's own rule does, and
/// stands since that rule's time, so one fact reads one way wherever
/// it is said.
pub fn stuck<'a>(session: Session<'a>, beside: &Beside<'a>) -> Option<Stuck<'a>> {
    let carry = || carried(session, beside.failed).map(Stuck::Carry);
    let past = || late(session, beside.now_ms).map(|(wait, until)| Stuck::Late(wait, until));
    match said_stuck(session) {
        Some(said) if said["why"] == "carry-stuck" => carry().or(Some(Stuck::Said(said))),
        Some(said) if said["why"] == "job-late" => past().or(Some(Stuck::Said(said))),
        Some(said) => Some(Stuck::Said(said)),
        None => past().or_else(carry),
    }
}

/// Whether the node says a cell's machine is out of reach: its session's
/// `state`, as today, or its cell's `standing`, as the node's cells say
/// it.
fn out_of_reach(session: Session) -> bool {
    !session.reachable() || said_unreachable(session)
}

/// Whether the node's word for how it stands this boot is that its
/// machine is out of reach, which says nothing of whether it has ended.
fn said_unreachable(session: Session) -> bool {
    session.0.get("standing").and_then(Value::as_str) == Some("unreachable")
}

/// Whether the node has closed it or passed it over this boot.
fn ended(session: Session) -> bool {
    match session.lives() {
        Lives::Closed => true,
        Lives::PassedOver => !said_unreachable(session),
        Lives::Running | Lives::Parked => false,
    }
}

/// How a cell stands, given who has something Joel can do now, the
/// machine's queue and whether he put off what it wants (`put_off`).
///
/// One the node has closed or passed over, or that has no presence, has
/// ended, whatever it asked. One live needs him only where its want is
/// his to answer now, from here (`Session::stands_to_joel`, For You's
/// rule), and not put off: one parked with such a want needs him, and
/// one whose want rides out its machine's redial needs him for that
/// minute, as For You lists it. Past that, and from the first where the
/// node's own word for the cell is that it's out of reach, one out of
/// reach is only that, parked or not, and what it asked counts nowhere,
/// since nothing he presses reaches it. One the node says is stuck is
/// stuck, whatever its presence does, his pause included, and so is
/// one whose job is past its time or whose carry failed ([`stuck`]);
/// one Joel paused is paused, and never taken for stuck on that account. One in a
/// turn, or whose job waits its turn in the machine's queue, is moving;
/// one idle is quiet; one parked is dormant, but one that parked while
/// paused (`paused: true` beside its parked state) is still paused, as
/// the node rules it: his pause is why no message wakes it.
pub fn stood(
    session: Session,
    joel_can: &JoelCan,
    jobs: &[Value],
    put_off: bool,
    beside: &Beside,
) -> Standing {
    if ended(session) || session.presence().is_none() {
        return Standing::Ended;
    }
    // The node's word for a cell comes after its machine's redial, so no
    // want of such a cell rides anything out.
    if said_unreachable(session) {
        return Standing::Unreachable;
    }
    // An ask he has written to its session about waits on that session,
    // not on him (`cell_ask.rs`), whether the session runs to make a
    // reply or not: one parked or paused makes none and stands as that,
    // its row saying he answered. Held to needing him there, an ask he
    // had answered was counted again the moment its session parked,
    // with no word that it asked a second time (DM2UB0, 2026-12-18).
    let rests = session.stands_wanting_nothing(jobs);
    let answered = crate::cell_ask::awaits_reply(session);
    if !(put_off || answered) && session.stands_to_joel(joel_can, jobs) == Stands::Needs {
        return Standing::Needs;
    }
    if out_of_reach(session) {
        return Standing::Unreachable;
    }
    if stuck(session, beside).is_some() {
        return Standing::Stuck;
    }
    match rests {
        Stands::Needs | Stands::Listening => Standing::Quiet,
        Stands::Working | Stands::InLine => Standing::Moving,
        Stands::Paused => Standing::Paused,
        Stands::Parked if parked_paused(session) => Standing::Paused,
        Stands::Parked => Standing::Dormant,
        Stands::Off => Standing::Ended,
    }
}

/// Whether a parked session's presence says it parked while paused.
fn parked_paused(session: Session) -> bool {
    session
        .presence()
        .is_some_and(|presence| presence["paused"] == true)
}

/// Where a session standing as `state` (its id) comes in the one order
/// every list keeps, served on its row so the launcher, picking one of
/// several (Ask's orchestrator), keeps the order Agents lists in rather
/// than a copy of its own; one not running comes after them all.
pub fn rank(state: &str) -> usize {
    RUNNING
        .iter()
        .position(|stands| stands.id() == state)
        .unwrap_or(RUNNING.len())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_session_stands_as_its_presence_says() {
        let cases = [
            (
                "one wanting Joel needs him",
                json!({"busy": true}),
                true,
                false,
                "needs",
            ),
            (
                "a want that isn't his reads as what it does",
                json!({"busy": true}),
                false,
                false,
                "working",
            ),
            (
                "one at work is working",
                json!({"busy": true}),
                false,
                false,
                "working",
            ),
            (
                "one waiting its turn is in line",
                json!({"busy": true}),
                false,
                true,
                "inLine",
            ),
            (
                "one idle is listening, never waiting",
                json!({"busy": false}),
                false,
                false,
                "listening",
            ),
            (
                "one the harness says is waiting is still only listening",
                json!({"busy": false, "state": "waiting"}),
                false,
                false,
                "listening",
            ),
            (
                "one paused is paused",
                json!({"state": "paused"}),
                false,
                true,
                "paused",
            ),
            (
                "one paused that wants Joel needs him",
                json!({"state": "paused"}),
                true,
                false,
                "needs",
            ),
            (
                "one parked is parked, never listening",
                json!({"state": "parked"}),
                false,
                false,
                "parked",
            ),
            (
                "one parked that wants Joel is still parked",
                json!({"state": "parked"}),
                true,
                false,
                "parked",
            ),
            ("none at all is off", Value::Null, false, false, "off"),
        ];
        for (what, presence, asks, queued, want) in cases {
            assert_eq!(state(Some(&presence), asks, queued).id(), want, "{what}");
        }
        assert_eq!(
            state(None, true, true),
            Stands::Off,
            "one with no presence is off"
        );
    }

    /// A session's record as the node sends one live: running, here, in
    /// reach, with this presence.
    fn live(presence: &Value) -> Value {
        json!({"standing": "running", "state": "idle", "here": true, "presence": presence})
    }

    /// The same, the node saying `field` of it at its record's top.
    fn said(presence: &Value, field: &str, value: &str) -> Value {
        let mut record = live(presence);
        record[field] = json!(value);
        record
    }

    /// The same, the node saying any `value` as `field` of it.
    fn said_of(presence: &Value, field: &str, value: Value) -> Value {
        let mut record = live(presence);
        record[field] = value;
        record
    }

    /// How a cell stands with nothing in the queue and nothing put off.
    fn stands(record: &Value) -> &'static str {
        stood(
            Session(record),
            &JoelCan::default(),
            &[],
            false,
            &Beside::default(),
        )
        .id()
    }

    #[test]
    fn a_cell_needs_joel_only_where_its_want_is_his_and_not_put_off() {
        let asking = json!({"wants": {"kind": "approval"}, "busy": false});
        let record = live(&asking);
        assert_eq!(stands(&record), "needs", "a want that is his");
        let none = Beside::default();
        let put_off = stood(Session(&record), &JoelCan::default(), &[], true, &none);
        assert_eq!(
            put_off,
            Standing::Quiet,
            "one he put off stands as it would wanting nothing"
        );
        let action = live(&json!({"wants": {"kind": "action"}, "busy": true}));
        assert_eq!(
            stands(&action),
            "moving",
            "one with nothing he can do now reads as what it does"
        );
        let look = json!({"kind": "approval", "ask": {"choices": [{"value": "seen"}]}});
        let shows = live(&json!({"wants": look, "busy": false}));
        assert_eq!(
            stands(&shows),
            "quiet",
            "one that only shows him something asks nothing"
        );
        let closed = said(&asking, "standing", "closed");
        assert_eq!(
            stands(&closed),
            "ended",
            "one the node closed has ended, whatever it asked"
        );
    }

    #[test]
    fn a_cell_wanting_nothing_stands_as_its_presence_and_the_node_say() {
        let peer = json!({"why": "peer-silent", "since": NOON, "by": "session",
            "of": "[4c1d09aa] to TIDE01"});
        let mut node_stuck = live(&json!({"busy": true}));
        node_stuck["stuck"] = json!({"why": "gone", "since": NOON, "by": "node"});
        let cases = [
            ("his own pause", live(&json!({"state": "paused"})), "paused"),
            (
                "one its harness says is stuck",
                live(&json!({"busy": true, "stuck": peer})),
                "stuck",
            ),
            ("one the node alone says is stuck", node_stuck, "stuck"),
            (
                "one its harness says is stuck, for no reason said",
                live(&json!({"busy": true, "stuck": {"since": NOON, "by": "session"}})),
                "stuck",
            ),
            (
                "one the node says is stuck, for no reason said",
                said_of(&json!({"busy": true}), "stuck", json!({"since": NOON})),
                "stuck",
            ),
            (
                "one whose own presence says what only a node can know",
                live(&json!({"busy": true,
                    "stuck": {"why": "gone", "since": NOON, "by": "node"}})),
                "moving",
            ),
            (
                "one paused that the node says is stuck",
                live(&json!({"state": "paused", "stuck": peer})),
                "stuck",
            ),
            (
                "a stuck that is no object is none",
                live(&json!({"busy": true, "stuck": "peer"})),
                "moving",
            ),
            ("one in a turn", live(&json!({"busy": true})), "moving"),
            ("one idle", live(&json!({"busy": false})), "quiet"),
            (
                "one parked",
                said(&json!({"state": "parked"}), "standing", "parked"),
                "dormant",
            ),
            (
                "one that parked while paused",
                said(
                    &json!({"state": "parked", "paused": true}),
                    "standing",
                    "parked",
                ),
                "paused",
            ),
            (
                "one with no presence",
                json!({"standing": "running"}),
                "ended",
            ),
            (
                "one the node passed over",
                json!({"presence": {"busy": true}}),
                "ended",
            ),
        ];
        for (what, record, want) in cases {
            assert_eq!(stands(&record), want, "{what}");
        }
        let waiting = [json!({"owner": {"session": "s-1"}, "state": "waiting", "place": 2})];
        let queued = live(&json!({"busy": false, "session": "s-1"}));
        assert_eq!(
            stood(
                Session(&queued),
                &JoelCan::default(),
                &waiting,
                false,
                &Beside::default()
            ),
            Standing::Moving,
            "one whose job waits its turn in the machine's queue is moving"
        );
    }

    /// The moment the cases of what holds a cell stuck are judged at.
    const NOON: i64 = 1_797_249_600_000;

    /// A session in a turn, going by TIDE01, that waits on a job for
    /// each of `untils`, each ending then where it says a time.
    fn waiting(untils: &[Option<i64>]) -> Value {
        let waits: Vec<Value> = untils
            .iter()
            .map(|until| {
                let mut wait = json!({"job": "j1", "label": "cargo test"});
                if let Some(until) = until {
                    wait["until"] = json!(clock::text_of(*until));
                }
                wait
            })
            .collect();
        live(
            &json!({"busy": true, "session": "s-1", "addresses": ["TIDE01"],
            "waits": waits}),
        )
    }

    /// How a cell stands at noon, the node's carries `failed`.
    fn stands_beside(record: &Value, failed: &[&Value]) -> &'static str {
        let beside = Beside {
            now_ms: NOON,
            failed,
        };
        stood(Session(record), &JoelCan::default(), &[], false, &beside).id()
    }

    #[test]
    fn a_job_past_its_time_holds_its_cell_stuck_after_five_minutes() {
        const MINUTE: i64 = 60_000;
        let cases = [
            ("within its time", vec![Some(NOON + MINUTE)], "moving"),
            (
                "five minutes past it, within its grace",
                vec![Some(NOON - 5 * MINUTE)],
                "moving",
            ),
            (
                "more than five minutes past it",
                vec![Some(NOON - 5 * MINUTE - 1)],
                "stuck",
            ),
            ("with no time to be past", vec![None], "moving"),
            (
                "one of several past it",
                vec![None, Some(NOON + MINUTE), Some(NOON - 6 * MINUTE)],
                "stuck",
            ),
        ];
        for (what, untils, want) in cases {
            assert_eq!(stands_beside(&waiting(&untils), &[]), want, "a job {what}");
        }
        let beside = Beside {
            now_ms: NOON,
            failed: &[],
        };
        let two = waiting(&[Some(NOON - 6 * MINUTE), Some(NOON - 9 * MINUTE)]);
        assert_eq!(
            stuck(Session(&two), &beside).and_then(|held| held.since()),
            Some(NOON - 9 * MINUTE),
            "of two past their time it's held by the longest so, since its time ended"
        );
        let mut said = waiting(&[Some(NOON - 9 * MINUTE)]);
        said["stuck"] = json!({"why": "gone", "since": NOON - MINUTE, "by": "node"});
        let held = stuck(Session(&said), &beside);
        assert!(
            matches!(held, Some(Stuck::Said(_))),
            "the node's own word is read first: {held:?}"
        );
        assert_eq!(
            held.and_then(|held| held.since()),
            Some(NOON - MINUTE),
            "and since when is the node's"
        );
        // Its own harness says the same job late, a limit sooner than
        // this rule's five minutes.
        let own = |until: i64| {
            let mut own = waiting(&[Some(until)]);
            own["presence"]["stuck"] = json!({"why": "job-late", "since": until,
                "by": "session", "of": "cargo test"});
            own
        };
        let held = |until: i64| {
            let record = own(until);
            let held = stuck(Session(&record), &beside);
            (
                matches!(held, Some(Stuck::Late(..))),
                held.and_then(|held| held.since()),
            )
        };
        assert_eq!(
            [held(NOON - 9 * MINUTE), held(NOON - MINUTE)],
            [
                (true, Some(NOON - 9 * MINUTE)),
                (false, Some(NOON - MINUTE))
            ],
            "a job its session says is late is said by this rule where it's past its \
             time here too, so one late job reads one way, and by the session's word \
             while it's within this rule's grace"
        );
        let mut asking = waiting(&[Some(NOON - 9 * MINUTE)]);
        asking["presence"]["wants"] = json!({"kind": "approval"});
        assert_eq!(
            stands_beside(&asking, &[]),
            "needs",
            "one that asks him needs him first"
        );
        let mut paused = waiting(&[Some(NOON - 9 * MINUTE)]);
        paused["presence"]["state"] = json!("paused");
        assert_eq!(
            stands_beside(&paused, &[]),
            "stuck",
            "and one stuck is that before it's paused"
        );
    }

    #[test]
    fn a_carry_that_failed_holds_its_cell_stuck_until_it_is_carried_again() {
        const HOUR: i64 = 3_600_000;
        let carry = |session: &str, address: &str, state: &str, at: i64| {
            json!({"session": session, "address": address, "state": state,
                "at": clock::text_of(at)})
        };
        let carries = [
            carry("s-1", "TIDE01", "stuck", NOON - HOUR),
            carry("s-2", "REEF02", "refused", NOON - 2 * HOUR),
            carry("s-2", "REEF02", "arrived", NOON - HOUR),
            carry("s-3", "KELP01", "carrying", NOON - 3 * HOUR),
            carry("s-4", "SKIF01", "arrived", NOON - 2 * HOUR),
            carry("s-4", "SKIF01", "refused", NOON - HOUR),
            carry("s-6", "CHAN01", "arrived", NOON - 2 * HOUR),
            carry("s-6", "CHAN01", "stuck", NOON - HOUR),
        ];
        let failed = failed(carries.iter());
        assert_eq!(
            failed
                .iter()
                .map(|carry| carry["address"].as_str())
                .collect::<Vec<_>>(),
            [Some("TIDE01"), Some("CHAN01")],
            "each session's newest carry where that stands unfinished: not one refused, \
             which never left, nor one carried again since, nor one on its way"
        );
        let cell = |session: &str, address: &str| {
            live(&json!({"busy": true, "session": session, "addresses": [address]}))
        };
        let cases = [
            ("the session carried", cell("s-1", "TIDE01"), "stuck"),
            (
                "one going by its address under another id, as one carried runs on",
                cell("s-9", "tide01"),
                "stuck",
            ),
            (
                "one whose newest carry is stuck",
                cell("s-6", "CHAN01"),
                "stuck",
            ),
            (
                "one whose carry was refused, which never left",
                cell("s-4", "SKIF01"),
                "moving",
            ),
            (
                "one carried again since its refusal",
                cell("s-2", "REEF02"),
                "moving",
            ),
            ("one on its way", cell("s-3", "KELP01"), "moving"),
            ("one never carried", cell("s-5", "LAMP01"), "moving"),
        ];
        for (what, record, want) in cases {
            assert_eq!(stands_beside(&record, &failed), want, "{what}");
        }
        let beside = Beside {
            now_ms: NOON,
            failed: &failed,
        };
        let late = waiting(&[Some(NOON - 2 * HOUR)]);
        assert!(
            matches!(stuck(Session(&late), &beside), Some(Stuck::Late(..))),
            "a job past its time is said before a carry that failed"
        );
        assert_eq!(
            stuck(Session(&cell("s-1", "TIDE01")), &beside).and_then(|held| held.since()),
            Some(NOON - HOUR),
            "a carry holds its cell since it was ordered"
        );
    }

    #[test]
    fn the_nodes_word_of_a_stuck_carry_is_said_by_that_carry_where_it_is_kept() {
        const HOUR: i64 = 3_600_000;
        let carries = [
            json!({"session": "s-1", "address": "TIDE01", "state": "stuck",
            "at": clock::text_of(NOON - HOUR)}),
        ];
        let failed = failed(carries.iter());
        let beside = Beside {
            now_ms: NOON,
            failed: &failed,
        };
        let by_node = |why: &str, session: &str, address: &str| {
            let cell = json!({"busy": true, "session": session, "addresses": [address]});
            let mut said = live(&cell);
            said["stuck"] = json!({"why": why, "since": NOON - HOUR / 2, "by": "node",
                "of": "tern never answered"});
            said
        };
        let held = |record: &Value| {
            let held = stuck(Session(record), &beside)?;
            let by = match held {
                Stuck::Carry(carry) => carry["address"].as_str(),
                Stuck::Said(said) => said["why"].as_str(),
                Stuck::Late(..) => None,
            };
            Some((by?.to_owned(), held.since()?))
        };
        assert_eq!(
            [
                held(&by_node("carry-stuck", "s-1", "TIDE01")),
                held(&by_node("carry-stuck", "s-5", "LAMP01")),
                held(&by_node("gone", "s-1", "TIDE01")),
            ],
            [
                Some(("TIDE01".to_owned(), NOON - HOUR)),
                Some(("carry-stuck".to_owned(), NOON - HOUR / 2)),
                Some(("gone".to_owned(), NOON - HOUR / 2))
            ],
            "the node's word that a carry is stuck is said by that carry where it is \
             among those kept, since the carry was ordered as Carried says it, by the \
             word itself and its own time where it isn't, and any other word of the \
             node's is read ahead of the carry"
        );
    }

    /// The node's cells say how each stands in words of their own, and
    /// a paused one's has been `stuck` and is to be `paused` (VTE40Q,
    /// 2026-12-14). This rule reads a session's record and never those
    /// words, so a pause stands the same whatever a cell is called.
    #[test]
    fn a_pause_is_read_from_the_presence_and_never_from_what_its_cell_is_called() {
        let paused = json!({"state": "paused"});
        let parked = said(
            &json!({"state": "parked", "paused": true}),
            "standing",
            "parked",
        );
        let called = |record: &Value, keys: &[(&str, Value)]| {
            let mut record = record.clone();
            for (key, value) in keys {
                record[*key] = value.clone();
            }
            record
        };
        let words = [
            ("nothing more", vec![]),
            ("stuck, a word", vec![("stuck", json!("paused"))]),
            (
                "paused, and by whom",
                vec![("paused", json!(true)), ("paused_by", json!("TIDE01"))],
            ),
        ];
        for (what, keys) in words {
            assert_eq!(
                stands(&called(&live(&paused), &keys)),
                "paused",
                "one paused, its record saying {what}"
            );
            assert_eq!(
                stands(&called(&parked, &keys)),
                "paused",
                "one that parked while paused, its record saying {what}"
            );
            assert_eq!(
                stands(&called(&live(&json!({"busy": true})), &keys)),
                "moving",
                "one in a turn stands by its presence, its record saying {what}"
            );
        }
    }

    #[test]
    fn a_cell_on_a_machine_out_of_reach_is_only_that() {
        let away = |presence: &Value| {
            let mut record = said(presence, "state", "unreachable");
            record["here"] = json!(false);
            record
        };
        assert_eq!(stands(&away(&json!({"busy": true}))), "unreachable");
        let asking = json!({"wants": {"kind": "approval"}, "busy": false});
        assert_eq!(
            stands(&away(&asking)),
            "unreachable",
            "what it asked counts nowhere, since nothing he presses reaches it"
        );
        let mut parked = away(&json!({"state": "parked"}));
        parked["standing"] = json!("parked");
        assert_eq!(stands(&parked), "unreachable", "it wins over dormant");
        let told = said(&json!({"busy": false}), "standing", "unreachable");
        assert_eq!(
            stands(&told),
            "unreachable",
            "the node's own word for it is read, and is no word that it ended"
        );
        let mut wanting = said(&asking, "standing", "unreachable");
        wanting["here"] = json!(true);
        assert_eq!(
            stands(&wanting),
            "unreachable",
            "by the node's word alone, what it asked still counts nowhere"
        );
        let stuck = json!({"busy": false, "stuck": {"why": "peer-silent", "since": NOON,
            "by": "session", "of": "[4c1d09aa] to REEF01"}});
        assert_eq!(
            stands(&away(&stuck)),
            "unreachable",
            "one stuck when its machine went is out of reach, which is all he can know"
        );
        let mut closed = away(&json!({"busy": false}));
        closed["standing"] = json!("closed");
        assert_eq!(stands(&closed), "ended", "one closed there has ended");
    }

    #[test]
    fn a_parked_cell_whose_want_is_his_needs_him() {
        let mut record = live(&json!({"state": "parked", "wants": {"kind": "approval"}}));
        record["standing"] = json!("parked");
        let none = Beside::default();
        let stands = |put_off| stood(Session(&record), &JoelCan::default(), &[], put_off, &none);
        assert_eq!(stands(false), Standing::Needs, "as For You lists it");
        assert_eq!(
            stands(true),
            Standing::Dormant,
            "and put off, it is dormant for its hour"
        );
    }

    #[test]
    fn every_list_of_cells_keeps_one_order_and_colours_only_what_is_wrong() {
        let mut order = STANDINGS;
        order.reverse();
        order.sort();
        let said: Vec<_> = order.iter().map(|standing| standing.id()).collect();
        assert_eq!(
            said.join(" "),
            "needs stuck paused moving quiet dormant unreachable ended"
        );
        let hues: Vec<_> = STANDINGS
            .iter()
            .map(|standing| standing.hue().unwrap_or("none"))
            .collect();
        assert_eq!(
            hues.join(" "),
            "alert warning muted none none muted muted muted"
        );
        let strips: Vec<_> = STANDINGS.iter().map(|standing| standing.strip()).collect();
        assert_eq!(
            strips,
            [
                Some(1.0),
                Some(0.85),
                Some(0.3),
                Some(0.6),
                Some(0.2),
                Some(0.05),
                Some(0.02),
                None
            ],
            "a strip draws the most urgent tallest, and no cell that has ended"
        );
        let resting: Vec<_> = STANDINGS
            .iter()
            .filter(|standing| standing.rests())
            .map(|standing| standing.id())
            .collect();
        assert_eq!(resting.join(" "), "quiet dormant unreachable ended");
        for standing in STANDINGS {
            assert_eq!(
                Standing::of_id(standing.id()),
                Some(standing),
                "{} is found by its id",
                standing.id()
            );
            assert_eq!(
                standing.lives(),
                standing != Standing::Ended,
                "only one ended isn't live, {} is",
                standing.id()
            );
        }
        assert_eq!(Standing::of_id("working"), None, "an old word names none");
    }

    #[test]
    fn every_list_keeps_one_order_of_states() {
        let mut order = [
            Stands::Paused,
            Stands::Parked,
            Stands::Listening,
            Stands::Off,
            Stands::InLine,
            Stands::Needs,
            Stands::Working,
        ];
        order.sort();
        let said: Vec<_> = order.iter().map(|stands| stands.id()).collect();
        assert_eq!(
            said.join(" "),
            "needs working inLine listening paused parked off"
        );
        let ranked: Vec<_> = order.iter().map(|stands| rank(stands.id())).collect();
        assert_eq!(
            ranked,
            [0, 1, 2, 3, 4, 5, 6],
            "a served rank keeps the same order, one off last"
        );
        assert_eq!(rank("lost"), RUNNING.len(), "a state not known comes last");
    }

    #[test]
    fn a_sessions_acts_follow_how_it_stands() {
        let cases = [
            (Stands::Working, true, true, "switch talk pause stop close"),
            (Stands::Working, true, false, "switch talk pause stop"),
            (Stands::InLine, false, true, "talk pause stop close"),
            (Stands::Listening, true, true, "switch talk pause close"),
            (Stands::Needs, true, false, "switch talk pause"),
            (Stands::Paused, true, true, "switch talk resume close"),
            (Stands::Parked, false, true, "wake talk"),
        ];
        for (stands, windowed, here, want) in cases {
            let got = acts(stands, windowed, here, false).join(" ");
            assert_eq!(got, want, "the acts of one {}, here {here}", stands.id());
            // With a map told, each is opened on it right after Talk, and
            // nothing else of its acts moves.
            let mapped = acts(stands, windowed, here, true).join(" ");
            let wanted = want.replacen("talk", "talk map", 1);
            assert_eq!(
                mapped,
                wanted,
                "one {} with a map, here {here}",
                stands.id()
            );
            // Carried home, it's asked after what holds it and before
            // what ends it, and nothing else of its acts moves.
            let carried = with_carry(acts(stands, windowed, here, false)).join(" ");
            let ending = [" stop", " close"].into_iter().find(|id| want.contains(id));
            let wanted = ending.map_or_else(
                || format!("{want} carry"),
                |id| want.replacen(id, &format!(" carry{id}"), 1),
            );
            assert_eq!(carried, wanted, "one {} carried, here {here}", stands.id());
        }
    }

    #[test]
    fn return_does_the_act_its_state_makes_harmless() {
        let cases = [
            (Stands::Working, true, "switch"),
            (Stands::InLine, true, "switch"),
            (Stands::Needs, true, "switch"),
            (Stands::Working, false, "talk"),
            (Stands::Listening, true, "talk"),
            (Stands::Paused, true, "resume"),
            (Stands::Paused, false, "resume"),
            (Stands::Parked, false, "wake"),
        ];
        for (stands, windowed, want) in cases {
            let got = returns(stands, windowed);
            assert_eq!(
                got,
                want,
                "Return on one {}, windowed {windowed}",
                stands.id()
            );
            let offered = acts(stands, windowed, true, false);
            assert!(
                offered.contains(&got),
                "Return on one {} isn't among its acts",
                stands.id()
            );
        }
    }

    #[test]
    fn one_not_live_never_looks_live() {
        let hues: Vec<_> = RUNNING
            .iter()
            .chain([Stands::Off].iter())
            .map(|stands| format!("{}:{}", stands.id(), hue(*stands, false)))
            .collect();
        let want = "needs:alert working:program inLine:program listening:program \
                    paused:muted parked:muted off:muted";
        assert_eq!(hues.join(" "), want);
        let warned: Vec<_> = [
            Stands::Needs,
            Stands::Working,
            Stands::Listening,
            Stands::Paused,
            Stands::Off,
        ]
        .iter()
        .map(|stands| format!("{}:{}", stands.id(), hue(*stands, true)))
        .collect();
        let want = "needs:alert working:warning listening:warning paused:muted off:muted";
        assert_eq!(
            warned.join(" "),
            want,
            "a tier 2 figure warns only on one live and not waiting on Joel"
        );
    }

    #[test]
    fn the_hue_kept_for_for_you_is_the_one_it_would_wear_unwaited() {
        let kept: Vec<_> = [
            (Stands::Needs, false),
            (Stands::Needs, true),
            (Stands::Working, false),
            (Stands::Working, true),
            (Stands::Paused, true),
            (Stands::Parked, false),
        ]
        .iter()
        .map(|(stands, warns)| format!("{}:{warns}:{}", stands.id(), unwaited_hue(*stands, *warns)))
        .collect();
        assert_eq!(
            kept.join(" "),
            "needs:false:program needs:true:warning working:false:program \
             working:true:warning paused:true:muted parked:false:muted",
            "one waiting keeps a live one's hue, warned as its limit nears; one not live stays muted"
        );
    }

    #[test]
    fn close_says_what_stays() {
        let said =
            Said::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read");
        let cases = [
            (true, 0, "its worktree stays."),
            (true, 1, "its worktree and 1 to-do stay."),
            (false, 2, "its folder and 2 to-dos stay."),
            (false, 0, "its folder stays."),
        ];
        for (in_tree, needs, want) in cases {
            let got = leaves(in_tree, needs, &said);
            assert_eq!(
                got, want,
                "what Close leaves, in a tree {in_tree}, with {needs}"
            );
        }
    }

    #[test]
    fn closing_costs_only_while_a_turn_is_under_way() {
        for stands in RUNNING {
            let under_way = matches!(stands, Stands::Needs | Stands::Working | Stands::InLine);
            assert_eq!(
                closing_costs(stands.id()),
                under_way,
                "closing one {} costs only while a turn is under way",
                stands.id()
            );
        }
        assert!(
            !closing_costs(Stands::Off.id()),
            "one off has nothing to lose"
        );
    }

    #[test]
    fn every_mark_a_session_wears_is_one_the_theme_draws() {
        // The launcher draws a served mark by its theme key, falling back
        // to the agent's where none matches, so a mark named out of step
        // with the theme would wear the agent's with nothing going red.
        let theme = include_str!("../../theme/glyphs.nix");
        let keys: Vec<&str> = theme
            .lines()
            .filter_map(|line| line.strip_prefix("  ")?.strip_suffix(" = {"))
            .collect();
        let worn = crate::shape::SHAPES
            .iter()
            .map(|shape| crate::shape::mark(shape).expect("the theme marks each shape"));
        for shape in std::iter::once(None).chain(worn.map(Some)) {
            for stands in RUNNING.into_iter().chain([Stands::Off]) {
                let mark = glyph(stands, shape);
                assert!(
                    keys.contains(&mark),
                    "one {} wears {mark}, which the theme doesn't draw",
                    stands.id()
                );
            }
        }
    }
}
