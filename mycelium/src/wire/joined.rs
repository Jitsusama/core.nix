//! What a join says of itself to its machine's node.

use serde::{Deserialize, Serialize};

use crate::record::Window;

/// What a join says of itself, for [`super::Request::Joined`]: the
/// session it joins, held on `on` as `held` or hosted there by `host`
/// as `conversation`, and the window here it runs in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Joined {
    /// The machine the joined session runs on.
    pub on: String,
    /// Its held id there, for a held session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    /// The key of the pi host there, for a hosted conversation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// The conversation's id, with `host`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation: Option<String>,
    /// The window here the join runs in.
    pub window: Window,
}
