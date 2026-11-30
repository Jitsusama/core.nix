//! The drive io.cost paces, over a window, for cadence's hour to tell a
//! slow drive from work held back while the drive had room. Never trouble
//! here: neither is a wait of Joel's.

use serde::{Deserialize, Serialize};

use crate::window::{Snapshot, float};

/// The drive io.cost paces, over a window: the reads it completed and the
/// milliseconds it spent reading, so a minute's mean read is the one sum
/// over the other; the share of its time io.cost's model reckons used;
/// and the rate io.cost let it run at by the window's end, in percent,
/// under 100 while it sees the drive missing its latency goal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Drive {
    pub reads: u64,
    pub read_ms: u64,
    pub used: f64,
    pub vrate: f64,
}

/// The paced drive between two snapshots `seconds` apart, or none where
/// either didn't read it or io.cost moved to another drive between them.
pub fn drive(then: &Snapshot, now: &Snapshot, seconds: f64) -> Option<Drive> {
    let (was, is) = (then.paced.as_ref()?, now.paced.as_ref()?);
    let (read_was, read_is) = (then.reads?, now.reads?);
    if was.device != is.device {
        return None;
    }
    Some(Drive {
        reads: read_is.reads.saturating_sub(read_was.reads),
        read_ms: read_is.read_ms.saturating_sub(read_was.read_ms),
        used: float(is.usage_us.saturating_sub(was.usage_us)) / (seconds * 1e6),
        vrate: is.vrate,
    })
}
