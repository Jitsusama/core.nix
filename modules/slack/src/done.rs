//! The messages done with, kept between runs. slack-unreads holds each
//! message wanting Joel in its own memory and says one done for a day
//! once he's read it in Slack, which For You's History lists. A switch
//! restarts the daemon, and with nothing kept every message done went
//! with it: History's Slack rows were gone after each switch that
//! restarted it (K205V7 read it on his machine, 2026-12-09). So each done
//! one is written to a file of the daemon's own, whole at each change,
//! and read back as it starts, done as it was and for no longer than its
//! day. One not yet done isn't kept: Slack says it again in the first
//! round.
//!
//! The file holds what the shell is told of each, its words among them,
//! so the service names one in the runtime folder, beside the socket
//! that said them already: a fenced session is given a runtime folder
//! of its own and so reads neither, where the state home is open to it;
//! it's never on a disk, and goes when he logs out, so a reboot still
//! empties the day's. It's made for its owner alone (0600, in a folder
//! 0700). What's read back is held to what the daemon would have said:
//! its words cut as they were, its day counted from no later than now,
//! and no link, which Return on its row opens, so that is made again
//! from where Slack says its workspace is. With no file named, or
//! one that can't be read or written, nothing is kept and the daemon
//! holds what it did before: what's done since it started.

use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::messages::{Done, GONE_FROM_SLACK, KEPT, READ_IN_SLACK, Raised, iso};
use crate::{FIRST_WORDS, LONGEST, cut, search};

/// One done message as the file keeps it: what the shell is told of it,
/// with how it was done and when, in milliseconds since the epoch.
#[derive(Serialize, Deserialize)]
struct Kept {
    channel: String,
    ts: String,
    place: String,
    who: String,
    first: String,
    text: String,
    at: u64,
    team: String,
    how: String,
    done: u64,
}

impl Kept {
    fn of(one: &Raised) -> Option<Kept> {
        let done = one.done.as_ref()?;
        Some(Kept {
            channel: one.channel.clone(),
            ts: one.ts.clone(),
            place: one.place.clone(),
            who: one.who.clone(),
            first: one.first.clone(),
            text: one.text.clone(),
            at: one.at,
            team: one.team.clone(),
            how: done.how.to_owned(),
            done: done.millis,
        })
    }

    /// The message as it was held, or none where the file says a way of
    /// being done that nothing here says. Who said it is taken as named,
    /// and what its markup linked to is left out: both are asked only of
    /// one still waiting. Its link is left empty, to be made again once
    /// Slack says where its workspace is (`Messages::finish`), its row
    /// opening its conversation until then; and one said done after
    /// `now`, as by a clock since set back, is done as of `now`, so it
    /// still goes a day on.
    fn raised(self, now: u64) -> Option<Raised> {
        let how = [READ_IN_SLACK, GONE_FROM_SLACK]
            .into_iter()
            .find(|how| *how == self.how)?;
        let done = self.done.min(now);
        Some(Raised {
            key: search::key(&self.channel, &self.ts),
            channel: self.channel,
            ts: self.ts,
            place: self.place,
            who: self.who,
            user: String::new(),
            named: true,
            mine: false,
            first: cut(&self.first, FIRST_WORDS),
            text: cut(&self.text, LONGEST),
            at: self.at,
            link: String::new(),
            links: Vec::new(),
            team: self.team,
            done: Some(Done {
                how,
                at: iso(done),
                millis: done,
            }),
        })
    }
}

/// The file the done messages are kept in, and what it last held.
pub struct DoneFile {
    path: Option<PathBuf>,
    written: String,
}

impl DoneFile {
    /// The file at `path`, or nowhere to keep them.
    #[must_use]
    pub fn at(path: Option<PathBuf>) -> DoneFile {
        DoneFile {
            path,
            written: String::new(),
        }
    }

    /// Each message the file says was done no more than a day before
    /// `now`; none from no file, or one that doesn't read as it's written,
    /// which is said, as a file not yet there isn't: that's a first run.
    #[must_use]
    pub fn read(&self, now: u64) -> Vec<Raised> {
        let Some(path) = self.path.as_deref() else {
            return Vec::new();
        };
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
            Err(error) => {
                eprintln!("<4>couldn't read the messages done with: {error}");
                return Vec::new();
            }
        };
        let kept: Vec<Kept> = match serde_json::from_str(&text) {
            Ok(kept) => kept,
            Err(error) => {
                let how = stopped(&error);
                eprintln!("<4>the messages done with aren't as they were kept: {how}");
                return Vec::new();
            }
        };
        kept.into_iter()
            .filter(|one| now.saturating_sub(one.done) <= KEPT)
            .filter_map(|one| one.raised(now))
            .collect()
    }

    /// Keeps each of `held` that's done, writing the file anew whole
    /// where they differ from what it last wrote, so it's never read
    /// half written. A file that can't be written is said once for each
    /// change, not at every round.
    pub fn keep(&mut self, held: &[Raised]) {
        let Some(path) = &self.path else { return };
        let done: Vec<Kept> = held.iter().filter_map(Kept::of).collect();
        let Ok(text) = serde_json::to_string(&done) else {
            return;
        };
        if text == self.written {
            return;
        }
        if let Err(error) = write(path, &text) {
            eprintln!("<4>couldn't keep the messages done with: {error}");
        }
        self.written = text;
    }
}

/// Where and how a kept file stopped reading as what was written, for
/// the journal: serde's own words for it quote the value it met where
/// that's of another kind than was kept, and what's kept is Slack's
/// words, which the journal holds none of.
pub(crate) fn stopped(error: &serde_json::Error) -> String {
    let (kind, line, column) = (error.classify(), error.line(), error.column());
    format!("{kind:?} at line {line} column {column}")
}

/// Writes `text` to `path` for its owner alone, beside it first and then
/// in its place.
pub(crate) fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)?;
    }
    let beside = path.with_extension("new");
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&beside)?;
    file.write_all(text.as_bytes())?;
    drop(file);
    std::fs::rename(&beside, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn done(ts: &str, how: &'static str, millis: u64) -> Raised {
        Raised {
            key: search::key("D1", ts),
            channel: "D1".to_owned(),
            ts: ts.to_owned(),
            place: "Ada".to_owned(),
            who: "Ada".to_owned(),
            user: "U7".to_owned(),
            named: true,
            mine: false,
            first: "hi".to_owned(),
            text: "hi\nthere".to_owned(),
            at: crate::millis(ts).unwrap(),
            link: String::new(),
            links: vec!["https://example.com".to_owned()],
            team: "T1".to_owned(),
            done: Some(Done {
                how,
                at: iso(millis),
                millis,
            }),
        }
    }

    fn folder(test: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("slack-done-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn where_a_kept_file_stopped_reading_is_said_with_none_of_what_it_held() {
        let odd = serde_json::from_str::<Vec<u64>>(r#"["lunch at noon"]"#);
        let error = odd.expect_err("words read as a number");
        // serde's own words for it quote what it met.
        let quoted = error.to_string();
        assert!(
            quoted.contains("lunch"),
            "serde no longer quotes it: {quoted}"
        );
        assert_eq!(stopped(&error), "Data at line 1 column 16");
    }

    #[test]
    fn what_was_done_is_read_back_as_it_was_and_no_longer_than_its_day() {
        let folder = folder("read-back");
        let path = folder.join("kept").join("done.json");
        let now = 1_730_400_000_000;
        let read = done("1730300001.000100", READ_IN_SLACK, now);
        let gone = done("1730300002.000100", GONE_FROM_SLACK, now + 1);
        let mut waiting = done("1730300003.000100", READ_IN_SLACK, now);
        waiting.done = None;
        let mut file = DoneFile::at(Some(path.clone()));
        file.keep(&[read.clone(), gone.clone(), waiting]);
        // Read back by a daemon started after it: each done one as the
        // shell was told it, and the one still waiting not at all.
        let said = |held: &[Raised]| serde_json::to_value(held).unwrap();
        let again = DoneFile::at(Some(path.clone())).read(now + KEPT);
        assert_eq!(said(&again), said(&[read.clone(), gone.clone()]));
        assert_eq!(
            again.iter().map(|one| &one.key).collect::<Vec<_>>(),
            [&read.key, &gone.key]
        );
        assert_eq!(again[0].done, read.done);
        // A day past the first's being done, only the second is.
        let later = DoneFile::at(Some(path.clone())).read(now + KEPT + 1);
        assert_eq!(said(&later), said(&[gone]));
        // It's his alone to read.
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!((mode(&path), mode(path.parent().unwrap())), (0o600, 0o700));
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn what_is_read_back_is_held_to_what_the_daemon_would_say() {
        let folder = folder("held-to");
        let path = folder.join("done.json");
        let now = 1_730_400_000_000;
        let mut one = done("1730300001.000100", READ_IN_SLACK, now + 5_000);
        one.link = "https://elsewhere.example/archives/D1/p1730300001000100".to_owned();
        one.text = "word ".repeat(200);
        one.first = "word ".repeat(200);
        DoneFile::at(Some(path.clone())).keep(std::slice::from_ref(&one));
        let read = DoneFile::at(Some(path)).read(now);
        // No link is read back, its words are no longer than the daemon
        // cuts them, and a stamp ahead of the clock counts from now.
        let lengths = |one: &Raised| (one.first.chars().count(), one.text.chars().count());
        assert_eq!(
            read.iter()
                .map(|one| (one.link.as_str(), one.done.as_ref().map(|done| done.millis)))
                .collect::<Vec<_>>(),
            [("", Some(now))]
        );
        assert!(
            lengths(&read[0]).0 <= FIRST_WORDS && lengths(&read[0]).1 <= LONGEST,
            "{:?}",
            lengths(&read[0])
        );
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_file_is_written_only_as_what_is_done_changes() {
        let folder = folder("changes");
        let path = folder.join("done.json");
        let one = done("1730300001.000100", READ_IN_SLACK, 1_730_400_000_000);
        let mut file = DoneFile::at(Some(path.clone()));
        file.keep(std::slice::from_ref(&one));
        std::fs::remove_file(&path).unwrap();
        file.keep(std::slice::from_ref(&one));
        assert!(!path.exists(), "the same done ones were written again");
        file.keep(&[]);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[]");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn no_file_one_unreadable_or_a_way_unknown_keeps_nothing() {
        let folder = folder("nothing");
        let path = folder.join("done.json");
        let one = done("1730300001.000100", READ_IN_SLACK, 1_730_400_000_000);
        let none = Vec::<Raised>::new();
        let mut nowhere = DoneFile::at(None);
        nowhere.keep(std::slice::from_ref(&one));
        assert_eq!(nowhere.read(1_730_400_000_000), none);
        assert_eq!(DoneFile::at(Some(path.clone())).read(0), none);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(&path, "[{\"channel\": \"D1\"").unwrap();
        assert_eq!(DoneFile::at(Some(path.clone())).read(0), none);
        let mut file = DoneFile::at(Some(path.clone()));
        file.keep(std::slice::from_ref(&one));
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, text.replace(READ_IN_SLACK, "readSomewhere")).unwrap();
        assert_eq!(
            DoneFile::at(Some(path.clone())).read(1_730_400_000_000),
            none
        );
        // A file that can't be written, its folder being a file, keeps
        // nothing and stops nothing.
        let mut under = DoneFile::at(Some(path.join("done.json")));
        under.keep(std::slice::from_ref(&one));
        assert_eq!(under.read(1_730_400_000_000), none);
        let _ = std::fs::remove_dir_all(folder);
    }
}
