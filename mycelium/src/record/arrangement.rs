//! A person's arrangement with an author on a host, as a node keeps
//! it: the author's requests for their review in one repository are
//! answered in their name.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A person's arrangement with one author for one repository of a
/// host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrangement {
    /// The paths it narrows the repository to.
    pub paths: Vec<String>,
    /// What the person bid of a post under it.
    pub mode: Mode,
    /// Whether it stands.
    pub state: State,
}

/// What a person bids of a post in their name under an arrangement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// It goes.
    Post,
    /// The review is done whole and held for one press of theirs.
    Show,
}

/// Whether an arrangement stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// It covers what it says.
    Stands,
    /// It covers nothing more.
    Ended,
}

/// What an arrangement is kept by.
pub type Key = (String, String, String, String);

impl<'de> Deserialize<'de> for Arrangement {
    fn deserialize<D: Deserializer<'de>>(_said: D) -> Result<Self, D::Error> {
        todo!("read an arrangement whole or not at all")
    }
}

impl Serialize for Arrangement {
    fn serialize<S: Serializer>(&self, _to: S) -> Result<S::Ok, S::Error> {
        todo!("write an arrangement as it was said")
    }
}

impl Arrangement {
    /// What it is kept by.
    #[must_use]
    pub fn key(&self) -> Key {
        todo!("key an arrangement by its person, host, author and repository")
    }

    /// Whether this one takes the place of `held`.
    #[must_use]
    pub fn replaces(&self, _held: &Self) -> bool {
        todo!("let only an arrangement made later replace the one held")
    }
}
