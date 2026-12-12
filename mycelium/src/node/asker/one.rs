//! One claim proved by itself.
//!
//! The proof of every claim standing ([`super::proved`]) reads the
//! files each claimed process holds open, so one session's process
//! can slow it for every session beside. A carry the person asks
//! reads no fence and wants one thing proved: which process owns
//! the session it carries. So that claim alone is held to its log
//! here ([`owned_alone`]), and the claims beside it are counted by
//! what the kernel and their hosts say of them and no more, with no
//! file their processes hold read: a session slows no look but its
//! own.
//!
//! What backs a claim short of its log is here too, read by both
//! proofs, so the two can't come to differ in it: [`backed`] where
//! the kernel tells of its processes, [`listed`] and
//! [`backed_as_listed`] where the machine's tools do.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::{
    Claim, PI, PS, Processes, holds_log, hosts_session, lists_log, named_pi, ran, started, starts,
    tool,
};

/// The most descriptors of a process that are read for what it
/// holds, a machine's claim or a session's log: a process holding
/// very many slows a look by so many reads and no more.
pub(in crate::node) const FDS_MOST: usize = 4096;

/// What process `pid` in `procs` names each file it holds open, as
/// the kernel tells it in that process's `fd` folder, [`FDS_MOST`]
/// descriptors read at most and in the kernel's order: none where
/// the folder can't be read, and no name for a descriptor whose
/// link can't be. A file held past that count goes unnamed.
pub(super) fn names_held(procs: &Path, pid: i32) -> impl Iterator<Item = PathBuf> {
    let open = fs::read_dir(procs.join(pid.to_string()).join("fd"));
    let open = open.into_iter().flatten().flatten().take(FDS_MOST);
    open.filter_map(|file| fs::read_link(file.path()).ok())
}

/// The process `claim` names, where what the kernel and its host say
/// back it, its log aside: the process started when it says, as the
/// kernel in `procs` tells it; and where a pi host holds it, the
/// host's own record in `hosts` lists the session, else its process
/// is pi's own and no other session of `claims` held by no host
/// names that process.
pub(super) fn backed(claim: &Claim, claims: &[Claim], procs: &Path, hosts: &Path) -> Option<i32> {
    let (pid, ticks) = (claim.pid?, claim.start_ticks?);
    if started(procs, pid)? != ticks {
        return None;
    }
    let held = match &claim.host {
        Some(host) => hosts_session(hosts, host, pid, ticks, &claim.session),
        None => named_pi(procs, pid) && alone(claims, pid),
    };
    held.then_some(pid)
}

/// Whether one session of `claims` alone, held by no host, names
/// process `pid`.
fn alone(claims: &[Claim], pid: i32) -> bool {
    let its = |claim: &&Claim| claim.host.is_none() && claim.pid == Some(pid);
    claims.iter().filter(its).count() == 1
}

/// When each process started and the name it goes by, as the `ps`
/// under `root` lists them ([`starts`]), asked once for every claim.
///
/// # Errors
///
/// Where `ps` can't be run, ends badly or runs past its time.
pub(super) fn listed(root: &Path) -> Result<HashMap<i32, (i64, String)>, String> {
    tool(root, PS)
        .and_then(|mut ps| {
            ps.args(["-axo", "pid=,lstart=,comm="])
                .env("TZ", "UTC")
                .env("LC_ALL", "C");
            ran(ps)
        })
        .map(|listed| starts(&String::from_utf8_lossy(&listed)))
        .ok_or_else(|| {
            "this machine's processes can't be listed, so who owns a session can't be \
             proved and no carry is ordered"
                .to_owned()
        })
}

/// The process `claim` names, where `listed` backs it, its log
/// aside: held by no host, started in the second it says, named
/// `pi` whole, and named by no other session of `claims` held by no
/// host.
pub(super) fn backed_as_listed(
    claim: &Claim,
    claims: &[Claim],
    listed: &HashMap<i32, (i64, String)>,
) -> Option<i32> {
    let (pid, at) = (claim.pid?, claim.started_at?);
    let (second, name) = listed.get(&pid)?;
    let backed =
        claim.host.is_none() && *second == at.div_euclid(1000) && name == PI && alone(claims, pid);
    backed.then_some(pid)
}

/// The process proved to own `session`, and the processes the other
/// claims name beside it. The session's own claim is proved as
/// [`super::proved`] proves one: backed by the kernel and its host
/// ([`backed`], or [`backed_as_listed`] where the machine's tools
/// tell of its processes), and its process holding the session's
/// log in `logs` open. Each other claim is counted beside where it
/// is backed so, whether or not its process holds its log: no file
/// that process holds is read, so nothing it holds can slow this
/// look. Those beside are then every process [`super::proved`]
/// would prove and any other that is backed but for its log, and
/// what reads them only ever says of more that a hold isn't known
/// to be the session's own.
///
/// This fences habit, as [`super::proved`] does.
///
/// # Errors
///
/// Where no claim, or more than one, names `session`; where its
/// claim isn't backed or its process doesn't hold its log; and
/// where the machine's processes can't be listed.
pub fn owned_alone(
    claims: &[Claim],
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
    session: &str,
) -> Result<(i32, Vec<i32>), String> {
    let unproved = || format!("who owns {session} can't be proved here");
    let mut named = claims.iter().filter(|claim| claim.session == session);
    let (Some(own), None) = (named.next(), named.next()) else {
        return Err(unproved());
    };
    let others = claims.iter().filter(|claim| claim.session != session);
    let logs = fs::canonicalize(logs).unwrap_or_else(|_| logs.to_owned());
    match processes.kernel() {
        Processes::Folder(procs) => {
            let pid = backed(own, claims, procs, hosts)
                .filter(|pid| holds_log(procs, *pid, &logs, session))
                .ok_or_else(unproved)?;
            let beside = others.filter_map(|claim| backed(claim, claims, procs, hosts));
            Ok((pid, beside.collect()))
        }
        Processes::Listed(root) => {
            let listed = listed(root)?;
            let pid = backed_as_listed(own, claims, &listed)
                .filter(|pid| lists_log(root, *pid, &logs, session))
                .ok_or_else(unproved)?;
            let beside = others.filter_map(|claim| backed_as_listed(claim, claims, &listed));
            Ok((pid, beside.collect()))
        }
        Processes::Unattended(_) => Err(unproved()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// A process holding more files than a look reads has no more
    /// of their names read than the most a look reads, so one
    /// session's process slows a look by so many reads and no more.
    #[test]
    fn a_process_holding_very_many_files_has_only_the_most_read() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let held = dir.path().join("7003").join("fd");
        fs::create_dir_all(&held).expect("the folder of the files the process holds");
        let holds = FDS_MOST + 3;
        for fd in 0..holds {
            symlink(format!("/quay/held-{fd}"), held.join(fd.to_string())).expect("a file held");
        }
        let read = names_held(dir.path(), 7003).count();
        assert_eq!(
            read, FDS_MOST,
            "a process holding {holds} files had {read} of their names read, where a look \
             reads {FDS_MOST} at most"
        );
    }
}
