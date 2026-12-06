//! A quest's record as its folder holds it: its README, with the
//! sessions each machine keeps beside it laid over.
//!
//! A room writes no session into a README it shares with the machine a
//! person sits at, since a file both wrote is never merged and the two
//! copies stood apart from the room's first write. It keeps its own in
//! `attachments/sessions-from-<machine>.json`: each session the README
//! doesn't hold as the room has it, and the id of each the README holds
//! that the room took out. Every reader here took a quest's sessions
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

use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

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

/// The README of the quest in `folder` as every reader here takes it:
/// its own text, its sessions read with each machine's laid over. None
/// where it has no README, which is no quest, or one that can't be read.
#[must_use]
pub fn readme(folder: &Path) -> Option<String> {
    let readme = read(&folder.join(README))?;
    let kept: Vec<String> = beside(folder)
        .iter()
        .filter_map(|path| read(path))
        .collect();
    Some(laid_over(&readme, &kept))
}

/// The text of the file at `path`. None where it isn't there, which
/// holds nothing: a folder with no README is no quest, and a machine's
/// file gone since it was listed keeps nothing. One that is there and
/// can't be read is said, since a quest read without it passes for one
/// that isn't, or for one no session of that machine is attached to.
fn read(path: &Path) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(err) => {
            if !matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
                eprintln!(
                    "cadence: {} couldn't be read, so what it holds of its quest is left out: \
                     {err}",
                    path.display()
                );
            }
            None
        }
    }
}

/// The files of the record in `folder` whose writing changes who is
/// attached to it: its README, then what each machine keeps beside it.
#[must_use]
pub fn files(folder: &Path) -> Vec<PathBuf> {
    let mut files = vec![folder.join(README)];
    files.extend(beside(folder));
    files
}

/// The file each machine keeps its sessions in beside the README in
/// `folder`, in the order of their names. Only a plain file named as
/// one is taken, in a folder that is one: never a link or a pipe, which
/// a read would follow or wait on, nor one past `MOST`.
fn beside(folder: &Path) -> Vec<PathBuf> {
    let attachments = folder.join(ATTACHMENTS);
    if !fs::symlink_metadata(&attachments).is_ok_and(|found| found.is_dir()) {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(&attachments) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| entry.file_name().to_str().is_some_and(named))
        .map(|entry| entry.path())
        .filter(|path| {
            fs::symlink_metadata(path).is_ok_and(|found| found.is_file() && found.len() <= MOST)
        })
        .collect();
    files.sort();
    files
}

/// Whether `name` is a file a machine keeps its sessions in: the
/// machine's name, as the harness allows one, between `OPENS` and
/// `CLOSES`.
fn named(name: &str) -> bool {
    let machine = name
        .strip_prefix(OPENS)
        .and_then(|rest| rest.strip_suffix(CLOSES))
        .unwrap_or_default();
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '.';
    machine.starts_with(allowed) && machine.chars().all(|c| allowed(c) || c == '-')
}

/// `readme` with what each machine keeps, the text of each file in
/// `kept`, laid over its sessions in turn, as the harness's own readers
/// lay one: a session the machine took out is left out, one it holds
/// otherwise reads as it holds it, in the README's order, and then come
/// those the README never held. A README with no front matter, or one no
/// machine keeps anything of, is given back as it stands, as is one
/// whose files hold no record of sessions.
#[must_use]
pub fn laid_over(readme: &str, kept: &[String]) -> String {
    let kept: Vec<Kept> = kept
        .iter()
        .map(String::as_str)
        .filter_map(machine)
        .collect();
    let parts = readme
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"));
    let (Some((front, rest)), false) = (parts, kept.is_empty()) else {
        return readme.to_owned();
    };
    let (before, mut items, after) = listed(front);
    for machine in &kept {
        lay(&mut items, machine);
    }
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

/// Lays what one machine keeps over `items`. A session it both took out
/// and holds is out, as the harness reads it.
fn lay(items: &mut Vec<Item>, machine: &Kept) {
    let held: BTreeSet<String> = items.iter().map(|item| item.id.clone()).collect();
    items.retain(|item| !machine.gone.contains(&item.id));
    for item in &mut *items {
        if let Some(own) = machine.sessions.iter().find(|own| own.id == item.id) {
            item.lines.clone_from(&own.lines);
        }
    }
    let new = machine
        .sessions
        .iter()
        .filter(|own| !held.contains(&own.id));
    items.extend(new.cloned());
}

/// What a machine's file `text` keeps; none where it is no record of
/// sessions, as one cut short or written by something else isn't. A
/// session that names no id, or whose id isn't one the harness mints, is
/// left out.
fn machine(text: &str) -> Option<Kept> {
    let value: Value = serde_json::from_str(text).ok()?;
    let record = value.as_object()?;
    let list = |key: &str| record.get(key).and_then(Value::as_array);
    Some(Kept {
        sessions: list("sessions")
            .into_iter()
            .flatten()
            .filter_map(item)
            .collect(),
        gone: list("gone")
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_str().map(str::to_owned))
            .collect(),
    })
}

/// A session a machine's file holds, as the README's list would hold
/// it, with what the readers here take of one: where it ran, whether it
/// is still attached, and its process's machine and pid. Each value is a
/// room's own words, so one that isn't a single line of plain text is
/// left out: set down as it stands it would read as lines of its own,
/// and could name another session detached.
fn item(session: &Value) -> Option<Item> {
    let text = |value: &Value, key: &str| {
        let said = value.get(key)?.as_str()?;
        (!said.trim().is_empty() && !said.contains(char::is_control)).then(|| said.to_owned())
    };
    let id = text(session, "id").filter(|id| minted(id))?;
    let mut lines = vec![format!("  - id: {id}")];
    lines.extend(text(session, "cwd").map(|cwd| format!("    cwd: {cwd}")));
    lines.extend(text(session, "status").map(|status| format!("    status: {status}")));
    if let Some(process) = session.get("process") {
        let host = text(process, "hostId").map(|host| format!("      hostId: {host}"));
        let pid = process.get("pid").and_then(Value::as_u64);
        let pid = pid.map(|pid| format!("      pid: {pid}"));
        if host.is_some() || pid.is_some() {
            lines.push("    process:".to_owned());
            lines.extend(host.into_iter().chain(pid));
        }
    }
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

    fn over(readme: &str, kept: &[&str]) -> String {
        let kept: Vec<String> = kept.iter().map(|text| (*text).to_owned()).collect();
        laid_over(readme, &kept)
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
            !read.contains("process:\ntrees"),
            "a process with nothing a reader takes still opened: {read}"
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
        let quest = measures::quest(&readme(folder).expect("read")).expect("a quest");
        assert_eq!(
            quest.attached,
            ["room-1", "from-room-7"],
            "a file not named for a machine, a folder, a link or one past the most was read"
        );
        assert_eq!(
            files(folder),
            [
                folder.join(README),
                attachments.join("sessions-from-room-7.json")
            ],
            "the record's files were other than its README and the one machine's"
        );
        assert_eq!(
            readme(&folder.join("gone")),
            None,
            "a README not there was read"
        );
    }
}
