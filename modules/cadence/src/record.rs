//! A quest's record as its folder holds it: its README, with the
//! sessions each machine keeps beside it laid over.
//!
//! A room writes no session into a README it shares with the machine a
//! person sits at, since a file both wrote is never merged and the two
//! copies stood apart from the room's first write. It keeps its own in
//! `attachments/sessions-from-<machine>.json`: each session the README
//! doesn't hold as the room has it, and the id of each the README holds
//! that the room took out. A room's file speaks for the room alone: what
//! it took out is of the README's own entries, never of another room's,
//! and each session it holds reads as running on the room the file is
//! named for. Every reader here took a quest's sessions
//! from its README alone, so a quest whose only sessions sat in rooms
//! read as one no session was attached to: named as taken up by no cell
//! while a live one worked it, and a session that had put it down there
//! woken to it again.
//!
//! The README's text is given back with its `sessions:` list written as
//! the harness writes one, so each reader's own parse of that list
//! (revive.rs, idle.rs, hour/measures/cells.rs and axes/plans.rs) takes
//! a room's session as it takes any other, and none reads two places.
//! The text is only ever read here, line by line, and never written.
//!
//! A file named for the machine that reads is laid over like any
//! other, its sessions read as running here: a room that reads its own
//! store keeps its sessions so. On a machine a person sits at, whose
//! harness writes no such file, one there is another writer's; it is
//! taken all the same, since whoever can write it can write the README
//! it lies beside, which names a machine for each session outright.
//!
//! What is left out of a record is given back beside it with why, for
//! the reader that runs once an hour to say, each as one line whatever
//! its folder is named: a file past its most, one that is no plain file
//! or holds no record of sessions, and a folder of them that can't be
//! listed. Left out unsaid, a room's live session
//! read as none, with nothing to find it by; said by every reader, the
//! tick said it twelve times an hour.

use crate::card::one_line;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, ErrorKind, Read as _};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// The file a quest's folder keeps its front matter in.
const README: &str = "README.md";

/// The folder of a quest in which each machine keeps its own files.
const ATTACHMENTS: &str = "attachments";

/// What opens the name of the file a machine keeps its sessions in, the
/// machine's name after it.
const OPENS: &str = "sessions-from-";

/// What closes that file's name, after the machine's.
const CLOSES: &str = ".json";

/// The most a machine's file may hold and be read, in bytes: a hundred
/// sessions with every field the harness writes come to a tenth of it.
const MOST: u64 = 1 << 20;

/// The most a README may hold and be read, in bytes: the longest of the
/// thousand one store kept on 5 December 2026 was a ninetieth of it.
const MOST_OF_A_README: u64 = 1 << 24;

/// The key the front matter lists a quest's sessions under.
const LIST: &str = "sessions:";

/// One session of the list: its id, and its lines as the list holds them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Item {
    id: String,
    lines: Vec<String>,
}

/// What one machine keeps of a quest's sessions: those the README
/// doesn't hold as it has them, and the ids of those it took out.
#[derive(Debug)]
struct Kept {
    sessions: Vec<Item>,
    gone: BTreeSet<String>,
}

/// A quest's record as it was read.
#[derive(Debug)]
pub struct Record {
    /// Its README as every reader here takes it: its own text, its
    /// sessions read with each machine's laid over.
    pub readme: String,
    /// When the latest of the files that say who is attached to it was
    /// written, in seconds, where its store says: its README, or a
    /// machine's file that was read. A room attaching writes only its
    /// own, so the README's writing alone read a quest a room had just
    /// taken up as one long left.
    pub written: Option<i64>,
    /// What beside the README was left out of it, each with why.
    pub left: Vec<String>,
}

/// The README of the quest in `folder` as every reader here takes it.
/// None where it has no README, which is no quest, or one that can't be
/// read; what was left out, and why, is [`read`]'s to give, to the one
/// reader that says it.
#[must_use]
pub fn readme(folder: &Path) -> Option<String> {
    read(folder).ok().flatten().map(|record| record.readme)
}

/// The record of the quest in `folder`: none where it has no README,
/// which is no quest.
///
/// # Errors
///
/// Where its README is there and can't be read, in words to say: read
/// as none, its quest passes for one that isn't.
pub fn read(folder: &Path) -> Result<Option<Record>, String> {
    let left = |path: &Path, why: &str| {
        one_line(&format!(
            "{} couldn't be read, so what it holds of its quest is left out: {why}",
            path.display()
        ))
    };
    let path = folder.join(README);
    let (readme, written) = match text(&path, || fs::metadata(&path), MOST_OF_A_README) {
        Got::Text(text, written) => (text, written),
        Got::Absent => return Ok(None),
        Got::Left(why) => return Err(left(&path, &why)),
    };
    let (beside, unlisted) = beside(folder);
    let mut record = Record {
        readme: String::new(),
        written,
        left: unlisted.into_iter().collect(),
    };
    let mut machines = Vec::new();
    for path in beside {
        let name = path.file_name().and_then(|name| name.to_str());
        let machine = machine(name.unwrap_or_default());
        let held = match text(&path, || fs::symlink_metadata(&path), MOST) {
            Got::Text(text, written) => kept(machine, &text)
                .map(|held| (held, written))
                .ok_or_else(|| "it holds no record of sessions".to_owned()),
            // Gone since it was listed, it keeps nothing.
            Got::Absent => continue,
            Got::Left(why) => Err(why),
        };
        match held {
            Ok((held, written)) => {
                machines.push(held);
                record.written = record.written.max(written);
            }
            Err(why) => record.left.push(left(&path, &why)),
        }
    }
    record.readme = laid_over(&readme, &machines);
    Ok(Some(record))
}

/// What reading a file gave: its text and when it was written, in
/// seconds, where its store says; nothing where it isn't there; or why
/// it was left out.
pub(crate) enum Got {
    Text(String, Option<i64>),
    Absent,
    Left(String),
}

/// Why a file that isn't the one found at its path is left out.
const CHANGED: &str = "it was changed for another as it was read";

/// The flag a file is opened with so the open waits on nothing: a pipe
/// put at its path since the look opens at once with it, where it would
/// wait for a writer without, and reading a plain file is the same
/// either way. The kernel's `O_NONBLOCK`, by its number on each system
/// this is built for, as the crate links no libc to name it.
#[cfg(target_os = "macos")]
const UNWAITING: i32 = 0x0004;
#[cfg(not(target_os = "macos"))]
const UNWAITING: i32 = 0o4000;

/// The text of the file at `path`, found there by a `look` and read as
/// [`as_found`] reads it. A writer that replaces a file by writing
/// beside it and renaming puts another in its place between the look
/// and the read, which is no fault of the file's: it is looked at once
/// more and read as it now stands, and left out only where it changed
/// again. The open-work counts are read by it too, as any file is that
/// another session writes at a path the machine's settings name.
pub(crate) fn text(path: &Path, look: impl Fn() -> io::Result<fs::Metadata>, most: u64) -> Got {
    match as_found(path, look(), most) {
        Got::Left(why) if why == CHANGED => as_found(path, look(), most),
        got => got,
    }
}

/// The text of the file at `path`, which was `found` there, where it is
/// a plain file holding no more than `most` bytes. It is opened once
/// and what was opened is held to what was found, so a file changed
/// for another between the look and the read is left out, and one that
/// grew is never read whole. A file changed for a pipe in that instant
/// is left out the same way and not waited on: the open is given
/// [`UNWAITING`], so a writer in the quest's own folder can't hold a
/// reader here until its unit's time is up.
fn as_found(path: &Path, found: io::Result<fs::Metadata>, most: u64) -> Got {
    let absent =
        |err: &io::Error| matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
    let found = match found {
        Ok(found) => found,
        Err(err) if absent(&err) => return Got::Absent,
        Err(err) => return Got::Left(err.to_string()),
    };
    if !found.is_file() {
        return Got::Left("it isn't a plain file".to_owned());
    }
    let past = format!("it holds more than {most} bytes");
    if found.len() > most {
        return Got::Left(past);
    }
    let mut open = fs::OpenOptions::new();
    open.read(true).custom_flags(UNWAITING);
    let read = open.open(path).and_then(|file| {
        let opened = file.metadata()?;
        if (opened.dev(), opened.ino()) != (found.dev(), found.ino()) {
            return Err(io::Error::other(CHANGED));
        }
        let written = opened.modified().ok();
        let written = written.and_then(|at| at.duration_since(UNIX_EPOCH).ok());
        let written = written.and_then(|since| i64::try_from(since.as_secs()).ok());
        let mut text = String::new();
        file.take(most.saturating_add(1))
            .read_to_string(&mut text)?;
        Ok((text, written))
    });
    match read {
        Ok((text, _)) if u64::try_from(text.len()).is_ok_and(|held| held > most) => Got::Left(past),
        Ok((text, written)) => Got::Text(text, written),
        Err(err) if absent(&err) => Got::Absent,
        Err(err) => Got::Left(err.to_string()),
    }
}

/// The file each machine keeps its sessions in beside the README in
/// `folder`, in the order of their names, and what to say where they
/// can't be listed. Only a file named as one is taken, in a folder that
/// is one and no link to one; a quest with no such folder keeps none.
/// A machine's file named otherwise, or gone between this listing and
/// its read, keeps its word from the record with nothing said and the
/// record not marked short: neither can be told here from a folder that
/// never held it.
fn beside(folder: &Path) -> (Vec<PathBuf>, Option<String>) {
    let attachments = folder.join(ATTACHMENTS);
    let unlisted = |why: &str| {
        let said = format!(
            "{} couldn't be listed, so what each machine keeps of its quest is left out: {why}",
            attachments.display()
        );
        (Vec::new(), Some(one_line(&said)))
    };
    match fs::symlink_metadata(&attachments) {
        Ok(found) if found.is_dir() => {}
        Ok(_) => return unlisted("it isn't a folder"),
        Err(err) if matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            return (Vec::new(), None);
        }
        Err(err) => return unlisted(&err.to_string()),
    }
    let entries = match fs::read_dir(&attachments) {
        Ok(entries) => entries,
        Err(err) => return unlisted(&err.to_string()),
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| entry.file_name().to_str().is_some_and(named))
        .map(|entry| entry.path())
        .collect();
    files.sort();
    (files, None)
}

/// Whether `name` is a file a machine keeps its sessions in: the
/// machine's name, as the harness allows one, between `OPENS` and
/// `CLOSES`.
fn named(name: &str) -> bool {
    let machine = machine(name);
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '.';
    machine.starts_with(allowed) && machine.chars().all(|c| allowed(c) || c == '-')
}

/// The machine the file `name` is named for: what stands between
/// `OPENS` and `CLOSES`, and nothing where it is named otherwise.
fn machine(name: &str) -> &str {
    name.strip_prefix(OPENS)
        .and_then(|rest| rest.strip_suffix(CLOSES))
        .unwrap_or_default()
}

/// `readme` with what each machine keeps, `kept`, laid over its
/// sessions as `laid` lays them. A README with no front matter, or one
/// no machine keeps anything of, is given back as it stands.
fn laid_over(readme: &str, kept: &[Kept]) -> String {
    let parts = readme
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"));
    let (Some((front, rest)), false) = (parts, kept.is_empty()) else {
        return readme.to_owned();
    };
    let (before, items, after) = listed(front);
    let items = laid(items, kept);
    let mut lines: Vec<&str> = before;
    if items.is_empty() {
        lines.push("sessions: []");
    } else {
        lines.push(LIST);
        lines.extend(
            items
                .iter()
                .flat_map(|item| &item.lines)
                .map(String::as_str),
        );
    }
    lines.extend(after);
    format!("---\n{}\n---{rest}", lines.join("\n"))
}

/// A front matter's lines before its list of sessions, the list's
/// sessions, and its lines after the list. The list runs from the key at
/// the line's start through each line set in from it, as every reader
/// here takes it, and a session opens at `  - `. One with no list has
/// every line before it.
fn listed(front: &str) -> (Vec<&str>, Vec<Item>, Vec<&str>) {
    let lines: Vec<&str> = front.lines().collect();
    let Some(at) = lines.iter().position(|line| line.starts_with(LIST)) else {
        return (lines, Vec::new(), Vec::new());
    };
    let held = lines[at + 1..]
        .iter()
        .take_while(|line| line.starts_with(' '))
        .count();
    let mut items: Vec<Item> = Vec::new();
    for line in &lines[at + 1..at + 1 + held] {
        if let Some(opens) = line.strip_prefix("  - ") {
            let id = opens.strip_prefix("id:").unwrap_or_default();
            items.push(Item {
                id: id.trim().trim_matches(['"', '\'']).to_owned(),
                lines: Vec::new(),
            });
        }
        if let Some(item) = items.last_mut() {
            item.lines.push((*line).to_owned());
        }
    }
    (lines[..at].to_vec(), items, lines[at + 1 + held..].to_vec())
}

/// The README's sessions, `items`, with what each machine keeps laid
/// over, as the harness lays its own machine's: a session of the
/// README's own that a machine took out is left out, though that
/// machine holds it too; one a machine holds otherwise reads as it
/// holds it, in the README's order; and then come those the README
/// never held, whatever is said to be gone. What a machine took out is
/// of the README's own entries, so it never takes out a session another
/// machine holds: read in the order of the files' names, one room's
/// list took out another's live session, or didn't, by how the two
/// rooms were named. That order now says one thing only, whose word on
/// a session two machines hold stands: the later's. Each session is
/// found by its id, never by a walk of the list, so a file of as many
/// sessions as its most allows costs a reader no more than its length.
fn laid(mut items: Vec<Item>, kept: &[Kept]) -> Vec<Item> {
    let own: BTreeSet<String> = items.iter().map(|item| item.id.clone()).collect();
    // Each session a machine holds as the last to hold it has it, and
    // the ids of those the README never held, in the order first held.
    let mut held: BTreeMap<&str, &Item> = BTreeMap::new();
    let mut added: Vec<&str> = Vec::new();
    for session in kept.iter().flat_map(|machine| holding(machine, &own)) {
        let first = held.insert(session.id.as_str(), session).is_none();
        if first && !own.contains(&session.id) {
            added.push(session.id.as_str());
        }
    }
    let gone: BTreeSet<&str> = kept
        .iter()
        .flat_map(|machine| machine.gone.iter().map(String::as_str))
        .collect();
    items.retain(|item| held.contains_key(item.id.as_str()) || !gone.contains(item.id.as_str()));
    for item in &mut items {
        if let Some(session) = held.get(item.id.as_str()) {
            item.lines.clone_from(&session.lines);
        }
    }
    let added = added.into_iter().filter_map(|id| held.get(id).copied());
    items.extend(added.cloned());
    items
}

/// The sessions `machine` holds, less each of the README's `own` that
/// it also took out, which is out as the harness reads it.
fn holding<'a>(machine: &'a Kept, own: &'a BTreeSet<String>) -> impl Iterator<Item = &'a Item> {
    machine
        .sessions
        .iter()
        .filter(move |session| !(own.contains(&session.id) && machine.gone.contains(&session.id)))
}

/// What the file `text` of `machine` keeps; none where it is no record
/// of sessions, as one cut short or written by something else isn't. A
/// session that names no id, or whose id isn't one the harness mints, is
/// left out.
fn kept(machine: &str, text: &str) -> Option<Kept> {
    let value: Value = serde_json::from_str(text).ok()?;
    let record = value.as_object()?;
    let list = |key: &str| record.get(key).and_then(Value::as_array);
    Some(Kept {
        sessions: list("sessions")
            .into_iter()
            .flatten()
            .filter_map(|session| item(session, machine))
            .collect(),
        gone: list("gone")
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_str().map(str::to_owned))
            .collect(),
    })
}

/// A session the file of `machine` holds, as the README's list would
/// hold it, with what the readers here take of one: where it ran,
/// whether it is still attached, and its process's machine and pid. Its
/// machine is the one its file is named for, whatever the file says of
/// it: a room's file speaks for the room's sessions, so none it holds
/// reads as running on another machine, where reviving would look its
/// pid up, or start it again in the folder the room named. Each other
/// value is a room's own words, so one that isn't a single line of
/// plain text is left out: set down as it stands it would read as lines
/// of its own, and could name another session detached.
fn item(session: &Value, machine: &str) -> Option<Item> {
    let text = |value: &Value, key: &str| {
        let said = value.get(key)?.as_str()?;
        (!said.trim().is_empty() && !said.contains(char::is_control)).then(|| said.to_owned())
    };
    let id = text(session, "id").filter(|id| minted(id))?;
    let mut lines = vec![format!("  - id: {id}")];
    lines.extend(text(session, "cwd").map(|cwd| format!("    cwd: {cwd}")));
    lines.extend(text(session, "status").map(|status| format!("    status: {status}")));
    lines.push("    process:".to_owned());
    lines.push(format!("      hostId: {machine}"));
    let pid = session
        .get("process")
        .and_then(|process| process.get("pid"));
    lines.extend(
        pid.and_then(Value::as_u64)
            .map(|pid| format!("      pid: {pid}")),
    );
    Some(Item { id, lines })
}

/// Whether `id` reads as a session's: letters, digits and the marks
/// between them, with no space a reader would trim or split at.
fn minted(id: &str) -> bool {
    id.chars()
        .all(|c| c.is_ascii_alphanumeric() || ['-', '_', '.'].contains(&c))
}

#[cfg(test)]
mod tests;
