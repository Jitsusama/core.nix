//! What idle.rs keeps from one tick to the next of what it said: the
//! spells told, the steps woken to, and what each orchestrator last
//! heard of a session, with how long that stands and what ends it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Quiet;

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
/// of, in seconds, and it still have only answered: two minutes. Two
/// ticks running that both find it under way are a stretch this long
/// or longer, so the session worked, and its next idleness is news
/// whatever step it names. The ticks come five minutes apart by the
/// timer, and each reads its clock in whole seconds as it starts, late
/// by seconds or by minutes under load: held to the five minutes
/// itself, two ticks 299 s apart left a session that had worked unsaid
/// for the rest of the day. Two this close are one run by hand on
/// another's heels, or a tick minutes late before one on time. A step's
/// name alone can't show work: one that works hours on the step it was
/// heard of, a spared helper that takes its next piece naming none, and
/// one naming no step that is given a piece would each sit unsaid for
/// the rest of the day.
pub const ANSWERS_WITHIN: i64 = 2 * 60;

/// How far apart two ticks that both see a session under way may be, in
/// seconds, and be one stretch: thirteen minutes, two ticks and three
/// minutes' lateness, so one tick that never ran breaks none though
/// the next starts late. Past it cadence wasn't looking, and what it
/// saw at either end says nothing of between.
const ONE_STRETCH: i64 = 13 * 60;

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
    /// the tick before, and a job is no turn at all. A tick whose clock
    /// reads before the last one's begins a stretch of its own.
    pub(super) fn sees(&mut self, s: &Quiet, now: i64) {
        let under_way = s.running && (s.busy || s.working);
        self.moved = under_way.then(|| match self.moved {
            Some((from, till)) if (0..=ONE_STRETCH).contains(&(now - till)) => (from, now),
            _ => (now, now),
        });
    }

    /// Whether it still stands for `s` as it is seen now: on the quest
    /// it was heard of on, seen under way since for no longer than an
    /// answer takes, and spared still, or naming no other step than the
    /// one heard of. One that waits on an answer names none, and keeps
    /// what was heard of it.
    pub(super) fn stands(&self, s: &Quiet) -> bool {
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
    pub(super) fn has_heard(&self, s: &Quiet, step: Option<&str>, by: &str, now: i64) -> bool {
        (step.is_some() || s.spared)
            && self.heard.get(&s.session).is_some_and(|heard| {
                heard.step.as_deref() == step
                    && heard.by.eq_ignore_ascii_case(by)
                    && (0..HEARD_FOR).contains(&(now - heard.at))
            })
    }

    /// Counts `by` as having heard it at `now` (see `has_heard`).
    pub(super) fn hears(&mut self, s: &Quiet, step: Option<&str>, by: &str, now: i64) {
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
    pub(super) fn promise(&self, s: &Quiet, step: &str, by: &str, now: i64) -> String {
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
