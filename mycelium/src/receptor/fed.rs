//! What a node says it counted of the cells a receptor reads for,
//! beside `wanted`: how many cells sense its source ([`SENSED_BY`]),
//! and how often a moved unit of it was passed to one ([`FED`]). Each
//! is the node's word alone, so a receptor's file saying either is
//! malformed, as one saying `wanted` is.

use serde::{Deserialize, Serialize};

/// The word a served record says how many cells of the node's
/// machine hold a taken sense of its source by.
pub const SENSED_BY: &str = "sensed_by";

/// The word a served record says how often its node fed cells by.
pub const FED: &str = "fed";

/// How many times a node passed a moved unit of a receptor's source to
/// a cell: each cell counted once a minute at most, as its tie counts
/// a feeding, so a source that moves each second weighs no more.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fed {
    /// In the last hour.
    pub hour: u32,
    /// In the last day, as a tie's `today` is.
    pub today: u32,
}

/// What a node said it counted of the cells a receptor reads for, as
/// the receptor's cell in the networks holds it: apart from the cell's
/// other fields, so a cell that is no receptor's holds no room for it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Counted {
    /// How many cells sense its source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensed_by: Option<u64>,
    /// How often it fed them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fed: Option<Fed>,
}
