//! Seven of the numbers protocol/coming-next/ending-an-idle-cell.md
//! says by hand of what a node holds, for a test outside the crate to
//! hold that page to. They live in modules apart, some of them
//! private to the crate, so one name gathers them. Two are
//! milliseconds, how long a message is kept and how long a tie of
//! talk lives; the other four spans are durations. The ten minutes
//! count from a store's opening, for another account's lease the
//! node keeps no copy of.

pub use crate::node::LEAVING_EVERY as LOOKS_FOR_IDLE_EVERY;
pub use crate::node::idle::IDLE_AFTER;
pub use crate::node::tie::LIVES_FOR as TIE_LIVES_FOR;
pub use crate::state::KEPT_MESSAGES as MESSAGES_IN_MEMORY;
pub use crate::store::folders::NOT_KNOWN_FOR as LEASE_READS_AS_WORK_FOR;
pub use crate::store::tidy::{EVERY as TIDIED_EVERY, KEPT as MESSAGE_KEPT_FOR};
