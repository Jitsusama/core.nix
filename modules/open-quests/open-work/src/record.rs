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

/// The record is written each hour or oftener; one this many seconds old has
/// stopped coming, as its page says too (../open-work-page.py).
pub const STOPPED: u64 = 2 * 60 * 60;

/// A record dated further ahead of this machine's clock than this many
/// seconds came at no time it tells and would never read as stopped, so
/// it's turned away, as its page turns it away.
const AHEAD: u64 = 10 * 60;

/// The first second of 2020: no record came before its page was written.
const EARLIEST: u64 = 1_577_836_800;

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

/// How many items in how many hyphae a record's first line counts, as
/// `OPEN WORK WITH NO LIVE OWNER: 57 items in 24 hyphae`, where it reads so.
/// A record written before 17 December 2026 counts them as quests, and
/// is read the same.
pub fn counted(first: &str) -> Option<(u64, u64)> {
    let (_, count) = first.rsplit_once(": ")?;
    let words: Vec<&str> = count.split_whitespace().collect();
    match words.as_slice() {
        [
            items,
            "item" | "items",
            "in",
            quests,
            "hypha" | "hyphae" | "quest" | "quests",
        ] => Some((items.parse().ok()?, quests.parse().ok()?)),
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
    /// The record at `path`, by a clock that reads `now`: read through no
    /// link and no further than a record runs, every character the kit
    /// keeps from a terminal left out (`layout::drawn`), since its words
    /// are another machine's. When it came is asked of the file that was
    /// opened, so a pass that keeps a newer record meanwhile can't give
    /// these words that one's time. One dated before any came, or ahead
    /// of the clock, is turned away as its page turns it away.
    pub fn read(path: &Path, now: u64) -> Result<Self, Unread> {
        let gone = |error: io::Error| match error.kind() {
            io::ErrorKind::NotFound => Unread::Gone,
            _ => Unread::Failed(error),
        };
        // Asked of the name first, since opening what is no plain file
        // can wait on whatever is at its other end.
        let named = fs::symlink_metadata(path).map_err(gone)?;
        if named.file_type().is_symlink() {
            return Err(Unread::Unfit(
                "it is a link, and a record is read through none",
            ));
        }
        if !named.file_type().is_file() {
            return Err(Unread::Unfit("it is no plain file"));
        }
        let file = File::open(path).map_err(gone)?;
        let about = file.metadata().map_err(Unread::Failed)?;
        if !about.file_type().is_file() {
            return Err(Unread::Unfit("it is no plain file"));
        }
        let mut held = Vec::new();
        file.take(MOST_READ + 1)
            .read_to_end(&mut held)
            .map_err(Unread::Failed)?;
        if held.len() as u64 > MOST_READ {
            return Err(Unread::Unfit("it is larger than a record of open work is"));
        }
        let came = about
            .modified()
            .map_err(Unread::Failed)?
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let record = Self::of(&String::from_utf8_lossy(&held), came)
            .ok_or(Unread::Unfit("it does not end as a whole record does"))?;
        if came < EARLIEST {
            return Err(Unread::Unfit("it is dated before any record came"));
        }
        if came > now.saturating_add(AHEAD) {
            return Err(Unread::Unfit("it is dated ahead of this machine's clock"));
        }
        Ok(record)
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

    /// Whether it has stopped coming, by a clock that reads `now`. One
    /// the clock is behind, by no more than a record is read at, has not.
    pub fn stopped(&self, now: u64) -> bool {
        now.saturating_sub(self.came) > STOPPED
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::mem;
    use std::path::PathBuf;
    use std::process;
    use std::time::Duration;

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
    fn the_opening_stops_before_the_first_part_a_machine_writes_of_its_own_quests() {
        // As open-work-record.py writes it: its counts, what it was read from, then its
        // parts, each headed at the margin by its figure.
        let whole = "OPEN WORK WITH NO LIVE OWNER: 1 item in 1 quest\nDRIVING OR ACTIVE AMONG \
            THEM: 1 item in 1 quest\n\nWritten today by the machine that keeps the quests.\n\n\
            1. DRIVING OR ACTIVE: 1 item in 1 quest\n\n  A Quest  [ABCDEF]\n    - An item.\n\n\
            End of the record.\n";
        let record = Record::of(whole, 0).expect("it ends as a whole record does");
        assert_eq!(
            record.opening().last().map(String::as_str),
            Some("Written today by the machine that keeps the quests.")
        );
    }

    #[test]
    fn a_second_line_that_counts_a_part_is_kept_in_the_opening() {
        // As the machine that keeps the record writes it now: the part of the first line's
        // items whose quests are driving or active, on a line of its own under it.
        let whole = WHOLE.replacen(
            "\n\n",
            "\nDRIVING OR ACTIVE AMONG THEM: 1 item in 1 quest\n\n",
            1,
        );
        let record = Record::of(&whole, 0).expect("it ends as a whole record does");
        assert_eq!(
            record.opening()[..3],
            [
                "OPEN WORK WITH NO LIVE OWNER: 3 items in 2 quests",
                "DRIVING OR ACTIVE AMONG THEM: 1 item in 1 quest",
                ""
            ]
        );
        assert_eq!(
            record.opening().last().map(String::as_str),
            Some("  1. What you type in    3 items in 2 quests")
        );
        assert_eq!(counted(&record.lines[0]), Some((3, 2)));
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
        assert_eq!(
            counted("OPEN WORK WITH NO LIVE OWNER: 57 items in 24 hyphae"),
            Some((57, 24)),
            "as a record written since counts them"
        );
        assert_eq!(counted("OPEN WORK: 1 item in 1 hypha"), Some((1, 1)));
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
        // A clock a little behind the record's time reads it as just come.
        assert!(!record.stopped(1_000 - AHEAD), "by a clock behind it");
    }

    /// The program that lays the record as a page and keeps it.
    const PAGE: &str = include_str!("../../open-work-page.py");

    #[test]
    fn the_record_is_read_by_the_bounds_its_page_reads_it_by() {
        for (bound, written) in [
            (MOST_READ, "MOST_READ = 1024 * 1024"),
            (STOPPED, "STOPPED = 2 * 60 * 60"),
            (AHEAD, "AHEAD = 10 * 60"),
            (EARLIEST, "EARLIEST = 1_577_836_800"),
        ] {
            assert!(
                PAGE.lines().any(|line| line == written),
                "open-work-page.py holds no line `{written}`, \
                 a bound this file reads the record by too"
            );
            let (_, figures) = written.split_once(" = ").expect("a name and its bound");
            let product: u64 = figures
                .split(" * ")
                .map(|figure| figure.replace('_', "").parse::<u64>().expect("a figure"))
                .product();
            assert_eq!(bound, product, "{written}");
        }
        let ends = format!("ENDS = b\"{ENDS}\\n\"");
        assert!(
            PAGE.lines().any(|line| line == ends),
            "open-work-page.py holds no line `{ends}`, which this file ends the record by too"
        );
    }

    /// A time records come at, and a clock a minute past it.
    const CAME: u64 = 1_796_000_000;
    const NOW: u64 = CAME + 60;

    /// An empty folder of one test's own, under the system's, gone when
    /// the test is done with it.
    struct Folder(PathBuf);

    impl Folder {
        fn of(test: &str) -> Self {
            let folder = env::temp_dir().join(format!("open-work-{}-{test}", process::id()));
            // What a run that was stopped left goes first.
            if let Err(error) = fs::remove_dir_all(&folder) {
                let gone = io::ErrorKind::NotFound;
                assert_eq!(error.kind(), gone, "clearing {}: {error}", folder.display());
            }
            fresh(&folder).unwrap_or_else(|error| panic!("making {}: {error}", folder.display()));
            Self(folder)
        }
    }

    /// A folder made there, and only where nothing is: one that something
    /// else made since the clearing is not written into, and the folder
    /// above it is the system's to have made.
    fn fresh(folder: &Path) -> io::Result<()> {
        fs::create_dir(folder)
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            // One that can't be removed is the system's to clear.
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_tests_folder_opens_empty_whatever_a_stopped_run_left() {
        let left = Folder::of("left");
        fs::write(left.0.join("open-work.txt"), "left").expect("a file can be written there");
        // A run that is stopped drops nothing.
        mem::forget(left);
        let folder = Folder::of("left");
        let holds = fs::read_dir(&folder.0).expect("the folder can be read");
        assert_eq!(holds.count(), 0, "what the stopped run left is still there");
    }

    #[test]
    fn a_tests_folder_is_never_one_that_was_there() {
        let folder = Folder::of("there");
        let again = fresh(&folder.0).map_err(|error| error.kind());
        assert_eq!(again, Err(io::ErrorKind::AlreadyExists));
    }

    /// A file holding `words` there, dated `came`.
    fn kept(folder: &Path, words: &[u8], came: u64) -> PathBuf {
        let path = folder.join("open-work.txt");
        fs::write(&path, words).expect("a file there can be written");
        File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(UNIX_EPOCH + Duration::from_secs(came)))
            .expect("its time can be set");
        path
    }

    /// Why what's at `path` is no record.
    fn unfit(path: &Path) -> &'static str {
        match Record::read(path, NOW) {
            Err(Unread::Unfit(why)) => why,
            other => panic!("it was read as {other:?}"),
        }
    }

    #[test]
    fn a_kept_record_is_read_with_the_time_it_came() {
        let folder = Folder::of("whole");
        let path = kept(&folder.0, WHOLE.as_bytes(), CAME);
        let record = Record::read(&path, NOW).expect("a whole record is read");
        assert_eq!(record.came, CAME);
        assert_eq!(record.lines.len(), 10, "{:?}", record.lines);
    }

    #[test]
    fn no_record_there_is_none_come() {
        let folder = Folder::of("gone");
        let read = Record::read(&folder.0.join("open-work.txt"), NOW);
        assert!(matches!(read, Err(Unread::Gone)), "{read:?}");
    }

    #[test]
    fn a_link_to_a_record_is_not_read() {
        let folder = Folder::of("link");
        let whole = kept(&folder.0, WHOLE.as_bytes(), CAME);
        let link = folder.0.join("link.txt");
        std::os::unix::fs::symlink(&whole, &link).expect("a link there can be made");
        assert_eq!(
            unfit(&link),
            "it is a link, and a record is read through none"
        );
    }

    #[test]
    fn a_folder_is_no_record() {
        let folder = Folder::of("folder");
        assert_eq!(unfit(&folder.0), "it is no plain file");
    }

    #[test]
    fn a_file_is_read_as_far_as_a_record_runs_and_no_further() {
        let folder = Folder::of("size");
        let most = usize::try_from(MOST_READ).expect("a record's size is a size");
        let ends = format!("\n{ENDS}\n");
        let mut words = vec![b'a'; most - ends.len()];
        words.extend_from_slice(ends.as_bytes());
        let path = kept(&folder.0, &words, CAME);
        let record = Record::read(&path, NOW).expect("a record of the most bytes is read");
        assert_eq!(record.lines.len(), 1, "one line of the letter");
        words.insert(0, b'a');
        let path = kept(&folder.0, &words, CAME);
        assert_eq!(unfit(&path), "it is larger than a record of open work is");
    }

    #[test]
    fn a_file_that_does_not_end_whole_is_no_record() {
        let folder = Folder::of("cut");
        let path = kept(&folder.0, b"OPEN WORK\n", CAME);
        assert_eq!(unfit(&path), "it does not end as a whole record does");
    }

    #[test]
    fn a_record_dated_ahead_of_the_clock_is_turned_away() {
        let folder = Folder::of("ahead");
        let path = kept(&folder.0, WHOLE.as_bytes(), NOW + AHEAD);
        let record = Record::read(&path, NOW).expect("one ten minutes ahead is read");
        assert!(!record.stopped(NOW), "it has just come");
        let path = kept(&folder.0, WHOLE.as_bytes(), NOW + AHEAD + 1);
        assert_eq!(unfit(&path), "it is dated ahead of this machine's clock");
    }

    #[test]
    fn a_record_dated_before_any_came_is_turned_away() {
        let folder = Folder::of("early");
        let path = kept(&folder.0, WHOLE.as_bytes(), EARLIEST);
        assert!(Record::read(&path, NOW).is_ok(), "the first second is read");
        let path = kept(&folder.0, WHOLE.as_bytes(), EARLIEST - 1);
        assert_eq!(unfit(&path), "it is dated before any record came");
    }
}
