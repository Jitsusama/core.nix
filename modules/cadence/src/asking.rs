//! Whom cadence asks about the targets `watch.rs` finds missed, and what
//! it remembers between ticks so each is asked once: the session keeping
//! the cycle fast, or the one switching the machine for an alarm only a
//! switch answers, or the one watching Joel slowed for what he uses
//! waiting on the processor, and the orchestrator above them when the one
//! asked doesn't answer or isn't there. A budget nearing its allowance is told
//! to the orchestrator alone, as a finding nothing waits on.
//!
//! Long because its tests walk each alarm through the ticks it's asked,
//! answered, escalated and forgotten on, reading the state between them.

mod budgets;
mod unlisted;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::hour::measures::load::MACHINE_OWNER;
use crate::watch::Snapshot;
use budgets::{budgeting, standing};

/// How long the watcher has to answer before the orchestrator is asked.
pub const ANSWER_WITHIN: i64 = 20 * 60;
/// How long the watcher may be gone before the orchestrator is asked.
pub const DOWN_FOR: i64 = 10 * 60;
/// How long a key is remembered, so a target missed all day is said once:
/// from its asking for a question unanswered, and from the last tick its
/// alarm stood for one answered.
const REMEMBER: i64 = 2 * 86_400;
/// How long an answered alarm still standing stays quiet before it's asked
/// again, so an answer saying why it can't be mended yet isn't asked for
/// each two days, but one whose answerer has gone or forgotten comes back.
const ASKED_AGAIN: i64 = 7 * 86_400;

/// A question cadence asked, waiting on its answer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Asked {
    pub id: String,
    pub at: i64,
    pub text: String,
    /// The switcher it went to, or none for the watcher: kept, since who
    /// owns switching can change while it waits, and only the one asked
    /// answers it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
}

/// What cadence remembers between ticks.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct State {
    #[serde(default)]
    pub asked: BTreeMap<String, Asked>,
    #[serde(default)]
    pub seen: BTreeMap<String, i64>,
    /// The last tick each alarm asked of stood, but a budget's.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stood: BTreeMap<String, i64>,
    #[serde(default)]
    pub escalated: BTreeMap<String, i64>,
    #[serde(default)]
    pub down_since: Option<i64>,
    /// For how many milliseconds of waking time no budget has been watched,
    /// as spend-watch's standing couldn't be read.
    #[serde(default)]
    pub unwatched_ms: Option<i64>,
    /// When cadence last ticked, so where the clocks can't be read, a long
    /// gap between ticks is read as a sleep.
    #[serde(default)]
    pub ticked: Option<i64>,
    /// The machine's sleep at the last tick, so a sleep or a boot between
    /// ticks is told from a tick skipped while awake.
    #[serde(default)]
    pub asleep: Option<crate::watch::asleep::Asleep>,
    /// The first of the ticks running that couldn't read the net's
    /// holds, so their going unread is said once it has lasted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds_unread: Option<i64>,
}

/// Who a question goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum To {
    Watcher,
    /// Whoever switches the machine, for an alarm only a switch answers:
    /// on 18 November one went to the watcher, which could only pass it on.
    Switcher,
    /// Whoever sent the hold the net is held by, for an alarm only ending
    /// that hold answers.
    Holder,
    /// Whoever watches Joel slowed, for what he uses waiting on the
    /// processor: on 2 December one went to the watcher, which keeps no
    /// part of the machine's load and could only pass it on.
    Machine,
    Orchestrator,
}

impl To {
    /// How the mesh is to carry it. The watcher's, the switcher's and the
    /// holder's answers are waited on, read from what they sent; the
    /// orchestrator is told as a finding, which wants no answer, since one
    /// sent back to cadence's address reaches no session, and on 9 November
    /// a question to the orchestrator sat unanswered on the mesh.
    #[must_use]
    pub fn intent(self) -> &'static str {
        match self {
            To::Watcher | To::Switcher | To::Holder | To::Machine => "question",
            To::Orchestrator => "finding",
        }
    }

    /// The address it goes to, and the session it was asked of by name, whose
    /// silence is then said as that session's. The switcher or the holder
    /// the snapshot doesn't name is asked as the watcher, so the watcher's
    /// silence isn't said as theirs.
    #[must_use]
    pub fn addressed<'a>(
        self,
        s: &'a Snapshot,
        watcher: &'a str,
        orchestrator: &'a str,
    ) -> (&'a str, Option<&'a str>) {
        let named = match self {
            To::Watcher => None,
            To::Switcher => s.switcher.as_deref(),
            To::Holder => s
                .net_held_since
                .as_ref()
                .and_then(|held| held.from.as_deref()),
            To::Machine => Some(MACHINE_OWNER),
            To::Orchestrator => return (orchestrator, None),
        };
        (named.unwrap_or(watcher), named)
    }
}

/// A question to send, and the key it was asked under, when it waits on an
/// answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub to: To,
    pub key: Option<String>,
    pub text: String,
}

/// How the gone watcher starts again, for the orchestrator: by its
/// session, and where, when it was last on another machine, since a
/// session starts again where its log is; nothing when none is known.
fn restart(s: &Snapshot) -> String {
    match (&s.watcher_session, &s.watcher_on) {
        (Some(session), None) => {
            format!(" Its session is {session}, which `pi --session` starts again.")
        }
        (Some(session), Some(on)) => format!(
            " Its session is {session}, last on {on}: `pi --session` starts it again there, \
             not on this machine."
        ),
        (None, _) => String::new(),
    }
}

/// One tick: what to ask whom, given the snapshot and what was asked
/// before. Each question to the watcher or the switcher is remembered by
/// its key once it has gone, with [`State::asked_as`], so its answer can
/// be waited on. An answer from the one asked settles it, and a held
/// net's question is settled too once its hold is seen to end or pass to
/// another, as is one about a break on main once the net holds main on
/// it no more. On a tick that couldn't read the net's holds, no one is
/// named silent about a break on main (`broken::unknown`). What is kept
/// of another machine no realm asked lists is let go unsaid (`unlisted`).
pub fn tick(s: &Snapshot, state: &mut State) -> Vec<Question> {
    let mut out = Vec::new();
    let mut escalate = |state: &mut State, key: String, text: String| {
        if let std::collections::btree_map::Entry::Vacant(slot) = state.escalated.entry(key) {
            slot.insert(s.now);
            out.push(Question {
                to: To::Orchestrator,
                key: None,
                text,
            });
        }
    };

    if s.watcher_alive {
        state.down_since = None;
    } else {
        let down = *state.down_since.get_or_insert(s.now);
        if s.now - down >= DOWN_FOR {
            let restart = restart(s);
            escalate(
                state,
                format!("down:{down}"),
                format!(
                    "The session keeping the delivery cycle fast has been gone {} min, so nobody \
                     answers the cycle's alarms.{restart} The latest card is in cadence's state folder.",
                    (s.now - down) / 60
                ),
            );
        }
    }

    settle_holds(s, state);
    unlisted::let_go(s, state);
    state.asked.retain(|_, q| {
        let answers = match &q.by {
            Some(by) => s.answered_by.get(by).map_or(&[][..], Vec::as_slice),
            None => &s.answered,
        };
        !answers.contains(&q.id)
    });
    let silent: Vec<(String, Asked)> = state
        .asked
        .iter()
        .filter(|(key, q)| s.now - q.at > ANSWER_WITHIN && !unknown(s, key))
        .map(|(k, q)| (k.clone(), q.clone()))
        .collect();
    for (key, q) in silent {
        // The switcher's silence is said whether the watcher is there or
        // not; the watcher's only while it is, as its being gone is said
        // on its own.
        let who = match &q.by {
            Some(by) if holding(&key) => {
                format!("{by}, which sent the hold the net is held by,")
            }
            Some(by) if machine(&key) => format!("{by}, which watches Joel slowed,"),
            Some(by) => format!("{by}, the session that switches the machine,"),
            None if s.watcher_alive => "The session keeping the delivery cycle fast".to_owned(),
            _ => continue,
        };
        escalate(
            state,
            format!("silent:{key}"),
            format!(
                "{who} hasn't answered cadence for {} min: \"{}\" Pivot or restart it.",
                (s.now - q.at) / 60,
                q.text
            ),
        );
    }

    let mut ask = |state: &mut State, key: String, text: String| {
        if !state.seen.contains_key(&key) {
            state.seen.insert(key.clone(), s.now);
            let to = if holding(&key) {
                To::Holder
            } else if s.switcher.is_some() && switching(&key) {
                To::Switcher
            } else if machine(&key) {
                To::Machine
            } else if budgeting(&key) {
                To::Orchestrator
            } else {
                To::Watcher
            };
            out.push(Question {
                to,
                // The orchestrator is told, and nothing waits on its answer.
                key: (to != To::Orchestrator).then_some(key),
                text,
            });
        }
    };
    let mut stands = BTreeSet::new();
    let unread = crate::watch::broken::unread(s, state.holds_unread);
    for breach in standing(s, state).into_iter().chain(unread) {
        let key = format!("alarm:{}", breach.key);
        stands.insert(key.clone());
        ask(state, key, format!("Cadence alarm: {}.", breach.text));
        budgets::remember(state, &breach.key, s.now);
    }

    forget(s, state, &stands);
    out
}

/// Forgets what's older than `REMEMBER`, a budget's alarm by
/// [`budgets::rests`] alone: the first tick after a sleep reads the file
/// from before it, and a level still standing would otherwise be told
/// again on waking, after a weekend as after a night.
///
/// Another alarm answered is forgotten once it hasn't stood for
/// `REMEMBER`, so a tick that couldn't read it, as when a node doesn't
/// answer or an update is tried again, doesn't clear it, and once it was
/// asked `ASKED_AGAIN` ago while it stands. From 2 to 4 December another
/// machine's update failing on one build was asked of the switcher again
/// each two days, though its answer said why it couldn't be mended yet
/// and nothing had moved. One that comes back within `REMEMBER` of
/// clearing isn't asked again until `ASKED_AGAIN`, as cadence can't tell
/// a clearing from a read that failed. A question left unanswered past
/// `REMEMBER` is forgotten with its alarm's key, so an alarm nobody
/// answers is asked again as it was before.
fn forget(s: &Snapshot, state: &mut State, stands: &BTreeSet<String>) {
    let keep = |at: &i64| s.now - *at < REMEMBER;
    for key in stands.iter().filter(|key| !budgeting(key)) {
        state.stood.insert(key.clone(), s.now);
    }
    let unanswered: Vec<String> = state
        .asked
        .iter()
        .filter(|(_, q)| !keep(&q.at))
        .map(|(key, _)| key.clone())
        .collect();
    for key in &unanswered {
        state.asked.remove(key);
        state.seen.remove(key);
    }
    let stood = &state.stood;
    state.seen.retain(|key, at| {
        if budgeting(key) {
            budgets::rests(s, key, *at)
        } else {
            let asked = *at;
            keep(stood.get(key).unwrap_or(&asked)) && s.now - asked < ASKED_AGAIN
        }
    });
    let seen = &state.seen;
    state.stood.retain(|key, _| seen.contains_key(key));
    state.escalated.retain(|_, at| keep(at));
}

/// Settles what is kept of the net's holds against what this tick read:
/// ends the questions of holds on the machine that ended, moves what a
/// build before kept, lets the mended go, and keeps when the net's
/// holds first went unread, for as long as they do.
fn settle_holds(s: &Snapshot, state: &mut State) {
    forget_ended_holds(s, state);
    keep_holds_said_before(s, state);
    let_mended_go(s, state);
    let since = state.holds_unread.unwrap_or(s.now);
    state.holds_unread = s.net_holds.unread().map(|_| since);
}

/// Whether the alarm under `key` tells of a break on main that this
/// tick can't say stands or is mended (`broken::unknown`).
fn unknown(s: &Snapshot, key: &str) -> bool {
    key.strip_prefix("alarm:")
        .is_some_and(|alarm| crate::watch::broken::unknown(s, alarm))
}

/// Ends each held net's question whose hold has ended, as ending it is the
/// answer in deed, so a holder isn't named silent about a hold it has
/// ended. Its key is forgotten with it, so a hold its sender sends again in
/// the same stop is asked again. An alarm that only stopped standing, as
/// its merges left the day, keeps its question while the hold does.
fn forget_ended_holds(s: &Snapshot, state: &mut State) {
    let ended: Vec<String> = state
        .seen
        .keys()
        .chain(state.asked.keys())
        .filter(|key| {
            holding(key)
                && key
                    .strip_prefix("alarm:")
                    .is_some_and(|alarm| crate::watch::held::ended(s, alarm))
        })
        .cloned()
        .collect();
    for key in &ended {
        state.seen.remove(key);
        state.asked.remove(key);
    }
}

/// Moves what a build before kept of a hold that still stands, keyed by
/// when it began alone, under the key the hold is said under now. Left
/// where it was, its question read as mended, since no hold stands under
/// that key, and the same hold was asked of a second time under the new
/// one. Where two holds began in one second the first takes it.
fn keep_holds_said_before(s: &Snapshot, state: &mut State) {
    fn moved<T>(kept: &mut BTreeMap<String, T>, from: &str, to: &str) {
        if let Some(said) = kept.remove(from) {
            kept.entry(to.to_owned()).or_insert(said);
        }
    }
    for hold in s.net_holds.known().unwrap_or_default() {
        let from = format!("alarm:{}", crate::watch::broken::key_before(hold));
        let to = format!("alarm:{}", crate::watch::broken::key(hold));
        moved(&mut state.asked, &from, &to);
        moved(&mut state.seen, &from, &to);
        moved(&mut state.stood, &from, &to);
        let (from, to) = (format!("silent:{from}"), format!("silent:{to}"));
        moved(&mut state.escalated, &from, &to);
    }
}

/// Ends each question about a break on main whose hold stands no more,
/// and the one about the net's holds gone unread once they read again:
/// mending it is the answer in deed, and asked of one that someone else
/// mended, the watcher was named silent to the orchestrator twenty
/// minutes on. Its key stays seen, as a break that comes again is said
/// under another.
fn let_mended_go(s: &Snapshot, state: &mut State) {
    state.asked.retain(|key, _| {
        key.strip_prefix("alarm:")
            .is_none_or(|alarm| !crate::watch::broken::mended(s, alarm))
    });
}

/// Whether an alarm's key says a machine isn't running what merged: a
/// merge not on, updates failing, the follower held, or another machine's
/// update failing. Only a switch, or its updater mended, answers those: on
/// 1 December a laptop's stopped update reached the watcher, who keeps
/// neither.
fn switching(key: &str) -> bool {
    [
        "alarm:noton:",
        "alarm:failing:",
        "alarm:heldfor:",
        "alarm:elsewhere:",
    ]
    .iter()
    .any(|alarm| key.starts_with(alarm))
}

/// Whether an alarm's key says what Joel uses waits on the processor,
/// which the one watching him slowed answers.
fn machine(key: &str) -> bool {
    key.starts_with("alarm:cpu:")
}

/// Whether an alarm's key says the net is held by a hold on the machine,
/// which only its sender ends.
fn holding(key: &str) -> bool {
    key.starts_with("alarm:netheld:")
}

impl State {
    /// Remembers that the question asked under `key` went as `id`, to the
    /// switcher `by` or else the watcher, so its answer is known.
    pub fn asked_as(&mut self, key: &str, id: &str, at: i64, text: &str, by: Option<&str>) {
        self.asked.insert(
            key.to_owned(),
            Asked {
                id: id.to_owned(),
                at,
                text: text.to_owned(),
                by: by.map(str::to_owned),
            },
        );
    }

    /// The sessions other than the watcher that a question waits on, whose
    /// answers are to be read.
    pub fn askers(&self) -> impl Iterator<Item = &str> {
        self.asked.values().filter_map(|q| q.by.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watch::tests::calm;

    #[test]
    fn an_alarm_only_a_switch_answers_is_one_of_four() {
        assert!(switching("alarm:noton:6a811d78d19a"), "a merge not on");
        assert!(
            switching("alarm:noton:after:1795000000"),
            "merges not on after one"
        );
        assert!(switching("alarm:failing:1795000000"), "updates failing");
        assert!(switching("alarm:heldfor:1795000000"), "the follower held");
        assert!(
            switching("alarm:elsewhere:there:the update was stopped"),
            "another machine's update failing"
        );
        assert!(!switching("alarm:cpu:498611"), "his processor");
        assert!(!switching("noton:6a811d78d19a"), "only an alarm");
    }

    #[test]
    fn the_watcher_and_the_switcher_are_asked_and_the_orchestrator_is_told() {
        assert_eq!(To::Watcher.intent(), "question", "waited on");
        assert_eq!(To::Switcher.intent(), "question", "waited on");
        assert_eq!(To::Orchestrator.intent(), "finding", "wants nothing back");
    }

    /// A switch alarm asked 25 minutes ago of `switcher`, or of the watcher
    /// with none, and a snapshot of now with that switcher named.
    fn a_switch_alarm_asked(switcher: Option<&str>) -> (Snapshot, State) {
        let mut state = State::default();
        let at = 100_000 - ANSWER_WITHIN - 300;
        state.asked_as(
            "alarm:noton:abc",
            "1-CADENCE-1-aa",
            at,
            "#1 isn't on.",
            switcher,
        );
        let mut s = calm(100_000);
        s.switcher = switcher.map(Into::into);
        (s, state)
    }

    /// `s` with `by` having answered the question asked under `id`.
    fn answered_by(s: &mut Snapshot, by: &str, id: &str) {
        s.answered_by.insert(by.into(), vec![id.into()]);
    }

    #[test]
    fn a_switch_alarm_goes_to_the_switcher_or_with_none_named_to_the_watcher() {
        let mut s = calm(100_000);
        s.landings = vec![crate::watch::Landing {
            merge: crate::watch::tests::merge("abc", 100_000 - 25 * 60),
            on: None,
        }];
        let asked = tick(&s, &mut State::default());
        assert_eq!(asked.len(), 1, "one alarm: {asked:?}");
        assert_eq!(asked[0].to, To::Watcher, "no switcher named");
        s.switcher = Some("SWITCH".into());
        let asked = tick(&s, &mut State::default());
        assert_eq!(asked[0].to, To::Switcher, "the switcher named");
    }

    #[test]
    fn what_joel_uses_waiting_on_the_cpu_is_asked_of_who_watches_him_slowed() {
        let mut s = calm(100_000);
        s.joel_cpu_avg300 = Some(11.0);
        let mut state = State::default();
        let asked = tick(&s, &mut state);
        assert_eq!(
            told_whom(&asked),
            [(To::Machine, true)],
            "asked of the delivery cycle's watcher, which can only pass it on: {asked:?}"
        );
        assert_eq!(To::Machine.intent(), "question", "waited on");
        assert_eq!(
            To::Machine.addressed(&s, "WATCH", "@ORCH"),
            (MACHINE_OWNER, Some(MACHINE_OWNER)),
            "asked by name, so its silence is said as its own"
        );
        assert!(!machine("alarm:noton:6a811d78d19a"), "a merge not on");

        let key = asked[0].key.clone().expect("waited on");
        state.asked_as(&key, "1-CADENCE-1-cc", 100_000, "hot.", Some(MACHINE_OWNER));
        let later = calm(100_000 + ANSWER_WITHIN + 60);
        let told = tick(&later, &mut state);
        let named = format!("{MACHINE_OWNER}, which watches Joel slowed, hasn't answered");
        assert!(
            told.iter().any(|q| q.text.starts_with(&named)),
            "its silence wasn't said as the machine's watcher's: {told:?}"
        );
    }

    pub(in crate::asking) fn told_whom(questions: &[Question]) -> Vec<(To, bool)> {
        questions.iter().map(|q| (q.to, q.key.is_some())).collect()
    }

    #[test]
    fn a_held_net_is_asked_of_the_hold_and_its_silence_named_as_the_holds() {
        let since = 100_000 - 31 * 60;
        let key = format!("alarm:netheld:{since}:P9R1KI");
        assert!(holding(&key), "the net held");
        assert!(!holding("alarm:heldfor:1795000000"), "the follower held");
        assert_eq!(To::Holder.intent(), "question", "waited on");
        let held = crate::watch::held::tests::held_for(31, &[100_000 - 60]);
        let held_by = |s: &Snapshot| {
            let mut s = s.clone();
            s.net_held_since.as_mut().expect("a hold").from = Some("OSPHT4".into());
            s
        };
        // Each holder in one stop is asked once, of the hold.
        let mut state = State::default();
        let to_holder = |asked: &[Question]| -> Vec<String> {
            asked
                .iter()
                .filter(|q| q.to == To::Holder)
                .filter_map(|q| q.key.clone())
                .collect()
        };
        assert_eq!(
            to_holder(&tick(&held, &mut state)),
            std::slice::from_ref(&key),
            "the first holder"
        );
        assert_eq!(
            to_holder(&tick(&held_by(&held), &mut state)),
            [format!("alarm:netheld:{since}:OSPHT4")],
            "the second holder in the same stop wasn't asked"
        );
        let again = tick(&held_by(&held), &mut state);
        assert!(to_holder(&again).is_empty(), "asked again: {again:?}");
        assert_eq!(
            to_holder(&tick(&held, &mut state)),
            std::slice::from_ref(&key),
            "a holder back in the same stop wasn't asked of its new hold"
        );
        // A holder silent while its hold stands is named as its sender.
        let mut state = State::default();
        let at = 100_000 - ANSWER_WITHIN - 300;
        state.asked_as(&key, "1-CADENCE-1-aa", at, "held.", Some("P9R1KI"));
        let named = "P9R1KI, which sent the hold the net is held by,";
        let told = tick(&held, &mut state);
        assert!(
            told.iter().any(|q| q.text.starts_with(named)),
            "the hold's sender wasn't named as such: {told:?}"
        );
        // Once its hold has ended, or another holds the net, it isn't.
        for (now, case) in [(calm(100_000), "ended"), (held_by(&held), "taken over")] {
            let mut state = State::default();
            state.asked_as(&key, "1-CADENCE-1-aa", at, "held.", Some("P9R1KI"));
            let told = tick(&now, &mut state);
            assert!(
                !told.iter().any(|q| q.text.starts_with(named)),
                "a hold {case} still named its sender silent: {told:?}"
            );
        }
        // A held.json the net hasn't rewritten lately says nothing ended.
        let mut unread = held.clone();
        unread.net_held = Some(unread.now - crate::watch::HELD_FRESH_S - 60);
        let mut state = State::default();
        state.asked_as(&key, "1-CADENCE-1-aa", at, "held.", Some("P9R1KI"));
        let told = tick(&unread, &mut state);
        assert!(
            told.iter().any(|q| q.text.starts_with(named)),
            "one stale read ended a silent holder's question: {told:?}"
        );
    }

    #[test]
    fn each_is_asked_where_it_answers_and_only_one_named_is_asked_by_name() {
        fn at(to: To, s: &Snapshot) -> (&str, Option<&str>) {
            to.addressed(s, "WATCH", "@ORCH")
        }
        let mut s = crate::watch::held::tests::held_for(31, &[]);
        s.switcher = Some("SWITCH".into());
        assert_eq!(
            at(To::Holder, &s),
            ("P9R1KI", Some("P9R1KI")),
            "the hold's sender"
        );
        assert_eq!(
            at(To::Switcher, &s),
            ("SWITCH", Some("SWITCH")),
            "the switcher"
        );
        assert_eq!(at(To::Watcher, &s), ("WATCH", None), "the watcher");
        assert_eq!(
            at(To::Orchestrator, &s),
            ("@ORCH", None),
            "the orchestrator"
        );
        s.switcher = None;
        if let Some(held) = s.net_held_since.as_mut() {
            held.from = None;
        }
        assert_eq!(
            at(To::Holder, &s),
            ("WATCH", None),
            "a hold naming no sender was asked of the watcher as the hold's sender"
        );
        assert_eq!(
            at(To::Switcher, &s),
            ("WATCH", None),
            "no switcher known was asked of the watcher as the switcher"
        );
    }

    #[test]
    fn only_the_one_asked_settles_a_question() {
        let (mut s, mut state) = a_switch_alarm_asked(Some("SWITCH"));
        s.answered = vec!["1-CADENCE-1-aa".into()];
        tick(&s, &mut state);
        assert!(
            state.asked.contains_key("alarm:noton:abc"),
            "the watcher's reply settles no question the switcher was asked"
        );
        s.answered.clear();
        s.switcher = Some("LATER".into());
        answered_by(&mut s, "LATER", "1-CADENCE-1-aa");
        tick(&s, &mut state);
        assert!(
            state.asked.contains_key("alarm:noton:abc"),
            "nor does a later switcher's, which was never asked"
        );
        answered_by(&mut s, "SWITCH", "1-CADENCE-1-aa");
        tick(&s, &mut state);
        assert!(state.asked.is_empty(), "the switcher asked does");

        let (mut s, mut state) = a_switch_alarm_asked(None);
        s.switcher = Some("SWITCH".into());
        answered_by(&mut s, "SWITCH", "1-CADENCE-1-aa");
        tick(&s, &mut state);
        assert!(
            state.asked.contains_key("alarm:noton:abc"),
            "the switcher's reply settles no question the watcher was asked"
        );
        s.answered = vec!["1-CADENCE-1-aa".into()];
        tick(&s, &mut state);
        assert!(state.asked.is_empty(), "the watcher's own does");
    }

    #[test]
    fn only_those_with_a_question_waiting_are_read_for_answers() {
        let (_, mut state) = a_switch_alarm_asked(Some("SWITCH"));
        state.asked_as("alarm:cpu:1", "1-CADENCE-1-bb", 100_000, "hot", None);
        assert_eq!(
            state.askers().collect::<Vec<_>>(),
            ["SWITCH"],
            "the watcher aside"
        );
    }

    #[test]
    fn a_watcher_gone_is_said_as_gone_not_also_as_silent() {
        let (mut s, mut state) = a_switch_alarm_asked(None);
        s.watcher_alive = false;
        assert_eq!(
            tick(&s, &mut state),
            [] as [Question; 0],
            "not silent, and not yet gone"
        );
    }

    #[test]
    fn each_alarm_only_a_switch_answers_goes_to_the_switcher() {
        let mut s = calm(100_000);
        s.switcher = Some("SWITCH".into());
        s.landings = vec![crate::watch::Landing {
            merge: crate::watch::tests::merge("abc", 100_000 - 25 * 60),
            on: None,
        }];
        s.follower.failed = Some((100_000 - 3600, "no space left".into()));
        s.follower.held = Some((100_000 - 3600, "switching would change x".into()));
        s.failing_elsewhere = vec![crate::elsewhere::Failing {
            machine: "there".into(),
            at: 100_000 - 600,
            error: "the update was stopped".into(),
            panicked: None,
        }];
        let asked = tick(&s, &mut State::default());
        let keys: Vec<_> = asked.iter().filter_map(|q| q.key.as_deref()).collect();
        assert!(
            keys.len() >= 4 && keys.iter().any(|k| k.starts_with("alarm:elsewhere:there:")),
            "a merge not on, failing, held and another machine's failing: {keys:?}"
        );
        assert!(
            asked.iter().all(|q| q.to == To::Switcher),
            "every one to the switcher: {asked:?}"
        );
    }

    /// Another machine's update failing, as the switcher is asked of it.
    fn failing_there(now: i64) -> Snapshot {
        let mut s = calm(now);
        s.switcher = Some("SWITCH".into());
        s.failing_elsewhere = vec![crate::elsewhere::Failing {
            machine: "there".into(),
            at: 100_000 - 600,
            error: "the update was stopped".into(),
            panicked: None,
        }];
        s
    }

    /// The keys of the questions about another machine's failing.
    fn elsewhere(asked: &[Question]) -> Vec<String> {
        asked
            .iter()
            .filter_map(|q| q.key.clone())
            .filter(|k| k.starts_with("alarm:elsewhere:"))
            .collect()
    }

    /// Another machine's failing, asked of the switcher at 100 000 and
    /// answered five minutes on, by its key.
    fn answered_there(state: &mut State) -> String {
        let asked = elsewhere(&tick(&failing_there(100_000), state));
        assert_eq!(asked.len(), 1, "not asked: {asked:?}");
        let id = "1-CADENCE-1-ee";
        state.asked_as(&asked[0], id, 100_000, "failing", Some("SWITCH"));
        let mut s = failing_there(100_300);
        answered_by(&mut s, "SWITCH", id);
        let again = elsewhere(&tick(&s, state));
        assert!(again.is_empty(), "asked as it was answered: {again:?}");
        asked[0].clone()
    }

    /// From 2 to 4 December the work Mac's update failing on one build was
    /// asked again each two days, though it was answered and nothing had
    /// moved: an alarm answered is asked once while it stands, a tick that
    /// doesn't read it doesn't clear it, and it's asked again once it has
    /// been gone longer than it's remembered and come back.
    #[test]
    fn an_alarm_answered_isnt_asked_again_while_it_stands() {
        let mut state = State::default();
        let key = answered_there(&mut state);
        let later = 100_000 + REMEMBER + 300;
        for (now, case) in [
            (later, "on the tick past its memory"),
            (later + 300, "on the tick after its memory"),
        ] {
            let asked = elsewhere(&tick(&failing_there(now), &mut state));
            assert!(asked.is_empty(), "a failure standing asked again {case}");
        }
        tick(&calm(later + 600), &mut state);
        assert!(state.seen.contains_key(&key), "forgotten as it went unread");
        let asked = elsewhere(&tick(&failing_there(later + 900), &mut state));
        assert!(
            asked.is_empty(),
            "a tick that didn't read the failure cleared it: {asked:?}"
        );
        let cleared = later + 900 + REMEMBER;
        tick(&calm(cleared), &mut state);
        assert!(
            !state.seen.contains_key(&key) && !state.stood.contains_key(&key),
            "remembered though gone two days"
        );
        assert_eq!(
            elsewhere(&tick(&failing_there(cleared + 300), &mut state)).len(),
            1,
            "a failure come back after two days gone wasn't asked"
        );
    }

    /// An answer saying why a failure can't be mended yet keeps it quiet a
    /// week, not for good, so one whose answerer has gone comes back.
    #[test]
    fn an_alarm_answered_and_still_standing_is_asked_again_a_week_on() {
        let mut state = State::default();
        answered_there(&mut state);
        for day in 1..7 {
            let asked = elsewhere(&tick(&failing_there(100_000 + day * 86_400), &mut state));
            assert!(asked.is_empty(), "asked again on day {day}: {asked:?}");
        }
        let asked = elsewhere(&tick(&failing_there(100_000 + ASKED_AGAIN), &mut state));
        assert!(asked.is_empty(), "asked again before its week: {asked:?}");
        assert_eq!(
            elsewhere(&tick(
                &failing_there(100_000 + ASKED_AGAIN + 300),
                &mut state
            ))
            .len(),
            1,
            "a failure answered and standing a week wasn't asked again"
        );
    }

    /// A question nobody answers is forgotten with its alarm, so a failure
    /// still standing is asked again rather than kept quiet for good.
    #[test]
    fn an_alarm_nobody_answers_is_asked_again_past_its_memory() {
        let mut state = State::default();
        let asked = elsewhere(&tick(&failing_there(100_000), &mut state));
        assert_eq!(asked.len(), 1, "not asked: {asked:?}");
        state.asked_as(
            &asked[0],
            "1-CADENCE-1-ff",
            100_000,
            "failing",
            Some("SWITCH"),
        );
        for now in [100_000 + ANSWER_WITHIN + 300, 100_000 + REMEMBER] {
            let asked = elsewhere(&tick(&failing_there(now), &mut state));
            assert!(asked.is_empty(), "asked again at {now}: {asked:?}");
        }
        assert!(
            !state.asked.contains_key(&asked[0]),
            "a question forgotten unanswered still waits on its answer"
        );
        let again = elsewhere(&tick(&failing_there(100_000 + REMEMBER + 300), &mut state));
        assert_eq!(
            again, asked,
            "a failure nobody answered went quiet while it stood"
        );
    }

    #[test]
    fn a_silent_switcher_is_named_to_the_orchestrator_though_the_watcher_is_gone() {
        let (mut s, mut state) = a_switch_alarm_asked(Some("SWITCH"));
        s.watcher_alive = false;
        let asked = tick(&s, &mut state);
        assert_eq!(
            asked.len(),
            1,
            "the silence, not yet the watcher's going: {asked:?}"
        );
        assert_eq!(asked[0].to, To::Orchestrator, "told");
        assert!(
            asked[0]
                .text
                .starts_with("SWITCH, the session that switches the machine,"),
            "named: {}",
            asked[0].text
        );
        let (s, mut state) = a_switch_alarm_asked(None);
        let asked = tick(&s, &mut state);
        assert!(
            asked[0]
                .text
                .starts_with("The session keeping the delivery cycle fast"),
            "with no switcher the watcher was asked, and is named: {}",
            asked[0].text
        );
    }

    #[test]
    fn a_question_unanswered_past_twenty_minutes_goes_to_the_orchestrator_once() {
        let mut state = State::default();
        state.asked_as(
            "alarm:cpu:1",
            "1-CADENCE-1-aa",
            100_000 - ANSWER_WITHIN - 1,
            "Cadence alarm: hot.",
            None,
        );
        let s = calm(100_000);
        let asked = tick(&s, &mut state);
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0].to, To::Orchestrator);
        assert!(
            asked[0].text.contains("Cadence alarm: hot."),
            "the orchestrator wasn't told what went unanswered: {}",
            asked[0].text
        );
        assert_eq!(tick(&s, &mut state), [] as [Question; 0]);
    }

    #[test]
    fn an_answered_question_is_let_go() {
        let mut state = State::default();
        state.asked_as(
            "alarm:cpu:1",
            "1-CADENCE-1-aa",
            100_000 - ANSWER_WITHIN - 1,
            "hot",
            None,
        );
        let mut s = calm(100_000);
        s.answered = vec!["1-CADENCE-1-aa".into()];
        assert_eq!(tick(&s, &mut state), [] as [Question; 0]);
        assert!(
            state.asked.is_empty(),
            "an answered question was kept: {:?}",
            state.asked
        );
    }

    #[test]
    fn a_watcher_gone_ten_minutes_is_told_to_the_orchestrator_with_its_session() {
        let here = " Its session is 01a1ae37, which `pi --session` starts again. The latest";
        let there = " Its session is 01a1ae37, last on a-room: `pi --session` starts it again \
                     there, not on this machine. The latest";
        for (on, said) in [(None, here), (Some("a-room"), there)] {
            let mut state = State::default();
            let mut s = calm(100_000);
            s.watcher_alive = false;
            s.watcher_session = Some("01a1ae37".into());
            s.watcher_on = on.map(str::to_owned);
            assert_eq!(tick(&s, &mut state), [] as [Question; 0]);
            s.now += DOWN_FOR;
            s.last_card = Some(s.now);
            let asked = tick(&s, &mut state);
            assert_eq!(asked.len(), 1);
            assert_eq!(asked[0].to, To::Orchestrator);
            assert!(
                asked[0].text.contains(said),
                "the gone watcher's session, or where it starts again, wasn't said: {}",
                asked[0].text
            );
        }
    }
}
