//! What a socket and a link say of a carry: the starts it would
//! ask, its arrival asked after, its trees asked let go, a pass
//! ahead of it asked laid, the scratch it left asked taken, and a
//! pass of its session's scratch asked sent ahead of it.

mod landed;
mod lay_ahead;
pub use landed::SettleLanded;
pub use lay_ahead::{BoundAhead, LaidAhead, LayAhead, LayAheadAsked};
mod send_ahead;
pub use send_ahead::{SendAhead, SentAhead};
mod settle;
pub use settle::{ScratchDid, Settle, SettleAsked, Settled, SettledScratch, SettledTree, TreeDid};
mod taking;
pub use taking::Taking;
mod unbegun;
pub use unbegun::Unbegun;
