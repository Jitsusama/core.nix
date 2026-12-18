//! The share of the last minute in which a machine's disks held all
//! its work at once, as it is measured: which groups it is read
//! from, and what the node's log is told where one says none.

use std::path::Path;

use super::Sources;
use crate::declared::{self, Declared};
use crate::room;

/// The share of the last minute in which its disks held all its work at
/// once, read from the groups its ceiling names where it names any, since
/// machine-wide a task held back by a cap of its own counts, and from the
/// machine's otherwise. Where a group it names says no minute, the
/// machine's is read beside the rest, said on the node's log as one
/// saying none or one that isn't a path below the root of control groups,
/// so a misspelt group holds the machine to the stricter minute rather
/// than turning its disk ceiling off; where the machine says none either,
/// the line says the part holds nothing. One that wasn't a name, read as
/// naming none, was said as written where the ceiling was read, so it
/// isn't said again here, though where the part holds nothing that is
/// said. Each line names the file that declared the ceiling, and none is
/// said of a ceiling with no disk part, to which its groups don't matter.
pub(super) fn io_full_minute(declared: Option<&Declared>, sources: &Sources) -> Option<f64> {
    let groups = declared
        .and_then(|declared| declared.kept_lively.as_ref())
        .filter(|lively| lively.io_full.is_some())
        .map_or(&[][..], |lively| &lively.io_full_from[..]);
    if groups.is_empty() {
        return room::io_full_minute(&sources.procs);
    }
    let minutes = room::io_full_minutes_of(&sources.cgroups, groups);
    if minutes.iter().all(Option::is_some) {
        return minutes.into_iter().flatten().reduce(f64::max);
    }
    let (outside, unread): (Vec<&String>, Vec<&String>) = groups
        .iter()
        .zip(&minutes)
        .filter_map(|(group, minute)| minute.is_none().then_some(group))
        .filter(|group| !group.is_empty())
        .partition(|group| !room::is_below_the_root(Path::new(group)));
    let worst = minutes.into_iter().flatten().reduce(f64::max);
    let machine = room::io_full_minute(&sources.procs);
    let then = match (worst, machine) {
        (None, None) => "and the machine says none either, so disk pressure holds nothing",
        (Some(_), None) => "and the machine says none, so the rest are read without them",
        (_, Some(_)) => "so the machine's disks are read beside the rest",
    };
    let file = sources
        .declared
        .as_deref()
        .map_or_else(String::new, |file| file.display().to_string());
    if !outside.is_empty() {
        said!(
            "{file}: {}, of the groups a ceiling reads its disks from, aren't paths \
             below the root of control groups, {then}",
            declared::quoted(&format!("{outside:?}"))
        );
    }
    if !unread.is_empty() {
        said!(
            "{file}: {}, of the groups a ceiling reads its disks from, say no \
             minute, {then}",
            declared::quoted(&format!("{unread:?}"))
        );
    }
    if outside.is_empty() && unread.is_empty() && worst.is_none() && machine.is_none() {
        said!(
            "{file}: none of the groups a ceiling reads its disks from is a name, \
             {then}"
        );
    }
    worst.into_iter().chain(machine).reduce(f64::max)
}
