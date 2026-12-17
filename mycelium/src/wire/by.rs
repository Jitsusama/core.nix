//! Who asks something of a node, as the node that judged its asker
//! says it.

use serde::{Deserialize, Serialize};

use crate::declared::Kind;

/// Who asks a run: the person, or an agent and the fence it runs in.
/// Ordered from loosest to strictest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum By {
    /// The person's own login.
    Person,
    /// An agent, in this fence.
    Agent(Kind),
}

impl std::fmt::Display for By {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            By::Person => f.write_str("the person"),
            By::Agent(kind) => write!(f, "a {kind} agent"),
        }
    }
}
