//! What a client from before asks to end a held session for the cell
//! that led its starter, which a node still reads and refuses.

use serde::{Deserialize, Serialize};

/// What a client from before this asks to end the session held here
/// as `held` for the cell that led its starter, once that starter
/// has ended. A node ends nothing for it and refuses in words. A
/// variant of its own that is still read, since read as
/// [`super::Request::EndStart`] with a field dropped it would end the hold
/// as the starter's own end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndOrphan {
    /// Its held id, as `holds` lists it.
    pub held: String,
    /// The machine whose node asks it.
    pub from: String,
    /// The ended starter, the cell that led it and asks in its
    /// place, the hypha the work returns to and what that cell
    /// says of its tree.
    pub orphaned: crate::hold::end::Orphaned,
}
