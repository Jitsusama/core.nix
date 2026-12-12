//! The memory a look's own starts haven't taken yet.
//!
//! After a boot the node begins every session the boot before it
//! ended at one look ([`super::begins_again`]), reading this
//! machine's memory before each. A session begun again takes its
//! memory only as its pi reads its log, after its holder answers,
//! so that read sees none of what the starts just before it will
//! take. Until 11 December 2026 nothing stood for it: a machine that
//! had parked sessions to make room would bring every one up at
//! once and run itself out of memory. A look began three until the
//! day before, and that count was, by accident, what let the read
//! see anything.
//!
//! So each session a look began that isn't here yet is allowed
//! [`ALLOWED_KIB`], taken off what the kernel says is free, and a
//! look stops itself where what it began would leave under a fifth.
//! No count bounds a look: a machine with memory for every session
//! begins every one, and one short of it begins what it has room
//! for and the rest at a later look, by which time the sessions
//! begun before have taken theirs where the kernel reads it. The
//! one wait a look keeps is on each session it began, before it
//! asks for the next ([`super::begun_paced`]), so those not here
//! yet are the few begun inside that wait's cap.

use std::fs;

use super::{Processes, Shared};
use crate::carry::easing;
use crate::record::{Session, State};
use crate::store::Store;

/// The memory a session begun again is taken to need until it says
/// it is here, in KiB: half a gibibyte. On 11 December 2026 the
/// twenty-six sessions a laptop held, an hour after they began and
/// at rest, took 357 MiB each at the median and 478 at the most, a
/// pi with its children; a room's pi six hours into its work took
/// 623.
pub(super) const ALLOWED_KIB: u64 = 512 * 1024;

/// What the log says where a look begins none for want of memory,
/// once until a look finds enough.
const SHORT: &str = "this machine has under a fifth of its memory free, so no session the boot \
                     before this one ended is begun again at this look: each waits for a look \
                     that finds more free";

/// Whether a machine whose kernel says `free` of its `total` KiB are
/// free would have under a fifth free once each of `coming`
/// sessions, begun and not yet here, took [`ALLOWED_KIB`].
pub(super) fn short(free: u64, total: u64, coming: u64) -> bool {
    let allowed = coming.saturating_mul(ALLOWED_KIB);
    free.saturating_sub(allowed).saturating_mul(5) < total
}

/// What the log says where a look stops for want of memory with
/// `coming` sessions it began not yet here.
pub(super) fn says(coming: u64) -> String {
    if coming == 0 {
        return SHORT.to_owned();
    }
    format!(
        "this machine would have under a fifth of its memory free once what this look began \
         took its own (sessions begun and not here yet: {coming}, each allowed {} MiB), so \
         this look begins no more: each of the rest waits for a look that finds more free",
        ALLOWED_KIB / 1024
    )
}

impl<S: Store> Shared<S> {
    /// Whether this machine is short of memory for one more session
    /// begun again, and how many of `begun`, the sessions this look
    /// began, aren't here yet by `sessions`: under a fifth of its
    /// memory free as its kernel's `meminfo` says, the share under
    /// which the node judges a machine short of it (`room::felt`),
    /// once each of those is allowed [`ALLOWED_KIB`]. A session is
    /// here once a presence of it on this machine says it runs. A
    /// machine whose kernel says neither word, as a Mac's, is never
    /// judged short, so there a look is paced only by each start's
    /// answer coming before the next.
    ///
    /// What it gives: a boot's first look begins no more sessions
    /// than this machine has memory for, by a read and no count.
    pub(super) fn short_of_memory(&self, begun: &[String], sessions: &[Session]) -> Option<u64> {
        let Processes::Folder(procs) = self.processes.kernel() else {
            return None;
        };
        let meminfo = fs::read_to_string(procs.join("meminfo")).ok()?;
        let read = |name: &str| {
            meminfo.lines().find_map(|line| {
                let kib = line.strip_prefix(name)?.trim().strip_suffix("kB")?;
                kib.trim().parse::<u64>().ok()
            })
        };
        let (free, total) = read("MemAvailable:").zip(read("MemTotal:"))?;
        let here = |id: &&String| {
            let lives = |one: &Session| matches!(one.state, State::Busy | State::Idle);
            let own = |one: &&Session| one.machine == self.machine && easing::id(one) == **id;
            sessions.iter().filter(own).any(lives)
        };
        let coming = begun.iter().filter(|id| !here(id)).count();
        let coming = u64::try_from(coming).unwrap_or(u64::MAX);
        short(free, total, coming).then_some(coming)
    }
}
