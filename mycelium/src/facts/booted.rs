//! When a machine booted and what its network has carried since, as
//! its kernel says them: read each time the machine is measured, from
//! four files of its `/proc`. And the id its system mints at each
//! boot, which names the boot as a second on a clock can't.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// When a machine booted, and the bytes it has received and sent
/// since over the interfaces its default routes leave by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Booted {
    /// The second it booted, as its kernel says it. The kernel counts
    /// it back from its clock, so a clock set moves it by as much: it
    /// is no name for a boot.
    pub at: String,
    /// The bytes received since, over each interface a default route
    /// of its leaves by, summed; none where no such interface's count
    /// is read, as on a machine with no route out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received: Option<u64>,
    /// The bytes sent since over the same interfaces; none where
    /// `received` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<u64>,
}

impl Booted {
    /// What the kernel whose folder is `procs` says, or none where it
    /// says no boot time, as a Mac does, which has no such folder.
    pub(super) fn read(procs: &Path) -> Option<Self> {
        // A file not there holds nothing: a Mac has no such folder,
        // and a count that is not read is left out, never said as 0.
        let said = |name: &str| std::fs::read_to_string(procs.join(name)).ok();
        let at = at(&said("stat")?)?;
        let routes = said("net/route").unwrap_or_default();
        let routes_v6 = said("net/ipv6_route").unwrap_or_default();
        let mut ways = ways_out(&routes);
        ways.extend(ways_out_v6(&routes_v6));
        let carried = said("net/dev").and_then(|counts| carried(&counts, &ways));
        Some(Self {
            at,
            received: carried.map(|(received, _)| received),
            sent: carried.map(|(_, sent)| sent),
        })
    }
}

/// This boot's id, where the system mints one at each boot: the id the
/// harness writes in a session's owner, so the two agree on which parks
/// this boot made. None where the system names no boot, or hasn't said.
#[must_use]
pub fn boot_id() -> Option<String> {
    said_boot(&super::here::boot()?)
}

/// A boot's id as the system said it, its line's end let go; none where
/// nothing is left.
pub(super) fn said_boot(said: &str) -> Option<String> {
    let id = said.trim();
    (!id.is_empty()).then(|| id.to_owned())
}

/// What another node said of a machine's boot, or none where the word
/// is in no shape known here: so a newer node's word costs its record
/// only this, never the whole machine. A word that can't be read at
/// all is none said too, where [`crate::heard::word`] reads it
/// apart.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Booted>, D::Error> {
    let said = crate::heard::misread::word("booted", said)?;
    Ok(crate::heard::misread::mapped("booted", said))
}

/// The second a kernel booted, from the `btime` line of its `stat`.
fn at(stat: &str) -> Option<String> {
    let seconds = stat
        .lines()
        .find_map(|line| line.strip_prefix("btime "))?
        .trim()
        .parse::<i64>()
        .ok()?;
    Some(jiff::Timestamp::from_second(seconds).ok()?.to_string())
}

/// Whether a route's flags, in hexadecimal, say it is up.
fn up(flags: &str) -> bool {
    u32::from_str_radix(flags, 16).is_ok_and(|flags| flags & 1 == 1)
}

/// The interfaces a kernel's IPv4 default routes leave by, from its
/// `net/route`, whose first line names its columns.
fn ways_out(routes: &str) -> Vec<&str> {
    routes.lines().skip(1).filter_map(way_out).collect()
}

/// The interface one line of a kernel's `net/route` leaves by, where
/// it is a default route: one to every address, under no mask, that
/// is up.
fn way_out(route: &str) -> Option<&str> {
    let mut fields = route.split_whitespace();
    let by = fields.next()?;
    let to = fields.next()?;
    let flags = fields.nth(1)?;
    let mask = fields.nth(3)?;
    (to == "00000000" && mask == "00000000" && up(flags)).then_some(by)
}

/// The interfaces a kernel's IPv6 default routes leave by, from its
/// `net/ipv6_route`.
fn ways_out_v6(routes: &str) -> Vec<&str> {
    routes.lines().filter_map(way_out_v6).collect()
}

/// The interface one line of a kernel's `net/ipv6_route` leaves by,
/// where it is a default route: one of no prefix that is up, but for
/// the loopback's, which is the kernel's own way of refusing.
fn way_out_v6(route: &str) -> Option<&str> {
    let mut fields = route.split_whitespace();
    let prefix = fields.nth(1)?;
    let flags = fields.nth(6)?;
    let by = fields.next()?;
    (prefix == "00" && by != "lo" && up(flags)).then_some(by)
}

/// The bytes received and sent over `ways`, each interface once, as a
/// kernel's `net/dev` counts them; none where it counts none of them.
fn carried(counts: &str, ways: &[&str]) -> Option<(u64, u64)> {
    let of = |line: &str| {
        let (name, counts) = line.split_once(':')?;
        if !ways.contains(&name.trim()) {
            return None;
        }
        let mut counts = counts.split_whitespace();
        let received = counts.next()?.parse::<u64>().ok()?;
        let sent = counts.nth(7)?.parse::<u64>().ok()?;
        Some((received, sent))
    };
    let summed = |sum: (u64, u64), each: (u64, u64)| {
        (sum.0.saturating_add(each.0), sum.1.saturating_add(each.1))
    };
    counts.lines().filter_map(of).reduce(summed)
}
