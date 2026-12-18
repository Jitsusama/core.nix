//! What a socket and a link say of a carry: the starts it would
//! ask, its arrival asked after, its trees asked let go, a pass
//! ahead of it asked laid and the scratch it left asked taken.

mod counted;
mod landed;
mod lay_ahead;
pub use counted::{CountedPart, FromCounted};
pub use landed::SettleLanded;
pub use lay_ahead::{LaidAhead, LayAhead, LayAheadAsked};
mod settle;
pub use settle::{ScratchDid, Settle, SettleAsked, Settled, SettledScratch, SettledTree, TreeDid};
mod taking;
pub use taking::Taking;
mod unbegun;
pub use unbegun::Unbegun;
