//! How long each act on a session took, step by step: every carry,
//! resume and fork a node or its commands finish keeps one JSON line in
//! a day's file of the node's `timings` folder, so the slowest step is
//! read from what happened rather than guessed. An armed node keeps a
//! line the same way for each machine it starts or stops, from its
//! asking on. `mycelium timings` reads
//! them back as how many there were, and how long each act and each of
//! its steps took at the middle, the ninetieth and the worst.
//!
//! A line names its subject by id alone, a quest's or a session's, or by
//! a machine's name, never
//! a brief or a folder's words, since the log is read by whoever reads
//! the node's state. Lines are appended one whole write each, from a
//! blocking task or a command, never the node's own thread, and the days
//! past [`KEPT_DAYS`] are let go only as a new day's file begins.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// How many days back a day's file is kept, counted from the newest, as
/// placements keeps its own.
pub const KEPT_DAYS: i64 = crate::placements::KEPT_DAYS;

/// The folder of a node's state its timings are kept in.
pub const FOLDER: &str = "timings";

/// The file of a quest's outbox a machine another made lays its
/// carries' lines in, one a line, for its maker to take home.
pub const CARRIED: &str = "carried.jsonl";

/// How many of a quest's carries that file keeps, the newest last: a
/// quest carried from one machine more often than this inside the
/// time its maker reads loses the oldest.
pub const CARRIED_KEPT: usize = 8;

/// Where a timed act reads the time, so a fake can say how long each step
/// took without waiting for it.
pub type Clock = Box<dyn FnMut() -> Instant>;

/// The clock that reads the time as it passes.
pub fn clock() -> Clock {
    Box::new(Instant::now)
}

/// `took` in whole milliseconds, the most a line holds where it's longer.
#[must_use]
pub fn millis(took: Duration) -> u64 {
    u64::try_from(took.as_millis()).unwrap_or(u64::MAX)
}

/// The acts that are timed: those on a session, and a node's start
/// and stop of a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Act {
    /// A quest's sessions carried to another machine.
    Carry,
    /// A parked session woken and started again.
    Resume,
    /// A session started anew from a copy of another's log.
    Fork,
    /// A session's work put in its quest's handover, as `pi-carry`
    /// packs it.
    Handover,
    /// A carried session's work taken out of the handover where it
    /// arrives, as `pi-carry arrive` lays it down.
    Arrive,
    /// A stopped machine started by an armed node, from its asking
    /// to the machine's first work.
    Start,
    /// A machine stopped by an armed node.
    Stop,
}

/// How long one step of an act took.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Took {
    /// The step, as its act names it.
    pub step: String,
    /// How long it took, in milliseconds.
    pub ms: u64,
}

/// One act, as it finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// When it finished, as an RFC 3339 time.
    pub at: String,
    /// What was done.
    pub act: Act,
    /// What it was done to, by id alone: a carry's quest, a resume's or
    /// a fork's session, a start's or a stop's machine by its name.
    pub subject: String,
    /// The machine it was done from.
    pub from: String,
    /// The machine it was done to, where that is another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// The step it failed at, where it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
    /// How long it took, all told, in milliseconds.
    pub ms: u64,
    /// How long each step took, in the order they finished.
    pub steps: Vec<Took>,
}

/// How long an act of `pi-carry`'s took, as the file it wrote says
/// beside what it carried: the handover in a session's done file, the
/// arrival in the file it sends home.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timed {
    /// How long it took, all told, in milliseconds.
    pub ms: u64,
    /// How long each step took, in the order they finished.
    pub steps: Vec<Took>,
    /// The step it failed at, where it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
}

/// How many steps of an act are kept at most: the hundred `pi-carry`
/// says and the one it sums the rest as.
pub const STEPS_MOST: usize = 101;

/// The most bytes of a step's name.
pub const STEP_MOST: usize = 24;

/// Whether `name` is a step's as a line keeps it: a lowercase letter,
/// then lowercase letters, digits and dashes, [`STEP_MOST`] bytes at
/// the most. A session writes the files that say one, and a node's
/// log names nothing in a session's own words.
fn plain(name: &str) -> bool {
    let mut bytes = name.bytes();
    name.len() <= STEP_MOST
        && bytes.next().is_some_and(|first| first.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

impl Timed {
    /// What `said` says an act took, as `pi-carry` writes one: its
    /// `ms`, each of its first [`STEPS_MOST`] `steps` that is a plain
    /// name and whole milliseconds, and where it `failed`. One that
    /// says no `ms` says nothing.
    #[must_use]
    pub fn said(said: &Value) -> Option<Self> {
        let ms = said.get("ms")?.as_u64()?;
        let steps = said.get("steps").and_then(Value::as_array);
        let steps = steps
            .into_iter()
            .flatten()
            .take(STEPS_MOST)
            .filter_map(|one| {
                let step = one.get("step")?.as_str().filter(|step| plain(step))?;
                let ms = one.get("ms")?.as_u64()?;
                Some(Took {
                    step: step.to_owned(),
                    ms,
                })
            })
            .collect();
        let failed = said.get("failed").and_then(Value::as_str);
        Some(Self {
            ms,
            steps,
            failed: failed.filter(|step| plain(step)).map(str::to_owned),
        })
    }
}

/// What a carry's line says of one session it carried, each part only
/// where a file on the machine that keeps the line says it: one left
/// out was said nowhere this machine reads, and took no time of none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moved {
    /// The session's id.
    pub session: String,
    /// When its carry was asked, as an RFC 3339 time: before it was
    /// told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<String>,
    /// How long after that its handover's packing began, in
    /// milliseconds: the session hearing it was told, and winding
    /// down what it ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub told: Option<u64>,
    /// Its handover, as its done file says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handover: Option<Timed>,
    /// Its arrival, as the file it sent home says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrive: Option<Timed>,
    /// Who packed it where it wasn't told to pack itself: `node`, by
    /// a run its node laid with no pi started. `told` is left out
    /// beside it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packed: Option<String>,
    /// True where its node asked the arrival that lands it parked:
    /// the shape asked, whatever it landed as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lands_parked: Option<bool>,
    /// What the carry first saw it as where it went: `parked` or
    /// `running`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<String>,
    /// When the presence it was seen by says it was written, as that
    /// presence says it: its own program's word, on the clock of the
    /// machine it landed on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub presence_at: Option<String>,
}

/// A carry as the node that carried it on keeps it: its record, who
/// ordered it and what it says of each session it carried. A reader
/// of records alone reads its line as one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carry {
    /// The carry's record.
    #[serde(flatten)]
    pub record: Record,
    /// Who ordered it, by address: a session, or the node under its
    /// own name, `node@<machine>`, where a program asked the carry of
    /// it or it eased its machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// Each session it carried.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sessions: Vec<Moved>,
}

/// What an act said of its steps, heard one line at a time, as a carry
/// says them: each line with an `ms` is a step that finished, and one
/// whose `state` is `failed` is the step it went no further than, whether
/// or not it says how long it took.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Heard {
    steps: Vec<Took>,
    failed: Option<String>,
}

impl Heard {
    /// Takes what `line` says of a step, where it says one finished or
    /// failed.
    pub fn hear(&mut self, line: &Value) {
        let Some(step) = line["step"].as_str() else {
            return;
        };
        if line["state"] == "failed" {
            self.failed = Some(step.to_owned());
        }
        if let Some(ms) = line["ms"].as_u64() {
            self.steps.push(Took {
                step: step.to_owned(),
                ms,
            });
        }
    }

    /// The record of `act` on `subject` from `from` to `to`, finished at
    /// `at` after `took`, with each step heard.
    #[must_use]
    pub fn record(
        self,
        (act, subject): (Act, &str),
        (from, to): (&str, Option<&str>),
        (at, took): (jiff::Timestamp, Duration),
    ) -> Record {
        Record {
            at: at.to_string(),
            act,
            subject: subject.to_owned(),
            from: from.to_owned(),
            to: to.map(str::to_owned),
            failed: self.failed,
            ms: millis(took),
            steps: self.steps,
        }
    }
}

/// Where a node keeps its timings: a folder of `<date>.jsonl` files, each
/// day's by the machine's own calendar.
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
    /// more than [`KEPT_DAYS`] before it when that file is new. It blocks
    /// on the disk, so the node calls it from a blocking task.
    ///
    /// # Errors
    ///
    /// When the folder can't be made or the file written.
    pub fn keep(&self, record: &impl Serialize, day: jiff::civil::Date) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let file = self.folder.join(format!("{day}.jsonl"));
        if !file.exists() {
            crate::placements::let_go_before(&self.folder, day);
        }
        let mut line = serde_json::to_vec(record)?;
        line.push(b'\n');
        // One write of the whole line, appended, so two acts kept at once
        // never interleave.
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)?
            .write_all(&line)
    }

    /// Keeps `record` as a line of today's file, saying on standard error
    /// where it couldn't, since a timing lost costs a number, never the
    /// act it timed.
    pub fn keep_today(&self, record: &Record) {
        self.keep_as_today(record, record);
    }

    /// Keeps `carry` as a line of today's file, as [`Self::keep_today`]
    /// keeps its record alone.
    pub fn keep_carry_today(&self, carry: &Carry) {
        self.keep_as_today(carry, &carry.record);
    }

    /// The carries kept from the day `since` on, the oldest day's
    /// first, each as its line says it.
    ///
    /// # Errors
    ///
    /// When the folder is there and can't be listed, or a day's file
    /// can't be read.
    pub fn carries(&self, since: jiff::civil::Date) -> io::Result<Vec<Carry>> {
        let lines: Vec<Carry> = crate::kept::lines(&self.folder, since)?;
        let carries = lines
            .into_iter()
            .filter(|line| line.record.act == Act::Carry);
        Ok(carries.collect())
    }

    /// Keeps `line`, which is `record` and may say more, as a line of
    /// today's file.
    fn keep_as_today(&self, line: &impl Serialize, record: &Record) {
        let day = jiff::Zoned::now().date();
        if let Err(error) = self.keep(line, day) {
            said!(
                "{} {} wasn't kept in {}: {error}",
                act_name(record.act),
                record.subject,
                self.folder.display()
            );
        }
    }
}

/// `act` as a line names it.
fn act_name(act: Act) -> &'static str {
    match act {
        Act::Carry => "carry",
        Act::Resume => "resume",
        Act::Fork => "fork",
        Act::Handover => "handover",
        Act::Arrive => "arrive",
        Act::Start => "start",
        Act::Stop => "stop",
    }
}

/// How long something took across many, in milliseconds: the middle, the
/// ninetieth of a hundred and the longest, each one that was taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Spread {
    /// The middle one.
    pub p50: u64,
    /// The one nine in ten took no longer than.
    pub p90: u64,
    /// The longest.
    pub max: u64,
}

impl Spread {
    /// The spread of `took`, or `None` where nothing was taken.
    #[must_use]
    pub fn of(mut took: Vec<u64>) -> Option<Self> {
        took.sort_unstable();
        let max = *took.last()?;
        let at = |share: usize| {
            // The nearest rank: the smallest that `share` in a hundred
            // took no longer than.
            let rank = (took.len() * share).div_ceil(100).max(1);
            took[rank - 1]
        };
        Some(Self {
            p50: at(50),
            p90: at(90),
            max,
        })
    }
}

/// How one step of an act stood across the records read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepSpread {
    /// The step.
    pub step: String,
    /// How many times it finished.
    pub count: usize,
    /// How long it took.
    pub ms: Spread,
}

/// The slowest of an act's records, and the step that took it longest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Slowest {
    /// What it was done to.
    pub subject: String,
    /// When it finished.
    pub at: String,
    /// How long it took, all told.
    pub ms: u64,
    /// Its longest step, where it had any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<Took>,
}

/// How one act stood across the records read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ActSpread {
    /// The act.
    pub act: Act,
    /// How many were read.
    pub count: usize,
    /// How many of those failed.
    pub failed: usize,
    /// How long each took, all told.
    pub ms: Spread,
    /// How long each step took, in the order steps were first seen.
    pub steps: Vec<StepSpread>,
    /// The slowest one.
    pub slowest: Slowest,
}

/// How each act read in `records` stood, in the order of [`Act`].
#[must_use]
pub fn summary(records: &[Record]) -> Vec<ActSpread> {
    let mut acts: Vec<Act> = records.iter().map(|one| one.act).collect();
    acts.sort_unstable();
    acts.dedup();
    acts.into_iter()
        .filter_map(|act| {
            let these: Vec<&Record> = records.iter().filter(|one| one.act == act).collect();
            let slowest = these.iter().max_by_key(|one| one.ms)?;
            let mut names: Vec<&str> = Vec::new();
            for took in these.iter().flat_map(|one| &one.steps) {
                if !names.contains(&took.step.as_str()) {
                    names.push(&took.step);
                }
            }
            let steps = names
                .into_iter()
                .filter_map(|name| {
                    let took: Vec<u64> = these
                        .iter()
                        .flat_map(|one| &one.steps)
                        .filter(|took| took.step == name)
                        .map(|took| took.ms)
                        .collect();
                    Some(StepSpread {
                        step: name.to_owned(),
                        count: took.len(),
                        ms: Spread::of(took)?,
                    })
                })
                .collect();
            Some(ActSpread {
                act,
                count: these.len(),
                failed: these.iter().filter(|one| one.failed.is_some()).count(),
                ms: Spread::of(these.iter().map(|one| one.ms).collect())?,
                steps,
                slowest: Slowest {
                    subject: slowest.subject.clone(),
                    at: slowest.at.clone(),
                    ms: slowest.ms,
                    step: slowest.steps.iter().max_by_key(|took| took.ms).cloned(),
                },
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::*;

    /// `step` as a line holds it, having taken `ms`.
    pub(crate) fn took(step: &str, ms: u64) -> Took {
        Took {
            step: step.to_owned(),
            ms,
        }
    }

    fn carry(subject: &str, steps: &[(&str, u64)], failed: Option<&str>) -> Record {
        Record {
            at: "2026-11-28T20:00:00Z".to_owned(),
            act: Act::Carry,
            subject: subject.to_owned(),
            from: "skiff".to_owned(),
            to: Some("tern".to_owned()),
            failed: failed.map(str::to_owned),
            ms: steps.iter().map(|(_, ms)| ms).sum(),
            steps: steps.iter().map(|&(step, ms)| took(step, ms)).collect(),
        }
    }

    #[test]
    fn a_carrys_lines_are_heard_as_its_steps_and_where_it_failed() {
        let mut heard = Heard::default();
        for line in [
            json!({"step": "find", "state": "doing", "said": "finding"}),
            json!({"step": "find", "state": "done", "said": "found", "ms": 40}),
            json!({"step": "push", "state": "doing", "said": "waiting"}),
            json!({"step": "push", "state": "doing", "said": "still waiting"}),
            json!({"step": "push", "state": "failed", "said": "refused", "ms": 900}),
        ] {
            heard.hear(&line);
        }
        let at: jiff::Timestamp = "2026-11-28T20:00:00Z".parse().expect("a time");
        let record = heard.record(
            (Act::Carry, "QEST-20261128-HARBOR"),
            ("skiff", Some("tern")),
            (at, Duration::from_millis(1_234)),
        );
        assert_eq!(
            record,
            Record {
                at: "2026-11-28T20:00:00Z".to_owned(),
                act: Act::Carry,
                subject: "QEST-20261128-HARBOR".to_owned(),
                from: "skiff".to_owned(),
                to: Some("tern".to_owned()),
                failed: Some("push".to_owned()),
                ms: 1_234,
                steps: vec![took("find", 40), took("push", 900)],
            },
            "a line with no ms is no step finished"
        );
        assert_eq!(
            serde_json::to_value(&record).expect("a line")["act"],
            "carry",
            "an act is kept by its name"
        );
    }

    #[test]
    fn a_step_failed_with_no_time_is_still_where_it_failed() {
        let mut heard = Heard::default();
        for line in [
            json!({"step": "find", "state": "done", "said": "found", "ms": 40}),
            json!({"step": "push", "state": "failed", "said": "refused"}),
        ] {
            heard.hear(&line);
        }
        let at: jiff::Timestamp = "2026-11-28T20:00:00Z".parse().expect("a time");
        let record = heard.record(
            (Act::Carry, "QEST-20261128-HARBOR"),
            ("skiff", Some("tern")),
            (at, Duration::from_millis(50)),
        );
        assert_eq!(
            (record.failed.as_deref(), record.steps),
            (Some("push"), vec![took("find", 40)]),
            "it failed at push, though push says no time"
        );
    }

    #[test]
    fn a_spread_is_taken_by_nearest_rank() {
        assert_eq!(Spread::of(Vec::new()), None, "nothing taken has no spread");
        assert_eq!(
            Spread::of(vec![7]),
            Some(Spread {
                p50: 7,
                p90: 7,
                max: 7
            })
        );
        assert_eq!(
            Spread::of((1..=10).rev().collect()),
            Some(Spread {
                p50: 5,
                p90: 9,
                max: 10
            }),
            "ten taken, out of order"
        );
    }

    #[test]
    fn each_act_and_step_is_summed_with_its_slowest() {
        let records = [
            carry("QEST-A", &[("find", 10), ("push", 100)], None),
            carry(
                "QEST-B",
                &[("find", 30), ("push", 5_000), ("share", 20)],
                None,
            ),
            carry("QEST-C", &[("find", 20)], Some("find")),
            Record {
                act: Act::Resume,
                subject: "01a1-ab".to_owned(),
                to: None,
                ..carry("", &[("spawned", 300)], None)
            },
        ];
        let summed = summary(&records);
        assert_eq!(
            summed.iter().map(|one| one.act).collect::<Vec<_>>(),
            [Act::Carry, Act::Resume],
            "each act once, in their order"
        );
        let carries = &summed[0];
        assert_eq!((carries.count, carries.failed), (3, 1));
        assert_eq!(
            carries
                .steps
                .iter()
                .map(|one| (one.step.as_str(), one.count, one.ms.max))
                .collect::<Vec<_>>(),
            [("find", 3, 30), ("push", 2, 5_000), ("share", 1, 20)],
            "steps in the order first seen"
        );
        assert_eq!(
            carries.slowest,
            Slowest {
                subject: "QEST-B".to_owned(),
                at: "2026-11-28T20:00:00Z".to_owned(),
                ms: 5_050,
                step: Some(took("push", 5_000)),
            },
            "the slowest names its longest step"
        );
    }

    #[test]
    fn a_record_is_kept_whole_a_line_a_day() {
        let folder = tempfile::tempdir().expect("a folder");
        let log = Log::at(folder.path().join("timings"));
        let day: jiff::civil::Date = "2026-11-28".parse().expect("a day");
        let one = carry("QEST-A", &[("find", 10)], None);
        log.keep(&one, day).expect("kept");
        log.keep(&one, day).expect("kept again");
        let kept = fs::read_to_string(folder.path().join("timings/2026-11-28.jsonl"))
            .expect("the day's file");
        let read: Vec<Record> = kept
            .lines()
            .map(|line| serde_json::from_str(line).expect("a record"))
            .collect();
        assert_eq!(read, [one.clone(), one]);
    }

    #[test]
    fn a_new_day_lets_go_of_the_days_past_those_kept() {
        let folder = tempfile::tempdir().expect("a folder");
        let timings = folder.path().join("timings");
        fs::create_dir_all(&timings).expect("made");
        fs::write(timings.join("2026-11-01.jsonl"), "").expect("an old day");
        fs::write(timings.join("2026-11-20.jsonl"), "").expect("a recent day");
        let day: jiff::civil::Date = "2026-11-28".parse().expect("a day");
        Log::at(timings.clone())
            .keep(&carry("QEST-A", &[], None), day)
            .expect("kept");
        assert!(!timings.join("2026-11-01.jsonl").exists(), "let go");
        assert!(timings.join("2026-11-20.jsonl").exists(), "kept");
    }
}
