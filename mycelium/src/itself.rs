//! What a node itself takes of its machine, counted by the node: the
//! processor time it has taken, what it has read and written, the
//! memory it holds, what its links have sent and the disk its state
//! takes. On 16 December 2026 a node at rest took a fifth of a core
//! and wrote 15 MB a minute, and only a count made by hand said so.
//!
//! Once a minute the node reads what its kernel counts of its one
//! process, its threads with it and no process it started: its clock
//! of processor time, and two small files of the kernel's folder,
//! `self/io` and `self/status`, where there is one. It sums what each
//! link's tally in its store says the link has sent, which the links
//! keep there each minute already, and counts the sessions on its
//! machine whose presence says busy, from the reading of presences
//! the store shares. Once an hour it sizes its state folder, one
//! look at each entry. It keeps the last hour's counts whole beside
//! its socket, where each measure of the machine reads them and says
//! what they come to ([`crate::facts::OwnNode`]).
//!
//! What it counts is what the kernel counts, so a figure made by hand
//! from the same files agrees with it. What a link another machine
//! dialled takes is that link's own process's, and is not counted
//! here but for the bytes it sent, which its tally says. What its
//! links received is not counted yet.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::facts::{Count, Counted, Readiness};
use crate::link::tally::Tally;
use crate::record::State;
use crate::store::Store;

/// How often a node counts itself: the rates are of ten minutes, and
/// a minute is the least that says one.
pub const COUNT_EVERY: Duration = Duration::from_secs(60);

/// How many counts a node keeps: an hour of them and the one the hour
/// is counted from.
const COUNTS_KEPT: usize = 61;

/// How many counts lie between two sizings of its state: an hour,
/// since a folder's size moves slowly and sizing looks at each entry.
const SIZED_EVERY: u32 = 60;

/// The most entries a sizing looks at; a state folder that holds more
/// has no size said.
const MOST_SIZED: u64 = 2_000_000;

/// What a node counts itself by.
#[derive(Debug, Clone)]
pub struct Given<S> {
    /// Its store, whose links' tallies and presences it reads.
    pub store: S,
    /// Its machine's name.
    pub machine: String,
    /// Where it keeps its counts ([`Counted::beside`]).
    pub record: PathBuf,
    /// Its state folder, which it sizes.
    pub state: PathBuf,
    /// Its kernel's folder of what it says, `/proc` or a stand-in.
    pub procs: PathBuf,
}

/// Counts what the node this runs in takes, every [`COUNT_EVERY`]
/// from now, keeping the counts where `given` says, for as long as it
/// is left to run. A count that can't be kept is told to the log
/// once, and again once one has been kept since.
pub async fn keep<S: Store + Send + 'static>(given: Given<S>) {
    let began = jiff::Timestamp::now();
    let mut keeper = Keeper {
        given,
        counted: Counted {
            since: began.as_second(),
            ..Counted::default()
        },
        links: Links::since(began.as_millisecond()),
        round: 0,
        unkept: false,
    };
    loop {
        // Away from the node's own threads: a reading of presences
        // another is making is waited on, and a sizing looks at
        // every entry of a folder.
        let Ok(kept) = tokio::task::spawn_blocking(move || keeper.counted()).await else {
            said!("what this node takes of its machine is counted no more: its count broke");
            return;
        };
        keeper = kept;
        tokio::time::sleep(COUNT_EVERY).await;
    }
}

/// A node's counting of itself, from one round to the next.
struct Keeper<S> {
    given: Given<S>,
    counted: Counted,
    links: Links,
    round: u32,
    unkept: bool,
}

impl<S: Store> Keeper<S> {
    /// This with one more count made and kept.
    fn counted(mut self) -> Self {
        let given = &self.given;
        let (io, memory) = (io(&given.procs), memory(&given.procs));
        let store = &given.store;
        let up = (store.machines().into_iter())
            .filter(|one| one.state == Readiness::Ready && one.name != given.machine)
            .map(|one| one.name);
        let sent = self.links.sent(up, |machine| store.tally(machine));
        let busy = (store.presences().iter())
            .filter_map(|presence| crate::mesh::session(presence, &given.machine))
            .filter(|session| session.machine == given.machine && session.state == State::Busy)
            .count();
        // Sized a minute after it starts, when its start's own
        // reading is done, and each hour from then.
        if self.round % SIZED_EVERY == 1 {
            self.counted.disk = sized(&given.state);
        }
        self.counted.memory = memory;
        self.counted.counts.push(Count {
            at: jiff::Timestamp::now().as_second(),
            processor: processor(),
            read: io.read,
            written: io.written,
            read_calls: io.read_calls,
            read_calls_bytes: io.read_calls_bytes,
            sent: Some(sent),
            received: None,
            busy_sessions: u32::try_from(busy).ok(),
        });
        let spare = self.counted.counts.len().saturating_sub(COUNTS_KEPT);
        self.counted.counts.drain(..spare);
        match self.counted.keep(&given.record) {
            Ok(()) => self.unkept = false,
            Err(error) if !self.unkept => {
                said!("what this node takes of its machine can't be kept: {error}");
                self.unkept = true;
            }
            Err(_) => {}
        }
        self.round = self.round.wrapping_add(1);
        self
    }
}

/// The processor time this process has taken, its threads' with it,
/// in nanoseconds, as its kernel's clock of it says.
fn processor() -> Option<u64> {
    let taken = rustix::time::clock_gettime(rustix::time::ClockId::ProcessCPUTime);
    let seconds = u64::try_from(taken.tv_sec).ok()?;
    let nanoseconds = u64::try_from(taken.tv_nsec).ok()?;
    seconds.checked_mul(1_000_000_000)?.checked_add(nanoseconds)
}

/// What a kernel counts of what a process read and wrote.
#[derive(Debug, Default, PartialEq, Eq)]
struct Io {
    /// The bytes it read that reached storage.
    read: Option<u64>,
    /// The bytes it wrote that reached storage.
    written: Option<u64>,
    /// The read calls it made.
    read_calls: Option<u64>,
    /// The bytes those calls gave back.
    read_calls_bytes: Option<u64>,
}

/// What the kernel whose folder is `procs` counts of what this process
/// read and wrote, in its `self/io`: each count none where the file or
/// its line isn't read, as on a Mac, which has no such folder.
fn io(procs: &Path) -> Io {
    let said = std::fs::read_to_string(procs.join("self").join("io")).unwrap_or_default();
    let count = |name: &str| {
        let line = said.lines().find_map(|line| line.strip_prefix(name))?;
        line.strip_prefix(':')?.trim().parse::<u64>().ok()
    };
    Io {
        read: count("read_bytes"),
        written: count("write_bytes"),
        read_calls: count("syscr"),
        read_calls_bytes: count("rchar"),
    }
}

/// The bytes of memory resident for this process, as the kernel whose
/// folder is `procs` says in its `self/status`, in kibibytes; none
/// where it isn't read.
fn memory(procs: &Path) -> Option<u64> {
    let said = std::fs::read_to_string(procs.join("self").join("status")).ok()?;
    let resident = said.lines().find_map(|line| line.strip_prefix("VmRSS:"))?;
    let kibibytes = resident
        .trim()
        .strip_suffix("kB")?
        .trim()
        .parse::<u64>()
        .ok()?;
    kibibytes.checked_mul(1024)
}

/// What a node's links have sent since it started, summed from the
/// tally each keeps of itself: a tally counts from its link's
/// beginning, so each is held against what it said a round before.
#[derive(Debug)]
struct Links {
    /// When the node started, in milliseconds since the epoch.
    began: i64,
    /// Each link's tally as last read, by the machine at its other end.
    read: BTreeMap<String, Read>,
    /// The bytes sent in all.
    sent: u64,
}

/// One link's tally as last read.
#[derive(Debug, Clone, Copy)]
struct Read {
    /// When that link began, as its tally says.
    since: i64,
    /// The bytes it had sent.
    bytes: u64,
    /// Whether its machine was linked then.
    up: bool,
}

impl Links {
    /// None read yet, by a node that started at `began`.
    const fn since(began: i64) -> Self {
        Self {
            began,
            read: BTreeMap::new(),
            sent: 0,
        }
    }

    /// The bytes sent in all, once the tally of each machine of `up`
    /// is read, and of each that was up a round before, whose link's
    /// last minute is kept as it ends. A link begun since the tally
    /// was last read sent all its tally says; one from before the
    /// node started is counted from where it is first read.
    fn sent(
        &mut self,
        up: impl Iterator<Item = String>,
        tally: impl Fn(&str) -> Option<Tally>,
    ) -> u64 {
        let mut reading: BTreeMap<String, bool> = (self.read.iter())
            .filter(|(_, read)| read.up)
            .map(|(machine, _)| (machine.clone(), false))
            .collect();
        reading.extend(up.map(|machine| (machine, true)));
        for (machine, up) in reading {
            let Some(tally) = tally(&machine) else {
                if let Some(read) = self.read.get_mut(&machine) {
                    read.up = up;
                }
                continue;
            };
            let (since, bytes) = (tally.since, tally.whole().bytes);
            let rose = match self.read.get(&machine) {
                Some(before) if before.since == since => bytes.saturating_sub(before.bytes),
                Some(_) => bytes,
                None if since >= self.began => bytes,
                None => 0,
            };
            self.sent = self.sent.saturating_add(rose);
            self.read.insert(machine, Read { since, bytes, up });
        }
        self.sent
    }
}

/// The bytes the folder `state` takes on its disk: each entry under it
/// once, by the blocks it holds, no link followed and nothing on
/// another disk counted. None where it can't be read or holds more
/// than [`MOST_SIZED`] entries; a folder under it that can't be read
/// is counted as empty.
fn sized(state: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt as _;
    let top = std::fs::symlink_metadata(state).ok()?;
    let (disk, mut bytes, mut seen) = (top.dev(), top.blocks().saturating_mul(512), 1_u64);
    let mut folders = vec![state.to_owned()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(entry_is) = entry.metadata() else {
                continue;
            };
            seen += 1;
            if seen > MOST_SIZED {
                return None;
            }
            if entry_is.dev() != disk {
                continue;
            }
            bytes = bytes.saturating_add(entry_is.blocks().saturating_mul(512));
            if entry_is.is_dir() {
                folders.push(entry.path());
            }
        }
    }
    Some(bytes)
}
