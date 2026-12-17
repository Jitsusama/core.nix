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
/// there is none, or what is there doesn't read as one: what is no
/// JSON, as a record torn or bytes cut short inside a character, or
/// JSON that is no object.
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

/// What follows a stop's key in the key each unconfirmed copy of it is
/// kept under, before what tells that copy's words from another's.
pub const UNCONFIRMED: &str = ":unconfirmed:";

/// The unconfirmed copies kept in `folder` of the stop whose key is
/// `key`, each with the name it's kept under, in the order of their
/// names, whatever words each held: a gateway's wording changes a text,
/// so the copy kept while answers couldn't be read may hold other words
/// than the stop read whole. Only those saying `by` said them, as an
/// unconfirmed record names its writer: a copy naming another is a typed
/// one's, and none of this stop's. None where there is no folder; what
/// reads as no record, as one torn, is left out, as it stands for no
/// stop.
///
/// # Errors
///
/// Why the folder couldn't be listed or a copy there couldn't be read:
/// that one may stand, so nothing is said of the stop by the rest.
pub fn copies(folder: &Path, key: &str, by: &str) -> std::io::Result<Vec<(String, Value)>> {
    let opening = file_name(&format!("{key}{UNCONFIRMED}"));
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    for entry in entries {
        let file = entry?.path();
        let name = file.file_stem().and_then(|name| name.to_str());
        if file.extension().is_some_and(|kind| kind == "json")
            && let Some(name) = name.filter(|name| name.starts_with(&opening))
            && let Some(record) = in_place(folder, name)?
            && record["said_by"] == by
        {
            found.push((name.to_owned(), record));
        }
    }
    found.sort_by(|(one, _), (other, _)| one.cmp(other));
    Ok(found)
}

/// The resume a stop's unconfirmed `copies` say of it: the last one's,
/// where each has been resumed. None where there are none, or where one
/// still stands, as the stop then does.
#[must_use]
pub fn resumed_in(copies: &[(String, Value)]) -> Option<&Value> {
    let ended = |copy: &Value| !copy.get("resumed").is_none_or(Value::is_null);
    let (_, last) = copies.last()?;
    copies
        .iter()
        .all(|(_, copy)| ended(copy))
        .then(|| &last["resumed"])
}

/// Whether `copy`, an unconfirmed copy of `stop`, stays once `stop` is
/// kept whole, where every other goes: one standing that holds more than
/// `stop` does. That is one Joel widened beside a `stop` that stands,
/// which reaches only what it named, and one kept live where `stop` is
/// kept in shadow, which holds nothing. A stop standing is never taken
/// away for less; Joel's resume ends both.
#[must_use]
pub fn stays(copy: &Value, stop: &Value) -> bool {
    let ended = |record: &Value| !record.get("resumed").is_none_or(Value::is_null);
    let shadow = |record: &Value| record["shadow"] == true;
    let widened = !ended(stop) && !copy["widened"].is_null();
    !ended(copy) && (widened || (shadow(stop) && !shadow(copy)))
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
mod tests;
