//! A session's fence to lower, as a socket is asked for it, and the
//! lowering a node keeps and answers.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::declared::Kind;

/// A session whose fence its node is asked to lower to none, for
/// [`super::Request::LowerFence`]: its id and why, and nothing else,
/// so an ask that says anything more is none. A node keeps the
/// strictest fence it saw each session in and raises it alone; this
/// returns a session seen in the agent fence by mistake to none, on
/// the word of an asker the node proves runs in no fence, which
/// vouches for what the session read and wrote while fenced.
///
/// The node takes it at its own socket alone, from the person's own
/// login or an agent it shows unfenced, of a session that stands
/// nowhere on its machine, and lowers only the agent fence, and
/// never one a hypha's own needs asked for. It keeps who
/// asked, when and why, and says so in its log. Asked again of a
/// session it lowered that was seen in no fence since, it answers
/// the lowering it kept and writes nothing; of a session it never
/// saw fenced it answers no lowering. A node from before it reads
/// no request in the line and refuses it whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LowerFence {
    /// The session, by its id: 1 to [`Self::SESSION_MOST`] bytes of
    /// letters, digits, `-` and `_`.
    pub session: String,
    /// Why its fence was a mistake, in one line: 1 to
    /// [`Self::WHY_MOST`] bytes, none of them a control character.
    pub why: String,
}

impl LowerFence {
    /// The longest id a session is named by, in bytes; a session's
    /// id is 36.
    pub const SESSION_MOST: usize = 128;

    /// The longest line that says why, in bytes: what a node keeps,
    /// logs and says again of an asker's own words is bounded so.
    pub const WHY_MOST: usize = 200;

    /// Whether the ask keeps its bounds, which a node asks before
    /// anything else and refuses whole where it doesn't: nothing of
    /// it is cut to fit.
    #[must_use]
    pub fn bounded(&self) -> bool {
        let an_id = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_');
        (1..=Self::SESSION_MOST).contains(&self.session.len())
            && self.session.chars().all(an_id)
            && (1..=Self::WHY_MOST).contains(&self.why.len())
            && !self.why.chars().any(char::is_control)
    }
}

/// What a node answers a [`LowerFence`]
/// ([`super::Response::FenceLowered`]): the session stands in no
/// fence there as it answers, by what the node saw and by the lines
/// it keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FenceLowered {
    /// The session, by its id.
    pub session: String,
    /// The newest lowering the node keeps of it; left out of a
    /// session it never saw in a fence and never lowered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lowered: Option<Lowering>,
}

/// One lowering of a session's fence, as the node that made it
/// keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lowering {
    /// The fence it was lowered from.
    pub was: Kind,
    /// When, by that node's clock.
    pub at: Timestamp,
    /// Who asked, as the node judged them.
    pub by: LoweredBy,
    /// The address of the session that asked, where an agent asked
    /// and the node knew one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
    /// The id of the session that asked, where an agent asked: the
    /// one that claimed its process, without which a node lowers
    /// nothing for an agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker_session: Option<String>,
    /// Why, as the asker said it.
    pub why: String,
}

/// Who asked a lowering, as the node that made it judged them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoweredBy {
    /// The person's own login.
    Person,
    /// An agent the node showed to run in no fence.
    Agent,
}
