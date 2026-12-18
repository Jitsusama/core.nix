//! What the node sends one session under its own name: a question,
//! which starts that session's turn, or a finding, which starts none
//! and is read with its next.

use super::{Shared, peer};
use crate::record::Intent;
use crate::store::Store;
use crate::wire::Draft;

impl<S: Store> Shared<S> {
    /// Sends `asked` to the session at `address` as a question from
    /// this node, which starts its turn where a finding starts none. An
    /// answer to it goes to this node's name, which reads none.
    pub(super) fn tell_asked(&self, address: &str, asked: String) -> Result<(), String> {
        let draft = Draft {
            from: self.speaker(),
            groups: vec![peer(address)?],
            intent: Some(Intent::Question),
            text: asked,
            re: None,
            realm: None,
            proposes: false,
        };
        self.say(&draft).map(drop)
    }

    /// Sends `told` to the session at `address` as a finding from this
    /// node.
    pub(super) fn tell_found(&self, address: &str, told: String) -> Result<(), String> {
        let draft = Draft {
            from: self.speaker(),
            groups: vec![peer(address)?],
            intent: Some(Intent::Finding),
            text: told,
            re: None,
            realm: None,
            proposes: false,
        };
        self.say(&draft).map(drop)
    }
}
