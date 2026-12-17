//! What the net keeps between runs, in its state folder
//! (`~/.local/state/net` unless `MERGE_NET_STATE` names another), so it
//! carries on where it was after a restart or a reboot:
//!
//! - `state.json`: the last head every changed check passed at, which the
//!   next head is compared with, and the last head it finished looking at.
//! - `quick.json`: the last head the quick look ran every changed check
//!   but the VM tests at, which its next look compares main's head with.
//! - `results.jsonl`: a line for each run of a check at a commit, with its
//!   exit, its log and the seconds it took, so no check that passed at a
//!   commit runs there again, and a round starts its longest checks first.
//!   A failure a quarantine excused is `passed` for blame and `excused`
//!   too; lines before 19 November lack `excused`, and there a `passed`
//!   with a `code` other than 0 says the same. A pass that ended 0 says
//!   whether its run `built` anything (`watch/built.rs`): one that
//!   built nothing says nothing of how long its check runs, and lines
//!   before 8 December lack the mark.
//! - `hold.json`: while a merge broke a test that hasn't passed at a head
//!   of main since, the test and the bad commit, which a switch reads to
//!   stay put; a hold on another test that it took the place of is kept
//!   behind it.
//! - `unwritten.json`: each failure of a held test still owed to its
//!   hold, a test, a head and when it was first owed, until a write of
//!   the hold places it or a day gives it up.
//! - `mac-unweighed.json`: since which head main has moved files a
//!   Mac's checks read in merges the net asked no Mac to compare, for a
//!   reader; nothing clears it yet (`macs.rs`).
//! - `unsettled.json`: a held test whose search couldn't tell which merge
//!   broke it, kept like a hold but leaving switches alone.
//! - `already-runs.json`: a hold whose bad merge the machine already runs,
//!   kept like a hold but leaving switches alone, since holding them keeps
//!   only fixes off the machine.
//! - `answers.jsonl`: a line for each hold, run again and pass `ready`
//!   answered, with the files it turned on (`answers.rs`).
//! - `findings/`: a file for each failure, for a session to tell its owner.
//! - `logs/`: each run's log, kept three days within a budget of bytes,
//!   and the net's own in `net.log`.
//! - `core/`: the net's own checkout of the repository it watches.
//! - `drv/`: the derivation each check builds at a commit, named
//!   `<commit>-<check>`, so a search evaluates each once.
//! - `pin-caches/`: a fetcher cache for each ask `ready` makes of Nix
//!   about a pin, gone when the ask ends; one an ask ended early left
//!   goes at the next ask or round, an hour on (`earlier/pins/afresh.rs`).
//! - `first-weighed/`: when `ready` first weighed a VM test's pass
//!   that may stand at a head behind main, a file for each head; one goes three hours
//!   on, as the next head's is kept (`ready/carried.rs`).
//! - `passes/first-weighed/`: the same of a gate's pass that may stand
//!   at the merge with none of its checks built, kept apart so it
//!   begins no VM test's count (`ready/weighed/pass.rs`).
//! - `through.jsonl`: a line for each weighing, pass or yes that held past a
//!   move of main, and each move that met a harness head's gate (`ready/weighed.rs`).
//! - `left.jsonl`: a line for each yes `ready` said on a pass that
//!   main's moves left stale, where git merges the two with no
//!   conflict, with the main, what it moved and how many paths the
//!   change took away (`ready/once.rs`).
//! - `weighed/`: the main at which `ready` last built the checks a
//!   head's stale pass named, with their names and the program that
//!   built them, a file for each head, so they aren't built again
//!   while main moves nothing that reaches the change; one speaks for
//!   a day, and goes as the next head's is kept (`ready/weighed.rs`).
//! - `pause`: while it's there, the net starts nothing.
//! - `at-once.json`: the count of VM tests the net last started at, and
//!   what was wrong with the count its environment said, for `status`.
//! - `elsewhere.json`: the tests whose runs go to another machine, and
//!   how, written by the machine's keeper; and `elsewhere/`, a note for
//!   each commit and test whose first run was asked of one, and `late`,
//!   when a run last wasn't back in time (`elsewhere.rs`).
//!
//! Long because what keeps a log, a head held, a job, a finding or an
//! excused run, is read from those same files, so the budget that ages
//! logs out reads them beside the code that writes them.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, ThreadId};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use journal::{Lines, names, sought};

mod holds;
mod journal;

/// The net's state folder and what it holds.
pub struct State {
    pub root: PathBuf,
    /// How many VM tests a round runs at once: `watch::AT_ONCE`, or the
    /// count the net's environment said as it started (`watch::take_count`).
    /// It's carried here rather than read where it's used, so each reader
    /// takes the one count, and a test runs a round at another.
    pub at_once: usize,
    /// A lock for each check at a commit, which whatever runs it holds, so
    /// a round and a search asking for the same runs share them. On
    /// 10 November the round at 7ee4bf22 ran vm-desktop-looks twice more
    /// while a search's two runs of it there still went, about 35 minutes
    /// each, and the round ended only with the last.
    turns: Mutex<HashMap<(String, String), Turn>>,
    writer: Mutex<Writer>,
    /// Held while a finding is looked for and written (`find`), so of two
    /// threads finding the same thing at once the second sees the first's.
    finding: Mutex<()>,
}

/// Who writes the hold now, and whether that write only builds, before
/// anything it decided lands.
#[derive(Default)]
pub struct Writer {
    by: Option<ThreadId>,
    building: bool,
}

/// The writer let go when a write ends, however it ends.
struct Written<'a>(&'a Mutex<Writer>);

impl Drop for Written<'_> {
    fn drop(&mut self) {
        *locked(self.0) = Writer::default();
    }
}

fn locked(writer: &Mutex<Writer>) -> MutexGuard<'_, Writer> {
    writer.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What whoever runs a check at a commit holds while it does.
pub type Turn = Arc<Mutex<()>>;

/// How a run of a check at a commit ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ran {
    Passed,
    Failed,
    /// Stopped before it ended, for running too long or going silent, so
    /// it says nothing of the test.
    Stalled,
}

impl State {
    /// The folder `MERGE_NET_STATE` names, or `~/.local/state/net`.
    pub fn from_env() -> Self {
        let root = std::env::var_os("MERGE_NET_STATE")
            .filter(|folder| !folder.is_empty())
            .map_or_else(
                || {
                    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                        .join(".local/state/net")
                },
                PathBuf::from,
            );
        Self::at(root)
    }

    /// The state kept in `root`.
    pub fn at(root: PathBuf) -> Self {
        Self {
            root,
            at_once: crate::watch::AT_ONCE,
            turns: Mutex::default(),
            writer: Mutex::default(),
            finding: Mutex::default(),
        }
    }

    /// Run `write` as the one write to the hold, whose builds `building`
    /// marks. The caller holds the write's own lock.
    pub fn writing<R>(&self, write: impl FnOnce() -> R) -> R {
        locked(&self.writer).by = Some(thread::current().id());
        let _written = Written(&self.writer);
        write()
    }

    /// Run `runs`, a write's builds before anything it decided lands, so a
    /// net leaving may end during them: the job stays on disk and the next
    /// build takes it up again. A build outside the write marks nothing,
    /// since the write may be landing meanwhile. On 17 November a net told
    /// at 00:45 that another build was installed waited to 01:37 on a Mac
    /// revert's comparison inside its write, testing nothing meanwhile.
    pub fn building<R>(&self, runs: impl FnOnce() -> R) -> R {
        let mine = {
            let mut writer = locked(&self.writer);
            let mine = writer.by == Some(thread::current().id());
            writer.building |= mine;
            mine
        };
        let ran = runs();
        if mine {
            // A net leaving holds the writer as it ends, so the write
            // goes no further than its builds.
            locked(&self.writer).building = false;
        }
        ran
    }

    /// The writer, held, while the write to the hold only builds; whoever
    /// holds it may end the net there.
    pub fn only_building(&self) -> Option<MutexGuard<'_, Writer>> {
        let writer = locked(&self.writer);
        writer.building.then_some(writer)
    }

    /// The lock whoever runs `check` at `commit` holds while it does.
    pub fn turn(&self, commit: &str, check: &str) -> Turn {
        self.turns
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry((commit.to_owned(), check.to_owned()))
            .or_default()
            .clone()
    }

    /// Make the folders it writes into.
    pub fn make(&self) -> Result<(), String> {
        for folder in ["findings", "logs", "settling"] {
            fs::create_dir_all(self.root.join(folder))
                .map_err(|error| format!("making {}: {error}", self.root.join(folder).display()))?;
        }
        Ok(())
    }

    pub fn hold_file(&self) -> PathBuf {
        self.root.join("hold.json")
    }

    pub fn paused(&self) -> bool {
        self.root.join("pause").exists()
    }

    /// Where a run of `check` at `commit`, its `attempt`th, logs.
    pub fn log(&self, commit: &str, check: &str, attempt: u32) -> PathBuf {
        self.root
            .join("logs")
            .join(format!("{}-{check}-{attempt}.log", short(commit)))
    }

    /// Remove each run's log last written more than `LOGS_KEPT` before
    /// `now`, leaving `net.log`, and say how many went. Nothing removed
    /// them before: by 11 November the folder held 8,737 logs, 12 GiB,
    /// growing by about 2 GiB a day on a disk three quarters full. Of
    /// those left, the newest are kept while they fit in `budget` bytes
    /// and the rest go too, since three days alone grew to 14 GiB; but
    /// never a log under `LOGS_READ` old, nor one of a head the net
    /// still holds, which it reads back to judge a test at a round's base
    /// or to tell an owner what a search found, nor one of a merge a kept
    /// job still settles or a finding names, which its owner is told to
    /// read: a Mac's failure a day before its finding is otherwise past
    /// `LOGS_READ` by the time it's told, on the busy days it's told on.
    /// Nor one of each check's newest few failures a quarantine excused
    /// ([`EXCUSED_KEPT`]), which makes no finding
    /// but is what its entry's owner reads to name a case's cause: the
    /// closed row's three failures of 20 to 22 November went for the
    /// budget, so theirs couldn't be named.
    pub fn age_out_logs(&self, now: SystemTime, budget: u64) -> Aged {
        let mut aged = Aged::default();
        let Ok(entries) = fs::read_dir(self.root.join("logs")) else {
            return aged;
        };
        let (passed, seen) = self.heads();
        let held: Vec<String> = [passed, seen, self.under_way()]
            .into_iter()
            .flatten()
            .chain(
                self.settling()
                    .iter()
                    .filter_map(|job| job["merge"].as_str().map(str::to_owned)),
            )
            .map(|head| format!("{}-", short(&head)))
            .collect();
        let told: HashSet<PathBuf> = self
            .logs_found()
            .into_iter()
            .chain(self.excused())
            .collect();
        let mut kept = Vec::new();
        for entry in entries.flatten() {
            if entry.file_name() == "net.log" {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let Ok(written) = meta.modified() else {
                continue;
            };
            if now.duration_since(written).is_ok_and(|age| age > LOGS_KEPT) {
                aged.old += usize::from(fs::remove_file(entry.path()).is_ok());
            } else {
                kept.push((written, meta.len(), entry.path()));
            }
        }
        kept.sort_by_key(|(written, _, _)| std::cmp::Reverse(*written));
        let mut size = 0;
        for (written, bytes, path) in kept {
            size += bytes;
            let young = !now
                .duration_since(written)
                .is_ok_and(|age| age >= LOGS_READ);
            let named = path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| held.iter().any(|head| name.starts_with(head)))
                || told.contains(&path);
            if size > budget && !young && !named {
                aged.over += usize::from(fs::remove_file(path).is_ok());
            }
        }
        aged
    }

    /// The head the next is compared with, and the last one looked at.
    pub fn heads(&self) -> (Option<String>, Option<String>) {
        let read = read_json(&self.root.join("state.json"));
        let field = |name: &str| {
            read.as_ref()
                .and_then(|state| state[name].as_str().map(str::to_owned))
        };
        (field("passed"), field("seen"))
    }

    /// The head a round began on and hasn't finished, until `set_heads`.
    pub fn under_way(&self) -> Option<String> {
        read_json(&self.root.join("state.json"))
            .and_then(|state| state["round"].as_str().map(str::to_owned))
    }

    /// Write down that a round begins on `head`, keeping the heads.
    pub fn begin(&self, head: &str) -> Result<(), String> {
        let path = self.root.join("state.json");
        let mut written = read_json(&path).unwrap_or_else(|| json!({}));
        written["round"] = json!(head);
        write_json(&path, &written)
    }

    /// Write down the heads, which ends any round under way.
    pub fn set_heads(&self, passed: &str, seen: &str) -> Result<(), String> {
        write_json(
            &self.root.join("state.json"),
            &json!({ "passed": passed, "seen": seen, "at": now() }),
        )
    }

    /// Write down that a hold on the machine starts nothing now, and why,
    /// for cadence: it waits out what a hold stops, a switch or a round,
    /// and counts from the hold's end, since on 13 November it said three
    /// merges weren't on and the net was six hours behind under a hold
    /// that stopped both from 09:55 to 15:47. It keeps `since`, when the
    /// net was first seen held, whatever held it (`held_since`), so cadence
    /// can say when holds have stopped the net too long while main moves,
    /// and `from`, the mesh address of the session whose hold stops it now,
    /// so cadence can ask them; null where no session's does, as for a
    /// pause file. A new holder keeps `since` and changes `from`, so an ask
    /// made once per `since` alone never reaches the new holder, and one
    /// that names its silence names the old holder's; an asker keys on
    /// both.
    /// `since` counts the time the net starts nothing: a round already
    /// running when a hold lands writes it as it ends.
    pub fn held(&self, why: &str, from: Option<&str>) -> Result<(), String> {
        let file = self.root.join("held.json");
        let at = now();
        let since = held_since(read_json(&file).as_ref(), at);
        write_json(
            &file,
            &json!({ "at": at, "why": why, "since": since, "from": from }),
        )
    }

    /// Write down the count this net runs at, and what was `wrong` with
    /// the one its environment said, for `merge-net status` to say: it is
    /// another process, with another environment, and the net's log says
    /// the count once, as the net starts, under every round since.
    pub fn set_count(&self, wrong: Option<&str>) -> Result<(), String> {
        write_json(
            &self.root.join("at-once.json"),
            &json!({ "count": self.at_once, "wrong": wrong, "at": now() }),
        )
    }

    /// The count the net last started at, and what was wrong with the one
    /// its environment said, if a net has written either down.
    pub fn count(&self) -> Option<(u64, Option<String>)> {
        let kept = read_json(&self.root.join("at-once.json"))?;
        let wrong = kept["wrong"].as_str().map(str::to_owned);
        Some((kept["count"].as_u64()?, wrong))
    }

    /// The last head the quick look ran its checks at, if any.
    pub fn quick(&self) -> Option<String> {
        read_json(&self.root.join("quick.json"))
            .and_then(|quick| quick["head"].as_str().map(str::to_owned))
    }

    /// Write down the head the quick look ran its checks at.
    pub fn set_quick(&self, head: &str) -> Result<(), String> {
        write_json(
            &self.root.join("quick.json"),
            &json!({ "head": head, "at": now() }),
        )
    }

    /// Each failure of a held test not yet written to its hold
    /// (`Settler::owe`). A list that doesn't read is said, since nothing
    /// of it is then written. So is each entry that doesn't, by what it
    /// holds, and the file is written again without them: left there,
    /// they were said by every build that owed nothing else.
    pub fn unwritten(&self) -> Vec<Owed> {
        let unread = |why: &str| {
            self.say(&format!(
                "what was owed the holds doesn't read, so nothing of it is written: {why}"
            ));
            Vec::new()
        };
        let text = match fs::read_to_string(self.root.join("unwritten.json")) {
            Ok(text) => text,
            // No file is nothing owed.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
            Err(error) => return unread(&error.to_string()),
        };
        let Ok(Value::Array(kept)) = serde_json::from_str(&text) else {
            return unread("it is no list");
        };
        let read: Vec<Owed> = kept.iter().filter_map(owed_in).collect();
        let unread: Vec<String> = kept
            .iter()
            .filter(|entry| owed_in(entry).is_none())
            .map(|entry| entry.to_string().chars().take(200).collect())
            .collect();
        if !unread.is_empty() {
            self.say(&format!(
                "entries of what was owed the holds don't read: {}, and nothing of them is \
                 written: {}",
                unread.len(),
                unread.join("; ")
            ));
        }
        // A time filled in, or brought back to now, is kept as it was
        // read: in memory alone, each build read it anew and counted
        // its day again, so a net replaced within the day never gave
        // the failure up.
        let refilled = kept
            .iter()
            .any(|entry| entry["at"].as_u64().is_none_or(|at| at > now()));
        if (!unread.is_empty() || refilled)
            && let Err(why) = self.set_unwritten(&read)
        {
            self.say(&format!(
                "what was owed the holds stays on disk as it was, not as it was read: {why}"
            ));
        }
        read
    }

    /// Keep the failures not yet written to their holds for the build
    /// after this one, or no file once there are none.
    pub fn set_unwritten(&self, owed: &[Owed]) -> Result<(), String> {
        let path = self.root.join("unwritten.json");
        if owed.is_empty() {
            return match fs::remove_file(&path) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    Err(format!("removing {}: {error}", path.display()))
                }
                _ => Ok(()),
            };
        }
        let owed: Vec<Value> = owed
            .iter()
            .map(|owed| json!({ "test": owed.test, "head": owed.head, "at": owed.at }))
            .collect();
        write_json(&path, &json!(owed))
    }

    /// Each run of `check` at `commit` so far, oldest first.
    pub fn runs(&self, commit: &str, check: &str) -> Vec<Ran> {
        let mut lines = self.results_naming(commit);
        let runs = runs_in(lines.by_ref(), commit, check);
        if lines.failed() { Vec::new() } else { runs }
    }

    /// The results journal's lines, read one at a time rather than whole.
    /// It held 119,000 lines in 31 MB by 24 November, and a search asks
    /// for each commit's runs in turn. Read whole on each of the watch's
    /// threads, a copy of it apiece, the watch held 2.2 GB that day across
    /// some 35 of glibc's arenas, and its unit had peaked at 4.8 GB. A line
    /// that isn't UTF-8 is read as near as it can be, hiding no line after
    /// it.
    fn results(&self) -> Lines<impl FnMut(&[u8]) -> bool> {
        self.lines(|_| true)
    }

    /// The journal's lines that `keep` takes, as text.
    fn lines<F: FnMut(&[u8]) -> bool>(&self, keep: F) -> Lines<F> {
        Lines::open(&self.root, keep)
    }

    /// The journal's lines that could be of `commit`'s runs: any naming it
    /// anywhere, so only those are decoded and parsed, the rest passed over
    /// as the bytes they were read as.
    fn results_naming(&self, commit: &str) -> Lines<impl FnMut(&[u8]) -> bool + use<>> {
        let sought = sought(commit);
        self.lines(move |line| names(line, sought.as_deref()))
    }

    /// The logs of `check`'s runs at `commit` that failed but counted as
    /// passed, since main's list as it was then excused what failed.
    pub fn excused_logs(&self, commit: &str, check: &str) -> Vec<PathBuf> {
        let mut lines = self.results_naming(commit);
        let logs = lines
            .by_ref()
            .filter_map(|line| serde_json::from_str::<Value>(&line).ok())
            .filter(|line| line["commit"] == commit && line["check"] == check)
            .filter(|line| {
                line["passed"] == true && line["code"].as_i64().is_some_and(|code| code != 0)
            })
            .filter_map(|line| line["log"].as_str().map(PathBuf::from))
            .collect();
        if lines.failed() { Vec::new() } else { logs }
    }

    pub fn record(
        &self,
        commit: &str,
        check: &str,
        ran: Ran,
        code: Option<i32>,
        log: &Path,
        seconds: u64,
    ) -> Result<(), String> {
        let mut line = ran_line(commit, check, ran, code, log, seconds);
        if ran == Ran::Passed && code == Some(0) {
            line["built"] = true.into();
        }
        append(&self.root.join("results.jsonl"), &line)
    }

    /// Keep that `check` passed at `commit` in `seconds` by a run that
    /// built nothing (`watch/built.rs`): a pass as any other to whoever
    /// asks what the check came to, and one `lasted` leaves out.
    pub fn record_unbuilt(
        &self,
        commit: &str,
        check: &str,
        log: &Path,
        seconds: u64,
    ) -> Result<(), String> {
        let mut line = ran_line(commit, check, Ran::Passed, Some(0), log, seconds);
        line["built"] = false.into();
        append(&self.root.join("results.jsonl"), &line)
    }

    /// How many seconds each check takes, by check: the middle of its
    /// newest [`NEWEST`] passes known to have built something, by how
    /// long they took, and the longer middle of an even count. A pass
    /// says how long the net waited for it, which is seconds where its
    /// run built nothing, and more than the check takes where builders
    /// were busy.
    ///
    /// A check with fewer than [`KNOWN`] such passes is read as every
    /// check was before a pass said what it built: by its passes not
    /// known to have built nothing, leaving out each that took under a
    /// third of the longest of its newest [`AMONG`] (`middle`).
    ///
    /// On 8 December vm-desktop-keeps-pace, 24 minutes long, was run
    /// again at a head it had passed at and took 5 s; read by its
    /// newest pass alone, it began last in the next round and that
    /// round stood 22 minutes for it. The round ran under a load of
    /// 168, and fourteen tests passed in fifteen minutes or more that
    /// take ten: the longest of a test's passes would have kept that
    /// figure for each until five passes on.
    pub fn lasted(&self) -> HashMap<String, u64> {
        // A failure may end early, an excused one too, and a stall at its
        // limit, so only a run that passed says how long a check takes.
        let mut lines = self.results();
        let mut newest: HashMap<String, Passes> = HashMap::new();
        let passes = lines
            .by_ref()
            .filter_map(|line| serde_json::from_str::<Value>(&line).ok())
            .filter(|line| line["passed"] == true && line["code"] == 0 && line["built"] != false);
        for line in passes {
            let (Some(check), Some(seconds)) = (line["check"].as_str(), line["seconds"].as_u64())
            else {
                continue;
            };
            let of = newest.entry(check.to_owned()).or_default();
            if line["built"] == true {
                keep(&mut of.built, NEWEST, seconds);
            }
            keep(&mut of.any, AMONG, seconds);
        }
        if lines.failed() {
            return HashMap::new();
        }
        newest
            .into_iter()
            .map(|(check, of)| (check, of.lasted()))
            .collect()
    }

    /// The hold a broken merge put on switching, if one stands.
    /// Where a hold marked `unsettled` is kept. Its search couldn't tell
    /// which merge broke its test, because runs stalled or no builder took
    /// them, so nothing is known to be broken. On 8 November a hold like
    /// that kept every switch off the machine while each run of the test
    /// had only waited in a builder's queue. So it's run again like a hold
    /// but kept apart from `hold.json`, which is all a switch reads.
    fn unsettled_file(&self) -> PathBuf {
        self.root.join("unsettled.json")
    }

    /// Where a hold marked `already_runs` is kept: the machine runs its bad
    /// merge already, so a switch brings it nothing new, and holding one
    /// keeps only the merges after it off the machine.
    fn already_runs_file(&self) -> PathBuf {
        self.root.join("already-runs.json")
    }

    /// Every file a hold is kept in, the one a switch reads first.
    fn hold_files(&self) -> [PathBuf; 3] {
        [
            self.hold_file(),
            self.unsettled_file(),
            self.already_runs_file(),
        ]
    }

    pub fn hold(&self) -> Option<Value> {
        self.hold_files().iter().find_map(|file| read_json(file))
    }

    pub fn set_hold(&self, hold: &Value) -> Result<(), String> {
        let kept = if hold["unsettled"] == true {
            self.unsettled_file()
        } else if hold["already_runs"] == true {
            self.already_runs_file()
        } else {
            self.hold_file()
        };
        write_json(&kept, hold)?;
        self.hold_files()
            .iter()
            .filter(|file| **file != kept)
            .try_for_each(|file| remove(file))
    }

    pub fn clear_hold(&self) -> Result<(), String> {
        self.hold_files().iter().try_for_each(|file| remove(file))
    }

    /// Write a finding for whoever owns what failed, as a file of its own.
    /// A finding of the same kind for the same test at the same commit is
    /// written once, however many rounds look at that commit.
    pub fn find(&self, finding: &Value) -> Result<PathBuf, String> {
        let commit = finding["commit"].as_str().unwrap_or_default();
        let check = finding["test"].as_str().unwrap_or("net");
        let kind = finding["kind"].as_str().unwrap_or_default();
        let _one_at_a_time = self.finding.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(kept) = self.kept(kind, check, commit) {
            return Ok(kept);
        }
        self.find_anew(finding)
    }

    /// Write a finding whatever is written already: for one that tells of
    /// a while, as the net's rounds not ending, which may come again at
    /// the same commit and is then told again.
    pub fn find_anew(&self, finding: &Value) -> Result<PathBuf, String> {
        let commit = finding["commit"].as_str().unwrap_or_default();
        let check = finding["test"].as_str().unwrap_or("net");
        let kind = finding["kind"].as_str().unwrap_or_default();
        let findings = self.root.join("findings");
        let named = format!("{}-{}-{check}", now(), short(commit));
        let path = findings.join(format!("{named}.json"));
        // Two kinds for one test at one commit in one second, as a hold
        // cleared for a test that then fails in quarantine, would write
        // over each other, so the second is named for its kind too. The
        // first takes the name in one step (`whole::write_new`): a round
        // settling a folder's gate and its settler telling who broke the
        // same check write at once, each on a thread of its own.
        if crate::whole::write_new(&path, &json_text(finding)?)? {
            return Ok(path);
        }
        let path = findings.join(format!("{named}-{kind}.json"));
        write_json(&path, finding)?;
        Ok(path)
    }

    /// The logs of the newest [`EXCUSED_KEPT`] runs of each check that a
    /// quarantine excused, as the results journal names them. Only lines
    /// holding `"excused":true`, as `record` writes it, are parsed; one of
    /// a log gone already names nothing kept.
    fn excused(&self) -> Vec<PathBuf> {
        const EXCUSED: &[u8] = b"\"excused\":true";
        let mut lines = self.lines(|line| line.windows(EXCUSED.len()).any(|at| at == EXCUSED));
        let runs: Vec<(String, PathBuf)> = lines
            .by_ref()
            // A line that isn't JSON is one a crash cut short, naming no log.
            .filter_map(|line| serde_json::from_str::<Value>(&line).ok())
            .filter(|line| line["excused"] == true)
            .filter_map(|line| {
                Some((
                    line["check"].as_str()?.to_owned(),
                    PathBuf::from(line["log"].as_str()?),
                ))
            })
            .collect();
        // A journal that can't be read keeps nothing more, as before.
        if lines.failed() {
            return Vec::new();
        }
        // The journal is appended to, so its last lines are each check's
        // newest runs.
        let mut each: HashMap<String, usize> = HashMap::new();
        runs.into_iter()
            .rev()
            .filter(|(check, _)| {
                let kept = each.entry(check.clone()).or_default();
                *kept += 1;
                *kept <= EXCUSED_KEPT
            })
            .map(|(_, log)| log)
            .collect()
    }

    /// The logs the findings name, for their owners to read.
    fn logs_found(&self) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(self.root.join("findings")) else {
            return Vec::new();
        };
        entries
            .filter_map(Result::ok)
            .filter(|entry| is_finding(&entry.path()))
            .filter_map(|entry| read_json(&entry.path()))
            // Only a Mac's: the logs a VM test's finding names age out with
            // the rest, as they did before a day-old finding could name one.
            .filter(|finding| finding["kind"] == "mac-unrun")
            .flat_map(|finding| {
                ["log", "failed_log"]
                    .into_iter()
                    .filter_map(|field| finding[field].as_str().map(PathBuf::from))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Whether a finding of `kind` for `test` at `commit` is written.
    pub fn found(&self, kind: &str, test: &str, commit: &str) -> bool {
        self.kept(kind, test, commit).is_some()
    }

    fn kept(&self, kind: &str, test: &str, commit: &str) -> Option<PathBuf> {
        fs::read_dir(self.root.join("findings"))
            .ok()?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| is_finding(path))
            .find(|path| {
                read_json(path).is_some_and(|finding| {
                    finding["kind"] == kind
                        && finding["test"] == test
                        && finding["commit"] == commit
                })
            })
    }

    /// Keep a job handed to the settler for `test` until it's settled.
    pub fn keep_settling(&self, test: &str, job: &Value) -> Result<(), String> {
        write_json(&self.settling_file(test), job)
    }

    /// Whether a job is kept for `test`.
    pub fn keeps_settling(&self, test: &str) -> bool {
        self.settling_file(test).exists()
    }

    /// Let go of `test`'s job, settled.
    pub fn settled(&self, test: &str) -> Result<(), String> {
        let kept = self.settling_file(test);
        match fs::remove_file(&kept) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("letting go of {}: {error}", kept.display()))
            }
            _ => Ok(()),
        }
    }

    /// Every job kept for the settler.
    pub fn settling(&self) -> Vec<Value> {
        let Ok(entries) = fs::read_dir(self.root.join("settling")) else {
            return Vec::new();
        };
        let mut kept: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .collect();
        kept.sort();
        kept.iter().filter_map(|path| read_json(path)).collect()
    }

    fn settling_file(&self, test: &str) -> PathBuf {
        self.root.join("settling").join(format!("{test}.json"))
    }

    /// Say something in the net's own log, and on its standard error.
    pub fn say(&self, what: &str) {
        say_in(&self.root, what);
    }
}

/// Say something in the net's log under `root`, and on standard error.
pub fn say_in(root: &Path, what: &str) {
    eprintln!("merge-net: {what}");
    let _ = append_line(
        &root.join("logs/net.log"),
        &format!("{} {}", now(), one_line(what)),
    );
}

/// What's said as one line of net.log, whose every line opens with its
/// time: a failed git's hints, said on lines of their own, are joined on
/// to the line before rather than left as lines with no time.
fn one_line(what: &str) -> String {
    what.split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

/// Each run of `check` at `commit` in a results journal's lines.
pub fn runs_in(
    lines: impl IntoIterator<Item = impl AsRef<str>>,
    commit: &str,
    check: &str,
) -> Vec<Ran> {
    lines
        .into_iter()
        .filter_map(|line| serde_json::from_str::<Value>(line.as_ref()).ok())
        .filter(|line| line["commit"] == commit && line["check"] == check)
        .map(|line| {
            if line["passed"] == true {
                Ran::Passed
            } else if line["stalled"] == true {
                Ran::Stalled
            } else {
                Ran::Failed
            }
        })
        .collect()
}

/// How long a run's log is kept. A finding names its log for a session to
/// read, which it does within the day, and a search reads only the logs of
/// the runs it made; three days leaves a weekend's findings readable
/// while they fit in `LOGS_BUDGET`.
const LOGS_KEPT: Duration = Duration::from_hours(72);

/// How long a run's log is kept whatever the budget. A search reads the
/// logs of its merges and their parents, and a settle queued behind
/// others reads those of its head and base, each within hours of the
/// runs; a day covers them, at the cost of a busy day's logs, about
/// 6.5 GiB on 16 November, outgrowing the budget.
const LOGS_READ: Duration = Duration::from_hours(24);

/// How many of each check's newest excused runs keep their logs past the
/// budget: enough for an entry's owner to name a cause, while a test
/// quarantined whole and broken outright, every run of it excused, can't
/// keep them all. On 30 November the net held 16 such logs, 8.7 MB.
const EXCUSED_KEPT: usize = 3;

/// How many of a check's newest passes that built something say how
/// long it takes, by the middle of them (`State::lasted`): five, so
/// that two passes slowed by busy builders change nothing, and a check
/// that came to take more or less reads so at its third such pass.
pub const NEWEST: usize = 5;

/// How many passes known to have built a check needs before they
/// alone say how long it takes: three, the fewest whose middle one
/// slow pass doesn't move. Until then the passes kept before a pass
/// said what it built are read with them, by their length (`AMONG`).
const KNOWN: usize = 3;

/// How many of a check's newest passes its longest is taken from, to
/// tell by length (`SHARE`) the passes that built nothing among those
/// kept before 8 December, which don't say. A search wrote two such
/// for each merge it tried that left its test as it was, twenty-four
/// where it tried twelve, so fewer would hold nothing else after one
/// search. This and `SHARE` go once no check is read by them.
const AMONG: usize = 50;

/// A pass not known to have built that took under one part in so many
/// of its check's longest says nothing of how long the check takes: a
/// third. On 8 December the passes that built nothing took 5 s of a
/// test's 1450. Length tells them poorly, which is why a pass now
/// says what it built: a test of nine minutes passed once in 1750 s
/// and read as that long for fifty passes, and a clippy check took a
/// place behind a round on one pass of 1325 s.
const SHARE: u64 = 3;

/// One check's newest passes, oldest first, by the seconds each took.
#[derive(Default)]
struct Passes {
    /// Those known to have built something, [`NEWEST`] at the most.
    built: VecDeque<u64>,
    /// Those not known to have built nothing, [`AMONG`] at the most.
    any: VecDeque<u64>,
}

impl Passes {
    /// How long the check takes by them (`State::lasted`).
    fn lasted(&self) -> u64 {
        if self.built.len() < KNOWN {
            return middle(&self.any);
        }
        let mut built: Vec<u64> = self.built.iter().copied().collect();
        built.sort_unstable();
        built[built.len() / 2]
    }
}

/// Keep `seconds` as the newest of `passes`, of which `most` are kept.
fn keep(passes: &mut VecDeque<u64>, most: usize, seconds: u64) {
    if passes.len() == most {
        passes.pop_front();
    }
    passes.push_back(seconds);
}

/// The middle of the newest [`NEWEST`] of one check's `passes`, oldest
/// first, that took its share of the longest of them or more: the
/// longer middle of an even count.
fn middle(passes: &VecDeque<u64>) -> u64 {
    let longest = passes.iter().copied().max().unwrap_or(0);
    let mut real: Vec<u64> = passes
        .iter()
        .rev()
        .copied()
        .filter(|seconds| seconds.saturating_mul(SHARE) >= longest)
        .take(NEWEST)
        .collect();
    real.sort_unstable();
    real.get(real.len() / 2).copied().unwrap_or(longest)
}

/// The line kept of a run of `check` at `commit` that came to `ran`.
fn ran_line(
    commit: &str,
    check: &str,
    ran: Ran,
    code: Option<i32>,
    log: &Path,
    seconds: u64,
) -> Value {
    json!({
        "at": now(),
        "commit": commit,
        "check": check,
        "passed": ran == Ran::Passed,
        // A pass that failed, which a quarantine excused, so whoever
        // counts real passes needn't read its code.
        "excused": ran == Ran::Passed && code != Some(0),
        "stalled": ran == Ran::Stalled,
        "code": code,
        "log": log.display().to_string(),
        "seconds": seconds,
    })
}

/// How many bytes of runs' logs are kept, the newest first. Three days
/// of logs grew to 14 GiB by 17 November on a disk 83% full, 13 GiB of
/// them a day or more old, which a session reads seldom.
pub const LOGS_BUDGET: u64 = 3 * 1024 * 1024 * 1024;

/// How many runs' logs a round removed: those over `LOGS_KEPT` old, and
/// those past `LOGS_BUDGET`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Aged {
    pub old: usize,
    pub over: usize,
}

/// A commit's first twelve characters, as names and logs give it.
pub fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

/// The failure owed that `entry` of the kept list says, where it reads
/// as one. One kept with no time, as an earlier build's, or with a time
/// still to come, is owed from now: the day it may stay owed is counted
/// from it, and one in the future never came of age.
fn owed_in(entry: &Value) -> Option<Owed> {
    Some(Owed {
        test: entry["test"].as_str()?.to_owned(),
        head: entry["head"].as_str()?.to_owned(),
        at: entry["at"].as_u64().map_or_else(now, |at| at.min(now())),
    })
}

/// A failure of a held test owed to its hold: the `test`, the `head` it
/// failed at, and when it was first owed, `at`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub test: String,
    pub head: String,
    pub at: u64,
}

/// Remove a file the hold is kept in, which may not be there.
fn remove(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("clearing the hold: {error}"))
        }
        _ => Ok(()),
    }
}

/// The gap between writes of `held.json` at which a hold ended and another
/// began: the net writes it each minute it looks while held. It is
/// cadence's `HELD_FRESH_S` (modules/cadence/src/watch.rs), at which
/// cadence reads the net as free, so the two say the same of a stop.
const HELD_GAP_S: u64 = 180;

/// When the net's stop, held again at `at`, began: when `prior`, the last
/// `held.json`, first saw it held, if it was held less than
/// `HELD_GAP_S` before; otherwise `at`. Whatever held it counts, since on
/// 19 November holds renewed and reworded stopped the net for over three
/// hours, and a stop counted from each rewording would never read long.
fn held_since(prior: Option<&Value>, at: u64) -> u64 {
    // A prior written later than now, or a stop begun after it, is a clock
    // that moved back, and begins the stop now.
    prior
        .filter(|prior| {
            prior["at"]
                .as_u64()
                .and_then(|last| at.checked_sub(last))
                .is_some_and(|gap| gap < HELD_GAP_S)
        })
        .and_then(|prior| prior["since"].as_u64())
        .filter(|since| *since <= at)
        .unwrap_or(at)
}

fn read_json(path: &Path) -> Option<Value> {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
}

/// Write a file whole, so a reader never sees half of it.
fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    crate::whole::write(path, &json_text(value)?)
}

/// Whether a file of the findings folder is a finding: a writer's partial
/// beside one holds the same words for a moment, and is none.
fn is_finding(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == "json")
}

/// A value as the text of a file of its own.
fn json_text(value: &Value) -> Result<String, String> {
    let text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    Ok(text + "\n")
}

fn append(path: &Path, value: &Value) -> Result<(), String> {
    append_line(path, &value.to_string())
        .map_err(|error| format!("writing {}: {error}", path.display()))
}

/// Add `line` to the end of `path` in one write. Two tests ending at once
/// append from two threads, and a line written in pieces, as `writeln!`
/// writes a JSON value, comes out woven into the other.
fn append_line(path: &Path, line: &str) -> std::io::Result<()> {
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(format!("{line}\n").as_bytes())
}

/// The time now, in seconds since the epoch, as every file here gives it.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// A state of a test's own, in a folder taken away when the test passes.
/// A run of the tests made over a hundred and kept them all: by 20
/// November one temporary folder held 3,800 of them. A failing test keeps
/// its folder and says where, so what it wrote can be read.
#[cfg(test)]
pub struct Scratch(State);

#[cfg(test)]
impl Scratch {
    /// A fresh state named `name`. The tests run side by side, so a number
    /// counted for each keeps two that chose the same name from emptying
    /// each other's folder.
    pub fn named(name: &str) -> Self {
        static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let made = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("merge-net-{name}-{}-{made}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let state = State::at(root);
        state.make().expect("a test's state folder");
        Self(state)
    }

    /// This state, running `count` VM tests at once.
    pub fn at_once(mut self, count: usize) -> Self {
        self.0.at_once = count;
        self
    }
}

#[cfg(test)]
impl std::ops::Deref for Scratch {
    type Target = State;

    fn deref(&self) -> &State {
        &self.0
    }
}

#[cfg(test)]
impl Drop for Scratch {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!(
                "the failing test's state is kept in {}",
                self.0.root.display()
            );
        } else {
            let _ = fs::remove_dir_all(&self.0.root);
        }
    }
}

#[cfg(test)]
mod lasting;
#[cfg(test)]
mod tests;
