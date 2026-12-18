//! How a held program ended, kept as `<id>.ended` in the realm's folder of
//! held sessions once its holder lets it go, so whoever asks after a hold
//! that is gone is told how it ended and the last it showed, rather than
//! only that nothing is held: a program that dies as it starts, as one
//! its launcher can't find does, leaves no other trace the asker can read.
//!
//! Its last output is kept as the lines a terminal shows of it, its
//! escapes and control characters taken out, so it can be printed to any
//! terminal as it is. It stays on this machine, in a folder only its
//! login reads, as the journal's account of each run does: the node sends
//! none of it over a link, and only what runs as this login, as an attach
//! over SSH does, reads it. Each is kept for [`KEPT_FOR`] wherever the
//! folder is: the login's runtime folder, which a login that lingers, as a
//! node's does on a cloud machine, keeps until a reboot, the temporary
//! folder where there is none, or a Mac's cache folder, on disk. A hold
//! started again as the same id takes its old one away. Nothing is kept
//! of what the program shows once a key is typed, as its echo or its
//! drawing may hold what was typed.

use std::collections::VecDeque;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::iter::Peekable;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::str::Chars;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

pub mod asked_by;
pub mod unstarted;

/// The most of a program's last output kept, in bytes, before it is
/// read as lines.
pub const TAIL_BYTES: usize = 8192;

/// The most lines of it said.
pub const TAIL_LINES: usize = 12;

/// The most characters of each of those lines.
pub const LINE_MOST: usize = 200;

/// The most of an outcome file read, far past what [`TAIL_LINES`] of
/// [`LINE_MOST`] and a program's words come to.
const READ_MOST: u64 = 64 * 1024;

/// The most words of a program kept, each cut to [`LINE_MOST`], so an
/// outcome stays well inside [`READ_MOST`] whatever it was started with.
const WORDS_MOST: usize = 32;

/// How long an outcome is kept once its hold ended.
pub const KEPT_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// How a held program ended, and what it showed last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    /// The hold's id.
    pub id: String,
    /// The program and its arguments, as last started.
    pub command: Vec<String>,
    /// When the hold began, as an RFC 3339 time.
    pub since: String,
    /// When it ended, as an RFC 3339 time.
    pub at: String,
    /// The code its program exited with, if it exited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    /// The signal that ended its program, if one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// The last lines its program showed, oldest first ([`plain`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tail: Vec<String>,
    /// Whether it ended as asked, as `holds <id> end` asks, rather than
    /// on its own: a program ended so exits as a signal or its park makes
    /// it, which says nothing of a failure.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asked: bool,
    /// Whether a key was typed in it, after which nothing it showed is
    /// kept, so its tail is empty for that rather than for showing nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub typed: bool,
    /// The process its program last ran as, if it started one, by which
    /// a reader knows the session that process was, as
    /// [`crate::mesh::held_by`] knows one that runs. A holder too old
    /// to say it leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// What its record last said of the terminals joined to it, as the
    /// hold ended ([`Counted`]), by which whoever starts its session
    /// again knows whether one ever was. A holder too old to count
    /// them leaves it out, and one that is no count is read as none
    /// ([`Counted::or_none`]), costing the outcome this word alone.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "Counted::or_none"
    )]
    pub counted: Option<Counted>,
}

/// What a hold's record said of the terminals joined to it: how many
/// were and, while none was, when the last left, as
/// [`crate::hold::Held`] says both. None joined with no time is a hold
/// nobody joined whose holder was told nobody had before it either.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counted {
    /// How many terminals were joined to it.
    pub joined: u32,
    /// While none was, when the last left or its holder began (RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unjoined_since: Option<String>,
}

impl Counted {
    /// What `said` counts, held to the record's rule
    /// ([`Self::held_to_the_record`]), or none where it is no count:
    /// read from its own JSON as it stands, so no shape of it, a number
    /// past holding or an array too deep, fails the outcome it is in.
    fn or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        let said = Option::<Box<serde_json::value::RawValue>>::deserialize(said)?;
        let counted = said.and_then(|said| serde_json::from_str::<Self>(said.get()).ok());
        Ok(counted.and_then(Self::held_to_the_record))
    }

    /// This count as a hold's record says one: a time only while none
    /// is joined, as [`crate::mesh::joined_as`] holds a link's, and
    /// only one that is a time. None joined beside a time that is none
    /// is no count at all: with no time it would say nobody ever was.
    fn held_to_the_record(self) -> Option<Self> {
        let Self {
            joined,
            unjoined_since,
        } = self;
        match unjoined_since.filter(|_| joined == 0) {
            Some(since) => (since.parse::<jiff::Timestamp>().is_ok()).then_some(Self {
                joined,
                unjoined_since: Some(since),
            }),
            None => Some(Self {
                joined,
                unjoined_since: None,
            }),
        }
    }
}

/// The most outcomes [`kept`] reads of one folder.
const KEPT_MOST: usize = 512;

impl Outcome {
    /// How it ended, in words that follow "it", as "exited 127".
    #[must_use]
    pub fn how(&self) -> String {
        if self.asked {
            return "was ended as asked".to_owned();
        }
        match (self.code, self.signal) {
            (Some(code), _) => format!("exited {code}"),
            (None, Some(signal)) => format!("was killed by signal {signal}"),
            (None, None) => "ended before its program started".to_owned(),
        }
    }
}

/// Where the outcome of the hold `id` in `dir` is kept.
#[must_use]
pub fn path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.ended"))
}

/// Keeps `outcome` in `dir`, whole or not at all, readable by this login
/// alone, and takes away any there older than [`KEPT_FOR`].
///
/// # Errors
///
/// Where the file can't be written.
pub fn write(dir: &Path, outcome: &Outcome) -> io::Result<()> {
    put(dir, outcome, false)
}

/// Keeps `outcome` as [`write`] does, its file saying `"unread": true`
/// beside it: the holder has not yet read the program's last output to
/// its end, so `tail` and `typed` may still change. The holder writes
/// the file again without the key once it has ([`rewrite`]); one killed
/// between the two leaves a file that says it for good. A file from a
/// holder before the key says none, and reads as whole.
///
/// # Errors
///
/// Where the file can't be written.
pub fn write_unread(dir: &Path, outcome: &Outcome) -> io::Result<()> {
    put(dir, outcome, true)
}

/// Keeps `outcome` in `dir`, its file saying `unread` where that is so.
fn put(dir: &Path, outcome: &Outcome, unread: bool) -> io::Result<()> {
    // Written beside it under a name no reader takes, then put in its
    // place, so a reader finds all of it or none.
    let writing = dir.join(format!(".{}.ended.part", outcome.id));
    // One a holder left part-written keeps its own mode, so it goes first,
    // and one put there since is refused rather than followed.
    let _ = fs::remove_file(&writing);
    let mut file = fs::File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&writing)?;
    let kept = Outcome {
        command: outcome
            .command
            .iter()
            .take(WORDS_MOST)
            .map(|word| word.chars().take(LINE_MOST).collect())
            .collect(),
        ..outcome.clone()
    };
    let mut said = serde_json::to_value(&kept).map_err(io::Error::other)?;
    if unread && let Some(said) = said.as_object_mut() {
        said.insert("unread".to_owned(), true.into());
    }
    file.write_all(&serde_json::to_vec(&said).map_err(io::Error::other)?)?;
    drop(file);
    fs::rename(&writing, path(dir, &outcome.id))?;
    prune(dir, SystemTime::now());
    Ok(())
}

/// Keeps `now` in `dir` in place of `was`, as a holder keeps its last
/// words once read, only while `was` is still what is kept, so a hold
/// started again as its id meanwhile never finds the old one's.
///
/// # Errors
///
/// Where the file can't be written.
pub fn rewrite(dir: &Path, was: &Outcome, now: &Outcome) -> io::Result<()> {
    // Read as it was kept, its words cut as `write` cuts them.
    let mut kept = was.clone();
    kept.command = kept
        .command
        .into_iter()
        .take(WORDS_MOST)
        .map(|word| word.chars().take(LINE_MOST).collect())
        .collect();
    cleaned(&mut kept);
    match read(dir, &was.id) {
        Ok(Some(there)) if there == kept => write(dir, now),
        _ => Ok(()),
    }
}

/// The outcome kept of the hold `id` in `dir`, if one is.
///
/// # Errors
///
/// Where one is kept but won't read.
pub fn read(dir: &Path, id: &str) -> io::Result<Option<Outcome>> {
    Ok(written(dir, id)?.map(|written| written.outcome))
}

/// A kept end as its file says it.
#[derive(Debug)]
pub struct Written {
    /// The outcome, as [`read`] reads it.
    pub outcome: Outcome,
    /// Whether the file says `unread`: its holder has yet to read the
    /// program's last output, so `tail` and `typed` may still change
    /// ([`write_unread`]). One that says no such key, or says it as
    /// anything but `true`, doesn't.
    pub unread: bool,
    /// When the file was written.
    pub at: SystemTime,
}

impl Written {
    /// Whether the tail is the program's last: the file says no
    /// `unread`, and was written `settled` ago or more. A holder from
    /// before the key keeps its end twice and says neither apart, so
    /// a file that says nothing is taken as whole only once such a
    /// holder's wait for last output is over.
    #[must_use]
    pub fn whole(&self, settled: Duration) -> bool {
        !self.unread && self.at.elapsed().is_ok_and(|age| age >= settled)
    }
}

/// The outcome kept of the hold `id` in `dir` as its file says it, if
/// one is.
///
/// # Errors
///
/// Where one is kept but won't read.
pub fn written(dir: &Path, id: &str) -> io::Result<Option<Written>> {
    use rustix::fs::{Mode, OFlags};
    // Never a link followed, a pipe waited on or a terminal taken, since
    // anything of this login may have put one there.
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = match rustix::fs::open(path(dir, id), flags, Mode::empty()) {
        Ok(file) => fs::File::from(file),
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let kept = file.metadata()?;
    if !kept.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "it isn't a plain file",
        ));
    }
    let at = kept.modified()?;
    let mut said = Vec::new();
    file.take(READ_MOST).read_to_end(&mut said)?;
    let mut outcome: Outcome = serde_json::from_slice(&said).map_err(io::Error::other)?;
    cleaned(&mut outcome);
    let unread = serde_json::from_slice::<serde_json::Value>(&said)
        .ok()
        .and_then(|said| said.get("unread").and_then(serde_json::Value::as_bool))
        .unwrap_or(false);
    Ok(Some(Written {
        outcome,
        unread,
        at,
    }))
}

/// Every outcome kept in `dir` that reads, at most [`KEPT_MOST`] of
/// them: none where the folder can't be listed, and none of one that
/// won't read, since a reader of them all judges what is there.
#[must_use]
pub fn kept(dir: &Path) -> Vec<Outcome> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let id = name.to_str()?.strip_suffix(".ended")?;
            // Its name is the id it is read by, so one named for
            // another hold is read as nobody's.
            read(dir, id).ok()?.filter(|outcome| outcome.id == id)
        })
        .take(KEPT_MOST)
        .collect()
}

/// Takes out of every word of `outcome` it prints what a terminal would
/// act on, since anything of this login may have written it.
fn cleaned(outcome: &mut Outcome) {
    let words = outcome.tail.iter_mut().chain(&mut outcome.command);
    let times = [&mut outcome.id, &mut outcome.since, &mut outcome.at];
    for word in words.chain(times) {
        *word = word.chars().filter(|shown| shows(*shown)).collect();
    }
}

/// Takes away the outcome kept of the hold `id` in `dir`, as a hold
/// started again as that id does, so it is never read as the new one's,
/// and with it who asked its end and what its holder last tried that
/// didn't start.
pub fn forget(dir: &Path, id: &str) {
    // One never kept leaves nothing to take away.
    let _ = fs::remove_file(path(dir, id));
    let _ = fs::remove_file(asked_by::path(dir, id));
    unstarted::forget(dir, id);
    prune(dir, SystemTime::now());
}

/// Takes away every outcome in `dir` last written before `now` less
/// [`KEPT_FOR`], every one a holder killed as it wrote left part
/// written, and what is kept beside them by their rules: who asked an
/// end ([`asked_by`]) and what a holder tried ([`unstarted`]).
fn prune(dir: &Path, now: SystemTime) {
    let Some(before) = now.checked_sub(KEPT_FOR) else {
        return;
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let old = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|written| written < before);
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let ended = [".ended", ".ended.part", ".asker", ".asker.part"];
        let tried = [".unstarted", ".unstarted.part", ".unstarted.told"];
        if old
            && ended
                .into_iter()
                .chain(tried)
                .any(|end| name.ends_with(end))
        {
            // Another holder ending may take it away first.
            let _ = fs::remove_file(&path);
            // A node's mark that it told what was tried is written
            // after it, and goes with it.
            if let Some(id) = name.strip_suffix(".unstarted") {
                let _ = fs::remove_file(unstarted::told(dir, id));
            }
        }
    }
}

/// The last of a program's output, at most [`TAIL_BYTES`], as it came.
#[derive(Debug, Default)]
pub struct Tail {
    bytes: VecDeque<u8>,
    /// Whether what was let go before what is kept ended partway through
    /// a line, so its first line is only the end of one.
    mid_line: bool,
    /// Whether a key was given the program, after which nothing is kept.
    typed: bool,
}

impl Tail {
    /// Keeps `bytes`, as the program showed them next.
    pub fn keep(&mut self, bytes: &[u8]) {
        if self.typed {
            return;
        }
        let start = bytes.len().saturating_sub(TAIL_BYTES);
        let kept = &bytes[start..];
        if start > 0 {
            self.bytes.clear();
            self.mid_line = bytes[start - 1] != b'\n';
        } else {
            let over = (self.bytes.len() + kept.len()).saturating_sub(TAIL_BYTES);
            if let Some(last) = self.bytes.drain(..over).next_back() {
                self.mid_line = last != b'\n';
            }
        }
        self.bytes.extend(kept);
    }

    /// Keeps nothing more, as a key was given the program, whose echo
    /// or drawing may hold it, and lets go of what it kept: the lines
    /// from before it aren't the program's last, which may come days on.
    pub fn typed(&mut self) {
        self.typed = true;
        self.bytes.clear();
        self.mid_line = false;
    }

    /// Whether a key was given the program, so nothing is kept for that.
    #[must_use]
    pub const fn was_typed(&self) -> bool {
        self.typed
    }

    /// What is kept, as the lines a terminal shows of it ([`plain`]),
    /// a first line cut short left out where a whole one follows it.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let (front, back) = self.bytes.as_slices();
        let mut bytes = [front, back].concat();
        if self.mid_line
            && let Some(first) = bytes.iter().position(|byte| *byte == b'\n')
            && !plain(&bytes[first + 1..]).is_empty()
        {
            bytes.drain(..=first);
        }
        plain(&bytes)
    }
}

/// Whether `shown` is printed as it is: not a control character, nor one
/// of the marks that reorder a line, which would make it read as what it
/// isn't.
fn shows(shown: char) -> bool {
    !shown.is_control()
        && !matches!(
            shown,
            '\u{061c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}

/// `bytes` as the last [`TAIL_LINES`] lines a terminal shows of them, each
/// at most [`LINE_MOST`] characters: escapes, as colours and cursor moves,
/// and control characters taken out, a carriage return before anything
/// but a newline drawing the line again, and blank lines left out.
#[must_use]
pub fn plain(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut chars = text.chars().peekable();
    while let Some(next) = chars.next() {
        match next {
            '\u{1b}' => past_escape(&mut chars),
            '\n' => lines.push(std::mem::take(&mut line)),
            '\r' => {
                // A terminal's "\r\n" may come as "\r\r\n", one line end.
                while chars.peek() == Some(&'\r') {
                    chars.next();
                }
                if chars.peek() != Some(&'\n') {
                    line.clear();
                }
            }
            '\t' => line.push(' '),
            shown if shows(shown) => line.push(shown),
            _ => {}
        }
    }
    lines.push(line);
    let lines: Vec<String> = lines
        .into_iter()
        .map(|line| line.trim_end().chars().take(LINE_MOST).collect::<String>())
        .filter(|line| !line.is_empty())
        .collect();
    let skipped = lines.len().saturating_sub(TAIL_LINES);
    lines.into_iter().skip(skipped).collect()
}

/// Reads `chars` past the escape whose `ESC` was just read: a control
/// sequence to its final byte, a string such as a title to its `BEL` or
/// string terminator, a character set's choice to its one letter, and any
/// other to the one character after `ESC`. One left open ends before the
/// line does, so the lines after it, which may say why, are still read.
fn past_escape(chars: &mut Peekable<Chars<'_>>) {
    match chars.next() {
        Some('[') => {
            // Its parameters and middle bytes, then its final one; any
            // other ends it unread, as a terminal drops one malformed.
            while let Some(&next) = chars.peek() {
                if !('\u{20}'..='\u{7e}').contains(&next) {
                    break;
                }
                chars.next();
                if ('\u{40}'..='\u{7e}').contains(&next) {
                    break;
                }
            }
        }
        Some(']' | 'P' | '_' | '^' | 'X') => {
            while let Some(&next) = chars.peek() {
                if next == '\n' {
                    break;
                }
                chars.next();
                if next == '\u{7}' {
                    break;
                }
                if next == '\u{1b}' && chars.peek() == Some(&'\\') {
                    chars.next();
                    break;
                }
            }
        }
        Some('(' | ')' | '*' | '+') => {
            chars.next();
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
