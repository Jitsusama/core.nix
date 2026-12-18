//! What a node's log says of a start its own read failed at as it
//! took a connection up, and how often.
//!
//! Whoever connects chooses how often, and a node short of files
//! fails each read the same way, so the first such start is said
//! whole and those that follow within [`SAID_EVERY`] for the same
//! socket and error are counted. The count is said by the clock once
//! that time is up, with the last few processes it counted, so a
//! burst that stops is dated within it and whoever was refused inside
//! it finds their process named; where the clock said none, as with
//! no runtime to wait in, the next such start says it first. A node
//! that ends inside that time says no count of what it left unsaid.
//!
//! What is read as a connection is taken up is whatever tells its
//! process from the next to bear its number ([`started_at`]): when
//! it began, where the kernel keeps a folder of processes, and the
//! number the kernel gave that process alone where it keeps none
//! and tells that, as on a Mac. Such a kernel tells no error of a
//! process it tells nothing of, so no line is said of one there.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use tokio::time::Instant;

use super::asker::unit::job;
use super::asker::{self, Processes};

/// What tells the process `pid` from any other to bear its number
/// while the machine runs, read of the kernel `processes` names:
/// when it started, in clock ticks since boot, where a folder of
/// processes is kept; the number the kernel gave it alone where
/// none is kept and the kernel tells that, as on a Mac, which a
/// process keeps through each program it takes up, as it keeps its
/// start; none of a process that has ended, and none where the
/// kernel tells neither.
pub(super) fn started_at(pid: Option<i32>, processes: &Processes) -> Option<u64> {
    match (pid?, processes.kernel()) {
        (pid, Processes::Folder(procs)) => asker::started(procs, pid),
        (pid, Processes::Listed(root)) if job::tells(root) => job::unique(root, pid),
        _ => None,
    }
}

/// Whether the node tells the process at a connection from one that
/// took its number since ([`started_at`]): of a kernel's folder of
/// processes, and of a listing only where the kernel tells the
/// number it gave each process alone. Where it tells neither, the
/// number a process bears is all there is.
pub(super) fn tells_apart(processes: &Processes) -> bool {
    match processes.kernel() {
        Processes::Listed(root) => job::tells(root),
        _ => true,
    }
}

/// How long after a node says that its own read of when a process it
/// took up began failed it says so again, for each socket and each
/// error.
const SAID_EVERY: Duration = Duration::from_secs(60 * 60);

/// How many of the processes left unsaid the count names, the last
/// of them.
const NAMED: usize = 4;

/// What each line is paced by: the folder a node reads processes
/// from, which socket took the connection up and the kernel's number
/// for the error, where it gave one. None of them is the asker's to
/// choose, so whoever connects grows nothing here.
type Key = (PathBuf, &'static str, Option<i32>);

/// What a node said last of one [`Key`], and what it left unsaid
/// since.
struct Lately {
    /// When it was said.
    said: Instant,
    /// The process it was said of.
    pid: i32,
    /// How many more went unsaid since.
    unsaid: u64,
    /// The last [`NAMED`] of those, oldest first.
    last: VecDeque<i32>,
}

impl Lately {
    /// Counts `pid` as one left unsaid.
    fn count(&mut self, pid: i32) {
        self.unsaid = self.unsaid.saturating_add(1);
        if self.last.len() == NAMED {
            self.last.pop_front();
        }
        self.last.push_back(pid);
    }

    /// What the log says of those left unsaid, each a `taken` taken
    /// up, and counts them no more. Nothing where none was.
    fn owed(&mut self, taken: &str) -> Option<String> {
        let unsaid = std::mem::take(&mut self.unsaid);
        let last = std::mem::take(&mut self.last);
        if unsaid == 0 {
            return None;
        }
        let last: Vec<String> = last.iter().map(ToString::to_string).collect();
        Some(format!(
            "{unsaid} more, each a {taken} just taken up, began unread as process {} did, in \
             the hour after that was said, and went unsaid; the last of them by process: {}",
            self.pid,
            last.join(", ")
        ))
    }
}

/// What each node in this process said lately, by [`Key`].
static SAID: Mutex<BTreeMap<Key, Lately>> = Mutex::new(BTreeMap::new());

/// What holds on a connection `taken` took up with no start read of
/// its process, as the line says it: what each socket does with one.
fn holds(taken: &str) -> &'static str {
    if taken == "worker" {
        "what is held to its process is refused, and its presence stands for no hold"
    } else {
        "what is held to its process is refused or weighed as no link's end, and the \
         person's places and sprout are judged on this node's disk"
    }
}

/// Says by the clock what `key` left unsaid, once [`SAID_EVERY`] is
/// up since its line: nothing where a later line took its place, or
/// where no runtime runs to wait in.
fn owe(key: Key, at: Instant) {
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    runtime.spawn(async move {
        tokio::time::sleep_until(at).await;
        let owed = {
            let mut lately = SAID
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            lately
                .get_mut(&key)
                .filter(|one| Instant::now().saturating_duration_since(one.said) >= SAID_EVERY)
                .and_then(|one| one.owed(key.1))
        };
        if let Some(owed) = owed {
            said!("{owed}");
        }
    });
}

/// [`super::started_at`] of the process at the other end of a
/// connection as it is taken up, `taken` saying which socket's: a
/// start the node's own read failed at is said in its log with the
/// error, once in [`SAID_EVERY`] for each socket and error, since
/// nothing else tells a node short of files from a process that had
/// gone, and the line says what then holds on that connection at
/// that socket. Those that follow inside that time are counted, and
/// the count is said once it is up. One that had gone is no fault
/// and is not said. The line says nothing mends it: a node still
/// short of files reads the next connection no better.
pub(super) fn start_taken(pid: i32, processes: &Processes, taken: &'static str) -> Option<u64> {
    let Processes::Folder(procs) = processes.kernel() else {
        return started_at(Some(pid), processes);
    };
    let error = match asker::start(procs, pid) {
        Ok(started) => return started,
        Err(error) => error,
    };
    let now = Instant::now();
    let key = (procs.clone(), taken, error.raw_os_error());
    let mut lately = SAID
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let owed = match lately.get_mut(&key) {
        Some(one) if now.saturating_duration_since(one.said) < SAID_EVERY => {
            one.count(pid);
            if one.unsaid == 1 {
                owe(key, one.said + SAID_EVERY);
            }
            return None;
        }
        Some(one) => one.owed(taken),
        None => None,
    };
    let said = Lately {
        said: now,
        pid,
        unsaid: 0,
        last: VecDeque::new(),
    };
    lately.insert(key, said);
    drop(lately);
    if let Some(owed) = owed {
        said!("{owed}");
    }
    said!(
        "when process {pid}, a {taken} just taken up, began wasn't read, so on this connection \
         {}: {error}; said once an hour for each socket and error",
        holds(taken)
    );
    None
}
