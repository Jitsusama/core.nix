//! A parked hold's program frozen where it stands for the session
//! that runs in it, and ended again where its machine needs the
//! memory or lays a new harness.
//!
//! A session that has said it parks asks `FreezeOwn` in place of
//! quitting, first and alone on a connection of its own, every other
//! one it held closed first. The node has that hold's holder freeze
//! its program ([`crate::hold::holder::frozen`]) and answers once it
//! is frozen, so the answer is read as the program thaws: a refusal
//! is read at once, and the session quits as it did before. The hold
//! is then parked as after a quit, to every reader, and woken as any
//! parked hold is.
//!
//! A frozen program holds nothing a park didn't write, so ending it
//! loses nothing and leaves the hold plain parked. Its node ends it
//! for two things. One is memory: nothing is frozen, and the longest
//! frozen is ended, where the machine has more than [`FLOOR`] of its
//! memory in use or its kernel says tasks stall on memory, judged as
//! a freeze is asked and at each look the node makes of its holds,
//! by no clock of its own. The other is a harness laid since, which
//! a program stopped before it never starts under
//! ([`super::lay::read`]).

use std::fs;

use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::{Holdings, Processes, Reply, Said};
use super::asker_hold;
use crate::hold::holder::frozen::{self, Standing};
use crate::store::Store;

/// What a freeze asked on a connection that holds a presence is
/// refused with: the session closes that one before it is frozen, so
/// its presence stands as after any park.
pub(in super::super) const OPENS: &str =
    "a freeze of its own hold is asked on a connection of its own, every other closed first";

/// The share of a machine's memory in use past which none of it is
/// spent on a frozen program, in fifths.
const FLOOR: (u64, u64) = (3, 5);

/// What a machine's kernel says of its memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) struct Memory {
    /// The bytes in use past the floor.
    pub(in super::super) over: u64,
    /// Whether tasks stall on memory.
    pub(in super::super) stalls: bool,
}

impl Memory {
    /// What `meminfo` and `pressure`, the kernel's two files, say:
    /// none where `meminfo` says no total or nothing of what can be
    /// had. Tasks stall where every task at once waited on memory in
    /// the last minute, or more than a hundredth of the last ten
    /// seconds had some task waiting.
    pub(in super::super) fn said(meminfo: &str, pressure: &str) -> Option<Self> {
        let read = |name: &str| {
            meminfo.lines().find_map(|line| {
                let kib = line.strip_prefix(name)?.trim().strip_suffix("kB")?;
                kib.trim().parse::<u64>().ok()?.checked_mul(1024)
            })
        };
        let (total, free) = read("MemTotal:").zip(read("MemAvailable:"))?;
        let share = |kind: &str, window: &str| {
            let line = pressure.lines().find_map(|line| line.strip_prefix(kind))?;
            let said = line
                .split_whitespace()
                .find_map(|one| one.strip_prefix(window))?;
            said.parse::<f64>().ok().filter(|share| share.is_finite())
        };
        let stalls = share("full ", "avg60=").is_some_and(|share| share > 0.0)
            || share("some ", "avg10=").is_some_and(|share| share > 1.0);
        let floor = total / FLOOR.1 * FLOOR.0;
        Some(Self {
            over: total.saturating_sub(free).saturating_sub(floor),
            stalls,
        })
    }

    /// What the kernel `processes` are read from says; none where it
    /// says nothing of memory, as a Mac's.
    fn of(processes: &Processes) -> Option<Self> {
        let Processes::Folder(procs) = processes.kernel() else {
            return None;
        };
        let read = |name: &str| fs::read_to_string(procs.join(name)).ok();
        Self::said(
            &read("meminfo")?,
            &read("pressure/memory").unwrap_or_default(),
        )
    }

    /// Whether the machine is short of memory, so nothing is frozen.
    fn short(self) -> bool {
        self.over > 0 || self.stalls
    }
}

/// How many of `frozen`, the longest frozen first, end for a machine
/// whose memory is as `memory` says: as many as give back what it
/// uses past its floor, one whose bytes the kernel doesn't say
/// counted as none; and one, where tasks stall on memory and it is
/// under its floor, each look ending the next while they do.
pub(in super::super) fn shed(frozen: &[Standing], memory: Memory) -> usize {
    let (mut back, mut ends) = (0_u64, 0);
    for one in frozen {
        if back >= memory.over {
            break;
        }
        back = back.saturating_add(one.keeps.unwrap_or(0));
        ends += 1;
    }
    ends.max(usize::from(memory.stalls)).min(frozen.len())
}

/// Ends the frozen program of `one`, held in `shared`, and says in
/// the log that it was `why`, with the bytes it kept.
fn ends<S>(shared: &Shared<S>, one: &Standing, why: &str) {
    if frozen::end(&shared.held, &one.id) {
        let kept = one
            .keeps
            .map_or_else(String::new, |bytes| format!(" ({bytes} bytes)"));
        said!("hold {}'s frozen program was ended {why}{kept}", one.id);
    }
}

/// Ends every frozen program `shared`'s node holds: a harness was
/// laid since each froze, and a program stopped under the one before
/// would wake as none starts now.
pub(super) fn laid_anew<S>(shared: &Shared<S>) {
    for one in frozen::standing(&shared.held) {
        ends(shared, &one, "as a harness was laid since it froze");
    }
}

/// What a look of `shared`'s node at its holds does for those frozen:
/// ends each whose holder has gone, which nothing else would
/// ([`frozen::left`]), reads the lay, which ends them all where a
/// harness was laid since ([`laid_anew`]), and ends the longest
/// frozen where the machine is short of memory ([`shed`]). Past the
/// records, nothing is read where none is frozen.
pub(in super::super) fn looked<S: Store>(shared: &Shared<S>) {
    for one in frozen::left(&shared.held) {
        ends(shared, &one, "as its holder had gone");
    }
    if frozen::standing(&shared.held).is_empty() {
        return;
    }
    super::lay::read(shared);
    let frozen = frozen::standing(&shared.held);
    let Some(memory) = Memory::of(&shared.processes) else {
        return;
    };
    for one in frozen.iter().take(shed(&frozen, memory)) {
        ends(shared, one, "to give its memory back");
    }
}

/// Has the program of the hold `client` runs in frozen and says
/// which hold that is, or says why it isn't, each refusal ending on
/// what its asker does in its place.
/// The hold is the asker's own, proved as a park's is
/// ([`asker_hold`]). It is frozen only where its machine's built
/// configuration says its holders freeze
/// ([`crate::declared::freezes()`]), which no machine a person works
/// at says; where the hold is marked parked, the mark being what
/// makes any end of the frozen program a park; where its holder's
/// record says it freezes; and where the machine isn't short of
/// memory, those frozen longest ended first ([`looked`]).
async fn freeze<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
) -> Result<String, String> {
    let (held, machine) = (&shared.held, &shared.machine);
    let id = asker_hold(held, client, &shared.processes)?;
    let declared = crate::declared::kept(&shared.declared);
    if !crate::declared::freezes(declared.as_ref()) {
        return Err(format!(
            "{machine} freezes no parked program, as its configuration doesn't declare that \
             its holders do, so park instead"
        ));
    }
    if crate::hold::parked(held, &id).symlink_metadata().is_err() {
        return Err(format!(
            "{machine} freezes only the program of a hold marked parked, which {id} isn't: \
             park first"
        ));
    }
    if !frozen::honoured(held, &id) {
        return Err(format!(
            "{machine}'s holder of {id} freezes no program, as one from before the ask or \
             in a scope that isn't its own to divide, so park instead"
        ));
    }
    // What is laid now is kept, so a harness laid after is known as
    // one laid since this program froze.
    super::lay::read(shared);
    looked(shared);
    if Memory::of(&shared.processes).is_some_and(Memory::short) {
        return Err(format!(
            "{machine} is short of memory, so {id}'s program isn't kept frozen: park instead"
        ));
    }
    let asked = frozen::ask(held, &id).await;
    asked.map_err(|why| format!("{machine} didn't freeze {id}: {why}"))?;
    let kept =
        frozen::keeps(held, &id).map_or_else(String::new, |bytes| format!(" ({bytes} bytes)"));
    said!("{id}, held here, is parked with its program frozen where it stands{kept}");
    Ok(id)
}

/// Answers `writing`, a connection whose first and only ask is a
/// freeze of its own hold, what [`freeze`] says of `client`. Once
/// frozen, the presence its session left standing is kept for the
/// parked hold by a look made here, as a look after any park keeps
/// one, and the answer is written for the program to read as it
/// thaws; nothing is held of the connection after. An asker that
/// hung up before it was frozen had given up on the answer and was
/// quitting to park, so a program frozen in the middle of that quit
/// is ended, which leaves its hold parked as the quit would have.
pub(in super::super) async fn tell<S: Store>(
    shared: &Shared<S>,
    holdings: &Holdings,
    client: (i32, Option<u64>),
    mut writing: OwnedWriteHalf,
) {
    let frozen = freeze(shared, client).await;
    if frozen.is_ok() {
        holdings.let_go_ended(shared);
    }
    let reply: Reply = frozen.as_ref().map(|_| Said::Frozen).map_err(Clone::clone);
    let heard = write(&mut writing, &reply).await;
    if let (Ok(id), Err(_)) = (frozen, heard)
        && frozen::end(&shared.held, &id)
    {
        said!("hold {id}'s frozen program was ended as its asker had hung up before it froze");
    }
}
