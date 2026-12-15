//! A mark asked laid or lifted on a machine, as a socket and a link
//! carry it.

use serde::{Deserialize, Serialize};

/// A mark asked laid or lifted ([`super::Request::Stays`]): whose it
/// is, which of the two, and who asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stay {
    /// The machine whose mark it is.
    pub machine: String,
    /// Whether the mark is lifted, where it is laid otherwise.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lift: bool,
    /// The machine that asked, as the end of its link with this
    /// one says; absent where a client asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}
