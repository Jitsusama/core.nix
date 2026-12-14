//! What each held session takes of this machine, as the kernel counts
//! it in the session's control group
//! (`agents.slice/mycelium-pi-<held>.scope`): processor time, memory
//! now and at its peak, bytes read and written, and processes; and the
//! same of the agents' slice whole. Nothing else measures a cell's
//! footprint, and the kernel already keeps these, so they are read
//! rather than sampled from `/proc`.
//!
//! They are read only while a place that shows one is watched: a maker
//! that shows a hold says so ([`Wanted::want`]), a reading follows within
//! a moment and then one each [`PACE`] for as long as makers keep
//! saying so, and the reader sleeps on a condition, with no clock,
//! once they stop. Processors busy are the processor time between two
//! readings over the time between them, so the first reading of a
//! session says none.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long between readings while a place shows a hold.
pub const PACE: Duration = Duration::from_secs(5);

/// How long after a maker last said it shows a hold the reader goes on
/// reading: past two readings, so one making late doesn't stop it.
pub const WANTED_FOR: Duration = Duration::from_secs(12);

/// Where a held session's scope starts its name, and how it ends.
const SCOPE: (&str, &str) = ("mycelium-pi-", ".scope");

/// The slice every held session's scope is in.
const SLICE: &str = "agents.slice";

/// What one control group holds, as its files say it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counted {
    /// Processor time used since it began, in microseconds.
    pub usage_usec: u64,
    /// Memory held now, in bytes.
    pub memory: u64,
    /// The most memory it held, in bytes, where the kernel keeps it.
    pub peak: Option<u64>,
    /// Bytes read from and written to disks since it began.
    pub read: u64,
    pub written: u64,
    /// Processes and threads in it.
    pub pids: u64,
}

/// One reading of the slice and of every scope in it, with when.
#[derive(Debug, Clone)]
pub struct Reading {
    pub at: Instant,
    /// The agents' slice whole; none where this machine has none.
    pub slice: Option<Counted>,
    /// Each held session's scope, by the id mycelium holds it under.
    pub scopes: HashMap<String, Counted>,
}

/// What a session's control group holds now: its counts, and the
/// processors it kept busy since the reading before, as cores, once
/// there are two readings of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Held {
    pub cores: Option<f64>,
    pub counted: Counted,
}

/// The processor time a `cpu.stat` says was used, in microseconds.
#[must_use]
pub fn usage_usec(cpu_stat: &str) -> Option<u64> {
    let line = cpu_stat
        .lines()
        .find_map(|line| line.strip_prefix("usage_usec "))?;
    line.trim().parse().ok()
}

/// The one number a file such as `memory.current` holds.
#[must_use]
pub fn number(text: &str) -> Option<u64> {
    text.trim().parse().ok()
}

/// The bytes an `io.stat` says were read and written, over every disk.
#[must_use]
pub fn io_bytes(io_stat: &str) -> (u64, u64) {
    let fields = io_stat.split_ascii_whitespace();
    fields.fold((0, 0), |(read, written), field| {
        let bytes = |lead: &str| {
            field
                .strip_prefix(lead)
                .and_then(|count| count.parse::<u64>().ok())
        };
        (
            read + bytes("rbytes=").unwrap_or(0),
            written + bytes("wbytes=").unwrap_or(0),
        )
    })
}

/// What the control group at `folder` holds; none where it has no
/// processor time to read, as once its session has gone.
#[must_use]
pub fn counted(folder: &Path) -> Option<Counted> {
    // A file not there holds nothing: a scope goes with its session
    // between the slice being listed and its files being read, and an
    // older kernel writes no `memory.peak`.
    let read = |file: &str| fs::read_to_string(folder.join(file)).ok();
    let (read_bytes, written) = read("io.stat").map_or((0, 0), |stat| io_bytes(&stat));
    Some(Counted {
        usage_usec: usage_usec(&read("cpu.stat")?)?,
        memory: read("memory.current").and_then(|text| number(&text))?,
        peak: read("memory.peak").and_then(|text| number(&text)),
        read: read_bytes,
        written,
        pids: read("pids.current")
            .and_then(|text| number(&text))
            .unwrap_or(0),
    })
}

/// The agents' slice of the account this daemon runs for, from the
/// control group the daemon itself is in (`/proc/self/cgroup`'s line),
/// under `root`, where the kernel mounts them (`/sys/fs/cgroup`): the
/// slice stands beside whatever the account's manager runs.
#[must_use]
pub fn slice_under(root: &Path, own_cgroup: &str) -> Option<PathBuf> {
    let own = own_cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::/"))?;
    let mut folder = root.to_path_buf();
    for part in own.split('/') {
        folder.push(part);
        // The account's manager is `user@<uid>.service`; its slices are
        // its children.
        if part.starts_with("user@") && part.ends_with(".service") {
            return Some(folder.join(SLICE));
        }
    }
    None
}

/// One reading of the slice at `slice`, at `at`.
#[must_use]
pub fn reading(slice: &Path, at: Instant) -> Reading {
    let entries = fs::read_dir(slice).into_iter().flatten().flatten();
    let scopes = entries.filter_map(|entry| {
        let name = entry.file_name().into_string().ok()?;
        let held = name.strip_prefix(SCOPE.0)?.strip_suffix(SCOPE.1)?;
        Some((held.to_owned(), counted(&entry.path())?))
    });
    Reading {
        at,
        slice: counted(slice),
        scopes: scopes.collect(),
    }
}

/// The processors kept busy between two counts of processor time,
/// `between` apart, as cores; none where no time passed or the count
/// began again.
#[must_use]
pub fn cores(before: u64, after: u64, between: Duration) -> Option<f64> {
    // The kernel counts processor time in microseconds.
    let used = Duration::from_micros(after.checked_sub(before)?);
    (!between.is_zero()).then(|| used.as_secs_f64() / between.as_secs_f64())
}

/// Whether a place shows a hold, as its maker last said, shared between
/// the loop that makes and the reader's thread.
#[derive(Debug, Default)]
pub struct Wanted {
    last: Mutex<Option<Instant>>,
    /// When the run of makers saying so that `last` is of began: the
    /// reader was asked to read from then, having rested before it.
    since: Mutex<Option<Instant>>,
    said: Condvar,
}

impl Wanted {
    /// A maker shows a hold at `now`, so the reader reads on.
    pub fn want(&self, now: Instant) {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if !Self::wanted(*last, now) {
            *self.since.lock().unwrap_or_else(PoisonError::into_inner) = Some(now);
        }
        *last = Some(now);
        drop(last);
        self.said.notify_all();
    }

    /// Whether a maker showed a hold within [`WANTED_FOR`] of `now`, so
    /// the reader reads on.
    #[must_use]
    pub fn wanted_at(&self, now: Instant) -> bool {
        let last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        Self::wanted(*last, now)
    }

    /// Since when makers have shown a hold without a rest between, where
    /// one did within [`WANTED_FOR`] of `now`: what the reader holds was
    /// asked of it then, and none where nothing is asked of it now.
    #[must_use]
    pub fn wanted_since(&self, now: Instant) -> Option<Instant> {
        if !self.wanted_at(now) {
            return None;
        }
        *self.since.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether a maker said so within [`WANTED_FOR`] of `now`.
    fn wanted(last: Option<Instant>, now: Instant) -> bool {
        last.is_some_and(|last| now.saturating_duration_since(last) < WANTED_FOR)
    }

    /// Waits until a maker shows a hold, for as long as that takes.
    pub(crate) fn wait_until_wanted(&self) {
        let last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let unwanted = |last: &mut Option<Instant>| !Self::wanted(*last, Instant::now());
        drop(self.said.wait_while(last, unwanted));
    }
}

/// Reads the slice each [`PACE`] while `wanted` says a place shows a
/// hold, handing each reading to `tell`, until `tell` says its hearer
/// has gone. Its own thread's.
pub fn read_while_wanted(slice: &Path, wanted: &Arc<Wanted>, tell: impl Fn(Reading) -> bool) {
    loop {
        wanted.wait_until_wanted();
        if !tell(reading(slice, Instant::now())) {
            return;
        }
        std::thread::sleep(PACE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of this case's own for a slice, emptied first.
    fn scratch(case: &str) -> PathBuf {
        let name = format!("agents-holds-{case}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    const CPU_STAT: &str = "usage_usec 1250000\nuser_usec 1000000\nsystem_usec 250000\n";

    fn group(folder: &Path, usage: u64, memory: u64) {
        fs::create_dir_all(folder).expect("the group's folder is made");
        let write = |file: &str, text: String| {
            fs::write(folder.join(file), text).expect("the group's file is written");
        };
        write("cpu.stat", format!("usage_usec {usage}\nuser_usec 1\n"));
        write("memory.current", format!("{memory}\n"));
        write("memory.peak", format!("{}\n", memory * 2));
        write("pids.current", "7\n".to_owned());
        write(
            "io.stat",
            "8:0 rbytes=100 wbytes=40 rios=3 wios=2\n259:0 rbytes=5 wbytes=60\n".to_owned(),
        );
    }

    #[test]
    fn each_file_is_read_as_the_kernel_writes_it() {
        assert_eq!(usage_usec(CPU_STAT), Some(1_250_000));
        assert_eq!(
            usage_usec("user_usec 5\n"),
            None,
            "no usage is none, never 0"
        );
        assert_eq!(number("2147483648\n"), Some(2_147_483_648));
        assert_eq!(number("max\n"), None, "a limit that is no number is none");
        let io = "8:0 rbytes=100 wbytes=40 rios=3\n259:0 rbytes=5 wbytes=60\n";
        assert_eq!(io_bytes(io), (105, 100), "every disk's bytes together");
        assert_eq!(
            io_bytes(""),
            (0, 0),
            "a group that did no reading or writing"
        );
    }

    #[test]
    fn the_slice_stands_under_the_accounts_own_manager() {
        let own = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/agents.service\n";
        let slice = slice_under(Path::new("/sys/fs/cgroup"), own);
        let want = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/agents.slice";
        assert_eq!(slice, Some(PathBuf::from(want)));
        let system = "0::/system.slice/agents.service\n";
        assert_eq!(
            slice_under(Path::new("/sys/fs/cgroup"), system),
            None,
            "a daemon no account's manager runs has no slice to read"
        );
    }

    #[test]
    fn a_reading_holds_the_slice_and_each_held_sessions_scope() {
        let folder = scratch("reading");
        let slice = folder.join(SLICE);
        group(&slice, 9_000_000, 5_000_000_000);
        group(
            &slice.join("mycelium-pi-e97304ff.scope"),
            2_000_000,
            1_500_000_000,
        );
        group(&slice.join("another.service"), 1, 1);
        // A scope whose session has gone has no files left to read.
        fs::create_dir_all(slice.join("mycelium-pi-gone0000.scope")).expect("an empty scope");
        let read = reading(&slice, Instant::now());
        let whole = read.slice.expect("the slice is read");
        assert_eq!((whole.usage_usec, whole.memory), (9_000_000, 5_000_000_000));
        let held: Vec<&String> = read.scopes.keys().collect();
        assert_eq!(held, ["e97304ff"], "only a held session's scope, by its id");
        let scope = read.scopes["e97304ff"];
        assert_eq!(scope.peak, Some(3_000_000_000));
        assert_eq!((scope.read, scope.written, scope.pids), (105, 100, 7));
        let _ = fs::remove_dir_all(folder);
    }

    #[test]
    fn a_machine_with_no_slice_reads_nothing() {
        let read = reading(Path::new("/nonexistent/agents.slice"), Instant::now());
        assert_eq!(read.slice, None);
        assert!(read.scopes.is_empty(), "no scope is read where none is");
    }

    #[test]
    fn cores_are_processor_time_over_the_time_between_two_readings() {
        let five = Duration::from_secs(5);
        assert_eq!(
            cores(1_000_000, 11_000_000, five),
            Some(2.0),
            "ten seconds in five"
        );
        assert_eq!(
            cores(11_000_000, 1_000_000, five),
            None,
            "a count that began again"
        );
        assert_eq!(cores(1, 2, Duration::ZERO), None, "no time between them");
    }

    #[test]
    fn a_hold_is_wanted_only_for_a_while_after_a_maker_says_so() {
        let now = Instant::now();
        assert!(!Wanted::wanted(None, now), "no maker has said so");
        assert!(
            Wanted::wanted(Some(now), now + Duration::from_secs(11)),
            "eleven seconds after a maker said so"
        );
        assert!(
            !Wanted::wanted(Some(now), now + WANTED_FOR),
            "it stops once none does"
        );
    }

    #[test]
    fn the_reader_reads_once_wanted_and_ends_when_its_hearer_has_gone() {
        let folder = scratch("reader");
        let slice = folder.join(SLICE);
        group(&slice, 1, 1);
        let wanted = Arc::new(Wanted::default());
        let (told, heard) = std::sync::mpsc::channel();
        let reader = {
            let wanted = Arc::clone(&wanted);
            std::thread::spawn(move || {
                read_while_wanted(&slice, &wanted, |reading| {
                    let _ = told.send(reading);
                    false
                });
            })
        };
        // Long enough for a reader that didn't wait to have read; one
        // slow to start can only pass this, never fail it.
        let unwanted = heard.recv_timeout(Duration::from_millis(100));
        assert!(
            unwanted.is_err(),
            "nothing is read while no place shows a hold"
        );
        wanted.want(Instant::now());
        let read = heard.recv_timeout(Duration::from_secs(30));
        assert!(read.is_ok(), "it reads once a maker shows one: {read:?}");
        reader
            .join()
            .expect("the reader ends once its hearer has gone");
        assert_eq!(heard.try_iter().count(), 0, "having read the once");
        let _ = fs::remove_dir_all(folder);
    }
}
