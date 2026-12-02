//! How a held program ended, kept as `<id>.ended` in the realm's folder of
//! held sessions once its holder lets it go, so whoever asks after a hold
//! that is gone is told how it ended and the last it showed, rather than
//! only that nothing is held: a program that dies as it starts, as one
//! its launcher can't find does, leaves no other trace the asker can read.
//!
//! Its last output is kept as the lines a terminal shows of it, its
//! escapes and control characters taken out, so it can be printed to any
//! terminal as it is. It stays on this machine, in a folder only its
//! login reads, as the journal's account of each run does; nothing here
//! crosses a link. Each is kept for [`KEPT_FOR`], and a hold started
//! again as the same id takes its old one away.

use std::collections::VecDeque;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

/// The most of a program's last output kept, in bytes, before it is
/// read as lines.
pub const TAIL_BYTES: usize = 8192;

/// The most lines of it said.
pub const TAIL_LINES: usize = 12;

/// The most characters of each of those lines.
pub const LINE_MOST: usize = 200;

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
}

impl Outcome {
    /// How it ended, in words that follow "it", as "exited 127".
    #[must_use]
    pub fn how(&self) -> String {
        String::new()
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
    let _ = outcome;
    prune(dir, SystemTime::now());
    Ok(())
}

/// The outcome kept of the hold `id` in `dir`, if one is.
#[must_use]
pub fn read(dir: &Path, id: &str) -> Option<Outcome> {
    let _ = (dir, id);
    None
}

/// Takes away the outcome kept of the hold `id` in `dir`, as a hold
/// started again as that id does, so it is never read as the new one's.
pub fn forget(dir: &Path, id: &str) {
    let _ = (dir, id);
}

/// Takes away every outcome in `dir` last written before `now` less
/// [`KEPT_FOR`].
fn prune(dir: &Path, now: SystemTime) {
    let _ = (dir, now);
}

/// The last of a program's output, at most [`TAIL_BYTES`], as it came.
#[derive(Debug, Default)]
pub struct Tail {
    bytes: VecDeque<u8>,
    /// Whether some came before what is kept, so its first line may be
    /// only the end of one.
    cut: bool,
}

impl Tail {
    /// Keeps `bytes`, as the program showed them next.
    pub fn keep(&mut self, bytes: &[u8]) {
        let _ = bytes;
    }

    /// What is kept, as the lines a terminal shows of it ([`plain`]),
    /// a first line cut short left out.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let _ = (&self.bytes, self.cut);
        Vec::new()
    }
}

/// `bytes` as the last [`TAIL_LINES`] lines a terminal shows of them, each
/// at most [`LINE_MOST`] characters: escapes, as colours and cursor moves,
/// and control characters taken out, a carriage return before anything
/// but a newline drawing the line again, and blank lines left out.
#[must_use]
pub fn plain(bytes: &[u8]) -> Vec<String> {
    let _ = bytes;
    Vec::new()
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
        }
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
        let many: String = (0..30).map(|line| format!("line {line}\n")).collect();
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
        std::fs::File::options()
            .write(true)
            .open(path(dir.path(), "old1"))
            .and_then(|file| file.set_modified(old))
            .expect("it is made a week old");
        write(dir.path(), &ended("new1")).expect("the new one is kept");
        assert_eq!(read(dir.path(), "new1"), Some(ended("new1")), "read back");
        assert_eq!(read(dir.path(), "old1"), None, "one past its week goes");
        let mode = std::fs::metadata(path(dir.path(), "new1"))
            .expect("it is there")
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "only its login reads it");
        forget(dir.path(), "new1");
        assert_eq!(read(dir.path(), "new1"), None, "forgotten");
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
    }
}
