//! A session's page read from its log on this machine: found by the
//! session its name ends in, read whole once after the logs it
//! rolled over from, and read on from where it was left. Where a
//! session's log is on another machine, another source gives the
//! page the same entries, and none of this is asked.
//!
//! A long session's logs are tens of megabytes, and read whole
//! before a row is written they keep him from where the talk is
//! for as long as they take (Joel, 2026-12-11: "usable quickly
//! eveen before it loads everything in"). So the end of its log
//! alone is read first, as a page of its newest entries that
//! stands while the whole is read behind it (`Log::newest`).

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::Page;
use crate::wrote;

/// How much of a log's end is read as the page of its newest
/// entries: read in a few hundredths of a second, and more talk
/// than he scrolls back through while the whole is read.
const NEWEST: u64 = 4 << 20;

/// One session's record as its log on this machine holds it: read
/// whole once, and from where it was left after that.
pub struct Log {
    path: PathBuf,
    /// Where the log was read to.
    to: u64,
    page: Page,
}

impl Log {
    /// Reads the log of `session` whole, found by its name under
    /// `folder`, pi's sessions folder, after the logs it rolled over
    /// from, the oldest first: a long session's log holds only what
    /// its model still saw when pi started it, and the talk before
    /// that is in the one it names. A log before it that is gone or
    /// can't be read is where the page starts later, and says so.
    ///
    /// # Errors
    ///
    /// The session has no log here, which is said as a file not
    /// found and is another machine's to say, or its log couldn't be
    /// read.
    pub fn of(folder: &Path, session: &str) -> io::Result<Self> {
        let mut by = HashMap::new();
        wrote::logs(folder, true, &mut by);
        let none = || io::Error::new(io::ErrorKind::NotFound, "no log of the session here");
        let path = by.get(session).cloned().ok_or_else(none)?;
        let mut page = Page::default();
        let (older, mut later) = before(&by, &path);
        for older in older.iter().rev() {
            // One that can't be read after all leaves the next to
            // start the page, as it would had it been gone.
            later |= wrote::read(older, 0, |entry| {
                page.take(entry);
            })
            .is_err();
        }
        if later {
            page.starts_later();
        }
        let mut log = Self { path, to: 0, page };
        log.more()?;
        Ok(log)
    }

    /// The newest entries of `session` as a page, read from the end
    /// of its log under `folder` alone: what is shown while `of`
    /// reads the record whole, with a first line that says the talk
    /// before it is being read still. None where the log's end is
    /// the whole record, which `of` reads as soon, where it holds
    /// no line of a page, or where the session has no log here. A
    /// log that can't be read on is a page as far as it was, and
    /// `of` says why it couldn't.
    pub fn newest(folder: &Path, session: &str) -> Option<Page> {
        let mut by = HashMap::new();
        wrote::logs(folder, true, &mut by);
        let path = by.get(session)?;
        let from = fs::metadata(path).ok()?.len().saturating_sub(NEWEST);
        // Read from partway in, the first line heard is the end of
        // one: the end of an entry is no entry whole, and is taken
        // as none.
        let (mut page, mut rolled) = (Page::default(), false);
        let _ = wrote::read(path, from, |line| {
            rolled |= wrote::rolled_from(line).is_some();
            page.take(line);
        });
        let before = from > 0 || rolled;
        if !before || page.lines().is_empty() {
            return None;
        }
        page.starts_unread(false);
        Some(page)
    }

    /// Reads what the log holds past where it was last read to, and
    /// says whether that added a line to the page.
    ///
    /// # Errors
    ///
    /// The log can't be read on or was cut short: it is read anew
    /// with `of`.
    pub fn more(&mut self) -> io::Result<bool> {
        let (page, mut changed) = (&mut self.page, false);
        self.to = wrote::read(&self.path, self.to, |entry| changed |= page.take(entry))?;
        Ok(changed)
    }

    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Whether `session` has a log under `folder`, found as `of`
    /// finds one and with nothing of it read: what says, before a
    /// record is asked for, that this machine holds it.
    pub fn here(folder: &Path, session: &str) -> bool {
        let mut by = HashMap::new();
        wrote::logs(folder, true, &mut by);
        by.contains_key(session)
    }
}

/// The logs the log at `path` rolled over from, the nearest first,
/// as far back as the search across cells follows them: each names
/// the one before it in its newest rollover's record. With them,
/// whether the oldest names one more that isn't among them, gone
/// from here or further back than is followed: pi rolls a log over
/// only to drop entries, so that one holds talk these don't.
fn before(by: &HashMap<String, PathBuf>, path: &Path) -> (Vec<PathBuf>, bool) {
    let mut logs: Vec<PathBuf> = Vec::new();
    let mut at = path;
    loop {
        let mut from = None;
        // A log read part of the way names what it did by there.
        let _ = wrote::read(at, 0, |line| {
            from = wrote::rolled_from(line).or(from.take());
        });
        let Some(session) = from else {
            return (logs, false);
        };
        let older = by.get(&session).filter(|_| logs.len() < wrote::ROLLED);
        let Some(older) = older else {
            return (logs, true);
        };
        // One met before is a ring of logs, followed once round.
        if older == path || logs.contains(older) {
            return (logs, false);
        }
        logs.push(older.clone());
        at = older;
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;
    use crate::record::tests::said;
    use crate::record::{COMING, MISSING};
    use crate::wrote::{Folder, add, replied, typed};

    #[test]
    fn a_long_log_s_end_alone_is_read_as_the_page_of_its_newest_entries() {
        let folder = Folder::of("record-newest");
        let log = |session: &str| format!("--src--/2026-12-09T10-00-00-000Z_{session}.jsonl");
        let newest = |session| Log::newest(&folder.0, session).map(|page| said(&page));
        let coming = format!("Missing : {COMING}");
        // Its first entry is longer than the end read, which so
        // starts inside it: the entry is none of the page's.
        let huge = "a".repeat(usize::try_from(NEWEST).expect("a length") + 1);
        let wrote = [
            typed("e1", &huge),
            typed("e2", "Two"),
            replied("e3", "Three"),
        ];
        folder.log(&log("s1"), None, &wrote);
        let held = [coming.as_str(), "Person e2: Two", "Model e3: Three"];
        assert_eq!(newest("s1").as_deref(), Some(&held.map(str::to_owned)[..]));
        let whole = Log::of(&folder.0, "s1").expect("the log is read whole");
        assert_eq!(said(whole.page()).len(), 3, "the whole of it, after");
        // A log read whole as soon is no page before the whole.
        folder.log(&log("s2"), None, &[typed("e1", "One")]);
        assert_eq!(newest("s2"), None, "a short log");
        // One that rolled over is short, and the talk before it is
        // in logs as long as any.
        let before = folder.0.join(log("s2")).to_string_lossy().into_owned();
        folder.log(&log("s3"), Some(&before), &[replied("e2", "Two")]);
        let held = [coming.as_str(), "Model e2: Two"];
        assert_eq!(newest("s3").as_deref(), Some(&held.map(str::to_owned)[..]));
        // An end that holds no line of a page says nothing of the
        // talk before it, and neither does a session with no log.
        folder.log(&log("s4"), None, &[typed("e1", "One"), typed("e2", &huge)]);
        assert_eq!(newest("s4"), None, "the end of one long entry");
        assert_eq!(newest("s5"), None, "a session with no log here");
    }

    #[test]
    fn a_session_s_log_is_read_whole_and_then_what_was_added_to_it() {
        use std::io::Write;
        let folder = Folder::of("record-log");
        let named = "--src--/2026-12-09T10-00-00-000Z_s1.jsonl";
        let path = folder.log(named, None, &[typed("e1", "One"), replied("e2", "Two")]);
        let mut log = Log::of(&folder.0, "s1").expect("the session's log is read");
        assert_eq!(said(log.page()), ["Person e1: One", "Model e2: Two"]);
        assert_eq!(log.more().ok(), Some(false), "a log nothing was added to");
        // It is here to read, and a session with no log isn't.
        let here = |session: &str| Log::here(&folder.0, session);
        assert_eq!((here("s1"), here("s2"), here("")), (true, false, false));
        // An entry half written is read once its end is.
        let whole = typed("e3", "Three").to_string();
        let (start, end) = whole.split_at(40);
        let mut held = fs::OpenOptions::new().append(true).open(&path);
        let held = held.as_mut().expect("the log");
        write!(held, "{start}").expect("half a line");
        assert_eq!(log.more().ok(), Some(false), "half an entry");
        writeln!(held, "{end}").expect("the rest of it");
        // What is no line of the page is read and adds none.
        add(
            &path,
            &[json!({"type": "custom", "id": "e4", "customType": "standing"})],
        );
        assert_eq!(log.more().ok(), Some(true), "an entry added");
        assert_eq!(log.more().ok(), Some(false), "an entry read twice");
        let held = ["Person e1: One", "Model e2: Two", "Person e3: Three"];
        assert_eq!(said(log.page()), held, "what was added, after the rest");
    }

    #[test]
    fn a_session_that_rolled_over_is_read_from_the_logs_before_it_the_oldest_first() {
        let folder = Folder::of("record-rolled");
        let log = |day: u8, session: &str| {
            format!("--src--/2026-12-{day:02}T10-00-00-000Z_{session}.jsonl")
        };
        let at = |named: &str| folder.0.join(named).to_string_lossy().into_owned();
        let (first, second, third) = (log(8, "s1"), log(9, "s2"), log(10, "s3"));
        let wrote = [
            typed("e1", "One"),
            replied("e2", "Two"),
            typed("e3", "Three"),
        ];
        folder.log(&first, None, &wrote);
        // A log rolled over to starts with what the model still saw
        // of the one before, each entry by the id it had there.
        let path = folder.log(&second, Some(&at(&first)), &[typed("e3", "Three")]);
        add(&path, &[replied("e4", "Four")]);
        let path = folder.log(&third, Some(&at(&second)), &[replied("e4", "Four")]);
        add(&path, &[typed("e5", "Five")]);
        let read = |session| Log::of(&folder.0, session).map(|log| said(log.page())).ok();
        let whole = [
            "Person e1: One",
            "Model e2: Two",
            "Person e3: Three",
            "Model e4: Four",
            "Person e5: Five",
        ];
        assert_eq!(read("s3").as_deref(), Some(&whole.map(str::to_owned)[..]));
        // A log before it that is gone is where the page starts
        // later, at what the next one kept of it, and says so.
        fs::remove_file(folder.0.join(&second)).expect("a log is swept");
        let missing = format!("Missing : {MISSING}");
        let later = [&missing, "Model e4: Four", "Person e5: Five"];
        assert_eq!(read("s3").as_deref(), Some(&later.map(str::to_owned)[..]));
        // One that says it rolled over from itself is read once.
        let own = log(11, "s4");
        folder.log(&own, Some(&at(&own)), &[typed("e1", "Round")]);
        let once = ["Person e1: Round".to_owned()];
        assert_eq!(read("s4").as_deref(), Some(&once[..]));
    }

    #[test]
    fn logs_further_back_than_are_followed_are_talk_the_page_says_it_lacks() {
        let folder = Folder::of("record-rolled-far");
        let at = |named: &str| folder.0.join(named).to_string_lossy().into_owned();
        let mut parent = None;
        for day in 0..=wrote::ROLLED + 1 {
            let named = format!("--src--/2026-11-{:02}T10-00-00-000Z_f{day}.jsonl", day + 1);
            let wrote = [typed(&format!("e{day}"), "More")];
            folder.log(&named, parent.as_deref(), &wrote);
            parent = Some(at(&named));
        }
        let newest = format!("f{}", wrote::ROLLED + 1);
        let read = Log::of(&folder.0, &newest).map(|log| said(log.page()));
        let read = read.expect("the newest log is read");
        let missing = format!("Missing : {MISSING}");
        let starts = [missing.as_str(), "Person e1: More"];
        assert_eq!(read[..2], starts, "a tenth log back");
        assert_eq!(read.len(), wrote::ROLLED + 2, "the logs followed, and so");
    }

    #[test]
    fn a_session_with_no_log_here_and_a_log_cut_short_are_each_said() {
        let folder = Folder::of("record-none");
        let named = "2026-12-09T10-00-00-000Z_s1.jsonl";
        folder.log(named, None, &[typed("e1", "One long line of his")]);
        let none = Log::of(&folder.0, "s2").map(|log| said(log.page()));
        let none = none.map_err(|error| error.kind());
        assert_eq!(
            none,
            Err(io::ErrorKind::NotFound),
            "a session with no log here"
        );
        let nowhere = Log::of(&folder.0.join("gone"), "s1").map(|log| said(log.page()));
        let nowhere = nowhere.map_err(|error| error.kind());
        assert_eq!(nowhere, Err(io::ErrorKind::NotFound), "no sessions folder");
        let mut log = Log::of(&folder.0, "s1").expect("the session's log is read");
        folder.log(named, None, &[typed("e9", "New")]);
        assert!(log.more().is_err(), "a log cut short was read on");
        assert_eq!(said(log.page()), ["Person e1: One long line of his"]);
        let anew = Log::of(&folder.0, "s1").expect("the log is read anew");
        assert_eq!(said(anew.page()), ["Person e9: New"], "read whole again");
    }
}
