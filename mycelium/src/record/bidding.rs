//! What a person bids of a post in their name on a change, as a node
//! keeps it.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a person bids of a post in their name on one change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bidding {
    /// What they bid of a post there.
    pub mode: Mode,
}

/// What a person bids of a post in their name on a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// It goes.
    Post,
    /// The review is done whole and held for one press of theirs.
    Show,
    /// Not this one.
    Decline,
}

impl<'de> Deserialize<'de> for Bidding {
    fn deserialize<D: Deserializer<'de>>(_said: D) -> Result<Self, D::Error> {
        todo!("read a bidding whole or not at all")
    }
}

impl Serialize for Bidding {
    fn serialize<S: Serializer>(&self, _to: S) -> Result<S::Ok, S::Error> {
        todo!("write a bidding as it was said")
    }
}

impl Bidding {
    /// The change and the person it is kept by.
    #[must_use]
    pub fn key(&self) -> (&str, &str) {
        todo!("key a bidding by its change and its person")
    }

    /// Whether this one takes the place of `held`.
    #[must_use]
    pub fn replaces(&self, _held: &Self) -> bool {
        todo!("let only a bidding bid later replace the one held")
    }
}
