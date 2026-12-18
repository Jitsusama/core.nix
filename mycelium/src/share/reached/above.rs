//! What a wait says of the READMEs above the hypha it waits for that
//! the machine holds another copy of than this end's.

use super::Reached;

/// The hypha above whose README `key` names: none.
pub(super) fn above_of(key: &str) -> Option<&str> {
    key.strip_prefix(key).filter(|above| !above.is_empty())
}

impl Reached {
    /// What a share says of the READMEs above that it found the
    /// machine holding another copy of: nothing.
    #[must_use]
    pub fn above_behind_said(&self) -> Option<String> {
        self.above_behind.first().map(|_| String::new())
    }
}
