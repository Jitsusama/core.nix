//! The ask for what may be sensed on a machine, as a socket carries
//! it.

use serde::{Deserialize, Serialize};

/// What may be sensed on this machine by whoever asks
/// ([`super::Request::Senseable`]): each source the node reads of
/// itself or its table says, the shapes a unit of it takes, and each
/// field and what it holds. With them come the units of the table
/// open to the asker: those open to every session, where no session
/// is named or the asker isn't proved to be it; those open to the
/// named session's fence, where it is; and every one, to the
/// person's own login.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Senseable {
    /// The address of the session that asks, where one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}
