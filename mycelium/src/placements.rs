//! The node's log of placements: each time it places work, what it knew
//! (the work, every machine's facts and load), how it judged each machine
//! and where the work went, a JSON line each in a file a day. It is what
//! a monitor reads to say whether placement chose well, and what a replay
//! places again under other weights to say whether they would choose
//! better, so it keeps everything placing read rather than only the
//! choice: of work that needs a machine by name, what it read of the
//! machines named, the only ones the work could go to ([`named`]). A
//! machine's facts are a line of their own, said once a day and again
//! as they move, and a placement's line names them ([`once`]), so
//! [`read`] is what reads a day's file as the placements it keeps.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::facts::Machine;
use crate::placement::{Decision, Loads, Miss, Placement, Work};

mod named;
mod once;
pub use once::Lacking;

/// How many days back a day's file of a log kept by the day is kept,
/// counted from the newest, for the logs that let go as this one's does
/// ([`let_go_before`]): two weeks.
pub const KEPT_DAYS: i64 = 14;

/// How many days back a day's file of placements is kept, counted from
/// the newest: three days is enough to tune weights on, and the log is
/// bounded on a disk that may already be filling.
pub const PLACEMENTS_KEPT_DAYS: i64 = 3;

/// How long after an ask that started nothing was kept the next one is,
/// in milliseconds: a minute. Every look at where work would go is such
/// an ask, thousands an hour on a busy node, each a line that says
/// something of every machine; one a minute still shows a monitor how
/// asks were judged through the day. A start is always kept.
const ASK_KEPT_EVERY: i64 = 60_000;

/// One placement, as the node made it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    /// When, as an RFC 3339 time.
    pub at: String,
    /// Whether it placed a start, which then counts as load, or only
    /// answered where work would go.
    pub start: bool,
    /// The work placed.
    pub work: Work,
    /// Every machine's facts, as placing read them and judged over
    /// them: of a run, no room says what a session started there
    /// would lack ([`crate::placement::as_a_run_meets`]), so
    /// deciding again over what is kept answers as the node did.
    /// Read from the line of work that needs a machine by name, the
    /// machines named alone, and so with the loads, with those
    /// refused, and with the decision of one that started nothing
    /// ([`named::alone`]). A line says each by the facts its day
    /// says of it and what moved since ([`once::Moved`]).
    pub machines: Vec<Machine>,
    /// Every machine's load beyond what its room says.
    pub loads: Loads,
    /// The machines refused before they were judged, and why: those whose
    /// ground is looser than the asker's fence, so a replay refuses them
    /// too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<Miss>,
    /// How each machine was judged, and where the work went.
    pub decision: Decision,
}

/// Where a node keeps its placements: a folder of `<date>.jsonl` files,
/// each day's by the machine's own calendar.
#[derive(Debug, Clone)]
pub struct Log {
    folder: PathBuf,
    /// When the last ask that started nothing was kept, by its own `at`
    /// in milliseconds, shared by every clone; none yet reads as the
    /// least there is.
    asked: Arc<AtomicI64>,
    /// The same of the last ask kept that was placed nowhere, counted
    /// apart: a start held for a machine that is gone is asked again
    /// each minute, and would otherwise take the minute's one line
    /// from the asks that were placed, which are the ones a replay
    /// reads.
    nowhere: Arc<AtomicI64>,
    /// Whether this log has let go of old days yet, shared by every
    /// clone: it does as it keeps its first line, since a node started
    /// on a filling disk can't wait for the next day's file.
    let_go: Arc<AtomicBool>,
    /// The facts this log has said today, which each line it keeps
    /// says what moved against, shared by every clone and held while
    /// a line is written, so no line names facts that come after it.
    said: Arc<Mutex<once::Said>>,
}

impl Log {
    /// The log kept in `folder`.
    #[must_use]
    pub fn at(folder: PathBuf) -> Self {
        Self {
            folder,
            asked: Arc::new(AtomicI64::new(i64::MIN)),
            nowhere: Arc::new(AtomicI64::new(i64::MIN)),
            let_go: Arc::new(AtomicBool::new(false)),
            said: Arc::default(),
        }
    }

    /// Whether `record`, an ask that started nothing, is one to keep: the
    /// first, one [`ASK_KEPT_EVERY`] or more after the last kept or as
    /// long before it, as after a clock set back, or one whose time
    /// can't be read. Kept, it is the last from then on, taken in one
    /// step, so of asks judged at once only one is kept. One placed
    /// nowhere is counted apart from those placed, each by its own
    /// last.
    fn ask_due(&self, record: &Record) -> bool {
        let Ok(at) = record.at.parse::<jiff::Timestamp>() else {
            return true;
        };
        let at = at.as_millisecond();
        let apart = |last: i64| at.saturating_sub(last).saturating_abs() >= ASK_KEPT_EVERY;
        // A loop of its own rather than `try_update`, which is newer than
        // the crate's oldest Rust, or `fetch_update`, which is deprecated.
        let kept = match record.decision.placement {
            Placement::Placed { .. } => &self.asked,
            Placement::Pending { .. } | Placement::Refused { .. } => &self.nowhere,
        };
        let mut last = kept.load(Ordering::Acquire);
        while apart(last) {
            let taken = kept.compare_exchange_weak(last, at, Ordering::AcqRel, Ordering::Acquire);
            match taken {
                Ok(_) => return true,
                Err(now) => last = now,
            }
        }
        false
    }

    /// Keeps `record` as [`Log::keep_each`] does, but one that started
    /// nothing only where an ask is due ([`ASK_KEPT_EVERY`]): for an ask
    /// of where work would go. A start is always kept.
    ///
    /// # Errors
    ///
    /// When the folder can't be made or the file written.
    pub fn keep(&self, record: &Record, day: jiff::civil::Date) -> io::Result<()> {
        if !record.start && !self.ask_due(record) {
            return Ok(());
        }
        self.keep_each(record, day)
    }

    /// Keeps `record` as a line of `day`'s file, whatever it started,
    /// whole or as work that names its machine is said
    /// ([`named::alone`]), behind the facts of each machine it says
    /// anew ([`once::Said::tell`]),
    /// letting go of the days more than [`PLACEMENTS_KEPT_DAYS`] before
    /// it when that file is new and as this log keeps its first line:
    /// for work placed to run or to start,
    /// which is kept each time though it counts as no start here.
    ///
    /// # Errors
    ///
    /// When the folder can't be made or the file written.
    pub fn keep_each(&self, record: &Record, day: jiff::civil::Date) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let file = self.folder.join(format!("{day}.jsonl"));
        let first = !self.let_go.swap(true, Ordering::Relaxed);
        if first || !file.exists() {
            let_go_past(&self.folder, day, PLACEMENTS_KEPT_DAYS);
        }
        let named = named::alone(record);
        let record = named.as_ref().unwrap_or(record);
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let (moved, mut lines) = said.tell(&record.machines, day)?;
        serde_json::to_writer(&mut lines, &once::Keeping::of(record, &moved))?;
        lines.push(b'\n');
        // One write, appended, of the facts said anew and the line that
        // names them, so two placements kept at once never interleave.
        let written = OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .and_then(|mut file| file.write_all(&lines));
        if written.is_err() {
            // Facts that may not be in the file are said again.
            said.forget();
        }
        written
    }
}

/// Every placement the log in `folder` keeps in the days from `since`
/// on, in day order, each as its node made it: a line's machines read
/// from the facts its day says of them; and beside them each day's
/// file that holds lines naming facts it doesn't say, for whoever
/// reads to say, since such a line is passed over. A folder not yet
/// made holds none, and a line that doesn't read is passed over, as
/// one cut short by a crash would be.
///
/// # Errors
///
/// When the folder or a day's file can't be read.
pub fn read(folder: &Path, since: jiff::civil::Date) -> io::Result<(Vec<Record>, Vec<Lacking>)> {
    let mut records = Vec::new();
    let mut lacking = Vec::new();
    for path in days_since(folder, since)? {
        let (kept, lacks) = once::day(&path, &fs::read_to_string(&path)?);
        records.extend(kept);
        lacking.extend(lacks);
    }
    Ok((records, lacking))
}

/// The `<date>.jsonl` files in `folder` named for `since` or a later
/// day, in day order, for any log kept by the day. A folder not yet
/// made holds none.
///
/// # Errors
///
/// When the folder can't be read.
pub fn days_since(folder: &Path, since: jiff::civil::Date) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut days: Vec<(jiff::civil::Date, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let day = named_day(&path)?;
            Some((day, path))
        })
        .filter(|&(day, _)| day >= since)
        .collect();
    days.sort();
    Ok(days.into_iter().map(|(_, path)| path).collect())
}

/// The day `path` is named for, where it is a `<date>.jsonl` file.
fn named_day(path: &Path) -> Option<jiff::civil::Date> {
    path.file_name()?
        .to_str()?
        .strip_suffix(".jsonl")?
        .parse()
        .ok()
}

/// Removes each `<date>.jsonl` file in `folder` from more than
/// [`KEPT_DAYS`] before `day`, leaving anything not named as a day.
pub(crate) fn let_go_before(folder: &Path, day: jiff::civil::Date) {
    let_go_past(folder, day, KEPT_DAYS);
}

/// Removes each `<date>.jsonl` file in `folder` from more than `days`
/// before `day`, leaving anything not named as a day and anything so
/// named that is no plain file, a link or a folder, and says each
/// that goes with the bytes it held, so the log tells what a node
/// took off a disk.
fn let_go_past(folder: &Path, day: jiff::civil::Date, days: i64) {
    let oldest = day.saturating_sub(jiff::Span::new().days(days));
    let Ok(entries) = fs::read_dir(folder) else {
        // Unread, nothing is let go; the next new day tries again.
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // What the entry itself is, never what a link leads to.
        let plain = entry.metadata().ok().filter(fs::Metadata::is_file);
        let Some(held) = plain.filter(|_| named_day(&path).is_some_and(|named| named < oldest))
        else {
            continue;
        };
        match fs::remove_file(&path) {
            Ok(()) => said!("{} was let go, {} bytes", path.display(), held.len()),
            // An old day left costs disk, never what the day keeps.
            Err(error) => said!("{} wasn't let go: {error}", path.display()),
        }
    }
}

#[cfg(test)]
mod tests {
    mod gone;
    mod named;
    mod once;
    use super::*;
    use crate::placement::{Judgement, Placement};

    fn record(machine: &str) -> Record {
        Record {
            at: "2026-11-16T01:20:00Z".to_owned(),
            start: true,
            work: Work {
                needs: Vec::new(),
                prefers: Vec::new(),
                tolerates: Vec::new(),
                may_wait: false,
                lasts: None,
                fence: None,
            },
            machines: Vec::new(),
            loads: Loads::new(),
            refused: Vec::new(),
            decision: Decision {
                placement: Placement::Placed {
                    machine: machine.to_owned(),
                    passed: Vec::new(),
                },
                judged: vec![Judgement {
                    machine: machine.to_owned(),
                    qualifies: true,
                    over: false,
                    unheard: false,
                    saturated: false,
                    kept_lively: false,
                    cordoned: false,
                    work_disk_filling: false,
                    preferred: 0,
                    headroom: 2.25,
                    chance: 1.0,
                    filled: false,
                    met: Vec::new(),
                }],
                weights: crate::placement::Weights::STARTING,
            },
        }
    }

    #[test]
    fn a_new_days_file_lets_go_of_days_past_the_third() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let kept = folder.path().join("placements");
        fs::create_dir_all(&kept).expect("the folder");
        for name in [
            "2026-11-12.jsonl",
            "2026-11-13.jsonl",
            "2026-11-14.jsonl",
            "notes.txt",
        ] {
            fs::write(kept.join(name), "").expect("a file");
        }
        let log = Log::at(kept.clone());
        log.keep(&record("kestrel"), jiff::civil::date(2026, 11, 16))
            .expect("kept");
        let mut names: Vec<String> = fs::read_dir(&kept)
            .expect("the folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "2026-11-13.jsonl",
                "2026-11-14.jsonl",
                "2026-11-16.jsonl",
                "notes.txt"
            ],
            "the fourth day back goes; the three and what isn't a day stay"
        );
    }

    #[test]
    fn an_ask_that_starts_nothing_is_kept_once_a_minute_and_a_start_always() {
        // Proves an ask of where work would go, which starts nothing, is
        // kept at most once a minute, and a start always. Each line holds
        // every machine's facts, and each look at where a start would go
        // kept one: 46,285 lines and 6.3 GiB in a day on 4 December.
        let folder = tempfile::tempdir().expect("a temporary folder");
        let log = Log::at(folder.path().join("placements"));
        let day = jiff::civil::date(2026, 11, 16);
        let at = |at: &str, start: bool| Record {
            at: at.to_owned(),
            start,
            ..record("kestrel")
        };
        for (said, start) in [
            ("2026-11-16T01:20:00Z", false),
            ("2026-11-16T01:20:30Z", false),
            ("2026-11-16T01:20:31Z", true),
            ("2026-11-16T01:20:59Z", false),
            ("2026-11-16T01:21:00Z", false),
            // One that lost its turn to a later one, seconds back.
            ("2026-11-16T01:20:45Z", false),
            // A time that can't be read is no reason to lose the line.
            ("soon", false),
            // A clock set back: the minute is counted from there on.
            ("2026-11-16T01:10:00Z", false),
        ] {
            log.keep(&at(said, start), day).expect("kept");
        }
        let kept: Vec<Record> =
            fs::read_to_string(folder.path().join("placements").join("2026-11-16.jsonl"))
                .expect("the day's file")
                .lines()
                .map(|line| serde_json::from_str(line).expect("a record"))
                .collect();
        let kept: Vec<&str> = kept.iter().map(|record| record.at.as_str()).collect();
        assert_eq!(
            kept,
            [
                "2026-11-16T01:20:00Z",
                "2026-11-16T01:20:31Z",
                "2026-11-16T01:21:00Z",
                "soon",
                "2026-11-16T01:10:00Z"
            ],
            "the first ask, the start, the ask a minute after the first, the one whose \
             time can't be read and the one from a clock set back"
        );
    }

    #[test]
    fn a_logs_first_line_lets_go_of_old_days_though_its_days_file_is_there() {
        // Proves a node starting on a day whose file is already there
        // lets go of the days past those kept as it keeps its first
        // line. Let go only as a day's file was first written, a node
        // restarted on a filling disk freed nothing until midnight.
        let folder = tempfile::tempdir().expect("a temporary folder");
        let kept = folder.path().join("placements");
        fs::create_dir_all(&kept).expect("the folder");
        for name in ["2026-10-20.jsonl", "2026-11-16.jsonl"] {
            fs::write(kept.join(name), "").expect("a file");
        }
        let log = Log::at(kept.clone());
        log.keep(&record("kestrel"), jiff::civil::date(2026, 11, 16))
            .expect("kept");
        assert!(
            !kept.join("2026-10-20.jsonl").exists(),
            "a day four weeks back is let go at the first line kept"
        );
    }

    #[test]
    fn each_placement_is_a_line_of_its_days_file() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let log = Log::at(folder.path().join("placements"));
        let day = jiff::civil::date(2026, 11, 16);
        log.keep(&record("kestrel"), day).expect("kept");
        log.keep(&record("skiff"), day).expect("kept");
        log.keep(&record("tern"), day.tomorrow().expect("a day"))
            .expect("kept");
        let read = |name: &str| -> Vec<Record> {
            fs::read_to_string(folder.path().join("placements").join(name))
                .expect("the day's file")
                .lines()
                .map(|line| serde_json::from_str(line).expect("a record"))
                .collect()
        };
        assert_eq!(
            read("2026-11-16.jsonl"),
            [record("kestrel"), record("skiff")],
            "the day's two, in order, read back whole"
        );
        assert_eq!(
            read("2026-11-17.jsonl"),
            [record("tern")],
            "the next day's in its own file"
        );
    }
}
