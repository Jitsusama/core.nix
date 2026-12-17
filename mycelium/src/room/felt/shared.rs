//! Whether the memory this machine's sessions share is spent.
//!
//! A session a node holds runs in a scope of the slice its account's
//! service manager keeps for agents ([`crate::hold::start::Scope`]),
//! and the kernel can hold that slice, the manager and each group
//! above it to a ceiling of memory. Sessions that fill one stall
//! there together with most of the machine's memory free, which the
//! machine's own count of free memory never says, and a session
//! begun beside them begins under the same ceiling. So such a group
//! is judged as the machine is: spent where under a fifth of its
//! ceiling is left and all its work at once stalled a tenth of the
//! last ten seconds or more ([`OVER_MEMORY_PRESSURE`]).
//!
//! What a group uses is counted whole, the files it has read with
//! the rest: the kernel gives those up before it stalls anything, so
//! a group kept at its ceiling by them alone is at it with its work
//! moving, and is not spent. A lane stalled at a cap of its own
//! stalls below these groups and fills none of them. Where the node
//! runs under no account's service manager its sessions are started
//! beside it, below no group read here.

use std::fs;
use std::path::{Component, Path, PathBuf};

use super::super::stalled_all_over;
use crate::balance::OVER_MEMORY_PRESSURE;
use crate::hold::uses::mounted;

/// The slice a hold's scope is started in
/// ([`crate::hold::start::Scope`]), below its account's service
/// manager.
const SLICE: &str = "agents.slice";

/// Whether a group every session of this machine's node runs below
/// is at its ceiling of memory with all its work stalling, as the
/// kernel says under `procs`: the node's own group from
/// `self/cgroup`, where groups are mounted from `self/mounts`, and
/// each group's own count there. A kernel that says neither, or
/// counts no such group, says none is.
pub(super) fn spent(procs: &Path) -> bool {
    // A kernel that names the node no group of its own keeps none
    // to read here, as a Mac's: no group is spent.
    let own = fs::read_to_string(procs.join("self").join("cgroup")).ok();
    let Some((root, own)) = mounted(procs).zip(own) else {
        return false;
    };
    shared(&own).iter().any(|group| crowded(&root.join(group)))
}

/// The groups every session a node holds runs below, as paths below
/// where groups are mounted, read of what the node's own `cgroup`
/// file says: the group of the account's service manager the node
/// runs under, each group above it, and the agents' slice of that
/// manager. None where the node runs under no such manager, or its
/// group's path climbs, as the kernel writes one this node isn't
/// shown.
fn shared(own: &str) -> Vec<PathBuf> {
    let group = own.lines().find_map(|line| line.strip_prefix("0::/"));
    let group = Path::new(group.unwrap_or_default());
    let of_a_manager = |group: &&Path| {
        let name = group.file_name().and_then(std::ffi::OsStr::to_str);
        name.is_some_and(|name| name.starts_with("user@") && name.ends_with(".service"))
    };
    let below = (group.components()).all(|part| matches!(part, Component::Normal(_)));
    let Some(manager) = group.ancestors().find(of_a_manager).filter(|_| below) else {
        return Vec::new();
    };
    let above = manager.ancestors().map(Path::to_owned);
    let mut groups: Vec<PathBuf> = above.filter(|group| group.file_name().is_some()).collect();
    groups.push(manager.join(SLICE));
    groups
}

/// Whether the group at `group` has under a fifth of its ceiling of
/// memory left, the lesser of its `memory.high` and `memory.max`,
/// and all its work at once stalled on memory a tenth of the last
/// ten seconds or more. One that says `max` of both has no ceiling
/// and is never at one.
fn crowded(group: &Path) -> bool {
    // A count a group has no file of is one its kernel keeps none
    // of, as the topmost group's ceiling: the group is at none.
    let read = |name: &str| fs::read_to_string(group.join(name)).ok();
    let bytes = |name: &str| read(name)?.trim().parse::<u64>().ok();
    let ceiling = bytes("memory.high").into_iter().chain(bytes("memory.max"));
    let Some((ceiling, used)) = ceiling.min().zip(bytes("memory.current")) else {
        return false;
    };
    let stalled = read("memory.pressure")
        .and_then(|pressure| stalled_all_over(&pressure, "avg10="))
        .is_some_and(|share| share >= OVER_MEMORY_PRESSURE);
    stalled && ceiling.saturating_sub(used).saturating_mul(5) < ceiling
}
