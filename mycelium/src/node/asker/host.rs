//! The pi host at a connection's other end, proved.
//!
//! A node takes a pi host at its word of two things: the spawner it
//! started for a session ([`super::Spawners::register`]), and which
//! conversation it holds as it asks who is joined to it at the worker
//! socket. Both go by one proof, kept here so the two can't come to
//! differ: the kernel names the process, the session's presence and
//! the owners this node proves say that process holds it, and no
//! other process of its user can make it speak.

use std::path::Path;

use super::{Claim, Processes, inspector_open, started, tracing_open};

/// A session as a refusal names it, since a process chose the name:
/// its first 64 characters with each control character escaped, so
/// no line is as long as the name and none starts a line of its own.
pub(in crate::node) fn named(session: &str) -> String {
    let cut: String = session.chars().take(64).collect();
    crate::declared::controls_escaped(&cut)
}

/// Why a process isn't taken as the pi host that holds a session.
#[derive(Debug, PartialEq, Eq)]
pub enum Unproved {
    /// The machine runs unattended, where every run is told its
    /// agent.
    Unattended,
    /// The machine tells of its processes by its tools, so not when
    /// one started.
    Startless,
    /// A process here might trace another of its user, and why.
    Traced(&'static str),
    /// The process, by its id, is no pi host that proves the session.
    NoHost(i32),
    /// Another process could run code inside the host, and why.
    Opened(String),
}

impl Unproved {
    /// Why a host's word for its spawner isn't taken.
    pub(super) fn of_a_spawner(self) -> String {
        match self {
            Self::Unattended => "this machine runs unattended, where every run is told its \
                                 agent, so no spawner is told"
                .into(),
            Self::Startless => {
                "this machine can't say when a process started, so no spawner is told".into()
            }
            Self::Traced(why) => format!("{why}, so a host's word can't be told from a command's"),
            Self::NoHost(pid) => format!(
                "process {pid} is no pi host proving the session, so it can't say its spawner"
            ),
            Self::Opened(why) => format!("{why}, so its word can't be told from a command's"),
        }
    }
}

/// The kernel's folder of processes on a machine where a pi host's
/// word can be told from a command's: where the kernel tells when a
/// process started, the machine doesn't run unattended, and no
/// process may trace another of its user.
///
/// # Errors
///
/// Which of those fails.
pub fn heard(processes: &Processes) -> Result<&Path, Unproved> {
    let procs = match processes {
        Processes::Folder(procs) => procs,
        Processes::Unattended(_) => return Err(Unproved::Unattended),
        Processes::Listed(_) => return Err(Unproved::Startless),
    };
    match tracing_open(procs) {
        Some(why) => Err(Unproved::Traced(why)),
        None => Ok(procs),
    }
}

/// Whether the process `host`, by its id and its start as the node
/// read them when it took the connection, is the pi host that holds
/// `session`, among the processes in `procs` ([`heard`]): `owners`
/// name it for the session, a claim of `claims` says a host holds
/// the session at that process and start, the kernel still tells
/// that start of it, and its inspector is shut.
///
/// # Errors
///
/// Which of that can't be shown.
pub fn holds(
    procs: &Path,
    (pid, ticks): (i32, u64),
    session: &str,
    owners: &[(String, i32)],
    claims: &[Claim],
) -> Result<(), Unproved> {
    let hosts_it = owners
        .iter()
        .any(|(owned, owner)| owned == session && *owner == pid)
        && claims.iter().any(|claim| {
            claim.session == session
                && claim.pid == Some(pid)
                && claim.host.is_some()
                && claim.start_ticks == Some(ticks)
        });
    if !hosts_it || started(procs, pid) != Some(ticks) {
        return Err(Unproved::NoHost(pid));
    }
    inspector_open(procs, pid).map_or(Ok(()), |why| Err(Unproved::Opened(why)))
}
