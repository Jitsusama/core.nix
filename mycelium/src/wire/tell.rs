//! A steer as a socket is asked for it: the session it is for, what is
//! said to it, and what its asker says of the asking.

use serde::{Deserialize, Serialize};

/// What the person says to a session, put into its steer inbox on the
/// one machine running the session that goes by `address`, in the
/// harness's own shape: text, act, at, from and id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tell {
    /// The session's address.
    pub address: String,
    /// What is said, as the launcher writes it.
    #[serde(deserialize_with = "super::words::word")]
    pub steer: serde_json::Value,
    /// Whether the end of a link says it for the person, as the
    /// tell of a carry that end runs: the link's key proved the
    /// other end the machine that made this one, and that
    /// machine's node said it checked the person asked. Only a
    /// link's end is to say it, and a node believes it only of
    /// an asker that speaks for a link, reading it here and
    /// never in what `steer` holds: a node where no person
    /// works, whose sessions run as an account of their own,
    /// of a bare carry bound for the machine that made it. Left
    /// out when not, so a node built before it reads the steer as
    /// before, and one that says it as one that doesn't.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Which of the person's surfaces asks it, as its asker says
    /// it: one word, kept only where the node proves the asker as
    /// it proves a sprout's. Any text reads here: a word no surface
    /// is named by ([`super::Sprout::is_a_surface`]) the node drops,
    /// telling the steer as one that named none. Left out where it
    /// says none, so a node built before it reads the steer as
    /// before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<String>,
}

impl Tell {
    /// `steer` said to the session that goes by `address`, by an
    /// asker that says nothing of itself.
    #[must_use]
    pub fn to(address: impl Into<String>, steer: serde_json::Value) -> Self {
        Self {
            address: address.into(),
            steer,
            proven: false,
            surface: None,
        }
    }

    /// This steer, said by the end of a link for the person where
    /// `proven`.
    #[must_use]
    pub fn proven(self, proven: bool) -> Self {
        Self { proven, ..self }
    }
}
