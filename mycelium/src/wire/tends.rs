//! What a session's tender says of itself to its machine's node.

use serde::{Deserialize, Serialize};

/// What a tender says: the session a pi host here holds that it tends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tends {
    /// The session it tends, by the id its presence names it by.
    pub session: String,
}

impl Tends {
    /// The longest session a tender may name, in bytes; a session's
    /// id is 36.
    pub const SESSION_MOST: usize = 256;

    /// Whether `session` is one a tender may name. Yet to be written:
    /// the cases that hold it to its words stand first and fail here.
    #[must_use]
    pub fn names_one(_session: &str) -> bool {
        todo!()
    }
}
