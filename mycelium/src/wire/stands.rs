//! How a session stands on the machine asked, as its node says it of
//! an id, with the bounds of an ask for it and how it is said in a
//! terminal; and the ask a node takes to ask it of another machine.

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

/// An ask of a node how sessions stand on a machine it names: the
/// node asks that machine over the link reaching it now, dialling
/// none, one ask of a machine at a time, and passes on what came
/// back of the sessions named alone, or says why not in words that
/// open with the machine's name. What it passes on is the word of
/// the machine a link here reaches under that name, which chose
/// each word of it, so nothing is judged by it. Named its own
/// machine, the node answers as of its own sessions.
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
