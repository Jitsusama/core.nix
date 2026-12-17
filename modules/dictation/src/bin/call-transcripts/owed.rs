//! The calls still owed a summary, found in the book itself, so none is
//! lost with what the daemon holds in memory: a summary can wait hours
//! for memory (ask.rs), and every update of the laptop restarts the
//! daemon, which on 2026-12-15 left a call with a transcript and no
//! summary, and no word of it.
//!
//! A call is owed one where it ended a while ago, within the week, is
//! written down, holds no summary and wasn't given up on. So a call
//! ended while there was no summarizer is taken up once there's one,
//! and a call the daemon stopped during is taken up once it's plainly
//! over. None is taken up while a call is being written, as hear.rs
//! gives the summarizer none until the speech model is let go.
//!
//! What can't be read from the book is kept between runs in one small
//! file of the daemon's state: which calls were given up on and Joel
//! told, so no restart tries them and tells him again, and which
//! calls' wait for memory he's been told of, so he's told once. A
//! notice's Try Again ends with the daemon that raised it, so a call
//! given up on for a cause that can pass is owed again a day on, and
//! a mark made before a call went on, rejoined, says nothing of it.

use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::book::Book;
use crate::private::{make_folder, write_whole};

/// How long after it ended a call is still owed a summary, in
/// milliseconds: a week, past which one that never came isn't looked
/// for, and what's kept of a call is let go.
const WITHIN: u64 = 7 * 24 * 60 * 60 * 1000;

/// How long a call has been over before it's taken up, in
/// milliseconds. A call the daemon stopped during reads as ended when
/// its transcript last changed (book.rs), and a call just ended comes
/// by itself, as it's put away (hear.rs).
const SETTLED: u64 = 2 * 60 * 1000;

/// How long the daemon has run before it takes any call up, in
/// milliseconds: a call that's on as it starts is found on again within
/// seconds (follow.rs), and is then being written.
const BEGUN: u64 = 30 * 1000;

/// How long a call given up on for a cause that can pass is left
/// before it's owed a summary again, in milliseconds. A day, so one
/// that keeps failing is tried, and Joel told, seven times at most.
const AGAIN: u64 = 24 * 60 * 60 * 1000;

/// The most of the file that's read, in bytes: a week of calls is a
/// few thousand.
const LARGEST: u64 = 1024 * 1024;

/// What Joel was last told of a call that has no summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    /// It was given up on, for a cause that can't pass.
    GivenUp,
    /// It was given up on, for a cause that can pass.
    Failed,
    /// Its summary waits for memory.
    Waits,
}

impl Told {
    const fn name(self) -> &'static str {
        match self {
            Self::GivenUp => "given-up",
            Self::Failed => "failed",
            Self::Waits => "waits",
        }
    }

    fn read(name: &str) -> Option<Self> {
        [Self::GivenUp, Self::Failed, Self::Waits]
            .into_iter()
            .find(|told| told.name() == name)
    }
}

/// What's owed, and what's kept of it between runs.
pub struct Owed {
    /// Where what Joel was told is kept, if anywhere.
    file: Option<PathBuf>,
    /// What he was last told of each call, and when, in milliseconds.
    told: BTreeMap<String, (Told, u64)>,
    /// The calls this run was given already, by the book or as they
    /// ended, so the book gives none twice: one that comes to nothing
    /// isn't found again each minute.
    taken: HashSet<String>,
    /// When this run began, in milliseconds.
    began: u64,
}

/// Where what's kept between runs is: `call-transcripts/summaries.json`
/// in the state folder, from `XDG_STATE_HOME` or else `HOME`, or
/// nowhere when neither names a folder from the root.
pub fn file() -> Option<PathBuf> {
    file_from(
        std::env::var_os("XDG_STATE_HOME").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
    )
}

/// The file from the state and home folders named, as `file` finds it.
fn file_from(state: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    state
        .filter(|state| state.is_absolute())
        .or_else(|| home.map(|home| home.join(".local/state")))
        .filter(|state| state.is_absolute())
        .map(|state| state.join("call-transcripts/summaries.json"))
}

impl Owed {
    /// What `file` keeps, for a run that began at `began`. A file that
    /// isn't there keeps nothing; one that can't be read is said, and
    /// keeps nothing either, so a call given up on before may be tried
    /// and told once more. What was told over a week ago is let go, in
    /// the file too, and nothing is taken as told later than now, which
    /// would otherwise never be let go.
    pub fn read(file: Option<PathBuf>, began: u64) -> Self {
        let (mut told, whole) = file.as_deref().map(told_in).unwrap_or_default();
        for (_, at) in told.values_mut() {
            *at = (*at).min(began);
        }
        let read = told.len();
        told.retain(|_, (_, at)| began.saturating_sub(*at) <= WITHIN);
        let mut owed = Self {
            file,
            taken: HashSet::new(),
            began,
            told,
        };
        if !whole || owed.told.len() < read {
            owed.keep(began);
        }
        owed
    }

    /// The calls in `book` owed a summary at `now` that this run hasn't
    /// been given yet, the longest ended first; none until the run has
    /// begun a while, and none while a call is being written.
    pub fn take_up(&mut self, book: &Book, now: u64) -> Vec<String> {
        if now < self.began.saturating_add(BEGUN) || book.being_written() {
            return Vec::new();
        }
        self.owe_again(now);
        let owed: Vec<String> = book
            .unsummed()
            .filter(|(_, ended)| (SETTLED..=WITHIN).contains(&now.saturating_sub(*ended)))
            .filter(|(key, ended)| !self.given_up(key, *ended) && !self.taken.contains(*key))
            .map(|(key, _)| key.to_owned())
            .collect();
        self.taken.extend(owed.iter().cloned());
        owed
    }

    /// Lets go, at `now`, of each call given up on a day ago or more
    /// for a cause that can pass, so the book gives it once more.
    fn owe_again(&mut self, now: u64) {
        let passed: Vec<String> = self
            .told
            .iter()
            .filter(|(_, (told, at))| *told == Told::Failed && now.saturating_sub(*at) >= AGAIN)
            .map(|(key, _)| key.clone())
            .collect();
        for key in &passed {
            self.told.remove(key);
            self.taken.remove(key);
        }
        if !passed.is_empty() {
            self.keep(now);
        }
    }

    /// Takes the call `key` as asked for, as it ended or by a notice's
    /// Try Again: it's no longer given up on, and the book needn't give
    /// it.
    pub fn asked(&mut self, key: &str, now: u64) {
        self.taken.insert(key.to_owned());
        if matches!(self.told.get(key), Some((Told::GivenUp | Told::Failed, _))) {
            self.told.remove(key);
            self.keep(now);
        }
    }

    /// Keeps that the call `key` was given up on at `now`, and whether
    /// for a cause that can pass.
    pub fn gave_up(&mut self, key: &str, now: u64, can_pass: bool) {
        let told = if can_pass {
            Told::Failed
        } else {
            Told::GivenUp
        };
        self.told.insert(key.to_owned(), (told, now));
        self.keep(now);
    }

    /// Keeps that Joel is told at `now` the call `key`'s summary waits
    /// for memory, and whether that's the first he's told of it.
    pub fn waits(&mut self, key: &str, now: u64) -> bool {
        if matches!(self.told.get(key), Some((Told::Waits, _))) {
            return false;
        }
        self.told.insert(key.to_owned(), (Told::Waits, now));
        self.keep(now);
        true
    }

    /// When Joel was told the summary of the call `key`, which ended
    /// at `ended`, waits for memory, where that's the last he was told
    /// of it and he was told since: kept across runs, and let go once
    /// it's summed up or given up on. A call that went on after,
    /// rejoined, is another matter; its wait isn't told anew (`waits`),
    /// so it has no such time again.
    pub fn told_it_waits(&self, key: &str, ended: u64) -> Option<u64> {
        match self.told.get(key) {
            Some((Told::Waits, at)) if *at >= ended => Some(*at),
            _ => None,
        }
    }

    /// Lets go of what's kept of the call `key`, summed up at `now`.
    pub fn summed(&mut self, key: &str, now: u64) {
        if self.told.remove(key).is_some() {
            self.keep(now);
        }
    }

    /// Whether the call `key`, which ended at `ended`, was given up on
    /// since: a call that went on after, rejoined, is another matter.
    fn given_up(&self, key: &str, ended: u64) -> bool {
        matches!(
            self.told.get(key),
            Some((Told::GivenUp | Told::Failed, at)) if *at >= ended
        )
    }

    /// Writes what's kept, less what was told longer ago than a call is
    /// owed a summary. A file that can't be written is said; what's
    /// kept then lasts this run alone.
    fn keep(&mut self, now: u64) {
        self.told
            .retain(|_, (_, at)| now.saturating_sub(*at) <= WITHIN);
        let Some(file) = &self.file else { return };
        let calls: Map<String, Value> = self
            .told
            .iter()
            .map(|(key, (told, at))| (key.clone(), json!({"told": told.name(), "at": at})))
            .collect();
        let written = file
            .parent()
            .map_or(Ok(()), make_folder)
            .and_then(|()| write_whole(file, &Value::Object(calls).to_string()));
        if let Err(why) = written {
            eprintln!(
                "call-transcripts: what's kept of the calls with no summary isn't written \
                 to {}, so it lasts until the daemon next starts: {why}",
                file.display()
            );
        }
    }
}

/// What `file` says Joel was told of each call, and whether that's the
/// whole of it: nothing where it isn't there or, said, can't be read,
/// and less than the whole, said too, where a call in it can't be.
fn told_in(file: &Path) -> (BTreeMap<String, (Told, u64)>, bool) {
    let unread = |why: &dyn std::fmt::Display| {
        eprintln!(
            "call-transcripts: what's kept of the calls with no summary isn't read from \
             {}, so a call given up on before may be tried again: {why}",
            file.display()
        );
        (BTreeMap::new(), true)
    };
    let text = match text_of(file, LARGEST) {
        Ok(text) => text,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return (BTreeMap::new(), true),
        Err(why) => return unread(&why),
    };
    let calls: Map<String, Value> = match serde_json::from_str(&text) {
        Ok(calls) => calls,
        Err(why) => return unread(&why),
    };
    let kept = calls.len();
    let told: BTreeMap<String, (Told, u64)> = calls
        .into_iter()
        .filter_map(|(key, said)| {
            let told = Told::read(said["told"].as_str()?)?;
            Some((key, (told, said["at"].as_u64()?)))
        })
        .collect();
    if told.len() < kept {
        eprintln!(
            "call-transcripts: what's kept of {} of the calls with no summary isn't read \
             from {}, as another build's may not be, so they may be tried again",
            kept - told.len(),
            file.display()
        );
    }
    let whole = told.len() == kept;
    (told, whole)
}

/// The file's text. A link isn't followed and a pipe isn't waited on,
/// as book.rs reads a call's record, since the summarizer's thread
/// reads this before anything else, and the thread that writes a call
/// down reads the voices kept (kept/store.rs) as it ends; and no more
/// is read than `largest`, the most the daemon would have written.
pub fn text_of(file: &Path, largest: u64) -> std::io::Result<String> {
    let held = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(file)?;
    if !held.metadata()?.is_file() {
        return Err(std::io::Error::other("it isn't a plain file"));
    }
    let mut text = String::new();
    held.take(largest + 1).read_to_string(&mut text)?;
    if !u64::try_from(text.len()).is_ok_and(|read| read <= largest) {
        return Err(std::io::Error::other(
            "it's larger than the daemon writes it",
        ));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::Record;

    const SECOND: u64 = 1000;
    const MINUTE: u64 = 60 * SECOND;
    const HOUR: u64 = 60 * MINUTE;
    const DAY: u64 = 24 * HOUR;

    /// A call that ended at `ended`, written down in a folder under
    /// `calls`, with no summary.
    fn call(calls: &Path, name: &str, ended: u64) -> Record {
        let folder = calls.join(name);
        Record {
            key: format!("call:{name}"),
            title: "Planning".to_owned(),
            started: ended.saturating_sub(MINUTE),
            ended: Some(ended),
            event: None,
            person: None,
            account: None,
            people: Vec::new(),
            known: None,
            transcript: Some(folder.join("transcript.md")),
            folder,
            opening: None,
            summary: None,
            transcribing: false,
        }
    }

    fn book(records: impl IntoIterator<Item = Record>) -> Book {
        let mut book = Book::default();
        for record in records {
            book.put(record);
        }
        book
    }

    /// A run that began long before `NOW`, keeping nothing in a file.
    fn settled() -> Owed {
        Owed::read(None, 0)
    }

    const NOW: u64 = 30 * DAY;

    #[test]
    fn a_call_written_down_with_no_summary_is_owed_one_the_longest_ended_first() {
        let calls = tempfile::tempdir().unwrap();
        let book = book([
            call(calls.path(), "today", NOW - 3 * MINUTE),
            call(calls.path(), "yesterday", NOW - DAY),
        ]);
        assert_eq!(
            settled().take_up(&book, NOW),
            ["call:yesterday", "call:today"],
            "a call the daemon restarted on, or that ended with no summarizer, is \
             never summed up"
        );
    }

    #[test]
    fn no_call_is_taken_up_while_one_is_being_written() {
        let calls = tempfile::tempdir().unwrap();
        let owed_one = call(calls.path(), "owed", NOW - DAY);
        let on = Record {
            transcribing: true,
            ended: None,
            ..call(calls.path(), "on", NOW)
        };
        let mut owed = settled();
        assert_eq!(
            owed.take_up(&book([owed_one.clone(), on]), NOW),
            <[&str; 0]>::default(),
            "a call was given to the summarizer while the speech model writes another"
        );
        assert_eq!(owed.take_up(&book([owed_one]), NOW), ["call:owed"]);
    }

    #[test]
    fn a_call_summed_up_never_written_down_or_not_ended_is_owed_none() {
        let calls = tempfile::tempdir().unwrap();
        let ended = NOW - DAY;
        let book = book([
            Record {
                summary: Some("- a summary".to_owned()),
                ..call(calls.path(), "summed", ended)
            },
            Record {
                transcript: None,
                ..call(calls.path(), "unheard", ended)
            },
            Record {
                ended: None,
                ..call(calls.path(), "on", ended)
            },
        ]);
        assert_eq!(
            settled().take_up(&book, NOW),
            <[&str; 0]>::default(),
            "a call with a summary, one with no transcript or one not ended was given \
             to the summarizer"
        );
    }

    #[test]
    fn a_call_just_ended_or_over_a_week_ago_isnt_taken_up() {
        let calls = tempfile::tempdir().unwrap();
        let book = book([
            call(calls.path(), "just", NOW - MINUTE),
            call(calls.path(), "old", NOW - 8 * DAY),
        ]);
        let mut owed = settled();
        assert_eq!(
            owed.take_up(&book, NOW),
            <[&str; 0]>::default(),
            "a call that may still be on, read as ended when its transcript last \
             changed, or one long past, was taken up"
        );
        assert_eq!(
            owed.take_up(&book, NOW + MINUTE),
            ["call:just"],
            "a call over for two minutes isn't taken up at the next look"
        );
    }

    #[test]
    fn a_run_takes_nothing_up_until_it_has_begun_a_while() {
        let calls = tempfile::tempdir().unwrap();
        let book = book([call(calls.path(), "owed", NOW - DAY)]);
        let mut owed = Owed::read(None, NOW);
        assert_eq!(
            owed.take_up(&book, NOW + 29 * SECOND),
            <[&str; 0]>::default(),
            "a daemon just started took a call up before a call that's on could be \
             found on again"
        );
        assert_eq!(owed.take_up(&book, NOW + 30 * SECOND), ["call:owed"]);
    }

    #[test]
    fn the_book_gives_a_call_once_a_run_and_none_asked_for_already() {
        let calls = tempfile::tempdir().unwrap();
        let book = book([
            call(calls.path(), "found", NOW - DAY),
            call(calls.path(), "ended", NOW - 3 * MINUTE),
        ]);
        let mut owed = settled();
        owed.asked("call:ended", NOW);
        assert_eq!(
            owed.take_up(&book, NOW),
            ["call:found"],
            "a call given to the summarizer as it ended was given it again by the book"
        );
        assert_eq!(
            owed.take_up(&book, NOW + MINUTE),
            <[&str; 0]>::default(),
            "a call that came to nothing is found again at each look"
        );
    }

    /// A run that begins a minute after `NOW`, keeping what's told in
    /// `file`, with the look it first takes calls up at.
    fn next_run(file: &Path) -> (Owed, u64) {
        let began = NOW + MINUTE;
        (Owed::read(Some(file.to_owned()), began), began + MINUTE)
    }

    #[test]
    fn a_call_given_up_on_stays_so_across_runs_unless_it_was_asked_for_again() {
        let calls = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("call-transcripts/summaries.json");
        let book = book([call(calls.path(), "failed", NOW - DAY)]);
        let mut owed = Owed::read(Some(file.clone()), 0);
        owed.gave_up("call:failed", NOW, false);
        let (mut next, look) = next_run(&file);
        assert_eq!(
            next.take_up(&book, look),
            <[&str; 0]>::default(),
            "a call given up on, and Joel told, is tried and told again at each \
             restart"
        );
        // Try Again reaches only the run that raised its notice.
        owed.asked("call:failed", NOW);
        let (mut next, look) = next_run(&file);
        assert_eq!(
            next.take_up(&book, look),
            ["call:failed"],
            "a call Joel asked to be tried again, the daemon restarting before it \
             was, stays given up on"
        );
    }

    #[test]
    fn a_call_given_up_on_for_a_cause_that_can_pass_is_owed_again_a_day_on() {
        let calls = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("summaries.json");
        let book = book([
            call(calls.path(), "failed", NOW - DAY),
            call(calls.path(), "unread", NOW - DAY),
        ]);
        let mut owed = Owed::read(Some(file.clone()), 0);
        assert_eq!(owed.take_up(&book, NOW), ["call:failed", "call:unread"]);
        owed.gave_up("call:failed", NOW, true);
        owed.gave_up("call:unread", NOW, false);
        let (mut next, look) = next_run(&file);
        assert_eq!(
            next.take_up(&book, look),
            <[&str; 0]>::default(),
            "a call that failed three times is tried and told again at each restart"
        );
        for mut run in [owed, next] {
            assert_eq!(
                run.take_up(&book, NOW + DAY),
                ["call:failed"],
                "a call given up on for a cause that can pass, its Try Again gone \
                 with the daemon that offered it, is never tried again; or one \
                 whose cause can't pass is"
            );
        }
    }

    #[test]
    fn a_mark_made_before_a_call_went_on_says_nothing_of_it() {
        let calls = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("summaries.json");
        Owed::read(Some(file.clone()), 0).gave_up("call:rejoined", NOW - DAY, false);
        let book = book([call(calls.path(), "rejoined", NOW - 3 * MINUTE)]);
        let (mut next, look) = next_run(&file);
        assert_eq!(
            next.told_it_waits("call:rejoined", 0),
            None,
            "a call given up on is read as told that it waits for memory"
        );
        assert_eq!(
            next.take_up(&book, look),
            ["call:rejoined"],
            "a call given up on, then rejoined with the daemon stopped during it, \
             is never summed up"
        );
        assert!(
            next.waits("call:rejoined", look),
            "its wait for memory isn't told, for a mark made before it went on"
        );
        assert_eq!(
            [look, look + 1].map(|ended| next.told_it_waits("call:rejoined", ended)),
            [Some(look), None],
            "when Joel was told a call waits isn't kept, or is for a call that went on after"
        );
    }

    #[test]
    fn a_calls_wait_for_memory_is_told_once_across_runs_and_let_go_once_summed() {
        let calls = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("summaries.json");
        let book = book([call(calls.path(), "e1", NOW - DAY)]);
        let mut owed = Owed::read(Some(file.clone()), 0);
        assert_eq!(owed.told_it_waits("call:e1", 0), None);
        assert!(owed.waits("call:e1", NOW), "the first wait isn't told");
        assert!(!owed.waits("call:e1", NOW), "a wait is told at every look");
        let (mut next, look) = next_run(&file);
        assert_eq!(
            next.told_it_waits("call:e1", NOW - DAY),
            Some(NOW),
            "when Joel was told a call waits isn't kept across runs, or moved with the run"
        );
        assert_eq!(
            next.take_up(&book, look),
            ["call:e1"],
            "a call that waited for memory as the daemon restarted is lost"
        );
        assert!(
            !next.waits("call:e1", look),
            "a wait told before the daemon restarted is told again after"
        );
        next.summed("call:e1", look);
        assert_eq!(next.told_it_waits("call:e1", 0), None);
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "{}",
            "what was told of a call summed up is kept"
        );
    }

    #[test]
    fn what_was_told_over_a_week_ago_is_let_go_and_a_file_unread_keeps_nothing() {
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("summaries.json");
        let mut owed = Owed::read(Some(file.clone()), 0);
        owed.gave_up("call:old", NOW - 8 * DAY, false);
        owed.gave_up("call:new", NOW, false);
        let kept = std::fs::read_to_string(&file).unwrap();
        assert!(
            kept.contains("call:new") && !kept.contains("call:old"),
            "the file keeps a call past its week, or lost one within it: {kept}"
        );
        assert!(
            Owed::read(Some(file.clone()), NOW + 8 * DAY)
                .told
                .is_empty(),
            "a run keeps what was told over a week before it began"
        );
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "{}",
            "the file keeps a call past its week until something else is told"
        );
        std::fs::write(&file, "not JSON").unwrap();
        assert!(
            Owed::read(Some(file), 0).told.is_empty(),
            "a file that isn't JSON kept something"
        );
    }

    #[test]
    fn a_call_the_file_cant_say_goes_and_a_time_yet_to_come_is_taken_as_now() {
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("summaries.json");
        let later = NOW + 30 * DAY;
        let kept = json!({
            "call:other": {"told": "a later build's", "at": NOW},
            "call:ahead": {"told": "waits", "at": later},
        });
        std::fs::write(&file, kept.to_string()).unwrap();
        let owed = Owed::read(Some(file.clone()), NOW);
        assert_eq!(
            owed.told,
            BTreeMap::from([("call:ahead".to_owned(), (Told::Waits, NOW))]),
            "a call's mark that can't be read is kept, or one dated after now, \
             which is never let go, keeps its date"
        );
        assert!(
            !std::fs::read_to_string(&file)
                .unwrap()
                .contains("call:other"),
            "a call the file can't say stays in it"
        );
    }

    #[test]
    fn a_link_or_more_than_the_daemon_writes_isnt_read() {
        let state = tempfile::tempdir().unwrap();
        let kept = state.path().join("kept.json");
        let told = json!({"call:e1": {"told": "waits", "at": NOW}}).to_string();
        std::fs::write(&kept, &told).unwrap();
        let link = state.path().join("summaries.json");
        std::os::unix::fs::symlink(&kept, &link).unwrap();
        assert!(
            Owed::read(Some(link), NOW).told.is_empty(),
            "a link was followed to what's kept"
        );
        let large = state.path().join("large.json");
        let padded = format!("{told}{}", " ".repeat(usize::try_from(LARGEST).unwrap()));
        std::fs::write(&large, padded).unwrap();
        assert!(
            Owed::read(Some(large), NOW).told.is_empty(),
            "a file larger than the daemon writes was read whole"
        );
    }

    #[test]
    fn whats_kept_is_in_the_state_folder_or_nowhere() {
        let from = |state: Option<&str>, home: Option<&str>| {
            file_from(state.map(PathBuf::from), home.map(PathBuf::from))
        };
        assert_eq!(
            from(Some("/state"), Some("/home/joel")),
            Some(PathBuf::from("/state/call-transcripts/summaries.json"))
        );
        assert_eq!(
            from(Some("state"), Some("/home/joel")),
            Some(PathBuf::from(
                "/home/joel/.local/state/call-transcripts/summaries.json"
            )),
            "a state folder not from the root is to be passed over for home"
        );
        assert_eq!(from(None, Some("joel")), None);
        assert_eq!(from(None, None), None);
    }
}
