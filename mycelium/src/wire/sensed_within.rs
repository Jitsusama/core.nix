//! What a cell asks to be told of what it senses: at once, or once a
//! record of its own has moved.

use serde::{Deserialize, Serialize};

/// As `Sensed`, held open: answered once a record of the cell's
/// own has moved after `after`, or with none once `within` seconds
/// pass; an asker that hangs up leaves the wait. An ask of its own
/// rather than a word more on `Sensed`, which a node that can't
/// wait would pass over and answer at once, as though it had
/// waited and nothing moved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SensedWithin {
    /// The cell's address.
    pub cell: String,
    /// The count the asker has read up to, or none for all.
    #[serde(default)]
    pub after: u64,
    /// How long to wait for a record to move, in seconds.
    pub within: u32,
}

/// What the cell at `cell` is told of what it senses: each of its
/// senses' records that moved after the count `after`. Answered
/// only to the session that is that cell, and to the person's own
/// login, which reads any cell's that senses here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SensedAsked {
    /// The cell's address.
    pub cell: String,
    /// The count the asker has read up to, or none for all.
    #[serde(default)]
    pub after: u64,
}
