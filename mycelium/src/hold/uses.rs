//! What a hold's scope uses, as the kernel counts it.
//!
//! A hold a service manager started runs in a scope of its own,
//! `mycelium-pi-<id>.scope` ([`super::start::Scope`]), and the kernel
//! counts what everything in that scope uses together: its processor
//! time, its memory now and at its most, the bytes it read and wrote
//! and its processes. A list of the sessions says those counts of
//! each session of this machine a hold of its own keeps, so whatever
//! weighs one session against another has a figure to weigh by. The
//! kernel counts nothing of a scope's network: what a list says of
//! that is what the machine's firewall counted of the scope, where
//! it counts ([`traffic`]).
//!
//! The scope is read from the holder's own control group, as the
//! kernel says it in the holder's `cgroup` file, and taken only where
//! its last name is the scope named for that hold's own id: a hold
//! started with no service manager, as on a Mac, has none, and a
//! holder found in any other group says nothing, so nothing else's
//! counts are ever said as a session's. Where control groups are
//! mounted is read from the kernel's own list of mounts.
//!
//! Each count runs from when the scope began, which is when the hold
//! did ([`Uses::since`]), so a rate is made of two readings and what
//! each says of when it was made ([`Uses::at`]). Not counted: what a
//! session starts as a service of its own, which runs outside the
//! scope; and, among the processes alone, those in a group below the
//! scope, which the scope's own list leaves out though its processor
//! time, memory and bytes count them.
//!
//! A reading opens a handful of small files a hold, and a list is
//! asked many times a second where a view polls, so a reading is
//! kept for [`KEPT_FOR`] and said again to each list inside it. It
//! is laid on the list as it is answered and never on a session the
//! node holds, whose every change is told on each watch and over
//! each link: a figure that moves at each reading would make every
//! session's record change each time it was read.
//!
//! Beside the scope's counts a reading says the bytes its session's
//! own log holds on the machine's disk ([`log`]), read with the
//! scope and kept as long; and a list says what the session's work
//! trees hold there ([`trees`]), read of its disk guard's counts
//! and kept by a clock of its own.

mod log;
pub mod traffic;
pub mod trees;

use std::collections::HashMap;
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::Held;
use crate::record::Session;
use traffic::{Tally, Traffic};

/// How long a reading of a hold's scope is kept: a list asked inside
/// it says that reading again, so a hold's files are read at most
/// once in this long however often the sessions are listed.
pub const KEPT_FOR: Duration = Duration::from_secs(5);

/// The most bytes read of one file the kernel says a count in, past
/// any a scope of a few hundred processes fills. A file that goes on
/// past it says no count.
const COUNT_MOST: u64 = 64 << 10;

/// The most bytes read of the kernel's list of mounts, past what a
/// machine with thousands of mounts fills.
const MOUNTS_MOST: u64 = 4 << 20;

/// What the kernel counts of one hold's scope, as a list of the
/// sessions says it of the session that hold keeps. Each count is a
/// whole number that runs from when the scope began, or none where
/// the kernel says none of it, which is never nought.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Uses {
    /// When this was read, as an RFC 3339 time by the node's clock.
    pub at: String,
    /// Since when the hold stands, as its record says, which is when
    /// its scope began counting.
    pub since: String,
    /// The processor time it used, in microseconds.
    #[serde(default)]
    pub cpu_usec: Option<u64>,
    /// The memory it holds now, in bytes.
    #[serde(default)]
    pub memory_bytes: Option<u64>,
    /// The most memory it held at once, in bytes.
    #[serde(default)]
    pub memory_peak_bytes: Option<u64>,
    /// The bytes it read from its disks.
    #[serde(default)]
    pub read_bytes: Option<u64>,
    /// The bytes it wrote to its disks.
    #[serde(default)]
    pub written_bytes: Option<u64>,
    /// How many processes run in the scope itself.
    #[serde(default)]
    pub processes: Option<u64>,
    /// The bytes its session's own log file holds, or none where
    /// the node finds no one log of that session.
    #[serde(default)]
    pub log_bytes: Option<u64>,
    /// What its session's work trees hold on the machine's disk, or
    /// none where its disk guard keeps no count of trees.
    #[serde(default)]
    pub trees: Option<trees::Trees>,
    /// What the machine's firewall counted of the scope's traffic,
    /// which runs from a `since` of its own; none where
    /// `traffic_unsaid` says why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traffic: Option<Traffic>,
    /// Why no `traffic` is said, in one of [`traffic`]'s four words;
    /// none beside a `traffic`, and from a node from before the key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traffic_unsaid: Option<String>,
}

/// Where a laying looks for a session's log.
#[derive(Debug, Clone, Copy)]
pub struct Logged<'a> {
    /// The folder pi keeps each session's log in, as the account
    /// this machine's sessions run as has it.
    pub logs: &'a Path,
    /// That account's home, which a session saying it began in a
    /// folder `~/` names began under; none where it isn't known.
    pub home: Option<&'a Path>,
}

impl Uses {
    /// What a record says its session's hold uses, or none where a
    /// later build says it in a shape this one can't read: it costs a
    /// reader the word and not the record.
    pub(crate) fn or_none<'de, D: serde::Deserializer<'de>>(
        said: D,
    ) -> Result<Option<Box<Self>>, D::Error> {
        let said = crate::heard::word(said)?;
        let read: Result<Option<Box<Self>>, _> = serde_json::from_value(said);
        Ok(read.ok().flatten())
    }
}

/// What is kept of the last reading of one hold.
struct Kept {
    /// Since when the hold read stood: a hold begun since under the
    /// same id is another, read for itself.
    since: String,
    /// When it was read, by a clock that never runs back.
    read: Instant,
    /// What it said, or none where the hold was found in no scope of
    /// its own.
    uses: Option<Box<Uses>>,
    /// The log found to be its session's, looked at again at each
    /// reading and looked for only where it is that log no more.
    log: Option<PathBuf>,
}

/// What is kept of each hold read, by its folder of holds and its id.
static KEPT: LazyLock<Mutex<HashMap<PathBuf, HashMap<String, Kept>>>> =
    LazyLock::new(Mutex::default);

/// Lays on each of `sessions` that runs on `machine` in a hold of its
/// own, one of `held`, the holds kept in `dir`, what that hold's scope
/// uses as the kernel says it under `procs`, its folder of processes:
/// the reading kept of the hold where one younger than [`KEPT_FOR`]
/// is, and else one made now. A session on another machine is left
/// as it is, since its own machine's node says it; so is one in a pi
/// host, which a hold here only joins or tends, that hold's scope
/// counting the joining program and not the session's; and so is one
/// whose hold is found in no scope of its own. What is kept of a
/// hold that is held no more goes with it.
///
/// Each reading made says the bytes of its session's log, found as
/// `logged` says where ([`log`]).
pub fn lay(
    sessions: &mut [Session],
    machine: &str,
    (dir, held): (&Path, &[Held]),
    procs: &Path,
    logged: Logged<'_>,
) {
    let mut folders = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let kept = folders.entry(dir.to_owned()).or_default();
    kept.retain(|id, _| held.iter().any(|one| one.id == *id));
    let now = Instant::now();
    // Each read once a laying, and only where a hold is read.
    let mut mounted_at = None;
    let mut logs = log::Logs::of(logged);
    let mut tally = None;
    for session in sessions {
        if !lays_on(session, machine) {
            continue;
        }
        let holding = (session.held.as_deref()).and_then(|id| held.iter().find(|one| one.id == id));
        let Some(holding) = holding else {
            continue;
        };
        let stands = |kept: &&Kept| {
            kept.since == holding.since && now.saturating_duration_since(kept.read) < KEPT_FOR
        };
        if let Some(kept) = kept.get(&holding.id).filter(stands) {
            session.uses.clone_from(&kept.uses);
            continue;
        }
        let root = mounted_at.get_or_insert_with(|| mounted(procs));
        let tally = tally.get_or_insert_with(|| Tally::read(procs, jiff::Timestamp::now()));
        let mut uses = (root.as_deref())
            .and_then(|root| read(root, procs, holding, tally))
            .map(Box::new);
        // The log found for this hold before is its session's still
        // while it is a file; only a hold in a scope is looked for.
        let before = (kept.get(&holding.id))
            .filter(|kept| kept.since == holding.since)
            .and_then(|kept| kept.log.clone());
        let mut log = None;
        if let Some(uses) = &mut uses {
            log = (before.filter(|log| log::bytes(log).is_some())).or_else(|| logs.found(session));
            uses.log_bytes = log.as_deref().and_then(log::bytes);
        }
        session.uses.clone_from(&uses);
        let reading = Kept {
            since: holding.since.clone(),
            read: now,
            uses,
            log,
        };
        kept.insert(holding.id.clone(), reading);
    }
}

/// Whether a laying on `machine` may say what `session`'s hold uses
/// ([`lay`]): one that runs there, and in no pi host. A list of the
/// sessions copies only such a one to lay on.
#[must_use]
pub fn lays_on(session: &Session, machine: &str) -> bool {
    session.machine == machine && session.host.is_none()
}

/// What the scope of `held` uses now, counted under `root`, where
/// control groups are mounted, and what `tally` holds of its
/// traffic; none where `held` runs in no scope of its own
/// ([`scope_of`]).
fn read(root: &Path, procs: &Path, held: &Held, tally: &Tally) -> Option<Uses> {
    let group = scope_of(procs, held)?;
    let (traffic, traffic_unsaid) = match tally.of(&group) {
        Ok(counted) => (Some(counted), None),
        Err(why) => (None, Some(why.to_owned())),
    };
    let scope = root.join(group);
    let counted = |name: &str| said(&scope.join(name), COUNT_MOST);
    let whole = |name: &str| -> Option<u64> { counted(name)?.trim().parse().ok() };
    let used = counted("cpu.stat").and_then(|stat| {
        let usage = (stat.lines()).find_map(|line| line.strip_prefix("usage_usec "));
        usage?.trim().parse().ok()
    });
    let io = counted("io.stat");
    let processes = counted("cgroup.procs").and_then(|listed| {
        let running = listed.lines().filter(|line| !line.is_empty()).count();
        u64::try_from(running).ok()
    });
    Some(Uses {
        at: jiff::Timestamp::now().to_string(),
        since: held.since.clone(),
        cpu_usec: used,
        memory_bytes: whole("memory.current"),
        memory_peak_bytes: whole("memory.peak"),
        read_bytes: io.as_deref().and_then(|io| summed(io, "rbytes=")),
        written_bytes: io.as_deref().and_then(|io| summed(io, "wbytes=")),
        processes,
        log_bytes: None,
        trees: None,
        traffic,
        traffic_unsaid,
    })
}

/// The scope `held` runs in, as a path below where control groups are
/// mounted: the group the kernel says its holder is in, on the one
/// line of that holder's `cgroup` file that tells of the groups
/// mounted there, and only where its last name is the scope a service
/// manager runs that hold's own id in. None for any other group, for
/// one whose path climbs, as the kernel writes one this node isn't
/// shown, and where the kernel says nothing of the holder.
fn scope_of(procs: &Path, held: &Held) -> Option<PathBuf> {
    let groups = said(
        &procs.join(held.holder.to_string()).join("cgroup"),
        COUNT_MOST,
    )?;
    let group = groups.lines().find_map(|line| line.strip_prefix("0::/"))?;
    let group = Path::new(group);
    let named = format!("mycelium-pi-{}.scope", held.id);
    let below = (group.components()).all(|part| matches!(part, Component::Normal(_)));
    (below && group.file_name().is_some_and(|last| last == named.as_str()))
        .then(|| group.to_owned())
}

/// Where the kernel mounts the control groups it counts by, as the
/// list of this process's mounts under `procs` says: the first of
/// the one kind every group is counted in. None where it lists none,
/// as on a machine whose groups are of the older kinds alone, and
/// where the kernel writes that place's name with an escape, as it
/// does a space.
pub(crate) fn mounted(procs: &Path) -> Option<PathBuf> {
    let mounts = said(&procs.join("self").join("mounts"), MOUNTS_MOST)?;
    mounts.lines().find_map(|line| {
        let mut words = line.split(' ');
        let (_, at, kind) = (words.next()?, words.next()?, words.next()?);
        (kind == "cgroup2" && !at.contains('\\')).then(|| PathBuf::from(at))
    })
}

/// The sum of each number said after `key` in a scope's `io.stat`,
/// which says a line a disk: nought where it names no disk yet, and
/// none where a number said so is none or the sum is past counting.
fn summed(io: &str, key: &str) -> Option<u64> {
    (io.split_ascii_whitespace())
        .filter_map(|word| word.strip_prefix(key))
        .try_fold(0_u64, |sum, said| sum.checked_add(said.parse().ok()?))
}

/// What the plain file at `path` says, read without waiting and
/// through no link, as a hold's record is; none where it is no such
/// file, says no text or goes on past `most` bytes.
fn said(path: &Path, most: u64) -> Option<String> {
    let file = super::open_small(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut said = String::new();
    let read = file.take(most + 1).read_to_string(&mut said).ok()?;
    u64::try_from(read)
        .is_ok_and(|read| read <= most)
        .then_some(said)
}
