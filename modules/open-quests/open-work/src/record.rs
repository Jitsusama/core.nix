//! The record of open work as open-work-page keeps it: read whole, as a
//! plain file, with the time it came. How it's read changes apart from
//! how it's set to a terminal, which setting.rs keeps.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::time::UNIX_EPOCH;

use terminal_kit::layout;

/// The record is a few tens of kilobytes; a file past this is no record.
const MOST_READ: u64 = 1024 * 1024;

/// The last line of a whole record, as the machine that keeps it writes one.
const ENDS: &str = "End of the record.";

/// The record is written each half hour; one this many seconds old has
/// stopped coming, as its page says too (../open-work-page.py).
pub const STOPPED: u64 = 2 * 60 * 60;

/// A whole record: its lines, without the one that ends it, and when it
/// came to this machine, in seconds since the epoch.
#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub lines: Vec<String>,
    pub came: u64,
}

/// Why a record isn't read.
#[derive(Debug)]
pub enum Unread {
    /// None is there: none has come.
    Gone,
    /// What's there is no record, and why.
    Unfit(&'static str),
    /// It couldn't be read, and what the system said.
    Failed(io::Error),
}

/// How many items in how many quests a record's first line counts, as
/// `OPEN WORK WITH NO LIVE OWNER: 57 items in 24 quests`, where it reads so.
pub fn counted(first: &str) -> Option<(u64, u64)> {
    let (_, count) = first.rsplit_once(": ")?;
    let words: Vec<&str> = count.split_whitespace().collect();
    match words.as_slice() {
        [items, "item" | "items", "in", quests, "quest" | "quests"] => {
            Some((items.parse().ok()?, quests.parse().ok()?))
        }
        _ => None,
    }
}

/// Whether a line opens a part of the record's list: at the margin, a
/// figure and a full stop, then its heading, as `3. ROOMS DO EVERYTHING`.
fn opens_a_part(line: &str) -> bool {
    line.split_once(". ").is_some_and(|(figure, _)| {
        !figure.is_empty() && figure.bytes().all(|digit| digit.is_ascii_digit())
    })
}

impl Record {
    /// The record at `path`, read through no link and no further than a
    /// record runs, every character the kit keeps from a terminal left
    /// out (`layout::drawn`), since its words are another machine's.
    pub fn read(path: &Path) -> Result<Self, Unread> {
        let about = fs::symlink_metadata(path).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => Unread::Gone,
            _ => Unread::Failed(error),
        })?;
        if about.file_type().is_symlink() {
            return Err(Unread::Unfit(
                "it is a link, and a record is read through none",
            ));
        }
        if !about.file_type().is_file() {
            return Err(Unread::Unfit("it is no plain file"));
        }
        let mut held = Vec::new();
        File::open(path)
            .and_then(|file| file.take(MOST_READ + 1).read_to_end(&mut held))
            .map_err(Unread::Failed)?;
        if held.len() as u64 > MOST_READ {
            return Err(Unread::Unfit("it is larger than a record of open work is"));
        }
        let came = about
            .modified()
            .ok()
            .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |since| since.as_secs());
        Self::of(&String::from_utf8_lossy(&held), came)
            .ok_or(Unread::Unfit("it does not end as a whole record does"))
    }

    /// The record its words spell, where they end as a whole one does.
    fn of(words: &str, came: u64) -> Option<Self> {
        let whole = words.strip_suffix('\n')?;
        let mut lines: Vec<String> = layout::drawn(whole)
            .lines()
            .map(|line| line.trim_end().to_owned())
            .collect();
        if lines.pop()? != ENDS {
            return None;
        }
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        Some(Self { lines, came })
    }

    /// What it opens with, before its list: how much is open, what was
    /// read and where the open work sits. A record with no list is all
    /// opening.
    pub fn opening(&self) -> &[String] {
        let list = self
            .lines
            .windows(2)
            .position(|pair| pair[0].is_empty() && opens_a_part(&pair[1]));
        match list {
            Some(gap) => &self.lines[..gap],
            None => &self.lines,
        }
    }

    /// Whether it has stopped coming, by a clock that reads `now`.
    pub fn stopped(&self, now: u64) -> bool {
        now.saturating_sub(self.came) > STOPPED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE: &str = "OPEN WORK WITH NO LIVE OWNER: 3 items in 2 quests\n\nRead \
        today.\n\n  1. What you type in    3 items in 2 quests\n\n1. WHAT YOU TYPE IN: 3 \
        items in 2 quests\n\n  A Quest  [ABCDEF]\n    - An item.\n\nEnd of the record.\n";

    #[test]
    fn a_whole_record_is_read_without_the_line_that_ends_it() {
        let record = Record::of(WHOLE, 7).expect("it ends as a whole record does");
        assert_eq!(record.came, 7);
        assert_eq!(
            record.lines.last().map(String::as_str),
            Some("    - An item.")
        );
    }

    #[test]
    fn a_record_that_does_not_end_whole_is_not_read() {
        for cut in [
            "",
            "OPEN WORK\n",
            "OPEN WORK\nEnd of the record.",
            "OPEN WORK\nnot the End of the record.\n",
        ] {
            assert_eq!(Record::of(cut, 0), None, "{cut:?}");
        }
    }

    #[test]
    fn the_opening_stops_before_the_first_part_of_the_list() {
        let record = Record::of(WHOLE, 0).expect("it ends as a whole record does");
        assert_eq!(
            record.opening().last().map(String::as_str),
            Some("  1. What you type in    3 items in 2 quests")
        );
    }

    #[test]
    fn a_record_with_no_list_is_all_opening() {
        let record = Record::of("NOTHING IS OPEN\n\nRead today.\n\nEnd of the record.\n", 0)
            .expect("it ends as a whole record does");
        assert_eq!(record.opening(), record.lines.as_slice());
    }

    #[test]
    fn the_first_line_is_counted_where_it_reads_as_a_count() {
        assert_eq!(
            counted("OPEN WORK WITH NO LIVE OWNER: 57 items in 24 quests"),
            Some((57, 24))
        );
        assert_eq!(counted("OPEN WORK: 1 item in 1 quest"), Some((1, 1)));
        assert_eq!(counted("OPEN WORK: none"), None);
        assert_eq!(counted("No count here"), None);
    }

    #[test]
    fn a_character_that_steers_a_terminal_is_left_out() {
        let record = Record::of("OPEN\u{1b}[2J WORK\u{202e}\nEnd of the record.\n", 0)
            .expect("it ends as a whole record does");
        assert_eq!(record.lines, ["OPEN[2J WORK"]);
    }

    #[test]
    fn a_record_stops_coming_past_two_hours() {
        let record = Record {
            lines: Vec::new(),
            came: 1_000,
        };
        assert!(!record.stopped(1_000 + STOPPED), "two hours on");
        assert!(record.stopped(1_001 + STOPPED), "a second past them");
        // A clock behind the record's time reads it as just come.
        assert!(!record.stopped(10), "by a clock behind it");
    }
}
