//! Whom Joel wrote to on this machine, read from the harness's record of
//! the lines he said (its own-lines.ts): a file a day in `own-lines`,
//! beside the steer folders, a JSON line for each line a session read as
//! his, saying when, the session's address and how it came.
//!
//! Lately lists the cells he was with, and most of his being with a cell
//! is typing at its window, which nothing else here hears: no ask goes
//! through the launcher and no record of the node's says it until a
//! presence carries when he last spoke. So the loop reads the record as
//! it makes the places: only the bytes since its last look, of the last
//! two days' files, a second apart at the least, and of each line only
//! when and whom. The words are never kept, and a line that came on a
//! command line (`start`), which nobody at the machine typed, isn't his
//! being with anyone.
//!
//! Any process of the account can write in that folder, so it's read
//! as the portals' files are (portals.rs): a file is opened without
//! following a link or waiting on a pipe and judged plain by what was
//! opened, no more than `LOOK_MOST` of it is read at a look, only a
//! file named for a day is read at all, `FILES_MOST` of them at a
//! look, and a line names a cell only by an address of an address's
//! shape.
//!
//! A line is read once, and the harness may write one between the
//! loop reading its clock and reading the file, stamped a moment after
//! the look. So a line stamped ahead of a look is kept for the look
//! that reaches it, `AHEAD_MOST` of them at the most, and never
//! dropped for being early.

use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::{address, clock};

/// The record's folder, beside the steer folders.
const FOLDER: &str = "own-lines";

/// How far apart, in milliseconds, two looks are at the least: the
/// folder is listed at each, and the loop makes its rows far more often.
const APART_MS: i64 = 1000;

/// A day, in milliseconds.
const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// The most of a file read at one look. A line is a few hundred bytes
/// and a busy second writes a handful, so this is never met by the
/// harness; what is longer with no line's end in it is no line of its
/// writing, and is stepped past.
const LOOK_MOST: u64 = 1 << 20;

/// The most files read at one look. The harness writes one a day for
/// each machine that writes here, so two days' are a handful; past
/// this the last by name are read, today's ahead of yesterday's.
const FILES_MOST: usize = 32;

/// The most lines stamped ahead of a look that are kept for a later
/// one, the soonest to come first: as many as the desk keeps of the
/// cells he was with (desk.rs), so more could never all be listed.
const AHEAD_MOST: usize = 64;

/// How a line came that he said himself (own-lines.ts's `OwnLineHow`).
const HIS: [&str; 4] = ["typed", "outside", "look", "skill"];

/// The record as far as it's been read.
pub struct Typed {
    folder: PathBuf,
    /// How many bytes of each file, by its name, have been read.
    read: HashMap<String, u64>,
    /// The lines read that say a moment no look has reached yet, the
    /// soonest first.
    ahead: Vec<(String, i64)>,
    looked_ms: i64,
}

impl Typed {
    /// The record kept beside `steer`, the harness's steer folders, none
    /// of it read yet.
    pub fn beside(steer: &Path) -> Self {
        Self {
            folder: steer.with_file_name(FOLDER),
            read: HashMap::new(),
            ahead: Vec::new(),
            looked_ms: i64::MIN,
        }
    }

    /// Whom he wrote to since the last look, each with when, in the
    /// order written, those an earlier look found stamped ahead of it
    /// first; none where the last look was under a second ago. A line
    /// stamped after `now_ms` waits for the look that reaches it.
    pub fn said(&mut self, now_ms: i64) -> Vec<(String, i64)> {
        // A clock set back since the last look reads as long ago, or
        // nothing would be read until it came round again.
        if (0..APART_MS).contains(&now_ms.saturating_sub(self.looked_ms)) {
            return Vec::new();
        }
        self.looked_ms = now_ms;
        let mut read = std::mem::take(&mut self.ahead);
        read.extend(self.written());
        let (said, mut ahead): (Vec<_>, Vec<_>) =
            read.into_iter().partition(|(_, at)| *at <= now_ms);
        // The soonest to come are kept, so a line a clock far ahead
        // stamped never crowds out one a moment early.
        ahead.sort_by_key(|(_, at)| *at);
        ahead.truncate(AHEAD_MOST);
        self.ahead = ahead;
        said
    }

    /// Whom the lines written to the record since the last look were
    /// said to, each with when, in the order written.
    fn written(&mut self) -> Vec<(String, i64)> {
        // A day is the person's where a session says their zone, and
        // the machine's otherwise, so yesterday's file may still grow.
        let earliest = clock::date_of(self.looked_ms - DAY_MS);
        // A machine no harness has written on has no such folder.
        let Ok(listed) = fs::read_dir(&self.folder) else {
            return Vec::new();
        };
        let mut names: Vec<String> = listed
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| day_of(name).is_some_and(|day| day >= earliest.as_str()))
            .collect();
        names.sort();
        let beyond = names.len().saturating_sub(FILES_MOST);
        let names = names.split_off(beyond);
        let listed: HashSet<&str> = names.iter().map(String::as_str).collect();
        self.read.retain(|name, _| listed.contains(name.as_str()));
        let mut said = Vec::new();
        for name in &names {
            let from = self.read.entry(name.clone()).or_insert(0);
            said.extend(
                lines(&self.folder.join(name), from)
                    .iter()
                    .filter_map(|line| his(line)),
            );
        }
        said
    }
}

/// The day a file of the record is named for, where it's named as the
/// harness names one: a date, a dash and whose it is, ending `.jsonl`.
fn day_of(name: &str) -> Option<&str> {
    let lines = Path::new(name)
        .extension()
        .is_some_and(|kind| kind == "jsonl");
    let (day, rest) = name.split_at_checked(10)?;
    let dated = day.bytes().enumerate().all(|(at, byte)| match at {
        4 | 7 => byte == b'-',
        _ => byte.is_ascii_digit(),
    });
    (lines && dated && rest.starts_with('-')).then_some(day)
}

/// The whole lines written to the file at `path` past `from` bytes,
/// `LOOK_MOST` of them at the most, moving `from` past them: a line
/// still being written is left for the next look. Nothing of a file
/// that is a link, or no plain file, as what was opened says.
fn lines(path: &Path, from: &mut u64) -> Vec<String> {
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path);
    // A file gone since it was listed has nothing more to say, and one
    // that can't be opened now is read at the next look, from here.
    let Ok(mut file) = opened else {
        return Vec::new();
    };
    // The same: what can't be judged plain isn't read.
    let Ok(found) = file.metadata() else {
        return Vec::new();
    };
    if !found.is_file() {
        return Vec::new();
    }
    // One shorter than was read is another file under the same name.
    if found.len() < *from {
        *from = 0;
    }
    if found.len() == *from {
        return Vec::new();
    }
    let mut new = Vec::new();
    // Nothing is taken as read until it has been.
    if file.seek(SeekFrom::Start(*from)).is_err() {
        return Vec::new();
    }
    // The same.
    if file.take(LOOK_MOST).read_to_end(&mut new).is_err() {
        return Vec::new();
    }
    let Some(last) = new.iter().rposition(|byte| *byte == b'\n') else {
        // A look's fill with no line's end in it is no line of the
        // harness's, and waiting on its end would read it again each
        // second for as long as it stood.
        let read = u64::try_from(new.len()).unwrap_or(0);
        if read >= LOOK_MOST {
            *from += read;
        }
        return Vec::new();
    };
    let whole = &new[..=last];
    *from += u64::try_from(whole.len()).unwrap_or(0);
    String::from_utf8_lossy(whole)
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Whom a line of the record was said to and when, where he said it
/// himself and it names both.
fn his(line: &str) -> Option<(String, i64)> {
    // A line that reads as nothing is no line of his.
    let line: Value = serde_json::from_str(line).ok()?;
    let how = line["how"].as_str()?;
    let address = line["address"]
        .as_str()
        .filter(|one| address::shaped(one))?;
    let at = clock::ms_of(&line["at"])?;
    HIS.contains(&how).then(|| (address.to_owned(), at))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    /// The moment the cases look at: 14 December 2026, 01:00 UTC.
    const NOW: i64 = 1_797_210_000_000;

    /// A record of this case's own, with its folder.
    fn record(case: &str) -> (Typed, PathBuf) {
        let state =
            std::env::temp_dir().join(format!("agents-typed-{case}-{}", std::process::id()));
        let folder = state.join(FOLDER);
        // What an earlier run under the same number left, where one did.
        let _ = fs::remove_dir_all(&state);
        fs::create_dir_all(&folder).expect("the case's folder is made");
        (Typed::beside(&state.join("steer")), folder)
    }

    /// Writes `text` at the end of `file`.
    fn add(file: &Path, text: &str) {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .expect("the record's file opens");
        file.write_all(text.as_bytes())
            .expect("the record's file is written");
    }

    /// A line of the record said to `address`, `how`, a minute before
    /// the cases' moment.
    fn line(address: &str, how: &str) -> String {
        line_at(address, how, NOW - 60_000)
    }

    /// A line of the record said to `address`, `how`, at `at_ms`.
    fn line_at(address: &str, how: &str, at_ms: i64) -> String {
        let at = clock::text_of(at_ms);
        format!(
            "{{\"at\":\"{at}\",\"address\":\"{address}\",\"how\":\"{how}\",\"words\":\"hello\"}}\n"
        )
    }

    #[test]
    fn each_line_he_typed_is_read_once_and_one_handed_over_at_a_start_never() {
        let (mut typed, folder) = record("once");
        let today = folder.join(format!("{}-from-harbour.jsonl", clock::date_of(NOW)));
        add(&today, &line("TIDE01", "typed"));
        add(&today, &line("ROOM01", "start"));
        add(&today, &line("REEF02", "outside"));
        let said = typed.said(NOW);
        let whom: Vec<&str> = said.iter().map(|(address, _)| address.as_str()).collect();
        assert_eq!(whom, ["TIDE01", "REEF02"], "whom he wrote to, in order");
        assert_eq!(said[0].1, NOW - 60_000, "each with when he did");
        add(&today, "no line of the record's\n");
        add(&today, &line("not a cell", "typed"));
        add(&today, &line("KELP01", "look"));
        assert_eq!(
            typed.said(NOW + 500),
            [],
            "a look within a second of the last reads nothing, written or not"
        );
        let half = line("SKIF01", "typed");
        add(&today, &half[..20]);
        let said = typed.said(NOW + 2000);
        assert_eq!(
            said.iter().map(|one| one.0.as_str()).collect::<Vec<_>>(),
            ["KELP01"],
            "only what was written since: no line still being written, none that isn't \
             the record's, and none naming what is no address"
        );
        add(&today, &half[20..]);
        let said = typed.said(NOW + 4000);
        assert_eq!(
            said.iter().map(|one| one.0.as_str()).collect::<Vec<_>>(),
            ["SKIF01"],
            "a line is read once it's whole"
        );
        fs::write(&today, line("REEF01", "typed")).expect("the file is written anew");
        let said = typed.said(NOW + 6000);
        assert_eq!(
            said.iter().map(|one| one.0.as_str()).collect::<Vec<_>>(),
            ["REEF01"],
            "a shorter file under the same name is read from its start"
        );
        add(&today, &line("LAMP01", "typed"));
        let said = typed.said(NOW + 5000);
        assert_eq!(
            said.iter().map(|one| one.0.as_str()).collect::<Vec<_>>(),
            ["LAMP01"],
            "a clock set back since the last look still reads"
        );
    }

    #[test]
    fn a_line_stamped_ahead_of_a_look_is_read_at_the_look_that_reaches_it() {
        let (mut typed, folder) = record("ahead");
        let today = folder.join(format!("{}-from-harbour.jsonl", clock::date_of(NOW)));
        add(&today, &line("TIDE01", "typed"));
        add(&today, &line_at("REEF02", "typed", NOW + 300));
        add(&today, &line_at("KELP01", "typed", NOW + 3000));
        assert_eq!(
            typed.said(NOW),
            [("TIDE01".to_owned(), NOW - 60_000)],
            "a line stamped after the look isn't said at it"
        );
        add(&today, &line_at("SKIF01", "typed", NOW + 1200));
        assert_eq!(
            typed.said(NOW + 2000),
            [
                ("REEF02".to_owned(), NOW + 300),
                ("SKIF01".to_owned(), NOW + 1200)
            ],
            "it's said at the look that reaches it, as the moment it says, though its \
             bytes were read before"
        );
        assert_eq!(
            typed.said(NOW + 4000),
            [("KELP01".to_owned(), NOW + 3000)],
            "and each is said once"
        );
        let most = i64::try_from(AHEAD_MOST).expect("the most fits");
        for at in 0..most + 5 {
            let far = NOW + 60_000 + (most + 5 - at) * 1000;
            add(&today, &line_at("LAMP01", "typed", far));
        }
        assert_eq!(typed.said(NOW + 6000), [], "none of them has come");
        assert_eq!(
            typed.ahead.len(),
            AHEAD_MOST,
            "no more are kept for later than Lately keeps cells"
        );
        assert_eq!(
            typed.ahead[0].1,
            NOW + 61_000,
            "and those are the soonest to come"
        );
    }

    #[test]
    fn a_look_reads_the_last_files_by_name_and_no_more() {
        let (mut typed, folder) = record("files");
        let today = clock::date_of(NOW);
        for at in 0..FILES_MOST + 3 {
            let file = folder.join(format!("{today}-from-m{at:03}.jsonl"));
            add(&file, &line(&format!("CELL{at:03}"), "typed"));
        }
        let said = typed.said(NOW);
        assert_eq!(said.len(), FILES_MOST, "a file past the most isn't read");
        assert_eq!(said[0].0, "CELL003", "the last by name are the ones read");
        assert_eq!(
            typed.read.len(),
            FILES_MOST,
            "and no more are kept track of than are read"
        );
    }

    #[test]
    fn only_the_last_two_days_plain_files_are_read() {
        let (mut typed, folder) = record("days");
        let named = |ms: i64| folder.join(format!("{}-from-harbour.jsonl", clock::date_of(ms)));
        add(&named(NOW - DAY_MS), &line("TIDE01", "typed"));
        add(&named(NOW - 3 * DAY_MS), &line("OLDC01", "typed"));
        let elsewhere = folder.join("elsewhere");
        add(&elsewhere, &line("LINK01", "typed"));
        std::os::unix::fs::symlink(&elsewhere, named(NOW)).expect("the link is made");
        add(&folder.join("zzz.jsonl"), &line("NAME01", "typed"));
        let today = clock::date_of(NOW);
        let pipe = folder.join(format!("{today}-from-pipe.jsonl"));
        let made = std::process::Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the pipe is made");
        let long = folder.join(format!("{today}-from-long.jsonl"));
        let most = usize::try_from(LOOK_MOST).expect("a look's most fits");
        add(&long, &"x".repeat(most + 10));
        add(&long, &format!("\n{}", line("LONG01", "typed")));
        let said = typed.said(NOW);
        assert_eq!(
            said.iter().map(|one| one.0.as_str()).collect::<Vec<_>>(),
            ["TIDE01"],
            "yesterday's is read; a day before it's, a link, a pipe and a file named \
             for no day aren't, and a look's fill with no line's end waits"
        );
        let said = typed.said(NOW + 2000);
        assert_eq!(
            said.iter().map(|one| one.0.as_str()).collect::<Vec<_>>(),
            ["LONG01"],
            "what was too long to be a line is stepped past, and the lines after it read"
        );
        let (mut none, folder) = record("none");
        fs::remove_dir_all(&folder).expect("the case's folder goes");
        assert_eq!(none.said(NOW), [], "no folder is nothing said");
    }
}
