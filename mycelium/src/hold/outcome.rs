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
//! node's does on a cloud room, keeps until a reboot, the temporary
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
    file.write_all(&serde_json::to_vec(&kept).map_err(io::Error::other)?)?;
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
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "it isn't a plain file",
        ));
    }
    let mut said = Vec::new();
    file.take(READ_MOST).read_to_end(&mut said)?;
    let mut outcome: Outcome = serde_json::from_slice(&said).map_err(io::Error::other)?;
    cleaned(&mut outcome);
    Ok(Some(outcome))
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
/// started again as that id does, so it is never read as the new one's.
pub fn forget(dir: &Path, id: &str) {
    // One never kept leaves nothing to take away.
    let _ = fs::remove_file(path(dir, id));
    prune(dir, SystemTime::now());
}

/// Takes away every outcome in `dir` last written before `now` less
/// [`KEPT_FOR`], and every one a holder killed as it wrote left part
/// written.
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
        if old && (name.ends_with(".ended") || name.ends_with(".ended.part")) {
            // Another holder ending may take it away first.
            let _ = fs::remove_file(path);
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
mod tests {
    use super::*;

    fn ended(id: &str) -> Outcome {
        Outcome {
            id: id.to_owned(),
            command: vec!["pi".to_owned()],
            since: "2026-12-01T19:00:00Z".to_owned(),
            at: "2026-12-01T19:00:01Z".to_owned(),
            code: Some(127),
            signal: None,
            tail: vec!["sh: pi: command not found".to_owned()],
            asked: false,
            typed: false,
            pid: None,
            counted: None,
        }
    }

    #[test]
    fn a_line_ended_twice_over_is_kept() {
        // A program's "\r\n" comes off a terminal as "\r\r\n".
        assert_eq!(plain(b"first\r\r\nsecond\r\r\n"), vec!["first", "second"]);
    }

    #[test]
    fn marks_that_reorder_a_line_are_taken_out() {
        assert_eq!(
            plain("a\u{202e}b\u{2066}c\u{200f}d".as_bytes()),
            vec!["abcd"],
            "so a line prints as it reads"
        );
    }

    #[test]
    fn a_tail_cut_keeps_what_it_can() {
        let mut tail = Tail::default();
        tail.keep(&[b'y'; TAIL_BYTES * 2]);
        assert_eq!(
            tail.lines(),
            vec!["y".repeat(LINE_MOST)],
            "a last line longer than what is kept is still said"
        );
        let mut tail = Tail::default();
        tail.keep(b"gone\n");
        tail.keep(b"first\n");
        // Past the most by "gone\n" alone, so the cut falls on a line's end.
        tail.keep(&[b'z'; TAIL_BYTES - 6]);
        assert_eq!(
            tail.lines(),
            vec!["first".to_owned(), "z".repeat(LINE_MOST)],
            "a line whole after the cut is kept"
        );
    }

    #[test]
    fn a_programs_output_reads_as_the_lines_a_terminal_shows() {
        let shown = b"\x1b[1;31merror:\x1b[0m no pi\r\n\x1b]0;a title\x07\
                      50%\r100%\n\n\tdone\x08\x1b(B\n";
        assert_eq!(
            plain(shown),
            vec!["error: no pi", "100%", " done"],
            "escapes, titles and controls go, a return draws the line again"
        );
        let many = (0..30)
            .map(|line| format!("line {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        let lines = plain(many.as_bytes());
        assert_eq!(lines.len(), TAIL_LINES, "only the last lines are said");
        assert_eq!(lines.last().map(String::as_str), Some("line 29"));
        let long = "x".repeat(LINE_MOST * 2);
        assert_eq!(
            plain(long.as_bytes())[0].chars().count(),
            LINE_MOST,
            "a long line is cut"
        );
    }

    #[test]
    fn a_tail_keeps_the_last_of_what_came_and_drops_a_line_cut_short() {
        let mut tail = Tail::default();
        tail.keep(b"first\n");
        tail.keep(b"second\n");
        assert_eq!(tail.lines(), vec!["first", "second"], "all of it is kept");
        let mut tail = Tail::default();
        tail.keep(&[b'y'; TAIL_BYTES]);
        tail.keep(b"\nthe end\n");
        assert_eq!(
            tail.lines(),
            vec!["the end"],
            "the line whose start was let go is left out"
        );
    }

    #[test]
    fn an_outcome_kept_is_read_back_and_one_past_its_week_goes() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().expect("a temporary folder");
        write(dir.path(), &ended("old1")).expect("the old one is kept");
        let old = SystemTime::now() - KEPT_FOR - Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(path(dir.path(), "old1"))
            .and_then(|file| file.set_modified(old))
            .expect("it is made a week old");
        write(dir.path(), &ended("new1")).expect("the new one is kept");
        assert_eq!(
            read(dir.path(), "new1").expect("it reads"),
            Some(ended("new1")),
            "read back"
        );
        assert_eq!(
            read(dir.path(), "old1").expect("it reads"),
            None,
            "one past its week goes"
        );
        let mode = fs::metadata(path(dir.path(), "new1"))
            .expect("it is there")
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "only its login reads it");
        forget(dir.path(), "new1");
        assert_eq!(
            read(dir.path(), "new1").expect("it reads"),
            None,
            "forgotten"
        );
    }

    #[test]
    fn one_that_wont_read_is_said_to_be_kept() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::write(path(dir.path(), "torn1"), b"{\"id\": \"torn").expect("a torn one");
        assert!(read(dir.path(), "torn1").is_err(), "a torn one is an error");
        assert!(
            read(dir.path(), "none1").is_ok_and(|kept| kept.is_none()),
            "none kept is none"
        );
    }

    #[test]
    fn a_part_written_one_past_its_week_goes() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let part = dir.path().join(".left1.ended.part");
        fs::write(&part, b"{").expect("a part written one");
        let old = SystemTime::now() - KEPT_FOR - Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(&part)
            .and_then(|file| file.set_modified(old))
            .expect("it is made a week old");
        write(dir.path(), &ended("new2")).expect("a new one is kept");
        assert!(
            !part.exists(),
            "a holder killed as it wrote leaves nothing for good"
        );
    }

    // Round council-20261202T074457221-000004: what came once a key was
    // typed was kept for a week, its echo among it.
    #[test]
    fn a_tail_keeps_nothing_once_a_key_is_typed() {
        let mut tail = Tail::default();
        tail.keep(b"before\n");
        tail.typed();
        tail.keep(b"hunter2\n");
        // Round council-20261202T130025555-000013: what came before was
        // kept, and shown at the hold's end as its last words, though days
        // of the program's work may have followed it.
        assert!(
            tail.lines().is_empty(),
            "nothing, not even what came before it, which isn't its last: {:?}",
            tail.lines()
        );
    }

    // Round council-20261202T130025555-000013: an escape left open took
    // every line after it, the ones saying why among them.
    #[test]
    fn an_escape_left_open_ends_with_its_line() {
        assert_eq!(
            plain(b"first\n\x1b]0;a title\nwhy it failed\n"),
            vec!["first", "why it failed"]
        );
        assert_eq!(
            plain(b"first\n\x1b[12\nwhy it failed\n"),
            vec!["first", "why it failed"]
        );
    }

    // Round council-20261202T130025555-000013: the Arabic letter mark
    // reorders a line as the others taken out do.
    #[test]
    fn the_arabic_letter_mark_is_taken_out() {
        assert_eq!(plain("a\u{061c}b".as_bytes()), vec!["ab"]);
    }

    // Round council-20261202T074457221-000004: a long last line cut short
    // and ending in a newline read as nothing at all.
    #[test]
    fn a_line_cut_short_is_kept_where_no_whole_one_follows_it() {
        let mut tail = Tail::default();
        let mut long = vec![b'y'; TAIL_BYTES + 10];
        long.push(b'\n');
        tail.keep(&long);
        assert_eq!(tail.lines(), vec!["y".repeat(LINE_MOST)]);
    }

    // Round council-20261202T074457221-000004: a long command made a good
    // outcome read as torn.
    #[test]
    fn an_outcome_of_a_long_command_reads_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut long = ended("long1");
        // Round council-20261202T130025555-000013: past the most words
        // kept, so dropping that cap fails.
        long.command = vec!["x".repeat(40 * 1024); WORDS_MOST * 2];
        write(dir.path(), &long).expect("it is kept");
        let kept = read(dir.path(), "long1")
            .expect("it reads")
            .expect("it is there");
        assert_eq!(kept.command.len(), WORDS_MOST, "its words are cut short");
        assert!(
            kept.command
                .iter()
                .all(|word| word.chars().count() <= LINE_MOST),
            "its words are cut: {:?}",
            kept.command.iter().map(String::len).collect::<Vec<_>>()
        );
    }

    // Round council-20261202T074457221-000004: only the tail was cleaned,
    // and the file was opened following a link and waiting on a pipe.
    #[test]
    fn what_is_read_is_cleaned_and_only_from_a_plain_file() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut planted = ended("plant1");
        planted.at = "2026\u{1b}]0;owned\u{7}-12-01".to_owned();
        planted.since = "a\u{202e}b".to_owned();
        planted.command = vec!["p\u{1b}[2Ji".to_owned()];
        planted.tail = vec!["t\u{7}ail".to_owned()];
        // A time that holds an escape is no time, so its count is none.
        planted.counted = Some(Counted {
            joined: 0,
            unjoined_since: Some("2026-12-09T08:00:00Z\u{1b}[2J".to_owned()),
        });
        fs::write(
            path(dir.path(), "plant1"),
            serde_json::to_vec(&planted).expect("JSON"),
        )
        .expect("one written by hand");
        let kept = read(dir.path(), "plant1")
            .expect("it reads")
            .expect("it is there");
        for said in [&kept.at, &kept.since, &kept.command[0], &kept.tail[0]] {
            assert!(said.chars().all(shows), "cleaned: {said:?}");
        }
        assert_eq!(kept.counted, None, "and what it counted is none: {kept:?}");
        std::os::unix::fs::symlink(path(dir.path(), "plant1"), path(dir.path(), "link1"))
            .expect("a link");
        assert!(read(dir.path(), "link1").is_err(), "a link is refused");
        let made = std::process::Command::new("mkfifo")
            .arg(path(dir.path(), "pipe1"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe is made");
        let (told, heard) = std::sync::mpsc::channel();
        let at = dir.path().to_owned();
        std::thread::spawn(move || {
            let _ = told.send(read(&at, "pipe1").is_err());
        });
        assert_eq!(
            heard.recv_timeout(Duration::from_secs(10)),
            Ok(true),
            "a pipe is refused rather than waited on"
        );
    }

    // Round council-20261202T074457221-000004: the last words written once
    // read could land over a new hold's of the same id.
    #[test]
    fn last_words_land_only_over_what_they_follow() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let first = ended("again2");
        let mut last = first.clone();
        last.tail.push("and then".to_owned());
        write(dir.path(), &first).expect("the first is kept");
        rewrite(dir.path(), &first, &last).expect("the last is kept");
        assert_eq!(
            read(dir.path(), "again2").expect("it reads"),
            Some(last.clone())
        );
        let mut newer = ended("again2");
        newer.code = Some(0);
        write(dir.path(), &newer).expect("a new hold's is kept");
        rewrite(dir.path(), &last, &first).expect("nothing is kept");
        assert_eq!(
            read(dir.path(), "again2").expect("it reads"),
            Some(newer),
            "the new hold's stands"
        );
    }

    #[test]
    fn how_it_ended_reads_after_it() {
        let mut outcome = ended("a1");
        assert_eq!(outcome.how(), "exited 127");
        outcome.code = None;
        outcome.signal = Some(9);
        assert_eq!(outcome.how(), "was killed by signal 9");
        outcome.signal = None;
        assert_eq!(outcome.how(), "ended before its program started");
        outcome.code = Some(75);
        outcome.asked = true;
        assert_eq!(
            outcome.how(),
            "was ended as asked",
            "an end asked for says nothing of the code it made"
        );
    }
}
