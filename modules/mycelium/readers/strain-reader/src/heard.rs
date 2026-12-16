//! What each cell was sent in the last hour, counted from the mesh's own
//! messages.
//!
//! The harness keeps each message as a file of its own in one folder,
//! named for the millisecond it was sent at, `<ms>-<from>-<pid>-<tail>
//! .json`, and moves it into a folder for its UTC day some hours on. So
//! the hour's messages are found by their names alone, in the folder and
//! in the day folders the hour touches, and only those are opened. A
//! message in both places is counted once.
//!
//! A message counts for each cell it was put to by address, once however
//! often it names it; a group it went to counts for nobody, as the daily
//! measure of the funnel counts what a cell heard. Of a message only its
//! `to` is kept: its words are passed over as they are read.
//!
//! The folder is written by every session of the account, so each file
//! is opened as a stranger's: never through a link, never waiting on a
//! pipe, a plain file of at most [`LARGEST`] bytes. One that is none of
//! those, or holds no message, is counted as unread and says nothing of
//! any cell.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use rustix::fs::{Mode, OFlags};
use serde::Deserialize;
use serde_json::Value;

use crate::is_address;

/// How far back a message still counts, in milliseconds: an hour, which
/// the design's aim for a cell's hearing is said by.
pub const WINDOW_MS: u64 = 3_600_000;

/// How far past now a message's name may say it was sent and still
/// count, in milliseconds: another machine's clock may run ahead of
/// this one's by a little, and its messages are named by its own.
const AHEAD_MS: u64 = 300_000;

/// The largest file read as a message, in bytes.
const LARGEST: u64 = 4 * 1024 * 1024;

/// The most messages of the hour that are opened. The busiest day read
/// held under two thousand an hour; past this the round counts what it
/// opened and says how many it left.
const MOST: usize = 50_000;

/// What the hour's messages put to each address.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Heard {
    /// How many messages were put to each address, by that address.
    pub by: BTreeMap<String, u32>,
    /// How many messages were read.
    pub read: usize,
    /// How many files named as the hour's held no message that could be
    /// read.
    pub unread: usize,
    /// How many of the hour's files were left unopened past [`MOST`].
    pub left: usize,
}

/// The one part of a message that is kept.
#[derive(Deserialize)]
struct Put {
    #[serde(default)]
    to: Value,
}

/// The millisecond a file's name says its message was sent at, where it
/// is named as a message is.
fn sent_at(name: &str) -> Option<u64> {
    let (stamp, rest) = name.strip_suffix(".json")?.split_once('-')?;
    (!rest.is_empty() && stamp.bytes().all(|each| each.is_ascii_digit()))
        .then(|| stamp.parse().ok())
        .flatten()
}

/// The UTC day `ms` falls on, as its folder is named.
fn day(ms: u64) -> String {
    let seconds = i64::try_from(ms / 1000).unwrap_or(i64::MAX);
    terminal_kit::time::rfc3339(seconds)
        .chars()
        .take(10)
        .collect()
}

/// The addresses a message's `to` names, each once, groups left out.
fn receivers(to: &Value) -> BTreeSet<String> {
    let named: Vec<&str> = match to {
        Value::String(all) => all.split(',').collect(),
        Value::Array(each) => each.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    named
        .into_iter()
        .map(str::trim)
        .filter(|name| !name.starts_with('#'))
        .map(|name| name.trim_start_matches('@'))
        .filter(|name| is_address(name))
        .map(str::to_owned)
        .collect()
}

/// Whom the message in `file` was put to, or none where it holds no
/// message that can be read.
fn put_to(file: &Path) -> Option<BTreeSet<String>> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    // A file that can't be opened so, as a link or one since moved to
    // its day's folder, says nothing of any cell: its caller counts it
    // unread, and one moved is read where it now lies.
    let opened = File::from(rustix::fs::open(file, flags, Mode::empty()).ok()?);
    let plain = opened
        .metadata()
        .is_ok_and(|held| held.is_file() && held.len() <= LARGEST);
    if !plain {
        return None;
    }
    let mut text = Vec::new();
    // A read that fails part way leaves a message cut short, which
    // parses as none and is counted unread by the caller.
    opened.take(LARGEST).read_to_end(&mut text).ok()?;
    let put: Put = serde_json::from_slice(&text).ok()?;
    Some(receivers(&put.to))
}

/// The names in `folder` of the messages sent within the hour before
/// `now_ms`.
fn within(folder: &Path, now_ms: u64) -> io::Result<Vec<String>> {
    let from = now_ms.saturating_sub(WINDOW_MS);
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let name = entry?.file_name();
        let Some(name) = name.to_str() else { continue };
        if sent_at(name).is_some_and(|at| at > from && at <= now_ms.saturating_add(AHEAD_MS)) {
            names.push(name.to_owned());
        }
    }
    Ok(names)
}

/// What the messages kept under `folder` put to each address in the
/// hour before `now_ms`, or why the folder couldn't be listed. A day's
/// folder that isn't there holds nothing.
pub fn heard(folder: &Path, now_ms: u64) -> io::Result<Heard> {
    let mut found: BTreeMap<String, std::path::PathBuf> = BTreeMap::new();
    for name in within(folder, now_ms)? {
        found.insert(name.clone(), folder.join(name));
    }
    let days: BTreeSet<String> = [now_ms.saturating_sub(WINDOW_MS), now_ms]
        .into_iter()
        .map(day)
        .collect();
    for day in days {
        let beneath = folder.join(day);
        // A day with no folder yet has had no message moved into it.
        let names = match within(&beneath, now_ms) {
            Ok(names) => names,
            Err(none) if none.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(other) => return Err(other),
        };
        for name in names {
            found.entry(name.clone()).or_insert(beneath.join(name));
        }
    }
    let mut heard = Heard {
        left: found.len().saturating_sub(MOST),
        ..Heard::default()
    };
    for file in found.values().take(MOST) {
        match put_to(file) {
            Some(receivers) => {
                heard.read += 1;
                for address in receivers {
                    *heard.by.entry(address).or_default() += 1;
                }
            }
            None => heard.unread += 1,
        }
    }
    Ok(heard)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::counts;

    /// 16 December 2026 at 04:30:00 UTC, in milliseconds.
    const NOW: u64 = 1_797_395_400_000;

    /// A folder of messages, each written as the harness names one.
    struct Mesh {
        folder: tempfile::TempDir,
        written: u32,
    }

    impl Mesh {
        fn new() -> Self {
            Self {
                folder: tempfile::tempdir().expect("a folder"),
                written: 0,
            }
        }

        /// Writes `message` as one sent `ago` milliseconds before
        /// [`NOW`], under `beneath` where it names a day.
        fn sent(&mut self, ago: u64, beneath: Option<&str>, message: &str) -> String {
            self.written += 1;
            let name = format!("{}-SENDER-1-{:08x}.json", NOW - ago, self.written);
            let folder = beneath.map_or_else(
                || self.folder.path().to_owned(),
                |day| self.folder.path().join(day),
            );
            fs::create_dir_all(&folder).expect("its folder is made");
            fs::write(folder.join(&name), message).expect("the message is written");
            name
        }

        fn heard(&self) -> Heard {
            heard(self.folder.path(), NOW).expect("the folder is listed")
        }
    }

    #[test]
    fn a_message_counts_for_each_address_it_was_put_to_and_for_no_group() {
        let mut mesh = Mesh::new();
        mesh.sent(
            1000,
            None,
            r##"{"to": ["@HARBOR", "#repo/tern", "SKIFF1", "@HARBOR"], "text": "words"}"##,
        );
        mesh.sent(
            2000,
            None,
            r#"{"to": "@HARBOR, #quest/osprey", "from": "SKIFF1"}"#,
        );
        let heard = mesh.heard();
        assert_eq!(heard.by, counts(&[("HARBOR", 2), ("SKIFF1", 1)]));
        assert_eq!((heard.read, heard.unread, heard.left), (2, 0, 0));
    }

    #[test]
    fn only_the_hour_s_messages_are_opened_wherever_they_lie() {
        let mut mesh = Mesh::new();
        mesh.sent(
            WINDOW_MS - 1000,
            Some("2026-12-16"),
            r#"{"to": ["@HARBOR"]}"#,
        );
        mesh.sent(1000, None, r#"{"to": ["@HARBOR"]}"#);
        // An hour and a second old: named as a message and never opened,
        // so what it holds is nothing a message does and is still not
        // counted as unread.
        mesh.sent(WINDOW_MS + 1000, None, "not a message");
        mesh.sent(WINDOW_MS + 1000, Some("2026-12-16"), "nor this");
        let heard = mesh.heard();
        assert_eq!(heard.by, counts(&[("HARBOR", 2)]));
        assert_eq!((heard.read, heard.unread), (2, 0));
    }

    #[test]
    fn a_message_in_the_folder_and_in_its_day_s_is_counted_once() {
        let mut mesh = Mesh::new();
        let name = mesh.sent(1000, None, r#"{"to": ["@HARBOR"]}"#);
        let day = mesh.folder.path().join("2026-12-16");
        fs::create_dir_all(&day).expect("the day's folder is made");
        fs::copy(mesh.folder.path().join(&name), day.join(&name)).expect("it is copied");
        assert_eq!(mesh.heard().by, counts(&[("HARBOR", 1)]));
    }

    #[test]
    fn the_hour_before_midnight_is_read_from_the_day_before_too() {
        let mut mesh = Mesh::new();
        // Five hours back from 04:30 is 23:30 the day before; read as of
        // half past midnight, it is within the hour.
        let name = mesh.sent(5 * WINDOW_MS, Some("2026-12-15"), r#"{"to": ["@HARBOR"]}"#);
        let at = sent_at(&name).expect("it is named as a message");
        let heard = heard(mesh.folder.path(), at + WINDOW_MS - 1).expect("it is listed");
        assert_eq!(heard.by, counts(&[("HARBOR", 1)]));
    }

    #[test]
    fn a_file_that_holds_no_message_or_is_no_plain_file_is_unread_and_counts_for_nobody() {
        let mut mesh = Mesh::new();
        mesh.sent(1000, None, "{ cut short");
        mesh.sent(1000, None, r#"{"to": {"HARBOR": 1}}"#);
        let real = mesh.sent(WINDOW_MS * 3, None, r#"{"to": ["@HARBOR"]}"#);
        let link = format!("{}-SENDER-1-link.json", NOW - 1000);
        std::os::unix::fs::symlink(mesh.folder.path().join(real), mesh.folder.path().join(link))
            .expect("a link is made");
        let heard = mesh.heard();
        assert_eq!(heard.by, counts(&[]), "nothing was put to anyone");
        // The message cut short and the link; the one whose `to` names
        // nobody is a message read.
        assert_eq!((heard.read, heard.unread), (1, 2));
    }

    #[test]
    fn what_is_no_address_is_never_counted() {
        let mut mesh = Mesh::new();
        mesh.sent(
            1000,
            None,
            r#"{"to": ["@harbor", "@HAR BOR", "@", "@HARBOR; rm", "need", "person", 7, null]}"#,
        );
        assert_eq!(mesh.heard().by, counts(&[]));
    }

    #[test]
    fn a_name_that_is_no_message_s_is_passed_over() {
        for name in [
            "notes.json",
            "1797395399000.json",
            "17x-A-1-b.json",
            "-A-1-b.json",
        ] {
            assert_eq!(sent_at(name), None, "{name} was read as a message's");
        }
        assert_eq!(
            sent_at("1797395399000-HARBOR-1-0a.json"),
            Some(1_797_395_399_000)
        );
    }

    #[test]
    fn a_folder_that_isnt_there_is_said_and_not_read_as_silence() {
        let none = heard(Path::new("/nonexistent/messages"), NOW);
        assert!(none.is_err(), "it was read as {none:?}");
    }
}
