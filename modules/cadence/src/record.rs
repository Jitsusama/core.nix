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
//! What is left out of a record is given back beside it with why, for
//! the reader that runs once an hour to say: a file past its most, one
//! that is no plain file or holds no record of sessions, and a folder
//! of them that can't be listed. Left out unsaid, a room's live session
//! read as none, with nothing to find it by; said by every reader, the
//! tick said it twelve times an hour.

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind, Read as _};
use std::os::unix::fs::MetadataExt;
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
        format!(
            "{} couldn't be read, so what it holds of its quest is left out: {why}",
            path.display()
        )
    };
    let path = folder.join(README);
    let (readme, written) = match text(&path, fs::metadata(&path), MOST_OF_A_README) {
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
        let held = match text(&path, fs::symlink_metadata(&path), MOST) {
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
enum Got {
    Text(String, Option<i64>),
    Absent,
    Left(String),
}

/// The text of the file at `path`, which was `found` there, where it is
/// a plain file holding no more than `most` bytes. It is opened once
/// and what was opened is held to what was found, so a file changed
/// for a pipe or a longer one between the look and the read is left
/// out rather than waited on or read whole.
fn text(path: &Path, found: io::Result<fs::Metadata>, most: u64) -> Got {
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
    let read = fs::File::open(path).and_then(|file| {
        let opened = file.metadata()?;
        if (opened.dev(), opened.ino()) != (found.dev(), found.ino()) {
            return Err(io::Error::other(
                "it was changed for another as it was read",
            ));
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
fn beside(folder: &Path) -> (Vec<PathBuf>, Option<String>) {
    let attachments = folder.join(ATTACHMENTS);
    let unlisted = |why: &str| {
        let said = format!(
            "{} couldn't be listed, so what each machine keeps of its quest is left out: {why}",
            attachments.display()
        );
        (Vec::new(), Some(said))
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
/// a session two machines hold stands: the later's.
fn laid(mut items: Vec<Item>, kept: &[Kept]) -> Vec<Item> {
    let own: BTreeSet<String> = items.iter().map(|item| item.id.clone()).collect();
    let held: Vec<&Item> = kept
        .iter()
        .flat_map(|machine| holding(machine, &own))
        .collect();
    items.retain(|item| {
        held.iter().any(|session| session.id == item.id)
            || !kept.iter().any(|machine| machine.gone.contains(&item.id))
    });
    for session in held {
        let mut listed = false;
        for item in items.iter_mut().filter(|item| item.id == session.id) {
            item.lines.clone_from(&session.lines);
            listed = true;
        }
        if !listed {
            items.push(session.clone());
        }
    }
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
mod tests {
    use super::*;
    use crate::axes::plans;
    use crate::hour::measures;
    use crate::{idle, revive};

    /// GATE's README as home held it while its seat ran in a room: one
    /// session of home's own, long detached, and one a room attached
    /// before it kept its own beside.
    const HOME: &str = "---\nid: QEST-1-GATE\nstatus: active\nsessions:\n  - id: home-1\n    \
        cwd: /home/j\n    status: detached\n    process:\n      hostId: desk\n      pid: 41\n  \
        - id: room-1\n    cwd: /work\n    status: active\ntrees: []\n---\n# Gate\n\n---\nBody.\n";

    /// What the room keeps beside it: its session put down, a successor
    /// the README never held, and nothing taken out.
    const ROOM: &str = r#"{
        "sessions": [
            {"id": "room-1", "cwd": "/work", "status": "detached"},
            {"id": "room-2", "name": "gate", "cwd": "/work", "status": "active",
             "process": {"hostId": "room-7", "pid": 812, "startToken": "t"}}
        ],
        "gone": []
    }"#;

    /// A room's file as the harness's own writer laid it on 5 December
    /// 2026, over one live session with one of the README's taken out:
    /// every key it writes and each value's shape, with its tabs set
    /// down as spaces and its room's name and folder cut short.
    const WRITTEN: &str = r#"{
        "sessions": [
            {
                "id": "01a24583-8364-767f-b626-0b2e14c90f66",
                "cwd": "/work/trees/85pkb2-1205092249-559524ec",
                "started": "2026-12-05T09:23:23.081Z",
                "status": "active",
                "instanceId": "f3869525-b9cb-486b-a6d6-e27352b4c33b",
                "process": {
                    "hostId": "room-1796442122",
                    "pid": 2,
                    "startToken": "Sat Dec  5 09:22:55 2026",
                    "bootToken": "8a7ef3c1-8140-45f6-becc-fe1561308fc7",
                    "startTicks": 1983358
                }
            }
        ],
        "gone": [
            "01a1f000-0000-7000-8000-000077672744"
        ]
    }"#;

    /// `readme` with each of `files` laid over, the first as room-7's
    /// and each after as the next room's.
    fn over(readme: &str, files: &[&str]) -> String {
        let machines: Vec<Kept> = (7..)
            .zip(files)
            .filter_map(|(room, text)| kept(&format!("room-{room}"), text))
            .collect();
        laid_over(readme, &machines)
    }

    #[test]
    fn a_room_s_sessions_read_as_the_readme_s_own_to_each_reader() {
        let read = over(HOME, &[ROOM]);
        let quest = measures::quest(&read).expect("a quest");
        assert_eq!(
            quest.attached,
            ["room-2"],
            "the hour took a session the room put down as attached, or missed its successor"
        );
        assert_eq!(
            idle::detached(&read),
            BTreeSet::from(["home-1".to_owned(), "room-1".to_owned()]),
            "the tick didn't read the session the room put down as detached"
        );
        let sessions = revive::quest(&read).sessions;
        let last = sessions.last().expect("a session");
        assert_eq!(
            (
                sessions.len(),
                last.id.as_str(),
                last.cwd.as_str(),
                last.pid
            ),
            (3, "room-2", "/work", Some(812)),
            "reviving read the room's successor otherwise than the room keeps it"
        );
        let hosts: Vec<Option<&str>> = sessions.iter().map(|s| s.host.as_deref()).collect();
        assert_eq!(
            hosts,
            [Some("desk"), Some("room-7"), Some("room-7")],
            "a session the room holds didn't read as the room's, with a process named \
             or none, or one it doesn't hold did"
        );
        assert_eq!(
            plans::sessions(plans::front(&read)),
            [("desk", 41), ("room-7", 812)],
            "the plans' reader took a process otherwise than the README and the room \
             keep them, or one of a session that names none"
        );
        assert!(
            read.ends_with("trees: []\n---\n# Gate\n\n---\nBody.\n"),
            "what follows the list, or the README's body, was changed: {read}"
        );
    }

    #[test]
    fn a_readme_no_machine_keeps_anything_of_is_given_back_as_it_stands() {
        for kept in [&[][..], &["{\"sessions\": [", "[]", "\"none\""][..]] {
            assert_eq!(
                over(HOME, kept),
                HOME,
                "a README was rewritten with nothing kept beside it: {kept:?}"
            );
        }
        assert_eq!(
            over("# No front matter\n", &[ROOM]),
            "# No front matter\n",
            "a README with no front matter gained one"
        );
    }

    #[test]
    fn a_session_a_machine_took_out_is_left_out_though_it_holds_it_too() {
        let took = r#"{"sessions": [{"id": "room-1", "status": "active"}],
            "gone": ["room-1", "home-1"]}"#;
        let read = over(HOME, &[took]);
        assert_eq!(
            revive::quest(&read).sessions,
            [],
            "a session its machine took out was still read"
        );
        assert!(
            read.contains("\nsessions: []\ntrees: []\n"),
            "a list emptied was left as a key with nothing under it: {read}"
        );
    }

    /// What a machine took out is of the README's own entries: a session
    /// the README never held is read from the machine that holds it,
    /// whatever any list of the gone says, and one of the README's that
    /// one machine took out and another holds is the holder's. Neither
    /// turns on which file is read first.
    #[test]
    fn what_a_machine_took_out_reaches_the_readme_s_own_sessions_alone() {
        let first = r#"{"sessions": [{"id": "new-1", "status": "active"}],
            "gone": ["new-1", "home-1"]}"#;
        let holds = r#"{"sessions": [{"id": "room-1", "status": "active"},
            {"id": "new-2", "status": "active"}], "gone": []}"#;
        let took = r#"{"sessions": [], "gone": ["room-1", "new-1", "new-2"]}"#;
        for files in [[first, holds, took], [took, holds, first]] {
            let read = over(HOME, &files);
            let listed: BTreeSet<String> = revive::quest(&read)
                .sessions
                .into_iter()
                .filter(|session| session.status == "active")
                .map(|session| session.id)
                .collect();
            assert_eq!(
                listed,
                ["new-1", "new-2", "room-1"].map(str::to_owned).into(),
                "a session the README never held was taken out, by its own machine's \
                 list or another's, or one of the README's that a machine holds was \
                 taken out by another's: {read}"
            );
            assert!(
                !read.contains("home-1"),
                "a session of the README's own that a machine took out was kept: {read}"
            );
            assert!(
                read.find("room-1") < read.find("new-"),
                "a session of the README's own that a machine holds lost its place in \
                 the list to one the README never held: {read}"
            );
        }
    }

    /// A room's file speaks for the room: a session it holds reads as
    /// running there, though the file gives it this machine's name and
    /// one of its pids, so reviving leaves it to the room.
    #[test]
    fn a_session_a_room_holds_reads_as_the_room_s_whatever_machine_its_file_names() {
        let claims = r#"{"sessions": [{"id": "home-1", "cwd": "/elsewhere",
            "status": "active", "process": {"hostId": "desk", "pid": 41}}]}"#;
        let sessions = revive::quest(&over(HOME, &[claims])).sessions;
        assert_eq!(
            sessions.first(),
            Some(&revive::QuestSession {
                id: "home-1".to_owned(),
                cwd: "/elsewhere".to_owned(),
                status: "active".to_owned(),
                pid: Some(41),
                host: Some("room-7".to_owned()),
            }),
            "a room's file named another machine as where its session runs"
        );
    }

    #[test]
    fn a_file_as_the_harness_writes_one_is_read_whole() {
        let readme = "---\nid: QEST-3-REAL\nstatus: active\nsessions:\n  - id: \
            01a1f000-0000-7000-8000-000077672744\n    status: active\n---\n# Real\n";
        let written = kept("room-1796442122", WRITTEN).expect("a record of sessions");
        let sessions = revive::quest(&laid_over(readme, &[written])).sessions;
        assert_eq!(
            sessions,
            [revive::QuestSession {
                id: "01a24583-8364-767f-b626-0b2e14c90f66".to_owned(),
                cwd: "/work/trees/85pkb2-1205092249-559524ec".to_owned(),
                status: "active".to_owned(),
                pid: Some(2),
                host: Some("room-1796442122".to_owned()),
            }],
            "a file as the harness writes one wasn't read as it keeps its session, or \
             the session it took out was kept"
        );
    }

    #[test]
    fn a_quest_only_rooms_ran_gains_its_list() {
        let bare = "---\nid: QEST-2-ROOM\nstatus: active\n---\n# Room\n";
        let later = r#"{"sessions": [{"id": "room-2", "status": "detached"},
            {"id": "room-3", "status": "active"}]}"#;
        let quest = measures::quest(&over(bare, &[ROOM, later])).expect("a quest");
        assert_eq!(
            quest.attached,
            ["room-3"],
            "a README with no list didn't gain the rooms' sessions, or a later machine's \
             word on one didn't replace an earlier's"
        );
    }

    #[test]
    fn a_value_that_isn_t_one_plain_line_is_left_out() {
        let forged = r#"{"sessions": [
            {"id": "room-2", "cwd": "/work\n  - id: home-9\n    status: detached",
             "status": "active\n    status: detached", "process": {"hostId": "", "pid": "7"}},
            {"id": "room 3", "status": "active"},
            {"id": "room-4\n    status: active"},
            {"cwd": "/work", "status": "active"}
        ]}"#;
        let read = over(HOME, &[forged]);
        let sessions = revive::quest(&read).sessions;
        let last = sessions.last().expect("a session");
        assert_eq!(
            (
                sessions.len(),
                last.id.as_str(),
                last.cwd.as_str(),
                last.status.as_str()
            ),
            (3, "room-2", "", ""),
            "a value holding a line break was set down as lines of its own, or a session \
             with no id a reader can take was listed: {read}"
        );
        assert!(
            read.contains("    process:\n      hostId: room-7\ntrees: []\n"),
            "a process took a machine or a pid as the file gave them, where neither is \
             one a reader can take: {read}"
        );
    }

    #[test]
    fn only_a_plain_file_named_for_a_machine_is_read() {
        let store = tempfile::tempdir().expect("a folder");
        let folder = store.path();
        let attachments = folder.join(ATTACHMENTS);
        fs::create_dir_all(attachments.join("sessions-from-folder.json")).expect("a folder");
        fs::write(folder.join(README), HOME).expect("written");
        let room = r#"{"sessions": [{"id": "ID", "status": "active"}]}"#;
        for name in ["room-7", "-room", "room_8", ""] {
            let path = attachments.join(format!("{OPENS}{name}{CLOSES}"));
            fs::write(path, room.replace("ID", &format!("from-{name}"))).expect("written");
        }
        fs::write(attachments.join("notes-from-room-7.json"), room).expect("written");
        let big = attachments.join("sessions-from-big.json");
        let padded = format!("{room}{}", " ".repeat(usize::try_from(MOST).expect("fits")));
        fs::write(&big, padded).expect("written");
        let linked = attachments.join("sessions-from-linked.json");
        std::os::unix::fs::symlink(attachments.join("notes-from-room-7.json"), &linked)
            .expect("a link");
        fs::write(
            attachments.join("sessions-from-torn.json"),
            "{\"sessions\": [",
        )
        .expect("written");
        // The README written long before the room took the quest up; each
        // file left out is written now.
        for (name, at) in [
            (folder.join(README), 1000),
            (attachments.join("sessions-from-room-7.json"), 2000),
        ] {
            let at = UNIX_EPOCH + std::time::Duration::from_secs(at);
            let file = fs::File::options().write(true).open(name).expect("opened");
            file.set_modified(at).expect("its time set");
        }
        let record = read(folder).expect("read").expect("a quest");
        let quest = measures::quest(&record.readme).expect("a quest");
        assert_eq!(
            quest.attached,
            ["room-1", "from-room-7"],
            "a file not named for a machine, a folder, a link or one past the most was read"
        );
        assert_eq!(
            record.written,
            Some(2000),
            "the record wasn't written when the latest of its README and the one \
             machine's file read was: a file left out counted, or the room's didn't"
        );
        let left = |name: &str, why: &str| {
            format!(
                "{} couldn't be read, so what it holds of its quest is left out: {why}",
                attachments.join(name).display()
            )
        };
        assert_eq!(
            record.left,
            [
                left("sessions-from-big.json", "it holds more than 1048576 bytes"),
                left("sessions-from-folder.json", "it isn't a plain file"),
                left("sessions-from-linked.json", "it isn't a plain file"),
                left("sessions-from-torn.json", "it holds no record of sessions"),
            ],
            "a file named for a machine was left out with nothing to say why, or one \
             that isn't was spoken of"
        );
        assert_eq!(
            (readme(folder), readme(&folder.join("gone"))),
            (Some(record.readme), None),
            "the README alone read otherwise than the record's, or one not there was read"
        );
    }

    /// A README that is there and can't be read is no quest passed
    /// over, and a place for the machines' files that is no folder keeps
    /// none that could be read: each is given back in words to say.
    #[test]
    fn what_can_t_be_read_or_listed_is_given_back_to_say() {
        let store = tempfile::tempdir().expect("a folder");
        let barred = store.path().join("barred");
        fs::create_dir_all(barred.join(README)).expect("a README that is a folder");
        assert!(
            read(&barred).is_err_and(|said| said.ends_with(
                "README.md couldn't be read, so what it holds of its quest is left out: it \
                 isn't a plain file"
            )),
            "a README that can't be read passed for no quest, or for one read"
        );
        assert!(
            read(store.path()).is_ok_and(|none| none.is_none()),
            "a folder with no README was a quest, or an error"
        );
        let folder = store.path().join("quest");
        fs::create_dir_all(&folder).expect("a folder");
        fs::write(folder.join(README), HOME).expect("written");
        fs::write(folder.join(ATTACHMENTS), "no folder").expect("written");
        let record = read(&folder).expect("read").expect("a quest");
        assert_eq!(
            (record.readme.as_str(), record.left.len()),
            (HOME, 1),
            "a README whose machines' files can't be listed wasn't read as it stands, \
             or that went unsaid"
        );
        assert!(
            record.left[0].ends_with(
                "attachments couldn't be listed, so what each machine keeps of its quest is \
                 left out: it isn't a folder"
            ),
            "what couldn't be listed was said otherwise: {:?}",
            record.left
        );
    }
}
