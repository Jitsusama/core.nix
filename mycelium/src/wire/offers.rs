//! What a node's providers' programs offer, and why any couldn't
//! say.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::offer::Offer;
use crate::placement::Need;

/// What a node's providers' programs offer, and why any couldn't say.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offers {
    /// Every shape offered, by each program in the order it was given.
    pub offers: Vec<Offer>,
    /// Why a program couldn't say what it offers, by the program, so
    /// none of them is taken as offering nothing.
    pub unanswered: BTreeMap<String, String>,
    /// The needs without a value a sprout may name that this node places
    /// by, such as [`Need::Cloud`], so a client offers work needing one
    /// only where it is placed by it. A node from before says none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Need>,
}
