//! The unit of the person's service manager a process runs in, as
//! the kernel's control group of that process names it, whether it
//! is one the machine runs its agents in, and whether a command had
//! that manager start it. And the login a process runs in outside
//! that manager's tree, with what the machine keeps of how that
//! login was made.

use std::fs;
use std::path::Path;

pub(super) mod agents_job;
pub(in crate::node) mod job;
pub(in crate::node::asker) mod launchd;

/// How the names of the units the machine runs its agents in begin,
/// below the person's service manager's own unit: pi's hosts, the
/// scope each held session runs in, the scope that holds each run an
/// agent laid, and the queues agents' commands wait their turn in,
/// here or for a builder elsewhere. The rest of `agents.slice` is
/// the person's as much as theirs: their own terminals, the node and
/// its links, and each run the person lays, whose scope is named
/// `mycelium-run-` and its letters with no `a-` between, run there.
const AGENTS_UNITS: [&str; 5] = [
    "agents.slice/pi-host-",
    "agents.slice/mycelium-pi-",
    "agents.slice/mycelium-run-a-",
    "jobs.slice/",
    "offload.slice/",
];

/// The agent's unit a process runs in, as its `cgroup` file tells it, by
/// the unit's own name, or none for any other.
pub(super) fn agents_unit(cgroup: &str) -> Option<String> {
    cgroup.lines().find_map(|line| {
        let below = below_manager(line)?;
        AGENTS_UNITS
            .iter()
            .any(|unit| below.starts_with(unit))
            .then(|| below.rsplit('/').next().unwrap_or(below).to_owned())
    })
}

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

/// The login that one `line` of a process's `cgroup` file names, by
/// its id: the scope the machine made for a session its user signed
/// in to, where the process runs in that scope itself. Such a scope
/// stands outside the tree of that user's service manager, and the
/// machine alone puts a process in it, as that manager's units are
/// the account's to make. None of a line that names any other
/// group, a group below such a scope among them.
pub(super) fn login(line: &str) -> Option<&str> {
    let path = line.strip_prefix("0::/user.slice/user-")?;
    let (user, scope) = path.split_once(".slice/")?;
    let session = scope.strip_prefix("session-")?.strip_suffix(".scope")?;
    let numbered = !user.is_empty() && user.bytes().all(|digit| digit.is_ascii_digit());
    let plain = !session.is_empty() && session.bytes().all(|letter| letter.is_ascii_alphanumeric());
    (numbered && plain).then_some(session)
}

/// Whether the login `session` was made at the machine's own screen
/// and keys, by a person and from no other machine, as the record
/// the machine keeps of each login under `run` says, in a folder no
/// process of the account writes: it names the console of the
/// machine that the login sits at, by its number (`VTNR`), is of
/// the kind a person's is (`CLASS`) and came from no other machine
/// (`REMOTE`). A login made over a link names no console, even one
/// made from this machine to itself, which the record doesn't say
/// is from another; and one the machine made to run a command by
/// the clock is of another kind. Not so where the record can't be
/// read or leaves any of the three unsaid.
pub(super) fn made_at_the_machine(run: &Path, session: &str) -> bool {
    let kept = run.join("systemd").join("sessions").join(session);
    // A record that can't be read says none of the three, so its
    // login is held as one not made here: the unread fails closed.
    let record = fs::read_to_string(kept).unwrap_or_default();
    let says = |key: &str| record.lines().find_map(|line| line.strip_prefix(key));
    let console = says("VTNR=").and_then(|number| number.parse::<u32>().ok());
    let sits = console.is_some_and(|number| number > 0);
    sits && says("CLASS=") == Some("user") && says("REMOTE=") == Some("0")
}
