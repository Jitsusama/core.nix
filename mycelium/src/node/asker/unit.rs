//! The unit of the person's service manager a process runs in, as
//! the kernel's control group of that process names it.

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
