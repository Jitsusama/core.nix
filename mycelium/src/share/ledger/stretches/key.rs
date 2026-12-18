//! A key of a map in stretches, held once for every map that holds it.

use std::borrow::Borrow;
use std::sync::Arc;

/// A key as a map in stretches holds it: its words, one in memory for
/// each stretch that was given this key and not the words anew, of a
/// ledger's maps and of every copy of them. It sorts and compares as
/// its words do.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key(Arc<String>);

impl Key {
    /// The key's words.
    pub(super) fn name(&self) -> &String {
        &self.0
    }

    /// The key's words, as their holder's own.
    pub(super) fn into_name(self) -> String {
        Arc::unwrap_or_clone(self.0)
    }
}

impl From<String> for Key {
    fn from(name: String) -> Self {
        Self(Arc::new(name))
    }
}

impl Borrow<str> for Key {
    fn borrow(&self) -> &str {
        self.0.as_str()
    }
}

impl AsRef<str> for Key {
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}
