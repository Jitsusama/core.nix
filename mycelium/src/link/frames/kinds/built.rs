//! The frames a link's cases build by name, which `../kinds.rs`
//! keeps apart from itself for its length: a presence that says its
//! body alone, and a steer.

use serde_json::Value;

use super::{Frame, says_its_body_alone};

impl Frame {
    /// A presence that says its body alone: `session`'s `body`, with
    /// no lease, no hold, no starter, no hold stood in before and no
    /// return beside it, as [`says_its_body_alone`] weighs one, and
    /// no word of its node's that it is stuck, which that lets by.
    pub(crate) fn presence(session: impl Into<String>, body: Value) -> Self {
        let alone = Self::Presence {
            session: session.into(),
            body,
            leases: None,
            held: None,
            stuck: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
            started_on: crate::wire::StartedOnSaid::default(),
        };
        assert!(
            says_its_body_alone(&alone),
            "a presence built to say its body alone: {alone:?}"
        );
        alone
    }

    /// A steer numbered `ask` for `address` saying `steer`, whose
    /// asker's node `checked` who asked or didn't: what the cases
    /// of a link say a steer by.
    pub(crate) fn steer(ask: u64, address: &str, steer: Value, checked: bool) -> Self {
        Self::Steer {
            ask,
            address: address.to_owned(),
            steer,
            checked,
            surface: None,
            on: None,
        }
    }
}
