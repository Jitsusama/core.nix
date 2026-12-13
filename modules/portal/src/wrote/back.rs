//! One session's log as it is first read and then read on: from its
//! end back, only as far as fills what is kept of a session's words,
//! and after that from where it was left.
//!
//! Most of a log is what tools printed, hundreds of megabytes of it
//! in a long session, and what is kept of one is its newest half
//! megabyte of words. Read from its start, every log on the machine
//! was read whole the first time a list searched them: gigabytes
//! from the disk for what the end of each holds.

use std::collections::{HashMap, HashSet};
use std::io;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{KEPT, ROLLED, Wrote, opened, read, rolled_from, said, written};

/// How much of a log is read at a time, going back.
const STEP: u64 = 1 << 16;

/// Gives `heard` each whole line a log holds, the newest first, until
/// it says it has heard enough or has the log's first, and says where
/// the last whole line ends: one still being written is left for the
/// next read.
///
/// # Errors
///
/// The log couldn't be read, or is no plain file.
fn back(path: &Path, mut heard: impl FnMut(&str) -> bool) -> io::Result<u64> {
    let log = opened(path)?;
    let mut from = log.metadata()?.len();
    // What is read and not yet given, which ends where a line does
    // once `to` is known: until then it is a line being written.
    let mut held: Vec<u8> = Vec::new();
    let mut to = None;
    while from > 0 {
        let step = from.min(STEP);
        from -= step;
        let mut read = vec![0; usize::try_from(step).unwrap_or_default()];
        log.read_exact_at(&mut read, from)?;
        let fresh = read.len();
        read.append(&mut held);
        held = read;
        if to.is_none() {
            let Some(end) = held.iter().rposition(|byte| *byte == b'\n') else {
                held.clear();
                continue;
            };
            held.truncate(end + 1);
            to = Some(from + u64::try_from(end + 1).unwrap_or(u64::MAX));
        }
        // A line is whole once the end of the one before it is held,
        // which is looked for in what was just read alone: a line of
        // megabytes is then gone over once.
        while let Some(before) = ended(&held, fresh) {
            let line = held.split_off(before + 1);
            if !heard(&String::from_utf8_lossy(&line)) {
                return Ok(to.unwrap_or_default());
            }
        }
    }
    if !held.is_empty() {
        heard(&String::from_utf8_lossy(&held));
    }
    Ok(to.unwrap_or_default())
}

/// Where the line before the last of `held` ends, looked for in its
/// first `fresh` bytes: `held` ends where a line does.
fn ended(held: &[u8], fresh: usize) -> Option<usize> {
    let within = fresh.min(held.len().saturating_sub(1));
    held[..within].iter().rposition(|byte| *byte == b'\n')
}

/// The newest lines read of one session's logs.
#[derive(Default)]
struct Newest {
    wrote: Vec<Wrote>,
    bytes: usize,
    /// How many lines it has taken, those since let go too.
    taken: usize,
}

impl Newest {
    /// Takes what a log's line holds, and lets the oldest go once
    /// twice what's kept is held, so a log read on holds no more.
    fn take(&mut self, line: &str, seen: &mut HashSet<String>) {
        let Some((id, who, text)) = written(line) else {
            return;
        };
        // A log that rolled over holds the newest of the one before.
        if !seen.insert(id.clone()) {
            return;
        }
        for wrote in said(&id, who, &text) {
            self.bytes += wrote.words.len();
            self.wrote.push(wrote);
            self.taken += 1;
        }
        if self.bytes > 2 * KEPT {
            self.trim(KEPT);
        }
    }

    /// Lets the oldest go until no more than `room` bytes are held.
    fn trim(&mut self, room: usize) {
        let mut gone = 0;
        while self.bytes > room && gone < self.wrote.len() {
            self.bytes -= self.wrote[gone].words.len();
            gone += 1;
        }
        self.wrote.drain(..gone);
    }
}

/// One session's log as last read: where it was read to, and what it
/// and the logs it rolled over from held.
pub(super) struct Read {
    path: PathBuf,
    to: u64,
    newest: Newest,
    pub(super) wrote: Arc<Vec<Wrote>>,
}

impl Read {
    /// Reads a session's log back from its end, and the logs it
    /// rolled over from while there is room for what they hold, the
    /// nearest first: an entry is read once, from the newest log
    /// that holds it. None where the session has no log among `by`.
    pub(super) fn first(by: &HashMap<String, PathBuf>, session: &str) -> Option<Self> {
        let path = by.get(session)?.clone();
        let mut seen = HashSet::new();
        let (mut newest, to, mut parent) = ending(&path, KEPT, &mut seen)?;
        newest.trim(KEPT);
        let mut visited = vec![session.to_owned()];
        while let Some(older) = parent.take().filter(|older| !visited.contains(older)) {
            if newest.bytes >= KEPT || visited.len() > ROLLED {
                break;
            }
            let room = KEPT - newest.bytes;
            let read = by
                .get(&older)
                .and_then(|path| ending(path, room, &mut seen));
            let Some((mut before, _, further)) = read else {
                break;
            };
            before.trim(room);
            before.wrote.append(&mut newest.wrote);
            before.bytes += newest.bytes;
            (newest, parent) = (before, further);
            visited.push(older);
        }
        let wrote = Arc::new(newest.wrote.clone());
        Some(Self {
            path,
            to,
            newest,
            wrote,
        })
    }

    /// Reads what the log holds past where it was last read to, and
    /// says whether that was anything he or the model wrote. A log
    /// that can't be read on, or was cut short, is said as changed
    /// and read from its end again the next time.
    pub(super) fn more(&mut self) -> Option<bool> {
        let taken = self.newest.taken;
        let mut seen = HashSet::new();
        let newest = &mut self.newest;
        self.to = read(&self.path, self.to, |line| newest.take(line, &mut seen)).ok()?;
        self.newest.trim(KEPT);
        // Counted by what was taken: as many lines may be held once
        // the oldest have made room for them.
        let changed = self.newest.taken != taken;
        if changed {
            self.wrote = Arc::new(self.newest.wrote.clone());
        }
        Some(changed)
    }
}

/// What one log holds at its end: its newest lines, read back until
/// more than `room` bytes of them are held or the log is read
/// through, where it was read to, and the session its newest
/// rollover's record says it rolled over from, where that record is
/// among what was read. None where the log can't be read.
fn ending(
    path: &Path,
    room: usize,
    seen: &mut HashSet<String>,
) -> Option<(Newest, u64, Option<String>)> {
    let mut newest = Newest::default();
    let mut parent = None;
    let to = back(path, |line| {
        parent = parent.take().or_else(|| rolled_from(line));
        let entry = written(line).filter(|(id, ..)| seen.insert(id.clone()));
        if let Some((id, who, text)) = entry {
            // An entry's lines in their order, those of the entry
            // after it behind them: turned about once all are read.
            let lines: Vec<Wrote> = said(&id, who, &text).collect();
            newest.bytes += lines.iter().map(|wrote| wrote.words.len()).sum::<usize>();
            newest.wrote.extend(lines.into_iter().rev());
        }
        newest.bytes <= room
    });
    newest.wrote.reverse();
    newest.taken = newest.wrote.len();
    Some((newest, to.ok()?, parent))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::Value;

    use super::super::{Folder, replied};
    use super::*;

    #[test]
    fn a_log_is_read_back_a_line_at_a_time_from_its_last_whole_one() {
        let folder = Folder::of("back");
        let path = folder.0.join("log");
        // A line longer than is read at a time, short ones either
        // side of it, a bare one, and one still being written.
        let long = "y".repeat(3 * usize::try_from(STEP).expect("a step") + 7);
        let lines = ["first", "", long.as_str(), "next", "last"];
        let whole = lines.join("\n") + "\n";
        fs::write(&path, format!("{whole}half a li")).expect("a log is written");
        let ends = u64::try_from(whole.len()).expect("a length");
        let mut heard = Vec::new();
        let to = back(&path, |line| {
            heard.push(line.to_owned());
            true
        });
        assert_eq!(to.expect("it reads"), ends, "where it ends");
        let given = lines.iter().rev().map(|line| format!("{line}\n"));
        let given: Vec<String> = given.collect();
        assert_eq!(heard, given, "each whole line, the newest first");
        // One that has heard enough is given no line more.
        let mut heard = Vec::new();
        let to = back(&path, |line| {
            heard.push(line.to_owned());
            heard.len() < 2
        });
        assert_eq!(to.expect("it reads"), ends, "where it ends");
        assert_eq!(heard, ["last\n", "next\n"], "the two it asked for");
        // A log that holds no whole line gives none, and ends at 0.
        for held in ["", "half a li"] {
            fs::write(&path, held).expect("a log is written");
            let to = back(&path, |line| panic!("a line of {held:?}: {line:?}"));
            assert_eq!(to.expect("it reads"), 0, "where {held:?} ends");
        }
    }

    #[test]
    fn a_first_read_goes_back_no_further_than_fills_what_is_kept() {
        let folder = Folder::of("ending");
        // Each entry is a hundred lines of a hundred bytes.
        let entry = |id: usize| {
            let line = |nth: usize| format!("{id:03} {nth:03} {}", "x".repeat(92));
            let text: Vec<String> = (0..100).map(line).collect();
            replied(&format!("e{id}"), &text.join("\n"))
        };
        let entries: Vec<Value> = (0..200).map(entry).collect();
        let log = folder.log("2026-12-09T12-00-00-000Z_s1.jsonl", None, &entries);
        let by = HashMap::from([("s1".to_owned(), log)]);
        let read = Read::first(&by, "s1").expect("it has a log");
        // Fifty-three entries hold more than is kept, which is all
        // that is read of two hundred: the oldest is never met.
        assert_eq!(read.newest.taken, 5_300, "lines read of 20,000");
        assert_eq!(read.newest.bytes, KEPT - KEPT % 100, "what is kept");
        let oldest = &read.wrote[0].words;
        assert!(oldest.starts_with("147 058 "), "the oldest kept: {oldest}");
        let newest = &read.wrote.last().expect("lines").words;
        assert!(newest.starts_with("199 099 "), "the newest: {newest}");
        assert_eq!(
            read.to,
            fs::metadata(&read.path).expect("a log").len(),
            "read to"
        );
    }
}
