//! The writer's session logs, read for what they said in the day, each
//! read on from where the hour before read it to. A session's log grows
//! for weeks and its last day alone can be hundreds of megabytes, nearly
//! all of it tool output, and each hour read that whole day again though
//! all but its newest hour had been read the hour before: on 18 December
//! the hour was seen at the end of one log of 256 MiB while his apps
//! waited on the disk. So what each log said in the day is kept in
//! cadence's folder with how far the log was read, and the next hour
//! reads only what was written since.
//!
//! What a reader is told is what the log read from the day's start says.
//! A log shorter than was read, or whose bytes before that point aren't
//! those read, is another log by that name and is read from the day's
//! start, which is said. A line that isn't whole is never read past: the
//! read stops before it, and a read on that meets one leaves the log to
//! the read from the day's start, which judges it as it always did.
//!
//! What is kept is a second copy of the writer's words of the last day,
//! beside the logs that hold them: it's written for its owner alone to
//! read, holds nothing said before the day, and goes nowhere from here.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read as _, Seek, SeekFrom};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::seconds;
use super::Said;
use crate::whole::write_whole_for_its_owner;

/// The file in cadence's folder that keeps what each log said.
const KEPT: &str = "lines-said.json";

/// Under this many bytes, the stretch of a log left to search for where
/// the day starts is read through instead.
const SEARCH_LEAST: u64 = 1 << 16;

/// How many lines past a point in a log are tried for a time.
const PROBED: usize = 8;

/// How many of a log's bytes before the point it was read to are kept to
/// tell it from another log put in its place: the end of an entry, which
/// holds its own time or the last of its words.
const ENDS: u64 = 64;

/// What was read of one log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Log {
    /// What it said after this time is kept.
    from: i64,
    /// How far it's read: the start of a line, every line before it whole.
    read_to: u64,
    /// Its bytes just before that point.
    ends: Vec<u8>,
    /// What it said, oldest first.
    said: Vec<Said>,
}

/// What the hour before read of each of the writer's logs, by its path,
/// and the logs read in this one.
#[derive(Debug, Default)]
pub struct Kept {
    logs: BTreeMap<String, Log>,
    /// What `logs` held as it was loaded, so it's written only changed.
    was: BTreeMap<String, Log>,
    read: BTreeSet<String>,
}

/// A stretch of a log as read: what it said after a time, how far its
/// whole lines went, none where no line's start was found, and what a
/// last line still being written says so far, where that reads whole.
struct Stretch {
    said: Vec<Said>,
    whole_to: Option<u64>,
    last: Option<Said>,
}

impl Kept {
    /// What is kept in `folder`, cadence's own: nothing where none was
    /// yet, and nothing, said, where it can't be read, since each log is
    /// then read from the day's start as all were.
    pub fn load(folder: &Path) -> Self {
        let path = folder.join(KEPT);
        let logs: BTreeMap<String, Log> = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|why| {
                eprintln!(
                    "cadence: {} isn't what was kept of the logs, so each is read from the \
                     day's start: {why}",
                    path.display()
                );
                BTreeMap::new()
            }),
            Err(why) if why.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
            Err(why) => {
                eprintln!(
                    "cadence: {} can't be read, so each log is read from the day's start: {why}",
                    path.display()
                );
                BTreeMap::new()
            }
        };
        Self {
            was: logs.clone(),
            logs,
            read: BTreeSet::new(),
        }
    }

    /// What the writer said in the session log at `log` after `from` and
    /// by `to`, each assistant message's text, read on from where the
    /// log was read to where that is kept, and from near `from`
    /// otherwise. What was said after `to` is kept for the hour it falls
    /// in.
    ///
    /// # Errors
    ///
    /// A log that can't be read, an assistant entry with no time to
    /// read, or a line of the assistant's that isn't whole within the
    /// day, as [`read_from`] judges them.
    pub fn said_in(&mut self, log: &Path, from: i64, to: i64) -> io::Result<Vec<Said>> {
        let name = log.to_string_lossy().into_owned();
        let mut file = File::open(log)?;
        let on = match self
            .logs
            .get(&name)
            .map(|was| (was, was.holds(&mut file, from)))
        {
            // A read on that fails met a line the read from the day's
            // start is to judge.
            Some((was, Ok(()))) => read_from(&mut file, was.read_to, false, from)
                .ok()
                .map(|read| (was.said.clone(), read)),
            Some((_, Err(why))) => {
                eprintln!(
                    "cadence: {name} is read from the day's start again, not on from where \
                     it was read to: {why}"
                );
                None
            }
            None => None,
        };
        let (before, read) = if let Some(on) = on {
            on
        } else {
            let start = start_of(&mut file, from)?;
            (Vec::new(), read_from(&mut file, start, start > 0, from)?)
        };
        let mut said: Vec<Said> = before
            .into_iter()
            .filter(|one| one.at > from)
            .chain(read.said)
            .collect();
        self.logs.remove(&name);
        if let Some(read_to) = read.whole_to {
            let ends = ends_before(&mut file, read_to)?;
            let kept = Log {
                from,
                read_to,
                ends,
                said: said.clone(),
            };
            self.logs.insert(name.clone(), kept);
        }
        self.read.insert(name);
        said.extend(read.last);
        said.retain(|one| one.at <= to);
        Ok(said)
    }

    /// Keeps in `folder` what was read of each log read since this was
    /// loaded, and lets go of every other, whose session the writer goes
    /// by no more; written only where it changed, and for its owner
    /// alone to read, as it holds the writer's words to Joel.
    pub fn save(mut self, folder: &Path) {
        self.logs.retain(|name, _| self.read.contains(name));
        if self.logs == self.was {
            return;
        }
        let path = folder.join(KEPT);
        let written = serde_json::to_string(&self.logs)
            .map_err(io::Error::other)
            .and_then(|text| write_whole_for_its_owner(&path, &text));
        // Unkept, each log is read from the day's start the next hour,
        // as it was before any was kept.
        if let Err(why) = written {
            eprintln!("cadence: keeping {}: {why}", path.display());
        }
    }
}

impl Log {
    /// Whether `file` is still the log this was read of, and this holds
    /// all it said after `from`; or why not.
    fn holds(&self, file: &mut File, from: i64) -> Result<(), String> {
        if self.from > from {
            return Err("what it said was kept from a later time than is asked".to_owned());
        }
        let size = file
            .metadata()
            .map_err(|why| format!("its size can't be read: {why}"))?
            .len();
        if size < self.read_to {
            return Err(format!(
                "it is {size} bytes, shorter than the {} read of it",
                self.read_to
            ));
        }
        let ends = ends_before(file, self.read_to)
            .map_err(|why| format!("where it was read to can't be read: {why}"))?;
        if ends != self.ends {
            return Err("it isn't the log that was read: its bytes before there differ".to_owned());
        }
        Ok(())
    }
}

/// The bytes of `file` just before `at`, [`ENDS`] of them or all there
/// are.
fn ends_before(file: &mut File, at: u64) -> io::Result<Vec<u8>> {
    let count = ENDS.min(at);
    file.seek(SeekFrom::Start(at - count))?;
    let mut ends = Vec::new();
    file.take(count).read_to_end(&mut ends)?;
    Ok(ends)
}

/// What the log at `log` said after `from` and by `to`, with nothing
/// kept of it: the read from the day's start alone.
#[cfg(test)]
pub fn said_in(log: &Path, from: i64, to: i64) -> io::Result<Vec<Said>> {
    Kept::default().said_in(log, from, to)
}

/// What the writer said after `from` in the log at `file`, in its lines
/// from `start` on, each assistant message's text; the first line is
/// passed over as a line's end where `start` is `mid_line`. Only lines
/// naming the assistant are parsed, since the log holds far more than
/// what it said. An assistant entry with no time to read, or a line
/// holding the assistant's words that isn't whole before the log's
/// last, leaves the log unread, unless the next message with a time is
/// from by `from`: messages are written in time order, so the torn one
/// was too, and a log torn by a crash and then resumed is unread for a
/// day at most, not for good. Only a message dates it, since a
/// session's header or an entry carried from another log may hold an
/// older time than the line before it.
fn read_from(file: &mut File, start: u64, mid_line: bool, from: i64) -> io::Result<Stretch> {
    file.seek(SeekFrom::Start(start))?;
    let mut reader = BufReader::new(file);
    let mut line = Vec::new();
    let mut at_byte = start;
    // Where the whole lines read so far end, once a line's start is known.
    let mut whole_to = (!mid_line).then_some(start);
    if mid_line {
        at_byte += u64::try_from(reader.read_until(b'\n', &mut line)?).unwrap_or(0);
        whole_to = line.ends_with(b"\n").then_some(at_byte);
    }
    let (mut said, mut last) = (Vec::new(), None);
    // Where a torn line starts, and whether lines with no time to read
    // came after it.
    let (mut torn, mut after) = (None, false);
    loop {
        line.clear();
        let read = u64::try_from(reader.read_until(b'\n', &mut line)?).unwrap_or(0);
        if read == 0 {
            break;
        }
        let began = at_byte;
        at_byte += read;
        let ended = line.ends_with(b"\n");
        if ended {
            whole_to = Some(at_byte);
        }
        let text = String::from_utf8_lossy(&line);
        if torn.is_some() {
            let next = serde_json::from_str::<Value>(&text).ok();
            let message = next.filter(|entry| entry["type"] == "message");
            match message.and_then(|entry| seconds(&entry["timestamp"])) {
                Some(at) if at <= from => (torn, after) = (None, false),
                Some(_) => {
                    return Err(io::Error::other("a line of the assistant's isn't whole"));
                }
                None => {
                    after |= !text.trim().is_empty();
                    continue;
                }
            }
        }
        if !text.contains("\"assistant\"") {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<Value>(&text) else {
            torn = Some(began);
            continue;
        };
        if entry["type"] != "message" || entry["message"]["role"] != "assistant" {
            continue;
        }
        let at = seconds(&entry["timestamp"])
            .ok_or_else(|| io::Error::other("an assistant entry has no time to read"))?;
        if at <= from {
            continue;
        }
        let words: Vec<&str> = entry["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|block| block["type"] == "text")
            .filter_map(|block| block["text"].as_str())
            .collect();
        let one = Said {
            at,
            text: words.join("\n"),
        };
        // A last line with no end may still be being written: it's told
        // as it reads now, and read again once it has its end.
        if ended {
            said.push(one);
        } else {
            last = Some(one);
        }
    }
    // Only the log's last line may still be being written; a torn one
    // with more after it, none of which dates it, is torn within the day.
    if torn.is_some() && after {
        return Err(io::Error::other("a line of the assistant's isn't whole"));
    }
    // A torn line left standing is read again, never read past.
    let whole_to = whole_to.map(|to| torn.map_or(to, |torn| to.min(torn)));
    Ok(Stretch {
        said,
        whole_to,
        last,
    })
}

/// Where to start reading the log at `file` for what was said after
/// `from`: a point whose next whole line is an entry at or before it, or
/// the log's start, found by halving, as a log's entries are in time
/// order and a session's log grows for weeks. A point with no time near
/// it is searched before, so nothing after `from` is passed over.
fn start_of(file: &mut File, from: i64) -> io::Result<u64> {
    let (mut low, mut high) = (0, file.metadata()?.len());
    while high - low > SEARCH_LEAST {
        let mid = low + (high - low) / 2;
        if time_after(file, mid)?.is_some_and(|at| at <= from) {
            low = mid;
        } else {
            high = mid;
        }
    }
    Ok(low)
}

/// The time of the first whole line after `offset` in `file` that has
/// one, among the next few.
fn time_after(file: &mut File, offset: u64) -> io::Result<Option<i64>> {
    file.seek(SeekFrom::Start(offset))?;
    let mut reader = BufReader::new(&mut *file);
    let mut line = Vec::new();
    reader.read_until(b'\n', &mut line)?;
    for _ in 0..PROBED {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        let at = serde_json::from_slice::<Value>(&line)
            .ok()
            .and_then(|entry| seconds(&entry["timestamp"]));
        if at.is_some() {
            return Ok(at);
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
