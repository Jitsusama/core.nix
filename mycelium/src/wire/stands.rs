//! How a session stands on the machine asked, as its node says it of
//! an id, with the bounds of an ask for it and how it is said in a
//! terminal; the carry its node says failed beside that word; and
//! the ask a node takes to ask it of another machine.

use serde::{Deserialize, Serialize};

/// How a session stands on the machine asked, as its node can say
/// it of an id: exactly one of these. Whoever reads it purges what
/// was held in a session's name, so everything the node can't know
/// reads [`Stands::Unknown`], which keeps a claim, and
/// [`Stands::Ended`] is said only of a session the node's record of
/// every end tells as it is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "lowercase")]
pub enum Stands {
    /// Its process runs here.
    Runs,
    /// It is parked here where its holder can wake it, or is coming
    /// back through a turn.
    Parked,
    /// It left for the machine `to`, which said it started it: how it
    /// stands is that machine's to say from then on.
    Carried {
        /// The machine that started it.
        to: String,
    },
    /// It ended here for good, as this node has seen `since` then.
    Ended {
        /// When this node first saw it ended.
        since: String,
        /// The rules the node that noted that end judged it by,
        /// each by its word, as its record keeps them: `seat` and
        /// `spoke` where sessions run as another account than the
        /// node; where they run as its own, `own`, `seen` and
        /// `leaving` of a session the node watched leave, `own`
        /// then `seen` of one it didn't or as a node older than
        /// `leaving` noted it, and `own` alone as a node older
        /// than `seen` noted it. None of an end a node older than
        /// they are noted. Whoever
        /// purges on an end takes one that lacks a word it needs
        /// as no end.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        by: Vec<String>,
        /// How the hold it ended in ended, in the word that node's
        /// record of the end says: `asked`, `exited`, `killed` or
        /// `unstarted`. None where the record says none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        how: Option<String>,
        /// The code its program exited with, of one that `exited`,
        /// as that node's record of the end says it. None of any
        /// other end, and of one a node from before this noted or
        /// answers of.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<i32>,
        /// Who asked that end, of one `asked` whose asker the node
        /// kept: a cell's address, `person` or `itself`. It is that
        /// node's word, and no node judges anything by it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        asked_by: Option<String>,
    },
    /// Nothing this node knows says which: no session of its own by
    /// that id, one that left with no word that it started elsewhere,
    /// one that ended before the node's record began or is yet to
    /// settle, or a node that can't read all it needs just now.
    Unknown,
}

impl Stands {
    /// The most ids one ask names.
    pub const MOST: usize = 256;

    /// The longest id an ask over a link may name, in bytes; a
    /// session's id is 36.
    pub const ID_MOST: usize = 128;

    /// Whether an ask that names `sessions` names no more than those
    /// bounds: what an end of a link holds the other end's ask to
    /// before its node is handed it, since the other end chooses
    /// what it names and a node says what it is handed.
    #[must_use]
    pub fn named_within(sessions: &[String]) -> bool {
        sessions.len() <= Self::MOST && sessions.iter().all(|id| id.len() <= Self::ID_MOST)
    }
}

/// How one session stands, as a node's answer says it of each id
/// asked: the word whoever purges reads, written as it is without
/// this, and beside it the carry the node kept as failed, where it
/// says one. A node or a command from before the carry reads the
/// word alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandsSaid {
    /// How it stands.
    #[serde(flatten)]
    pub stands: Stands,
    /// The session's newest carry from the machine asked, where its
    /// node kept that carry as failed: said beside a session that
    /// runs there, is parked there or isn't known, so whoever asked
    /// the carry reads that it failed by the session's id. It rides
    /// an answer others purge by, so one out of shape or past its
    /// bound ([`FailedCarry::WORD_MOST`]) reads as none said, whole,
    /// and fails no answer.
    #[serde(
        default,
        deserialize_with = "carry_said",
        skip_serializing_if = "Option::is_none"
    )]
    pub carry: Option<FailedCarry>,
}

/// The carry `said` beside how a session stands, whatever was said
/// there, taken by the one reader of a heard word
/// ([`crate::heard::word`]): none where it is shaped as no carry.
fn carry_said<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<FailedCarry>, D::Error> {
    crate::heard::word(said).map(|word| FailedCarry::read(&word))
}

impl From<Stands> for StandsSaid {
    fn from(stands: Stands) -> Self {
        Self {
            stands,
            carry: None,
        }
    }
}

impl AsRef<Stands> for StandsSaid {
    fn as_ref(&self) -> &Stands {
        &self.stands
    }
}

impl AsRef<Self> for Stands {
    fn as_ref(&self) -> &Self {
        self
    }
}

/// A carry of a session that its machine's node kept as failed, in
/// the words the record of carries says it: the machine it was
/// going to, the step it failed at and when it was ordered. Each is
/// text, not empty and [`Self::WORD_MOST`] bytes at most. The step
/// is kept as said, so a step a later node names reads, and the
/// time is for whoever uses it to parse: it tells which carry, and
/// no node holds it against a clock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FailedCarry {
    to: String,
    failed: String,
    at: String,
}

impl FailedCarry {
    /// The longest word of one, in bytes.
    pub const WORD_MOST: usize = 128;

    /// A carry to `to`, ordered at `at`, that failed at the step
    /// `failed`: none where a word is empty or past
    /// [`Self::WORD_MOST`].
    #[must_use]
    pub fn said(to: &str, failed: &str, at: &str) -> Option<Self> {
        let word = |word: &str| !word.is_empty() && word.len() <= Self::WORD_MOST;
        (word(to) && word(failed) && word(at)).then(|| Self {
            to: to.to_owned(),
            failed: failed.to_owned(),
            at: at.to_owned(),
        })
    }

    /// The carry `said` says, where it is shaped as one.
    fn read(said: &serde_json::Value) -> Option<Self> {
        let word = |name: &str| said.get(name).and_then(serde_json::Value::as_str);
        Self::said(word("to")?, word("failed")?, word("at")?)
    }

    /// The machine it was going to.
    #[must_use]
    pub fn to(&self) -> &str {
        &self.to
    }

    /// The step it failed at.
    #[must_use]
    pub fn failed(&self) -> &str {
        &self.failed
    }

    /// Its words: its machine, its step and when it was ordered.
    #[must_use]
    pub fn words(&self) -> [&str; 3] {
        [&self.to, &self.failed, &self.at]
    }
}

/// An ask of a node how sessions stand on a machine it names: the
/// node asks that machine over the link reaching it now, dialling
/// none, one ask of a machine at a time, and passes on what came
/// back of the sessions named alone, or says why not in words that
/// open with the machine's name. What it passes on is the word of
/// the machine a link here reaches under that name, which chose
/// each word of it, and nothing proves it. A node goes by it in one
/// thing alone: where that machine says a session's carry failed,
/// it lets go the turn it held for that carry, so the carry can be
/// asked of that machine again. Named its own machine, the node
/// answers as of its own sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandsOn {
    /// The machine asked, by its name.
    pub machine: String,
    /// Each session's id, within the bounds an ask over a link is
    /// held to ([`Stands::named_within`]).
    pub sessions: Vec<String>,
}

/// How it is said in a terminal, after its session's id; what the
/// node named is escaped, so nothing it holds steers a terminal.
impl std::fmt::Display for Stands {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Runs => f.write_str("runs here"),
            Self::Parked => f.write_str("is parked here, to be woken"),
            Self::Carried { to } => {
                write!(f, "was carried to {}, which started it", to.escape_debug())
            }
            Self::Ended { since, by, .. } => {
                write!(
                    f,
                    "ended here for good, as this node has seen since {}",
                    since.escape_debug()
                )?;
                if by.is_empty() {
                    return f.write_str(", noted by a node that says no rule it judged by");
                }
                let rules: Vec<String> = by
                    .iter()
                    .map(|rule| rule.escape_debug().to_string())
                    .collect();
                write!(f, ", judged by {}", rules.join(", "))
            }
            Self::Unknown => {
                f.write_str("isn't known to have ended: nothing here says how it stands")
            }
        }
    }
}

/// How it is said in a terminal, after its session's id: the word,
/// and after it the carry said beside a session that runs, is
/// parked or isn't known, its machine and step escaped.
impl std::fmt::Display for StandsSaid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.stands)?;
        let Some(carry) = &self.carry else {
            return Ok(());
        };
        let joined = match self.stands {
            Stands::Runs | Stands::Parked => ";",
            Stands::Unknown => ", but",
            Stands::Carried { .. } | Stands::Ended { .. } => return Ok(()),
        };
        write!(
            f,
            "{joined} its newest carry from here, to {}, failed at its {} step",
            carry.to.escape_debug(),
            carry.failed.escape_debug()
        )
    }
}
