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

use super::{Claim, Processes, Spawners, inspector_open, started, tracing_open};

/// A session as a refusal names it, since a process chose the name:
/// its first 64 characters with each control character escaped, so
/// no line is as long as the name and none starts a line of its own.
pub(in crate::node) fn named(session: &str) -> String {
    let cut: String = session.chars().take(64).collect();
    crate::declared::controls_escaped(&cut)
}

/// Which of the things a host's proof reads doesn't say the process
/// holds the session, the first of them in the order it reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Term {
    /// No owner the node proves names the process for the session.
    Owner,
    /// No claim says a host holds the session at the process and the
    /// start its connection was taken with.
    Claim,
    /// The kernel no longer tells that start of the process.
    Start,
}

impl Term {
    /// What a host's word for its spawner lacks by it, and when
    /// saying the word again works.
    const fn of_a_spawner(self) -> &'static str {
        match self {
            Self::Owner => {
                "no owner this node proves names that process for the session. Say it again \
                 once its presence and its host's record name that process, which holds its \
                 log open."
            }
            Self::Claim => {
                "no presence here says a host holds the session at that process and start. \
                 Say it again once its presence names a host, that process and that start."
            }
            Self::Start => {
                "the kernel no longer tells the start that process connected with. Say it \
                 again on a new connection."
            }
        }
    }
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
    /// The process, by its id, is no pi host that proves the session,
    /// and which term of the proof says so.
    NoHost(i32, Term),
    /// Another process could run code inside the host, and why.
    Opened(String),
}

impl Unproved {
    /// Why a host's word for its spawner isn't taken by the node of
    /// the machine `here`, which a process that proves no host is
    /// told by name, with the term that failed and what mends it.
    fn of_a_spawner(self, here: &str) -> String {
        match self {
            Self::Unattended => "this machine runs unattended, where every run is told its \
                                 agent, so no spawner is told"
                .into(),
            Self::Startless => {
                "this machine can't say when a process started, so no spawner is told".into()
            }
            Self::Traced(why) => format!("{why}, so a host's word can't be told from a command's"),
            Self::NoHost(pid, term) => format!(
                "{here} takes no spawner from process {pid}: {}",
                term.of_a_spawner()
            ),
            Self::Opened(why) => format!("{why}, so its word can't be told from a command's"),
        }
    }
}

impl Spawners {
    /// Those the node of the machine `here` keeps: one made without a
    /// name says «this machine» where this one says `here`.
    #[must_use]
    pub fn on(here: &str) -> Self {
        Self {
            here: here.to_owned(),
            ..Self::default()
        }
    }

    /// The kernel's folder of processes and the id of `host`, the
    /// process at a connection's other end and its start as the node
    /// read them, where it is proved the pi host that holds `session`
    /// ([`heard`], [`holds`]).
    ///
    /// # Errors
    ///
    /// Why its word for a spawner isn't taken.
    pub(super) fn host_of<'procs>(
        &self,
        host: (Option<i32>, Option<u64>),
        session: &str,
        processes: &'procs Processes,
        owners: &[(String, i32)],
        claims: &[Claim],
    ) -> Result<(&'procs Path, (i32, u64)), String> {
        let said = |why: Unproved| why.of_a_spawner(&self.here);
        let procs = heard(processes).map_err(said)?;
        let pid = host
            .0
            .ok_or("nothing names the process that says it, so no spawner is told")?;
        let ticks = host.1.ok_or_else(|| {
            format!("process {pid}'s start couldn't be read, so its spawner isn't told")
        })?;
        holds(procs, (pid, ticks), session, owners, claims).map_err(said)?;
        Ok((procs, (pid, ticks)))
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
/// Which of that can't be shown, the first of them as listed.
pub fn holds(
    procs: &Path,
    (pid, ticks): (i32, u64),
    session: &str,
    owners: &[(String, i32)],
    claims: &[Claim],
) -> Result<(), Unproved> {
    let owned = owners
        .iter()
        .any(|(owned, owner)| owned == session && *owner == pid);
    let claimed = claims.iter().any(|claim| {
        claim.session == session
            && claim.pid == Some(pid)
            && claim.host.is_some()
            && claim.start_ticks == Some(ticks)
    });
    let term = match (owned, claimed) {
        (false, _) => Term::Owner,
        (true, false) => Term::Claim,
        (true, true) if started(procs, pid) != Some(ticks) => Term::Start,
        (true, true) => {
            return inspector_open(procs, pid).map_or(Ok(()), |why| Err(Unproved::Opened(why)));
        }
    };
    Err(Unproved::NoHost(pid, term))
}
