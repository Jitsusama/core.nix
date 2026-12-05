//! The node's log of placements: each time it places work, what it knew
//! (the work, every machine's facts and load), how it judged each machine
//! and where the work went, a JSON line each in a file a day. It is what
//! a monitor reads to say whether placement chose well, and what a replay
//! places again under other weights to say whether they would choose
//! better, so it keeps everything placing read rather than only the
//! choice.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::facts::Machine;
use crate::placement::{Decision, Loads, Miss, Work};

/// How many days back a day's file is kept, counted from the newest: two
/// weeks of placements is enough to tune weights on, and each line
/// carries every machine's facts, so the log is bounded on a disk that
/// may already be filling.
pub const KEPT_DAYS: i64 = 14;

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
    /// Every machine's facts, as placing read them.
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
}

impl Log {
    /// The log kept in `folder`.
    #[must_use]
    pub fn at(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// Keeps `record` as a line of `day`'s file, letting go of the days
    /// more than [`KEPT_DAYS`] before it when that file is new.
    ///
    /// # Errors
    ///
    /// When the folder can't be made or the file written.
    pub fn keep(&self, record: &Record, day: jiff::civil::Date) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let file = self.folder.join(format!("{day}.jsonl"));
        if !file.exists() {
            let_go_before(&self.folder, day);
        }
        let mut line = serde_json::to_vec(record)?;
        line.push(b'\n');
        // One write of the whole line, appended, so two placements kept
        // at once never interleave.
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)?
            .write_all(&line)
    }
}

/// Removes each `<date>.jsonl` file in `folder` from more than
/// [`KEPT_DAYS`] before `day`, leaving anything not named as a day.
pub(crate) fn let_go_before(folder: &Path, day: jiff::civil::Date) {
    let oldest = day.saturating_sub(jiff::Span::new().days(KEPT_DAYS));
    let Ok(entries) = fs::read_dir(folder) else {
        // Unread, nothing is let go; the next new day tries again.
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let named = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(".jsonl"))
            .and_then(|stem| stem.parse::<jiff::civil::Date>().ok());
        if named.is_some_and(|named| named < oldest)
            && let Err(error) = fs::remove_file(&path)
        {
            // An old day left costs disk, never what the day keeps.
            said!("{} wasn't let go: {error}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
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
                    preferred: 0,
                    headroom: 2.25,
                    chance: 1.0,
                }],
                weights: crate::placement::Weights::STARTING,
            },
        }
    }

    #[test]
    fn a_new_days_file_lets_go_of_days_past_the_fortnight() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let kept = folder.path().join("placements");
        fs::create_dir_all(&kept).expect("the folder");
        for name in [
            "2026-11-01.jsonl",
            "2026-11-02.jsonl",
            "2026-11-03.jsonl",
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
                "2026-11-02.jsonl",
                "2026-11-03.jsonl",
                "2026-11-16.jsonl",
                "notes.txt"
            ],
            "the fifteenth day back goes; the fortnight and what isn't a day stay"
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
