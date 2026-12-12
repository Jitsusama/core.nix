//! What backs a claim short of its log.
//!
//! The proof of every claim standing ([`super::proved`]) holds each
//! claim to what the kernel and its host say of its process before
//! it reads the files that process holds open. That first part is
//! here, apart from the reading: [`backed`] where the kernel tells
//! of a machine's processes, [`listed`] and [`backed_as_listed`]
//! where its tools do.

use std::collections::HashMap;
use std::path::Path;

use super::{Claim, PI, PS, hosts_session, named_pi, ran, started, starts, tool};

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
