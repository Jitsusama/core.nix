//! A device the network knows that isn't on it now, as the record keeps
//! it beside the devices rather than among them: it has no address, link
//! or radio to draw, only what it is and when it was last on, so a game
//! console put away reads as away rather than gone.

use serde::{Deserialize, Serialize};

use super::Role;

/// A device off the network, kept only where net gives it a role beyond
/// joining, as a game console's, so a phone gone out of the house isn't
/// listed with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Offline {
    /// As a device's would be on the network: `mac:<mac>`.
    pub id: String,
    pub name: String,
    pub roles: Vec<Role>,
    /// The source that last saw it.
    pub source: String,
    pub vendor: Option<String>,
    pub model: Option<String>,
    pub macs: Vec<String>,
    /// When it was last on the network, as its source saw it.
    pub since: Option<u64>,
}
