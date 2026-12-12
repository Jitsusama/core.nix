//! What the kernel says of its zones' room and of its pages, as the
//! reviver reads them: whether a node gave up reclaiming, how far its
//! zones are short of their high watermarks, and the bytes in a page.
//! `src/revive.rs` says what is asked by them.

use std::ffi::{c_int, c_long};

unsafe extern "C" {
    fn sysconf(name: c_int) -> c_long;
}

/// `sysconf`'s name for the bytes in a page, on Linux.
const SC_PAGESIZE: c_int = 30;

/// The bytes in a page of memory on the running kernel, which is what
/// /proc/zoneinfo counts in: 4 KiB on most machines and 16 KiB on some,
/// and none where the kernel won't say.
pub fn page() -> Option<u64> {
    // SAFETY: sysconf only reads a constant of the running system.
    let bytes = unsafe { sysconf(SC_PAGESIZE) };
    u64::try_from(bytes).ok().filter(|bytes| *bytes > 0)
}

/// Whether any node in `zoneinfo`, the text of /proc/zoneinfo, has given
/// up reclaiming.
pub fn hopeless(zoneinfo: &str) -> bool {
    zoneinfo.lines().any(|line| {
        line.trim()
            .strip_prefix("node_unreclaimable:")
            .is_some_and(|flag| flag.trim() != "0")
    })
}

/// What one zone of /proc/zoneinfo says of its room.
#[derive(Default)]
struct Zone {
    free: Option<u64>,
    high: Option<u64>,
    managed: Option<u64>,
    /// Its free pages kept for contiguous allocations, which the kernel
    /// leaves out when it holds a zone's free pages to a watermark for
    /// kswapd.
    free_cma: Option<u64>,
    /// Whether its node gave up, where the zone says.
    gave_up: Option<bool>,
}

impl Zone {
    /// The pages this zone lacks of its high watermark: nought where it
    /// manages no page, as an empty Movable zone does with a high
    /// watermark of 32 all the same, nought where it says its node
    /// hasn't given up, and none where either figure is missing.
    fn short(&self) -> Option<u64> {
        if self.managed == Some(0) || self.gave_up == Some(false) {
            return Some(0);
        }
        let free = self.free?.saturating_sub(self.free_cma.unwrap_or(0));
        Some(self.high?.saturating_sub(free))
    }
}

/// The pages the zones in `zoneinfo` lack of their high watermarks, all
/// told, over the nodes that gave up: none where it names no zone, or
/// one whose free pages or high watermark can't be read, so that a text
/// this can't read is never taken for a node with room to spare.
pub fn short(zoneinfo: &str) -> Option<u64> {
    // A zone's own figures are a name, spaces and a number. The lines of
    // its per-processor lists, `high:` and `high_min:` among them, go on
    // after the name with what is no number, and are passed over.
    let figure =
        |line: &str, name: &str| -> Option<u64> { line.strip_prefix(name)?.trim().parse().ok() };
    let mut pages = 0u64;
    let mut zone: Option<Zone> = None;
    for line in zoneinfo.lines() {
        let line = line.trim();
        if line.starts_with("Node ") {
            if let Some(zone) = zone.replace(Zone::default()) {
                pages = pages.saturating_add(zone.short()?);
            }
        } else if let Some(zone) = &mut zone {
            if let Some(free) = figure(line, "pages free") {
                zone.free = Some(free);
            } else if let Some(high) = figure(line, "high") {
                zone.high = Some(high);
            } else if let Some(managed) = figure(line, "managed") {
                zone.managed = Some(managed);
            } else if let Some(free_cma) = figure(line, "nr_free_cma") {
                zone.free_cma = Some(free_cma);
            } else if let Some(flag) = line.strip_prefix("node_unreclaimable:") {
                zone.gave_up = Some(flag.trim() != "0");
            }
        }
    }
    Some(pages.saturating_add(zone?.short()?))
}
