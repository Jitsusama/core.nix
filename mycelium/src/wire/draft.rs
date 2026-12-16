//! A message as a client writes it, for the node to give its id and
//! time.

use serde::{Deserialize, Serialize};

use crate::group::Group;
use crate::record::Intent;

/// A message as a client writes it; the node gives it its id and time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    /// Who sends it: an address, or a person's name.
    pub from: String,
    /// The groups it goes to.
    pub groups: Vec<Group>,
    /// What it asks of those who hear it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<Intent>,
    /// What is said.
    pub text: String,
    /// The message it answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub re: Option<String>,
    /// The realm it is for, by a flow, if not this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    /// That it only proposes an answer to what `re` names, for the
    /// person behind those asked to confirm, so it answers no question
    /// itself, as the unanswered index reads it. A crossing doesn't carry
    /// it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proposes: bool,
}
