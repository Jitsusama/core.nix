//! A held session ended for good, as whoever may end it asks a node,
//! and as the node of the machine its starter is on asks for that
//! cell.

use serde::{Deserialize, Serialize};

/// End the session held as `held` for good, on the machine holding
/// it: here, or through the link reaching that machine. The
/// person's own login ends one, and so does the session that runs
/// in it, on the machine where it runs, or the cell the asked
/// node's book names its starter. No other session ends one,
/// whatever it leads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndAsked {
    /// Its held id, as `holds` lists it.
    pub held: String,
    /// What the ender may say of the tree it worked in: read, and
    /// nothing is judged or kept by it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<crate::hold::end::Tree>,
}

/// End the session held here as `held` for good, as the node of the
/// linked machine `from` asks for `cell`, whose start it is by that
/// node's book: only where this node's own book took it as relayed
/// from `from`, or as an arrival that left started by `cell`, heard
/// on `from`. Only this node's own process, or one judged the
/// person's, as a link's end is, asks it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndStartAsked {
    /// Its held id, as `holds` lists it.
    pub held: String,
    /// The machine whose node asks it.
    pub from: String,
    /// The cell whose start it is, as that node proved it asks.
    pub cell: String,
}
