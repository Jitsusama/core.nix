//! What a session's tender says of itself to its machine's node.

use serde::{Deserialize, Serialize};

/// What a tender says, for [`super::Request::Tends`]: the session a
/// pi host here holds that it tends. The hold it tends it from is
/// never said: the node reads it of the process at the connection's
/// other end, as the kernel names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tends {
    /// The session it tends, by the id its presence names it by.
    pub session: String,
}

impl Tends {
    /// The longest session a tender may name, in bytes; a session's
    /// id is 36.
    pub const SESSION_MOST: usize = 256;

    /// Whether `session` is one a tender may name: a plain word, of
    /// letters, digits, `.`, `_` and `-`, no longer than
    /// [`Self::SESSION_MOST`] bytes, so a refusal says it back whole.
    #[must_use]
    pub fn names_one(session: &str) -> bool {
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"._-".contains(&byte);
        !session.is_empty() && session.len() <= Self::SESSION_MOST && session.bytes().all(plain)
    }
}
