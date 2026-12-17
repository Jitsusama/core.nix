//! The unit of the person's service manager a process runs in, as
//! the kernel's control group of that process names it, and whether
//! a command had that manager start it.

use std::path::Path;

/// What follows the person's service manager's own unit in one
/// `line` of a process's `cgroup` file: the path of the unit the
/// process runs in below that manager, or none where the line tells
/// no group below one.
pub(super) fn below_manager(line: &str) -> Option<&str> {
    // Control groups v2 tell one line, its hierarchy 0 and no
    // controllers named: `0::<path>`.
    let path = line.strip_prefix("0::")?;
    let (_, below) = path.split_once(".service/").filter(|(manager, _)| {
        manager
            .rsplit('/')
            .next()
            .is_some_and(|unit| unit.starts_with("user@"))
    })?;
    Some(below)
}

/// The service of a person's service manager that one `line` of a
/// process's `cgroup` file names, after the id of the user whose
/// manager it is: the first unit below that manager, where it is a
/// service. None where the line tells no group below such a
/// manager, where the user's id is no number, and where that unit
/// is a scope, which keeps the forebears of what runs in it.
pub(super) fn service(line: &str) -> Option<(&str, &str)> {
    let (manager, below) = line.strip_prefix("0::")?.split_once(".service/")?;
    let user = manager.rsplit('/').next()?.strip_prefix("user@")?;
    // What a unit is, its name says after its last dot, in small
    // letters alone.
    let is = |unit: &str, kind: &str| unit.rsplit_once('.').is_some_and(|(_, last)| last == kind);
    let unit = below.split('/').find(|part| !is(part, "slice"))?;
    let numbered = !user.is_empty() && user.bytes().all(|digit| digit.is_ascii_digit());
    (numbered && is(unit, "service")).then_some((user, unit))
}

/// Whether a command had the manager of the user `user` start
/// `unit`, as the folder that manager keeps such units in under
/// `run`, the machine's folder of what stands while it runs, says:
/// a unit the machine declares is kept elsewhere, and never there.
pub(super) fn started_by_a_command(run: &Path, user: &str, unit: &str) -> bool {
    let kept = run
        .join("user")
        .join(user)
        .join("systemd")
        .join("transient");
    kept.join(unit).symlink_metadata().is_ok()
}
