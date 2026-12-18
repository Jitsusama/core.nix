//! What a machine's firewall counted of a control group's traffic.
//!
//! The kernel counts a scope's processor time, memory and disk for
//! whoever reads its files, and nothing of its network. A machine
//! may have its firewall count, by the control group of the socket
//! each packet belongs to, what every group sent and received, and
//! write those counts each half minute to one file any account
//! reads (core.nix's slice tally): each standing group by its path
//! below where control groups are mounted, with the second its
//! counts began and four counts of bytes, received and sent on a
//! link that leaves the machine and, apart, on one that never does,
//! as loopback is, where a session's model calls go to the
//! machine's relay.
//!
//! The node reads that file as it reads a scope's own, when a list
//! is answered, and keeps no count of its own: what it says is the
//! file's, of the one group asked. Where it finds no count to say
//! it says why in one word ([`UNCOUNTED`], [`UNREAD`], [`STALE`],
//! [`UNSEEN`]) and no count, since none is not nought.
//!
//! The counts run from the group's first packet the firewall
//! counted, which is `since`: the scope's own beginning, to the
//! second, where the firewall's table stood before it, and later
//! where the table was made afresh under it, as a firewall reload
//! makes it. Not counted: a packet with no socket on the machine, as
//! one forwarded for a container is.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Where a machine's firewall's counts are written, below the root
/// its kernel's folder of processes stands in.
const WRITTEN_AT: &str = "run/slice-tally/counters.json";

/// The most bytes read of that file: past what a machine of ten
/// thousand standing groups writes.
const WRITTEN_MOST: u64 = 4 << 20;

/// How many seconds after it was written a file's counts are still
/// said: four of its writer's half minutes. Older, its writer has
/// stopped, and what it holds is no reading of now.
const STALE_AFTER: i64 = 120;

/// Why no traffic is said, where the machine writes no such file:
/// it keeps no count, as a Mac and a machine without the tally.
pub const UNCOUNTED: &str = "uncounted";

/// Why none is said, where the file is there and in no shape known
/// here, or holds this group's counts in none.
pub const UNREAD: &str = "unread";

/// Why none is said, where the file was written over
/// [`STALE_AFTER`] seconds before the reading.
pub const STALE: &str = "stale";

/// Why none is said, where the file holds no count of the group:
/// nothing of it has been counted yet, or not when the file was
/// last written.
pub const UNSEEN: &str = "unseen";

/// What a machine's firewall counted of one control group's
/// traffic, in bytes of IP packets. Every count is a whole number: a
/// kind the group has sent or received none of is nought.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Traffic {
    /// Since when the four counts run, as an RFC 3339 time to the
    /// second: the group's first packet the firewall counted.
    pub since: String,
    /// The bytes it received on links that leave the machine.
    pub received: u64,
    /// The bytes it sent on links that leave the machine.
    pub sent: u64,
    /// The bytes it received on links that never leave the machine.
    pub received_here: u64,
    /// The bytes it sent on links that never leave the machine.
    pub sent_here: u64,
}

/// One group's counts as the file holds them, `since` a second of
/// the Unix clock.
#[derive(Deserialize)]
struct Counted {
    since: i64,
    received: u64,
    sent: u64,
    received_here: u64,
    sent_here: u64,
}

/// The file as its writer lays it: the second it was written, and
/// each standing group's counts by its path, an object taken as the
/// word it was written as ([`crate::heard::word`]). A group's counts
/// are read only when asked for, so one group in a shape not known
/// costs no other its counts.
#[derive(Deserialize)]
struct Written {
    at: i64,
    #[serde(deserialize_with = "crate::heard::word")]
    groups: serde_json::Value,
}

/// One reading of a machine's firewall's counts: every group's, or
/// why none can be said of any.
pub(crate) struct Tally(Result<Written, &'static str>);

impl Tally {
    /// What the machine whose kernel's folder of processes is
    /// `procs` wrote of its firewall's counts, read at `now`.
    pub(crate) fn read(procs: &Path, now: jiff::Timestamp) -> Self {
        Self(written(procs, now))
    }

    /// What it holds of `group`, a path below where control groups
    /// are mounted, or the word that says why nothing.
    pub(crate) fn of(&self, group: &Path) -> Result<Traffic, &'static str> {
        let written = self.0.as_ref().map_err(|why| *why)?;
        let counted = group.to_str().and_then(|group| written.groups.get(group));
        let counted = Counted::deserialize(counted.ok_or(UNSEEN)?).map_err(|_| UNREAD)?;
        let since = jiff::Timestamp::from_second(counted.since).map_err(|_| UNREAD)?;
        Ok(Traffic {
            since: since.to_string(),
            received: counted.received,
            sent: counted.sent,
            received_here: counted.received_here,
            sent_here: counted.sent_here,
        })
    }
}

/// The file below the root `procs` stands in, where it holds counts
/// written no more than [`STALE_AFTER`] seconds before `now`.
fn written(procs: &Path, now: jiff::Timestamp) -> Result<Written, &'static str> {
    let path = procs.parent().ok_or(UNCOUNTED)?.join(WRITTEN_AT);
    let Some(said) = super::said(&path, WRITTEN_MOST) else {
        // Nothing there is a machine that keeps no count; anything
        // else there that isn't the file is one this can't read.
        let nothing = path.symlink_metadata().is_err();
        return Err(if nothing { UNCOUNTED } else { UNREAD });
    };
    let written: Written = serde_json::from_str(&said).map_err(|_| UNREAD)?;
    if !written.groups.is_object() {
        return Err(UNREAD);
    }
    if now.as_second().saturating_sub(written.at) > STALE_AFTER {
        return Err(STALE);
    }
    Ok(written)
}
