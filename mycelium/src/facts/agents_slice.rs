//! What a machine's agents' slice takes, as its kernel counts it:
//! read each time the machine is measured, from two files of the
//! control group its account's service manager keeps for agents.
//!
//! Every session a node holds runs in a scope of that slice
//! ([`crate::hold::start::Scope`]), so its counts are what the
//! machine's sessions take together. Each is said as the kernel
//! says it, so a rate is made of two readings and when each was
//! made. A machine that keeps no such slice, as a Mac, says
//! nothing, never nought.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Sources;

/// The slice a hold's scope is started in
/// ([`crate::hold::start::Scope`]), below its account's service
/// manager.
const SLICE: &str = "agents.slice";

/// The agents' slice of the account's service manager a node runs
/// under, as a path below where groups are mounted, read of what the
/// node's own `cgroup` file says. None where [`manager`] says none.
pub(crate) fn below_manager(own: &str) -> Option<PathBuf> {
    manager(own).map(|manager| manager.join(SLICE))
}

/// The group of the account's service manager a node runs under, as
/// a path below where groups are mounted, read of what the node's
/// own `cgroup` file says. None where the node runs under no such
/// manager, or its group's path climbs, as the kernel writes one
/// this node isn't shown.
fn manager(own: &str) -> Option<&Path> {
    let group = own.lines().find_map(|line| line.strip_prefix("0::/"));
    let group = Path::new(group.unwrap_or_default());
    let of_a_manager = |group: &&Path| {
        let name = group.file_name().and_then(std::ffi::OsStr::to_str);
        name.is_some_and(|name| name.starts_with("user@") && name.ends_with(".service"))
    };
    let below = (group.components()).all(|part| matches!(part, Component::Normal(_)));
    group.ancestors().find(of_a_manager).filter(|_| below)
}

/// What the kernel counts of the agents' slice below the service
/// manager a machine's node runs under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentsSlice {
    /// When the counts were read, an RFC 3339 time.
    pub at: String,
    /// The processor time it has used since it began, in
    /// microseconds, its kernel's own time with its work's.
    pub cpu_usec: u64,
    /// The memory it uses now, in bytes, the files it has read
    /// among them.
    pub memory_bytes: u64,
}

impl AgentsSlice {
    /// What the kernel a machine is measured from says of its
    /// agents' slice, read at `at`: the slice below the manager its
    /// node's own group names ([`below_manager`]), under its root
    /// of control groups ([`Sources::cgroups`]). None where its
    /// node runs under no account's manager, where that manager
    /// keeps no such slice, and where the slice says either count
    /// as none: half of it would read as a slice that takes nothing
    /// of the other.
    pub(super) fn read(sources: &Sources, at: &str) -> Option<Self> {
        // A kernel that names the node no group of its own keeps no
        // slice to read, as a Mac's: the machine says none.
        let own = fs::read_to_string(sources.procs.join("self").join("cgroup")).ok()?;
        let slice = sources.cgroups.join(below_manager(&own)?);
        // A manager that has started no session yet keeps no slice,
        // so no file of it: a count not there is said as none, and
        // the record leaves the key out rather than say nought.
        let said = |name: &str| fs::read_to_string(slice.join(name)).ok();
        let cpu = said("cpu.stat")?;
        let used = cpu
            .lines()
            .find_map(|line| line.strip_prefix("usage_usec "))?;
        Some(Self {
            at: at.to_owned(),
            cpu_usec: used.trim().parse().ok()?,
            memory_bytes: said("memory.current")?.trim().parse().ok()?,
        })
    }
}

/// What another node said of a machine's agents' slice, or none
/// where the word is in no shape known here: so a newer node's word
/// costs its record only this, never the whole machine. A word that
/// can't be read at all is none said too, where
/// [`crate::heard::word`] reads it apart.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<AgentsSlice>, D::Error> {
    let said = crate::heard::misread::word("agents_slice", said)?;
    Ok(crate::heard::misread::mapped("agents_slice", said))
}
