//! What a reader writes down: every decision, one line each in a log, for
//! each stop a record of its own that only Joel ends, and each reply that
//! went out, which [`crate::gate`] counts. While the safe
//! word is in shadow, each stop's record says so, and nothing that acts on
//! records takes one marked shadow for a stop; it only says what it would
//! have refused.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use serde_json::{Value, json};

use crate::decide::{Decision, Reply};
use crate::gate::{Gate, Sent};
use crate::placed::Unsynced;

/// Where a decision came from, as the log and a record name it.
#[derive(Clone, Debug)]
pub struct Source<'a> {
    /// The key naming the saying, as `slack:<channel>:<ts>`.
    pub key: &'a str,
    /// The key naming the thread it's in, as `slack:<channel>:<thread>`.
    pub thread: &'a str,
    /// Where its platform shows it.
    pub link: &'a str,
    /// Who said it, as the platform names them.
    pub author: &'a str,
    /// What it says, as the platform gave it.
    pub text: &'a str,
    /// When it was said, as the platform says it.
    pub said_at: &'a str,
}

/// A decision's line in the log, saying what it would have done in shadow
/// and, for its reply, the rule that let it through or held it back.
#[must_use]
pub fn line(
    source: &Source<'_>,
    decision: &Decision,
    gate: Gate,
    heard_at: u64,
    shadow: bool,
) -> Value {
    json!({
        "heard_at": heard_at,
        "key": source.key,
        "thread": source.thread,
        "link": source.link,
        "author": source.author,
        "said_at": source.said_at,
        "verdict": decision.verdict.to_string(),
        "by_joel": decision.by_joel,
        "reaches": decision.reaches.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "fell_back": decision.fell_back,
        "would_reach": decision.would_reach.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "would_fall_back": decision.would_fall_back,
        "tell": decision.tell.to_string(),
        "reply": decision.reply.to_string(),
        "gate": gate.to_string(),
        "shadow": shadow,
        "text": source.text,
    })
}

/// A reply's line in the ledger of those that went out, with where it
/// went and what it said; in shadow, where it would have and what it
/// would have said, and `post` none where its words aren't written yet.
#[must_use]
pub fn sent(source: &Source<'_>, reply: Reply, at: u64, shadow: bool, post: &Value) -> Value {
    json!({
        "at": at,
        "thread": source.thread,
        "reply": reply.to_string(),
        "key": source.key,
        "shadow": shadow,
        "post": post,
    })
}

/// The replies a ledger says went out; a line it can't read is skipped,
/// since one torn line must not make the gate forget the rest.
#[must_use]
pub fn ledger(text: &str) -> Vec<Sent> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|one| {
            let reply = match one.get("reply").and_then(Value::as_str)? {
                "what-stopped" => Reply::WhatStopped,
                "joel-asked" => Reply::JoelAsked,
                _ => return None,
            };
            Some(Sent {
                at: one.get("at").and_then(Value::as_u64)?,
                thread: one.get("thread").and_then(Value::as_str)?.to_owned(),
                reply,
                shadow: one["shadow"] == true,
            })
        })
        .collect()
}

/// What the log at `path` holds, read whatever its bytes. A write cut
/// short inside a character leaves a log that isn't text, and read as
/// text it would be lost whole, each line with the torn one. What isn't
/// text reads here as a mark in its place, and each line's end stands,
/// so the torn line, cut short of its close, is the only one passed. A
/// whole line holding a byte that isn't text inside a string reads with
/// the mark there, so where a reader matches on that string it matches
/// nothing; one holding it outside a string is no JSON, and is passed
/// as the torn line is. A log that isn't there holds nothing.
///
/// # Errors
///
/// Why a log that is there couldn't be read.
pub fn text(path: &Path) -> std::io::Result<String> {
    match fs::read(path) {
        // A log that is text is kept as read, with no copy made of it.
        Ok(kept) => Ok(String::from_utf8(kept)
            .unwrap_or_else(|torn| String::from_utf8_lossy(torn.as_bytes()).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error),
    }
}

/// The logs that couldn't be read when last read, each with why, said
/// once for each cause until it reads again.
static UNREAD: Mutex<BTreeMap<PathBuf, String>> = Mutex::new(BTreeMap::new());

/// What to say of the log at `path` as it was just `read`, with the
/// journal's level for it: that it couldn't be and what its readers
/// take it for, the first time since it last read and again where why
/// has changed, so the cause last said is the one that lasts; that it
/// reads again, once it does, so quiet after the first means it still
/// can't be; and nothing else. Two threads reading one log may each
/// find it otherwise, and then one of the two is said a read late.
fn unread(path: &Path, read: &std::io::Result<String>) -> Option<(u8, String)> {
    let mut unread = UNREAD.lock().unwrap_or_else(PoisonError::into_inner);
    let log = path.display();
    match read {
        Ok(_) => unread.remove(path).map(|_| {
            let line = format!("{log} reads again, so it is taken as what it holds");
            (5, line)
        }),
        Err(error) => {
            let why = error.to_string();
            let said = unread.insert(path.to_owned(), why.clone());
            (said.as_ref() != Some(&why)).then(|| {
                let taken = "so it is taken as holding nothing until it reads";
                (3, format!("couldn't read {log}, {taken}: {why}"))
            })
        }
    }
}

/// Whether this process's error output is the journal's own stream, as
/// a unit's is.
static JOURNAL: LazyLock<bool> = LazyLock::new(|| terminal_kit::Environment::here().journal);

/// `line` as the error output takes it: opened with the journal's mark
/// for `level` where that output is the `journal`'s, and bare where it
/// is a terminal's or a pipe's, which carry no levels: the command
/// that watches sessions park reads a log here too.
fn marked(journal: bool, level: u8, line: &str) -> String {
    if journal {
        format!("<{level}>{line}")
    } else {
        line.to_owned()
    }
}

/// What the log at `path` holds, as [`text`] reads it. One that is
/// there and can't be read is taken as holding nothing, which is said
/// on the error output as [`unread`] words it, since each reader then
/// answers as of an empty log: no reply went out, no alert was told.
#[must_use]
pub fn held(path: &Path) -> String {
    held_to(path, *JOURNAL, &mut std::io::stderr())
}

/// [`held`], saying what it says on the error output `to`, which is
/// the `journal`'s or isn't.
fn held_to(path: &Path, journal: bool, to: &mut dyn Write) -> String {
    let read = text(path);
    if let Some((level, line)) = unread(path, &read) {
        say(to, &marked(journal, level, &line));
    }
    read.unwrap_or_default()
}

/// Says `line` on the error output as a warning: marked as one where
/// that output is the journal's, and bare at a terminal or a pipe. Not
/// built for this crate's own tests, where what places a record notes
/// its warnings in place of saying them (placed.rs).
#[cfg(not(test))]
pub(crate) fn warned(line: &str) {
    say(&mut std::io::stderr(), &marked(*JOURNAL, 4, line));
}

/// Writes `line` and its end to the error output `to` in one write,
/// so nothing another process says there lands between the two. One
/// that can't be written there is let go, since the command that
/// watches sessions park goes on past a terminal since closed, and
/// reads a log as it does.
fn say(to: &mut dyn Write, line: &str) {
    let _ = to.write_all(format!("{line}\n").as_bytes());
}

/// The lines of the log at `path` that read as JSON, of what it
/// [`held`].
#[must_use]
pub fn read(path: &Path) -> Vec<Value> {
    held(path)
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// A stop's own record, which stands until Joel resumes it.
#[must_use]
pub fn stop(source: &Source<'_>, decision: &Decision, heard_at: u64, shadow: bool) -> Value {
    json!({
        "id": source.key,
        "shadow": shadow,
        "said_by": source.author,
        "where": source.link,
        "words": source.text,
        "said_at": source.said_at,
        "heard_at": heard_at,
        "by_joel": decision.by_joel,
        "reaches": decision.reaches.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "fell_back": decision.fell_back,
        "resumed": Value::Null,
    })
}

/// Adds a line to the log at `path`, making its folder if it has none.
/// The line goes in one write, not a piece at a time as its JSON is
/// formed, so two writers' lines don't mix piece by piece and a writer
/// stopped between pieces leaves none half written. A log whose end is
/// no line's end, as a write cut short or the piecewise write left one,
/// gets the line on a fresh line of its own, so the torn end costs only
/// itself. Where two add at once, one may see the other's line part
/// written and start afresh too, which leaves an empty line between
/// them; whoever reads a log passes a line that isn't JSON.
///
/// # Errors
///
/// Why the line couldn't be written.
pub fn append(path: &Path, line: &Value) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut log = OpenOptions::new()
        .create(true)
        .read(true)
        .append(true)
        .open(path)?;
    let torn = torn(&mut log);
    put(&mut log, line, torn)
}

/// Whether `log` holds something and its last byte ends no line. One
/// that is empty answers no, told by its length. One whose length can't
/// be told, or whose end can't be read, answers yes: a line's end too
/// many leaves an empty line, which every reader passes, while one too
/// few joins the line added to a torn end, and it is lost with it.
fn torn(log: &mut (impl Read + Seek)) -> bool {
    let mut last = [0_u8];
    match log.seek(SeekFrom::End(0)) {
        Ok(0) => false,
        Ok(_) => {
            let read = log.seek(SeekFrom::End(-1)).is_ok() && log.read_exact(&mut last).is_ok();
            !read || last != *b"\n"
        }
        Err(_) => true,
    }
}

/// Writes `line` and its end to `log` in one write, after a line's end
/// of its own where the log's end is `torn`.
fn put(log: &mut impl Write, line: &Value, torn: bool) -> std::io::Result<()> {
    let fresh = if torn { "\n" } else { "" };
    log.write_all(format!("{fresh}{line}\n").as_bytes())
}

/// Writes a record whole, through a file beside it renamed into place
/// and synced there ([`crate::placed`]), so nothing reading the folder
/// finds one half written, the stop stands for whatever reads the
/// folder however long the disk takes, and once the sync is done a
/// power loss doesn't leave it empty. Where this keeps the record,
/// it answers only once both syncs, the record's and its folder's,
/// are done or have failed, so what a caller does after waits on the
/// disk. A record already there that reads is left as it stands,
/// with nothing synced, though another's sync of it may not be done,
/// since a stop said again is the same stop; what is there and isn't
/// a record stands for no stop, so the stop said is kept over it, as
/// a stop said live is, the folder held, over one that isn't said
/// live and nobody has resumed by then, which holds nothing. A
/// stop that may not last holds where none would hold nothing, so one
/// that only couldn't be synced is kept all the same, which is said
/// on the error output. Where this makes the folder, for the first
/// record a machine keeps, nothing here syncs the folder's own name
/// into the one above it.
///
/// # Errors
///
/// Why the record couldn't be written, or why what is already there
/// couldn't be read, which is then left: it may be the stop, whole.
pub fn keep(folder: &Path, name: &str, record: &Value) -> std::io::Result<bool> {
    kept(folder, name, record, Unsynced::Stands)
}

/// As [`keep`], with nothing synced, so it waits on no sync of its
/// record: for a stop on everything, which has agents'
/// work to freeze before it waits on the disk, and asks [`sync`] once
/// that is done. Until then the record may be lost to a power loss.
///
/// # Errors
///
/// As [`keep`] fails.
pub(crate) fn keep_unsynced(folder: &Path, name: &str, record: &Value) -> std::io::Result<bool> {
    kept(folder, name, record, Unsynced::Waits)
}

/// Syncs the record [`keep_unsynced`] kept under `name`, and then its
/// folder. It answers why each sync that failed did, the record's
/// own and then its folder's, for whoever asked to say; the stop is
/// kept all the same.
pub(crate) fn sync(folder: &Path, name: &str) -> [Option<std::io::Error>; 2] {
    crate::placed::sync(&folder.join(format!("{}.json", file_name(name))))
}

/// Keeps `record` under `name` as [`keep`] does, synced or not as
/// `unsynced` has it.
fn kept(folder: &Path, name: &str, record: &Value, unsynced: Unsynced) -> std::io::Result<bool> {
    fs::create_dir_all(folder)?;
    let path = folder.join(format!("{}.json", file_name(name)));
    // A stop not said live, which nobody resumed, holds no agent back
    // and gives way to one said live. What is no record is in no
    // stop's way: none reads there (src/placed.rs).
    let live = record["shadow"] == false;
    let gives_way = |there: &Value| there["shadow"] != false && !crate::resume::ended(there);
    crate::placed::unless(&path, record, unsynced, |there| !(live && gives_way(there)))
}

/// The record kept under `name` as it stands in place; none where
/// there is none, or what is there doesn't read as one: bytes cut
/// short inside a character, or JSON that is no object.
///
/// # Errors
///
/// Why what is there couldn't be read, where that isn't that nothing
/// is there.
pub fn in_place(folder: &Path, name: &str) -> std::io::Result<Option<Value>> {
    match fs::read(folder.join(format!("{}.json", file_name(name)))) {
        Ok(read) => Ok(serde_json::from_slice(&read).ok().filter(Value::is_object)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Takes away the record kept under `name`, if there is one.
///
/// # Errors
///
/// Why a record there couldn't be taken away.
pub fn forget(folder: &Path, name: &str) -> std::io::Result<()> {
    match fs::remove_file(folder.join(format!("{}.json", file_name(name)))) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// A key as a file's name: anything but letters, digits, `.` and `-`
/// becomes `-`, so a key can't reach outside its folder.
pub(crate) fn file_name(key: &str) -> String {
    key.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_in_place_is_read_as_it_stands_and_one_that_cant_be_read_says_why() {
        let folder =
            std::env::temp_dir().join(format!("pineapple-in-place-{}", std::process::id()));
        fs::create_dir_all(folder.join("barred.json")).expect("a folder in a record's place");
        fs::write(folder.join("whole.json"), r#"{"id": "whole"}"#).expect("one whole");
        fs::write(folder.join("torn.json"), r#"{"id": "to"#).expect("one torn");
        fs::write(folder.join("cut.json"), b"{\"words\": \"caf\xc3").expect("one cut");
        fs::write(folder.join("shut.json"), b"{\"words\": \"caf\xc3\"}").expect("one shut");
        let read = |name: &str| in_place(&folder, name);
        assert!(
            matches!(read("whole"), Ok(Some(record)) if record["id"] == "whole")
                && matches!(read("torn"), Ok(None))
                && matches!(read("cut"), Ok(None))
                && matches!(read("shut"), Ok(None))
                && matches!(read("absent"), Ok(None))
                && read("barred").is_err(),
            "a record reads as it stands, a torn one, one cut short inside a character, \
             one whole but for bytes that are no text, as nothing that lists the stops \
             reads it, and none at all read as none, and one the machine can't read \
             says why, not that none is there: {:?} {:?} {:?} {:?} {:?} {:?}",
            read("whole"),
            read("torn"),
            read("cut"),
            read("shut"),
            read("absent"),
            read("barred")
        );
        fs::remove_dir_all(&folder).expect("the case's folder goes");
    }

    #[test]
    fn a_key_stays_inside_its_folder() {
        assert_eq!(file_name("slack:C1:1.2"), "slack-C1-1.2", "colons go");
        assert_eq!(file_name("../../x"), "..-..-x", "slashes go");
    }

    #[test]
    fn a_ledger_reads_back_what_it_was_written_and_skips_a_torn_line() {
        let source = Source {
            key: "slack:C1:2.0",
            thread: "slack:C1:1.0",
            link: "https://example.slack.com/archives/C1/p2",
            author: "U0OTHER001",
            text: "pineapple override",
            said_at: "2.0",
        };
        let text = format!(
            "{}\n{{\"at\": 9, \"thr\n",
            sent(&source, Reply::WhatStopped, 7, true, &Value::Null)
        );
        assert_eq!(
            ledger(&text),
            [Sent {
                at: 7,
                thread: "slack:C1:1.0".to_owned(),
                reply: Reply::WhatStopped,
                shadow: true
            }],
            "the whole line is read and the torn one skipped"
        );
    }

    #[test]
    fn lines_added_by_many_at_once_are_each_kept_whole() {
        let log = std::env::temp_dir()
            .join(format!("pineapple-record-whole-{}", std::process::id()))
            .join("decisions.jsonl");
        let _ = fs::remove_dir_all(log.parent().expect("its folder"));
        // Every fiftieth line is long, as a saying's whole text makes one:
        // past a page and past any buffer a writer might be given.
        let line = |writer: u64, at: u64| {
            let words = if at.is_multiple_of(50) {
                "a b c ".repeat(12_000)
            } else {
                "a b c".to_owned()
            };
            json!({"writer": writer, "at": at, "reaches": ["a", "b", "c"], "words": words,
                "shadow": false, "resumed": null, "where": {"link": "x", "thread": "y"}})
        };
        let writers: Vec<_> = (0..8)
            .map(|writer| {
                let log = log.clone();
                std::thread::spawn(move || {
                    for at in 0..200 {
                        append(&log, &line(writer, at)).expect("a line is added");
                    }
                })
            })
            .collect();
        for writer in writers {
            writer.join().expect("a writer ends");
        }
        let kept = fs::read_to_string(&log).expect("the log is read");
        // An empty line stands where one writer saw another's line part
        // written, and every reader passes it.
        let mut read: Vec<String> = kept
            .lines()
            .filter(|kept| !kept.is_empty())
            .map(str::to_owned)
            .collect();
        let mut added: Vec<String> = (0..8)
            .flat_map(|writer| (0..200).map(move |at| line(writer, at).to_string()))
            .collect();
        read.sort();
        added.sort();
        let mixed = kept
            .lines()
            .find(|kept| !kept.is_empty() && serde_json::from_str::<Value>(kept).is_err());
        assert!(
            read == added,
            "each line added stands whole on a line of its own, none mixed into another: {}",
            mixed.map_or_else(
                || format!(
                    "each is JSON, yet {} were read of the {} added",
                    read.len(),
                    added.len()
                ),
                |mixed| mixed.chars().take(300).collect()
            )
        );
        let _ = fs::remove_dir_all(log.parent().expect("its folder"));
    }

    #[test]
    fn a_line_added_past_a_torn_end_stands_on_a_line_of_its_own() {
        let folder =
            std::env::temp_dir().join(format!("pineapple-record-torn-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let line = json!({"at": 7, "sent": true});
        for (name, was, now) in [
            (
                "torn",
                "{\"at\":1796712863862",
                "{\"at\":1796712863862\n{LINE}\n",
            ),
            ("whole", "{\"at\":3}\n", "{\"at\":3}\n{LINE}\n"),
            ("empty", "", "{LINE}\n"),
        ] {
            let log = folder.join(name);
            fs::create_dir_all(&folder).expect("the folder is made");
            fs::write(&log, was).expect("the log as it was");
            append(&log, &line).expect("a line is added");
            assert_eq!(
                fs::read_to_string(&log).expect("the log is read"),
                now.replace("{LINE}", &line.to_string()),
                "{name}: the line added reads whole, and only a torn end gets a line's end"
            );
        }
        append(&folder.join("none"), &line).expect("a line is added to no log");
        assert_eq!(
            fs::read_to_string(folder.join("none")).expect("the log is read"),
            format!("{line}\n"),
            "a log that wasn't there holds the line alone"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// A log of the length it says, whose end can't be read; with no
    /// length, one whose length can't be told either.
    struct Unread(Option<u64>);

    impl Read for Unread {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("its end can't be read"))
        }
    }

    impl Seek for Unread {
        fn seek(&mut self, _: SeekFrom) -> std::io::Result<u64> {
            self.0
                .ok_or_else(|| std::io::Error::other("its length can't be told"))
        }
    }

    #[test]
    fn a_log_whose_end_cant_be_read_is_taken_as_torn_and_an_empty_one_as_whole() {
        for (name, mut log, torn_end) in [
            ("empty", Unread(Some(0)), false),
            ("unread", Unread(Some(9)), true),
            ("unsized", Unread(None), true),
        ] {
            assert_eq!(
                torn(&mut log),
                torn_end,
                "{name}: only a log known to hold nothing is known to end whole unread"
            );
        }
        for (name, held, torn_end) in [
            ("nothing", "", false),
            ("a line", "{\"at\":3}\n", false),
            ("a torn line", "{\"at\":3", true),
        ] {
            assert_eq!(
                torn(&mut std::io::Cursor::new(held.as_bytes())),
                torn_end,
                "{name}: a log that reads is torn where its last byte ends no line"
            );
        }
    }

    #[test]
    fn a_log_torn_inside_a_character_still_gives_its_other_lines() {
        let folder =
            std::env::temp_dir().join(format!("pineapple-record-lossy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the folder is made");
        let log = folder.join("replies.jsonl");
        // The second line stops after the first byte of a two-byte
        // character, as a write cut short would leave it.
        let mut kept = b"{\"at\":1}\n{\"words\":\"caf".to_vec();
        kept.push(0xc3);
        fs::write(&log, &kept).expect("the torn log");
        append(&log, &json!({"at": 7})).expect("a line is added");
        assert!(
            fs::read_to_string(&log).is_err(),
            "the log isn't text, so reading it as text gives none of it"
        );
        assert_eq!(
            read(&log),
            [json!({"at": 1}), json!({"at": 7})],
            "the lines before and after the torn one are read, and it alone is passed"
        );
        assert_eq!(
            text(&log).expect("the log is read").lines().count(),
            3,
            "the torn line still stands as a line of its own"
        );
        assert_eq!(
            text(&folder.join("none")).expect("no log reads as empty"),
            "",
            "a log that isn't there holds nothing"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_whole_line_holding_a_byte_that_isnt_text_reads_with_a_mark_in_its_place() {
        let folder =
            std::env::temp_dir().join(format!("pineapple-record-marked-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the folder is made");
        let log = folder.join("decisions.jsonl");
        let mut kept = b"{\"words\":\"caf".to_vec();
        kept.push(0xc3);
        kept.extend_from_slice(b"\"}\n{\"at\":2}\n");
        fs::write(&log, &kept).expect("the spoiled log");
        assert_eq!(
            read(&log),
            [json!({"words": "caf\u{fffd}"}), json!({"at": 2})],
            "a line whole but for one byte reads, that byte as the mark, and so does \
             each line after it"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// An output that refuses each write, as a terminal since closed.
    struct Shut;

    impl Write for Shut {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_log_that_cant_be_read_holds_nothing_and_is_said_once_until_it_reads() {
        let folder =
            std::env::temp_dir().join(format!("pineapple-record-unread-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        // A folder where the log goes can't be read as one.
        let log = folder.join("phoned.jsonl");
        fs::create_dir_all(&log).expect("a folder where the log goes");
        let failed = text(&log);
        let why = failed
            .as_ref()
            .expect_err("a folder isn't read")
            .to_string();
        let said = |log: &Path, why: &str| {
            let taken = "so it is taken as holding nothing until it reads";
            Some((
                3,
                format!("couldn't read {}, {taken}: {why}", log.display()),
            ))
        };
        assert_eq!(
            (unread(&log, &failed), unread(&log, &failed)),
            (said(&log, &why), None),
            "it is said with the log's path and why, and only once while it lasts"
        );
        let other = folder.join("replies.jsonl");
        let gone = Err(std::io::Error::other("its disk is gone"));
        assert_eq!(
            (
                unread(&other, &failed),
                unread(&log, &gone),
                unread(&log, &gone),
                unread(&other, &failed)
            ),
            (
                said(&other, &why),
                said(&log, "its disk is gone"),
                None,
                None
            ),
            "another log that can't be read is said for itself, and one that fails \
             another way is said again, once"
        );
        let mut journal = Counted(0, Vec::new());
        assert_eq!(
            (held_to(&log, true, &mut journal), read(&log)),
            (String::new(), Vec::new()),
            "and it is taken as holding nothing"
        );
        fs::remove_dir(&log).expect("the folder goes");
        let again = format!(
            "{} reads again, so it is taken as what it holds",
            log.display()
        );
        assert_eq!(
            (
                held_to(&log, true, &mut journal),
                unread(&log, &Ok(String::new())),
                unread(&other, &failed),
                unread(&log, &failed),
                unread(&log, &Ok(String::new())),
                unread(&log, &Ok(String::new()))
            ),
            (
                String::new(),
                None,
                None,
                said(&log, &why),
                Some((5, again.clone())),
                None
            ),
            "a log that isn't there holds nothing and reads, which its reader has \
             said by then; the other still can't be read and stays said; one that \
             fails after it read is said again, and said to read again once"
        );
        assert_eq!(
            (marked(true, 3, "couldn't"), marked(false, 3, "couldn't")),
            ("<3>couldn't".to_owned(), "couldn't".to_owned()),
            "the journal's mark opens a line only where the error output is the journal's"
        );
        let taken = "so it is taken as holding nothing until it reads";
        assert_eq!(
            (journal.0, String::from_utf8_lossy(&journal.1).into_owned()),
            (
                2,
                format!(
                    "<3>couldn't read {}, {taken}: {why}\n<5>{again}\n",
                    log.display()
                )
            ),
            "a reader's error output is given each line once, in one write, under its level"
        );
        assert_eq!(
            (
                held_to(&other, false, &mut Shut),
                unread(&other, &Ok(String::new()))
            ),
            (String::new(), None),
            "a line a shut output refuses is let go, and counts as said"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// A writer that counts the writes it is asked for and takes each whole.
    struct Counted(usize, Vec<u8>);

    impl Write for Counted {
        fn write(&mut self, piece: &[u8]) -> std::io::Result<usize> {
            self.0 += 1;
            self.1.extend_from_slice(piece);
            Ok(piece.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_line_goes_to_its_log_in_one_write_whatever_its_end() {
        let line = json!({"at": 7, "words": "a b c ".repeat(12_000), "reaches": ["a", "b"]});
        for torn in [false, true] {
            let mut log = Counted(0, Vec::new());
            put(&mut log, &line, torn).expect("the line is written");
            assert_eq!(
                log.0, 1,
                "torn {torn}: the line and its ends go in one write"
            );
            let fresh = if torn { "\n" } else { "" };
            assert_eq!(
                String::from_utf8(log.1).expect("what was written is text"),
                format!("{fresh}{line}\n"),
                "torn {torn}: what is written is the line, its end, and a fresh start where torn"
            );
        }
    }
}
