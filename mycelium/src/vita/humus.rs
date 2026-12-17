//! The realm's ends as the humus says them: the folder each machine's
//! necromass is kept in, a file a day for each machine,
//! `<humus>/<machine>/<day>.jsonl`, and a line for each session that
//! ended, saying how in the mycelium's words.
//!
//! A node's own `end` records are one machine's and say what became of
//! a process: asked, exited, killed. A necromass says what the end was
//! to the work: a wall the next cell starts from (`septum`), a change
//! merged (`landed`), ended unfinished by itself (`autolysis`), ended
//! by whoever tends, gone with nobody's word (`lost`), dropped by the
//! rule (`dieback`), or nothing where no record can tell. And a machine
//! that makes others keeps their lines too, so its humus holds the
//! realm's ends where its node holds its own.
//!
//! The files are read by whoever counts, never by the node: a count
//! reads megabytes of them, which the node's one thread has no time for.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};

use super::{DAY, group};

/// How many bytes of the humus one count reads at the most: over a
/// thousand machines' days at what a busy machine's day came to in
/// December 2026, some 40 KB. A humus holding more in the days read
/// is said as unread, never counted in part.
const READ_MOST: u64 = 64 * 1024 * 1024;

/// Each way a necromass says a session ended, by its word there and
/// the field it is counted in.
const HOWS: [(&str, &str); 6] = [
    ("septum", "septum"),
    ("landed", "landed"),
    ("autolysis", "autolysis"),
    ("ended by tending", "tended"),
    ("lost", "lost"),
    ("dieback", "dieback"),
];

/// The sessions the humus at `humus` says ended in the day before
/// `now`, by how, as a group of the count read at `at`: each session
/// once, by the last line that says it ended in that day, on however
/// many machines hold one (`machines`). A line that is no necromass is
/// counted apart (`lines_unread`), and a humus that can't be read gives
/// no number, with why.
#[must_use]
pub fn ended(humus: &Path, now: Timestamp, at: &str) -> Value {
    let ends = match ends(humus, now) {
        Ok(ends) => ends,
        Err(why) => {
            let mut unread = json!({
                "hours": DAY, "n": null, "machines": null, "other": null, "unsaid": null,
                "lines_unread": null,
            });
            for (_, field) in HOWS {
                unread[field] = Value::Null;
            }
            return group(at, Some(why), unread);
        }
    };
    let mut numbers = json!({
        "hours": DAY, "n": ends.last.len(), "lines_unread": ends.lines_unread,
        "machines": ends.last.values().map(|end| &end.machine).collect::<BTreeSet<_>>().len(),
    });
    let how = |of: &dyn Fn(Option<&str>) -> bool| {
        let so = ends.last.values().filter(|end| of(end.how.as_deref()));
        so.count()
    };
    for (word, field) in HOWS {
        numbers[field] = how(&|said| said == Some(word)).into();
    }
    // A word a newer necromass says that this count doesn't know is its
    // own number, so it is never read as an end nothing was said of.
    numbers["other"] =
        how(&|said| said.is_some_and(|said| HOWS.iter().all(|(word, _)| *word != said))).into();
    numbers["unsaid"] = how(&|said| said.is_none()).into();
    group(at, None, numbers)
}

/// A session's end, as the last line of it in the day says.
struct End {
    at: Timestamp,
    machine: String,
    how: Option<String>,
}

/// What a humus's lines of the last day say.
struct Ends {
    /// Each session that ended in the day, by its id.
    last: BTreeMap<String, End>,
    /// The lines that are no necromass: no JSON, or one naming no
    /// session or no time it ended.
    lines_unread: u64,
}

/// The ends the humus at `humus` holds of the day before `now`, or why
/// it holds none that can be counted.
fn ends(humus: &Path, now: Timestamp) -> Result<Ends, String> {
    let machines = fs::read_dir(humus).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => format!("no humus is kept at {}", humus.display()),
        _ => format!("the humus at {} isn't read: {error}", humus.display()),
    })?;
    // A necromass is filed by the day its session ended as the machine
    // that wrote it tells the day, so a day either side of the two the
    // last 24 hours touch is read too, and each line by its own time.
    let today = now.to_zoned(jiff::tz::TimeZone::UTC).date();
    let days: Vec<String> = (-2..=1)
        .map(|after| today.saturating_add(jiff::Span::new().days(after)))
        .map(|day| format!("{day}.jsonl"))
        .collect();
    let mut ends = Ends {
        last: BTreeMap::new(),
        lines_unread: 0,
    };
    let mut left = READ_MOST;
    for machine in machines.flatten() {
        let Ok(name) = machine.file_name().into_string() else {
            continue;
        };
        for day in &days {
            let lines = match fs::read(machine.path().join(day)) {
                Ok(lines) => lines,
                // A machine with no end that day, or a file that is no
                // machine's folder.
                Err(error) if gone(&error) => continue,
                Err(error) => return Err(format!("{name}'s {day} isn't read: {error}")),
            };
            left = left
                .checked_sub(lines.len() as u64)
                .ok_or("the humus holds more of the last days than a count reads")?;
            ends.take(&name, &lines, now);
        }
    }
    Ok(ends)
}

/// Whether `error` says there is no such file to read.
fn gone(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

impl Ends {
    /// Takes in `machine`'s `lines`, keeping of each session the last
    /// that says it ended in the day before `now`.
    fn take(&mut self, machine: &str, lines: &[u8], now: Timestamp) {
        let lines = lines.split(|byte| *byte == b'\n');
        for line in lines.filter(|line| !line.trim_ascii().is_empty()) {
            let said: Value = serde_json::from_slice(line).unwrap_or_default();
            let at = said["ended"].as_str().and_then(|at| at.parse().ok());
            let (Some(session), Some(at)) = (said["session"].as_str(), at) else {
                self.lines_unread += 1;
                continue;
            };
            let at: Timestamp = at;
            if at > now || at < now - SignedDuration::from_hours(DAY) {
                continue;
            }
            if self.last.get(session).is_some_and(|last| last.at >= at) {
                continue;
            }
            let end = End {
                at,
                machine: machine.to_owned(),
                // An older necromass wrote the word for no word.
                how: (said["how"].as_str())
                    .filter(|how| *how != "unknown")
                    .map(str::to_owned),
            };
            self.last.insert(session.to_owned(), end);
        }
    }
}
