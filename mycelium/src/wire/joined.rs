//! What a join says of itself to its machine's node.

use serde::{Deserialize, Serialize};

use crate::record::Window;

/// What a join says of itself, for [`super::Request::Joined`]: the
/// session it joins, held on `on` as `held` or hosted there by `host`
/// as `conversation`, and the window here it runs in; and, of a view
/// from another machine, where it is from and whose (`afar`).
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
    /// Where the view is from and whose, of a join that is a view from
    /// another machine, as that machine's link key asks one here. Left
    /// out of a join of this machine's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub afar: Option<Afar>,
}

/// What a join that is a view from another machine says of it. A
/// node reads it, and nothing of mycelium's says it yet: the command
/// a link key runs here is to, once every node reads it, and it is
/// then that command's word and no more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Afar {
    /// The machine the view is from.
    pub machine: String,
    /// Whether that machine said the view is the person's. Left out
    /// where it said nothing of whose, as a build from before it
    /// could say leaves it: such a view may be the person's or an
    /// agent's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub person: bool,
}
