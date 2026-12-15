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
//! over. What can't be read from the book is kept between runs in one
//! small file of the daemon's state: which calls were given up on and
//! Joel told, so no restart tries them and tells him again, and which
//! calls' wait for memory he's been told of, so he's told once.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::book::Book;
use crate::private::{make_folder, write_whole};

/// How long after it ended a call is still owed a summary, in
/// milliseconds: a week, past which one that never came isn't looked
/// for, and what's kept of a call is let go.
const WITHIN: u64 = 7 * 24 * 60 * 60 * 1000;

/// How long a call has been over, and the daemon running, before it's
/// taken up, in milliseconds. A call the daemon stopped during reads as
/// ended when its transcript last changed (book.rs), so one that's
/// still on is given time to be found on again; and a call just ended
/// comes by itself, as it's put away (hear.rs).
const SETTLED: u64 = 2 * 60 * 1000;

/// What Joel was last told of a call that has no summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    /// It was given up on.
    GivenUp,
    /// Its summary waits for memory.
    Waits,
}

impl Told {
    const fn name(self) -> &'static str {
        match self {
            Self::GivenUp => "given-up",
            Self::Waits => "waits",
        }
    }

    fn read(name: &str) -> Option<Self> {
        [Self::GivenUp, Self::Waits]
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
    /// and told once more.
    pub fn read(file: Option<PathBuf>, began: u64) -> Self {
        let told = file.as_deref().map(told_in).unwrap_or_default();
        Self {
            file,
            told,
            taken: HashSet::new(),
            began,
        }
    }

    /// The calls in `book` owed a summary at `now` that this run hasn't
    /// been given yet, the longest ended first; none until the run has
    /// settled.
    pub fn take_up(&mut self, book: &Book, now: u64) -> Vec<String> {
        if now < self.began.saturating_add(SETTLED) {
            return Vec::new();
        }
        let owed: Vec<String> = book
            .unsummed()
            .filter(|(_, ended)| (SETTLED..=WITHIN).contains(&now.saturating_sub(*ended)))
            .filter(|(key, _)| !self.given_up(key) && !self.taken.contains(*key))
            .map(|(key, _)| key.to_owned())
            .collect();
        self.taken.extend(owed.iter().cloned());
        owed
    }

    /// Takes the call `key` as asked for, as it ended or by a notice's
    /// Try Again: it's no longer given up on, and the book needn't give
    /// it.
    pub fn asked(&mut self, key: &str, now: u64) {
        self.taken.insert(key.to_owned());
        if self.given_up(key) {
            self.told.remove(key);
            self.keep(now);
        }
    }

    /// Keeps that the call `key` was given up on at `now`.
    pub fn gave_up(&mut self, key: &str, now: u64) {
        self.told.insert(key.to_owned(), (Told::GivenUp, now));
        self.keep(now);
    }

    /// Keeps that Joel is told at `now` the call `key`'s summary waits
    /// for memory, and whether that's the first he's told of it.
    pub fn waits(&mut self, key: &str, now: u64) -> bool {
        if self.told.contains_key(key) {
            return false;
        }
        self.told.insert(key.to_owned(), (Told::Waits, now));
        self.keep(now);
        true
    }

    /// Lets go of what's kept of the call `key`, summed up at `now`.
    pub fn summed(&mut self, key: &str, now: u64) {
        if self.told.remove(key).is_some() {
            self.keep(now);
        }
    }

    fn given_up(&self, key: &str) -> bool {
        matches!(self.told.get(key), Some((Told::GivenUp, _)))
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

/// What `file` says Joel was told of each call, or nothing where it
/// isn't there or, said, can't be read.
fn told_in(file: &Path) -> BTreeMap<String, (Told, u64)> {
    let unread = |why: &dyn std::fmt::Display| {
        eprintln!(
            "call-transcripts: what's kept of the calls with no summary isn't read from \
             {}, so a call given up on before may be tried again: {why}",
            file.display()
        );
        BTreeMap::new()
    };
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return BTreeMap::new(),
        Err(why) => return unread(&why),
    };
    let calls: Map<String, Value> = match serde_json::from_str(&text) {
        Ok(calls) => calls,
        Err(why) => return unread(&why),
    };
    calls
        .into_iter()
        .filter_map(|(key, said)| {
            let told = Told::read(said["told"].as_str()?)?;
            Some((key, (told, said["at"].as_u64()?)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::Record;

    const MINUTE: u64 = 60 * 1000;
    const DAY: u64 = 24 * 60 * MINUTE;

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
    fn a_call_summed_up_being_written_or_never_written_down_is_owed_none() {
        let calls = tempfile::tempdir().unwrap();
        let ended = NOW - DAY;
        let book = book([
            Record {
                summary: Some("- a summary".to_owned()),
                ..call(calls.path(), "summed", ended)
            },
            Record {
                transcribing: true,
                ..call(calls.path(), "rejoined", ended)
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
            "a call with a summary, one being written, one with no transcript or one \
             not ended was given to the summarizer"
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
    fn a_run_takes_nothing_up_until_it_has_settled() {
        let calls = tempfile::tempdir().unwrap();
        let book = book([call(calls.path(), "owed", NOW - DAY)]);
        let mut owed = Owed::read(None, NOW);
        assert_eq!(
            owed.take_up(&book, NOW + MINUTE),
            <[&str; 0]>::default(),
            "a daemon just started took a call up before a call that's on could be \
             found on again"
        );
        assert_eq!(owed.take_up(&book, NOW + 2 * MINUTE), ["call:owed"]);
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

    #[test]
    fn a_call_given_up_on_stays_so_across_runs_until_its_asked_for_again() {
        let calls = tempfile::tempdir().unwrap();
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("call-transcripts/summaries.json");
        let book = book([call(calls.path(), "failed", NOW - DAY)]);
        Owed::read(Some(file.clone()), 0).gave_up("call:failed", NOW);
        let mut next = Owed::read(Some(file.clone()), 0);
        assert_eq!(
            next.take_up(&book, NOW),
            <[&str; 0]>::default(),
            "a call given up on, and Joel told, is tried and told again at each \
             restart"
        );
        next.asked("call:failed", NOW);
        assert_eq!(
            Owed::read(Some(file), 0).take_up(&book, NOW),
            ["call:failed"],
            "a call Joel asked to be tried again stays given up on"
        );
    }

    #[test]
    fn a_calls_wait_for_memory_is_told_once_across_runs_and_let_go_once_summed() {
        let state = tempfile::tempdir().unwrap();
        let file = state.path().join("summaries.json");
        let mut owed = Owed::read(Some(file.clone()), 0);
        assert!(owed.waits("call:e1", NOW), "the first wait isn't told");
        assert!(!owed.waits("call:e1", NOW), "a wait is told at every look");
        let mut next = Owed::read(Some(file.clone()), 0);
        assert!(
            !next.waits("call:e1", NOW + MINUTE),
            "a wait told before the daemon restarted is told again after"
        );
        next.summed("call:e1", NOW + MINUTE);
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
        owed.gave_up("call:old", NOW - 8 * DAY);
        owed.gave_up("call:new", NOW);
        let kept = std::fs::read_to_string(&file).unwrap();
        assert!(
            kept.contains("call:new") && !kept.contains("call:old"),
            "the file keeps a call past its week, or lost one within it: {kept}"
        );
        std::fs::write(&file, "not JSON").unwrap();
        assert!(
            Owed::read(Some(file), 0).told.is_empty(),
            "a file that isn't JSON kept something"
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
