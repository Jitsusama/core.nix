//! What a session's record says of it being stuck: why, since when,
//! and whose word that is. A record says it only of a session that
//! is stuck, and never of one paused, which stands as its person or
//! its orchestrator left it.
//!
//! The words are a closed set, so a reader draws each by name. A
//! node says some of a session, in that session's record. A session
//! says the others of itself, in its own presence, and its
//! machine's node reads them into its record
//! ([`Stuck::by_session`]).

use serde::Serialize;
use serde_json::Value;

/// The most characters [`Stuck::of`] holds.
pub const OF_MOST: usize = 120;

/// The last instant a date holds, in milliseconds since the epoch:
/// a session's word is since no later moment.
const LAST_INSTANT: i64 = 8_640_000_000_000_000;

/// That a session is stuck, as its record says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stuck {
    /// Why it is stuck.
    pub why: Why,
    /// Since when, in milliseconds since the epoch.
    pub since: i64,
    /// Whose word it is.
    pub by: By,
    /// What it is stuck on, in one line of [`OF_MOST`] characters at
    /// most, where whoever says it has more to say than the word.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// What hangs on it, where whoever says it counted that, so a
    /// reader weighs it by the record and guesses nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight: Option<Weight>,
}

/// What hangs on a session that is stuck, as the node that says it
/// counted it from the sessions it read then: no more than a count
/// and a word, each the node's own reading. A session counts where
/// it lives, or is parked with its hypha standing open, so waits on
/// the stuck one as a living one does.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Weight {
    /// How many such sessions its node's book of starts says it
    /// started.
    pub started: u32,
    /// How many such sessions name it as their orchestrator.
    pub orchestrates: u32,
    /// Its quest's priority, such as `driving`, where the node reads
    /// that quest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// The addresses of the first of those it started or
    /// orchestrates, [`FIRST_MOST`] at the most, in their order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub first: Vec<String>,
}

/// The most addresses [`Weight::first`] names.
pub const FIRST_MOST: usize = 2;

impl Weight {
    /// Whether anything hangs on its session: a session it started
    /// or orchestrates is counted, or its quest is the one being
    /// driven.
    #[must_use]
    pub fn bears(&self) -> bool {
        self.started + self.orchestrates > 0 || self.quest.as_deref() == Some("driving")
    }
}

impl Stuck {
    /// A node's word that a session is stuck for `why` since `since`,
    /// on `of` where it says more: the first line of that alone, cut
    /// to [`OF_MOST`] characters.
    #[must_use]
    pub fn by_node(why: Why, since: i64, of: Option<&str>) -> Self {
        let of = of
            .and_then(|of| of.lines().next())
            .map(|line| line.chars().take(OF_MOST).collect::<String>())
            .filter(|line| !line.is_empty());
        Self {
            why,
            since,
            by: By::Node,
            of,
            weight: None,
        }
    }

    /// The word a session says of itself in its presence's `stuck`,
    /// `said`, or none where that is in any shape but the one a
    /// session says its own in: `by` as `session`, `why` a word a
    /// session says, and `since` a whole number of milliseconds
    /// from the epoch to the last instant a date holds. A presence
    /// is whatever its session's machine wrote, so of its `of` the
    /// first line that says anything is kept, cut to [`OF_MOST`]
    /// characters, and of any other key nothing.
    #[must_use]
    pub fn by_session(said: &Value) -> Option<Self> {
        if said.get("by")?.as_str()? != "session" {
            return None;
        }
        let why = Why::of_a_session(said.get("why")?.as_str()?)?;
        let since = said.get("since")?.as_i64()?;
        if !(0..=LAST_INSTANT).contains(&since) {
            return None;
        }
        let of = (said.get("of").and_then(Value::as_str))
            .and_then(|of| of.lines().map(str::trim).find(|line| !line.is_empty()))
            .map(|line| line.chars().take(OF_MOST).collect::<String>());
        Some(Self {
            why,
            since,
            by: By::Session,
            of,
            weight: None,
        })
    }

    /// The same word, saying what hangs on its session.
    #[must_use]
    pub fn weighing(mut self, weight: Weight) -> Self {
        self.weight = Some(weight);
        self
    }
}

/// Why a session is stuck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Why {
    /// Its process went and it never said it ended.
    Gone,
    /// A carry of it neither arrived nor came back in time.
    CarryStuck,
    /// Its connection closed and the hold it ran in has run a program
    /// since in which nothing presented.
    NotPresenting,
    /// A run of its ended on a model call that failed, with no try
    /// of its own left: its own word.
    TurnFailed,
    /// A guard refused its calls in a row, none run between: its
    /// own word.
    CallsRefused,
    /// A call of its is held for its person while they are away,
    /// and it rests: its own word.
    CallHeld,
    /// A question it put to peers by name went unanswered, and it
    /// rests: its own word.
    PeerSilent,
    /// A job of its own is past the limit it was given: its own
    /// word.
    JobLate,
    /// A run of its is under way with no sign of it: its own word.
    StepSilent,
}

impl Why {
    /// The word a session says of itself that `said` names, or none
    /// for any other: a node's own words are no session's to say.
    fn of_a_session(said: &str) -> Option<Self> {
        Some(match said {
            "turn-failed" => Self::TurnFailed,
            "calls-refused" => Self::CallsRefused,
            "call-held" => Self::CallHeld,
            "peer-silent" => Self::PeerSilent,
            "job-late" => Self::JobLate,
            "step-silent" => Self::StepSilent,
            _ => return None,
        })
    }
}

/// Whose word it is that a session is stuck.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    /// Its machine's node's, or that of the node that ordered its
    /// carry.
    Node,
    /// The session's own, said in its presence and read from it by
    /// its machine's node.
    Session,
}
