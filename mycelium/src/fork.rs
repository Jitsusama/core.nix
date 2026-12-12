//! A session forked: a new session begun from a copy of another's log,
//! cut at the other's last finished turn, so the two go on apart from
//! the same past. The node copies the log into pi's own sessions folder,
//! as a file only it makes ([`Copied`]), and starts pi forking that copy
//! (`pi --fork <copy> --session-id <new id>`), so pi writes the new
//! session's file and header itself, in the format it owns. The copy goes
//! once the fork is present, or as soon as the fork fails.
//!
//! A turn is finished at an assistant message whose `stopReason` isn't
//! `toolUse`: one that stopped, ran out of room, was aborted or met an
//! error, since each ended its turn (F0BKO3, 28 November). Everything
//! the log holds before the turn after it began is kept as it is, and a
//! session that is idle is copied whole, what was put in its
//! conversation since its last turn included.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, SystemTime};

use serde::Deserialize;

/// How old a copy left beside pi's logs is before the next fork in its
/// folder takes it for one a node stopped mid-fork left, and removes it:
/// far longer than any fork waits for its session to be present.
const LEFT_AFTER: Duration = Duration::from_secs(60 * 60);

/// The steps of a fork, in the order they finish, as its timings line
/// names them.
pub const STEPS: [&str; 3] = ["copied", "spawned", "present"];

/// The folder within `sessions` pi keeps the sessions begun in `cwd`
/// in: `--<cwd>--`, its leading separator dropped and each `/`, `\` and
/// `:` within it made a `-`, as pi names it.
#[must_use]
pub fn folder_of(sessions: &Path, cwd: &Path) -> PathBuf {
    let cwd = cwd.to_string_lossy();
    let named: String = cwd
        .trim_start_matches(['/', '\\'])
        .chars()
        .map(|char| {
            if matches!(char, '/' | '\\' | ':') {
                '-'
            } else {
                char
            }
        })
        .collect();
    sessions.join(format!("--{named}--"))
}

/// The log of the session `id` within `sessions`, a file named
/// `<time>_<id>.jsonl`: looked for first in the folder of `cwd`, where
/// the session began, and then in every folder, since a session may have
/// moved folders since. None where there is none. A hidden file is never
/// a session's log, as a fork's own copy isn't.
///
/// # Errors
///
/// When `sessions` can't be read, or several logs go by `id` where it is
/// looked for, since which is the session's own can't be told.
pub fn log_of(sessions: &Path, cwd: Option<&Path>, id: &str) -> Result<Option<PathBuf>, String> {
    let ending = format!("_{id}.jsonl");
    let within = |folder: &Path| -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(folder) else {
            return Vec::new();
        };
        entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with(&ending) && !name.starts_with('.'))
            })
            .filter(|path| path.is_file())
            .collect()
    };
    let one = |found: Vec<PathBuf>| match found.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one.clone())),
        several => Err(format!(
            "several logs go by {}: {}",
            id.escape_debug(),
            several
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    };
    let began = cwd.map(|cwd| one(within(&folder_of(sessions, cwd))));
    if let Some(found) = began.transpose()?.flatten() {
        return Ok(Some(found));
    }
    let folders = fs::read_dir(sessions)
        .map_err(|error| format!("pi's sessions couldn't be read: {error}"))?;
    one(folders
        .flatten()
        .flat_map(|entry| within(&entry.path()))
        .collect())
}

/// What of a log a fork keeps: its first `bytes`, a newline after them
/// where they don't end `closed` with one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    /// How many of the log's bytes are kept.
    pub bytes: u64,
    /// Whether the last of them ends its line.
    pub closed: bool,
}

/// A line of a pi session's log, read only as far as a cut needs: what
/// kind of entry it is, and for a message, whose and how it ended.
#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "type")]
    kind: Option<String>,
    message: Option<Said>,
}

#[derive(Deserialize)]
struct Said {
    role: Option<String>,
    #[serde(rename = "stopReason")]
    stop: Option<String>,
}

impl Entry {
    /// Whether it is an assistant's message that ended its turn: any
    /// whose `stopReason` isn't `toolUse`.
    fn finishes(&self) -> bool {
        self.kind.as_deref() == Some("message")
            && self.message.as_ref().is_some_and(|said| {
                said.role.as_deref() == Some("assistant") && said.stop.as_deref() != Some("toolUse")
            })
    }

    /// Whether it is a message of a turn or one that begins one: any
    /// message, or a message an extension put in the conversation.
    fn begins_a_turn(&self) -> bool {
        matches!(self.kind.as_deref(), Some("message" | "custom_message"))
    }
}

/// What of `log`, a pi session's file read line by line, a fork keeps.
/// One of a session that is `idle` is kept whole, but for a line pi is
/// still writing. Of one that is busy, its header and every line before
/// the first message to come after the last finished assistant message,
/// or before its first message where none has finished yet; a line that
/// isn't whole JSON is cut there too, as a message would be. Each line
/// is read as far as [`Entry`] needs, so no log is held whole.
///
/// # Errors
///
/// When `log` can't be read or doesn't open with a pi session's header.
pub fn cut(mut log: impl BufRead, idle: bool) -> Result<Kept, String> {
    let mut line = Vec::new();
    let mut read = |line: &mut Vec<u8>| {
        line.clear();
        log.read_until(b'\n', line)
            .map(|_| ())
            .map_err(|error| format!("its log couldn't be read: {error}"))
    };
    read(&mut line)?;
    let opens = serde_json::from_slice::<Entry>(&line)
        .is_ok_and(|header| header.kind.as_deref() == Some("session"));
    if !opens {
        return Err("its log doesn't open with a pi session's header".to_owned());
    }
    let mut at = line.len() as u64;
    // The whole lines read so far, and where the turn after the last
    // finished one began, if it has.
    let mut whole = Kept {
        bytes: at,
        closed: line.ends_with(b"\n"),
    };
    let mut begun = None;
    loop {
        read(&mut line)?;
        if line.is_empty() {
            break;
        }
        let starts = at;
        at += line.len() as u64;
        let entry = serde_json::from_slice::<Entry>(&line);
        match &entry {
            Ok(entry) if entry.finishes() => begun = None,
            Ok(entry) if !entry.begins_a_turn() => {}
            _ => begun = begun.or(Some(starts)),
        }
        if entry.is_ok() {
            whole = Kept {
                bytes: at,
                closed: line.ends_with(b"\n"),
            };
        }
    }
    Ok(match begun {
        Some(bytes) if !idle => Kept {
            bytes,
            closed: true,
        },
        _ => whole,
    })
}

/// The name the node gives the copy of a log it forks into the session
/// `id`: one pi passes over as a session of its own, and the fence
/// believes the node made ([`copied_here`]).
#[must_use]
pub fn copy_name(id: &str) -> String {
    format!(".fork-{id}.jsonl")
}

/// A log's copy, cut for a fork, kept beside the log it was copied from:
/// readable by its owner alone, and removed once it is let go of,
/// whatever came of the fork.
#[derive(Debug)]
pub struct Copied {
    path: PathBuf,
}

/// The copies this process made and hasn't let go of, each by its full
/// path with the inode it was made as. The node alone makes them, and
/// alone starts pi on one, so a file anything else put under a copy's
/// name, or in a copy's place, is no copy of its own (KP0L6A, 29
/// November). Kept in memory, so a copy outlives no node that made it.
fn made() -> MutexGuard<'static, HashMap<PathBuf, u64>> {
    static MADE: OnceLock<Mutex<HashMap<PathBuf, u64>>> = OnceLock::new();
    MADE.get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

impl Copied {
    /// Copies `log`, cut as [`cut`] says for a session that is `idle` or
    /// not, for the session `id`, into the folder `log` is in, named by
    /// its full path as [`copied_here`] needs, made anew with mode 0600,
    /// never over a file already there. Copies a node stopped mid-fork
    /// left in that folder are removed first, once [`LEFT_AFTER`] old.
    ///
    /// # Errors
    ///
    /// When `log` can't be read or cut, or the copy can't be written.
    pub fn of(log: &Path, id: &str, idle: bool) -> Result<Self, String> {
        let folder = log.parent().ok_or("its log is in no folder")?;
        let folder = fs::canonicalize(folder).map_err(|error| {
            format!(
                "its log's folder {} wasn't found: {error}",
                folder.display()
            )
        })?;
        remove_left(&folder, SystemTime::now());
        let unread =
            |error: io::Error| format!("its log {} couldn't be read: {error}", log.display());
        let kept = cut(BufReader::new(File::open(log).map_err(unread)?), idle)?;
        let path = folder.join(copy_name(id));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(|error| format!("its copy {} wasn't made: {error}", path.display()))?;
        // Only once it made the file is it this copy's to remove, so one
        // there already is never let go of.
        let inode = file.metadata().map(|made| made.ino());
        let copy = Self { path };
        let inode = inode
            .map_err(|error| format!("its copy {} wasn't found: {error}", copy.path.display()))?;
        made().insert(copy.path.clone(), inode);
        let unwritten =
            |error: io::Error| format!("its copy {} wasn't written: {error}", copy.path.display());
        // A log only grows, so its first bytes are as they were when cut.
        let mut from = File::open(log).map_err(unread)?.take(kept.bytes);
        io::copy(&mut from, &mut file).map_err(unwritten)?;
        if !kept.closed {
            file.write_all(b"\n").map_err(unwritten)?;
        }
        file.sync_all().map_err(unwritten)?;
        Ok(copy)
    }

    /// Where the copy is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Forgets the copy was made, then removes it, now: in that order, so
    /// no file made at its path once it is gone, on an inode reused, is
    /// ever taken for it.
    pub fn remove(&self) {
        made().remove(&self.path);
        let _ = fs::remove_file(&self.path);
    }
}

impl Drop for Copied {
    fn drop(&mut self) {
        self.remove();
    }
}

/// Removes each fork's copy in `folder` last changed [`LEFT_AFTER`] or
/// more before `now`: one a node stopped mid-fork left, since a fork
/// removes its own whichever way it ends.
fn remove_left(folder: &Path, now: SystemTime) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let named = path.extension().is_some_and(|ext| ext == "jsonl")
            && entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(".fork-"));
        let left = entry
            .metadata()
            .and_then(|found| found.modified())
            .is_ok_and(|changed| {
                now.duration_since(changed)
                    .is_ok_and(|age| age >= LEFT_AFTER)
            });
        if named && left {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Whether `path` is a copy the node made for forking into the session
/// `id`, as [`Copied::of`] makes one, within pi's `sessions` folder: named
/// by its full path, with no link at any step of it, so it is the very
/// file it names; a regular file named [`copy_name`] of `id`, in one of
/// the folders `sessions` holds; this account's own, readable by it
/// alone; and one this process made and still holds, as the very file it
/// made. A start forking any other file is pi reading what an agent
/// chose, and goes through the launcher.
#[must_use]
pub fn copied_here(path: &Path, id: &str, sessions: &Path) -> bool {
    let Ok(real) = fs::canonicalize(path) else {
        return false;
    };
    let Ok(sessions) = fs::canonicalize(sessions) else {
        return false;
    };
    let named = path.file_name().and_then(|name| name.to_str()) == Some(copy_name(id).as_str());
    let within = path.parent().and_then(Path::parent) == Some(sessions.as_path());
    let Ok(found) = fs::symlink_metadata(path) else {
        return false;
    };
    real == path
        && named
        && within
        && found.file_type().is_file()
        && found.uid() == rustix::process::geteuid().as_raw()
        && found.mode() & 0o777 == 0o600
        && made().get(path) == Some(&found.ino())
}

/// A new session's id, as pi mints one: a version 7 UUID, its first 48
/// bits the milliseconds since 1970 `at`, the rest `random`.
#[must_use]
pub fn new_id(at: u64, random: [u8; 10]) -> String {
    let mut bytes = [0u8; 16];
    bytes[..6].copy_from_slice(&at.to_be_bytes()[2..]);
    bytes[6..].copy_from_slice(&random);
    bytes[6] = 0x70 | (bytes[6] & 0x0f);
    bytes[8] = 0x80 | (bytes[8] & 0x3f);
    let hex = bytes.iter().fold(String::new(), |mut hex, byte| {
        // Writing to a string never fails.
        let _ = write!(hex, "{byte:02x}");
        hex
    });
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

/// Ten bytes of the machine's randomness, for [`new_id`].
///
/// # Errors
///
/// When the machine's randomness can't be read.
pub fn random() -> io::Result<[u8; 10]> {
    let mut bytes = [0u8; 10];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = r#"{"type":"session","version":3,"id":"s","cwd":"/w"}"#;

    fn entry(kind: &str) -> String {
        format!(r#"{{"type":"{kind}","id":"e"}}"#)
    }

    fn said(role: &str, stop: Option<&str>) -> String {
        let stop = stop.map_or(String::new(), |stop| format!(r#","stopReason":"{stop}""#));
        format!(r#"{{"type":"message","message":{{"role":"{role}"{stop}}}}}"#)
    }

    fn log(lines: &[String]) -> String {
        lines
            .iter()
            .flat_map(|line| [line.as_str(), "\n"])
            .collect()
    }

    /// What a fork of a session whose log is `whole`, `idle` or busy,
    /// keeps of it, as its copy holds it.
    fn kept(whole: &str, idle: bool) -> Result<String, String> {
        let kept = cut(io::Cursor::new(whole), idle)?;
        let bytes = usize::try_from(kept.bytes).expect("a small log");
        let mut copy = whole[..bytes].to_owned();
        if !kept.closed {
            copy.push('\n');
        }
        Ok(copy)
    }

    #[test]
    fn a_session_whose_last_turn_finished_is_copied_whole() {
        let whole = log(&[
            HEADER.to_owned(),
            entry("model_change"),
            said("user", None),
            said("assistant", Some("toolUse")),
            said("toolResult", None),
            said("assistant", Some("stop")),
            entry("label"),
        ]);
        assert_eq!(kept(&whole, false), Ok(whole));
    }

    // What was put in an idle session's conversation since its last turn,
    // as a message a peer sent it, is its own and kept; of a busy one, it
    // may have begun the turn still running, so it is cut.
    #[test]
    fn an_idle_session_is_copied_whole_what_came_since_its_turn_included() {
        let finished = [
            HEADER.to_owned(),
            said("user", None),
            said("assistant", Some("stop")),
        ];
        let whole = log(&[finished.as_slice(), &[entry("custom_message")]].concat());
        assert_eq!(kept(&whole, true), Ok(whole.clone()));
        assert_eq!(kept(&whole, false), Ok(log(&finished)));
    }

    #[test]
    fn a_turn_still_running_is_cut_from_the_message_that_began_it() {
        let finished = [
            HEADER.to_owned(),
            said("user", None),
            said("assistant", Some("stop")),
            entry("compaction"),
        ];
        let running = [
            said("user", None),
            said("assistant", Some("toolUse")),
            said("toolResult", None),
        ];
        let whole = log(&[finished.as_slice(), running.as_slice()].concat());
        assert_eq!(kept(&whole, false), Ok(log(&finished)));
    }

    #[test]
    fn every_end_but_a_tool_use_finishes_a_turn() {
        for stop in ["stop", "length", "aborted", "error"] {
            let finished = [
                HEADER.to_owned(),
                said("user", None),
                said("assistant", Some(stop)),
            ];
            let whole = log(&[finished.as_slice(), &[said("user", None)]].concat());
            assert_eq!(kept(&whole, false), Ok(log(&finished)), "{stop}");
        }
    }

    #[test]
    fn a_turn_an_extension_began_is_cut_too() {
        let finished = [HEADER.to_owned(), said("assistant", Some("stop"))];
        let whole = log(&[
            finished.as_slice(),
            &[entry("custom_message"), said("assistant", Some("toolUse"))],
        ]
        .concat());
        assert_eq!(kept(&whole, false), Ok(log(&finished)));
    }

    #[test]
    fn a_session_with_no_finished_turn_keeps_only_what_came_before_its_first() {
        let before = [HEADER.to_owned(), entry("model_change")];
        let whole = log(&[before.as_slice(), &[said("user", None)]].concat());
        assert_eq!(kept(&whole, false), Ok(log(&before)));
    }

    // A line pi is still writing is cut, its bytes half a character's
    // too, idle or not; a whole one it hasn't ended yet is closed.
    #[test]
    fn a_line_still_being_written_is_cut() {
        let finished = log(&[HEADER.to_owned(), said("assistant", Some("stop"))]);
        let mut writing = format!("{finished}{{\"type\":\"message\",\"text\":\"").into_bytes();
        writing.extend_from_slice(&"é".as_bytes()[..1]);
        for idle in [false, true] {
            let kept = cut(io::Cursor::new(&writing), idle).expect("cut");
            assert_eq!(
                kept,
                Kept {
                    bytes: finished.len() as u64,
                    closed: true
                },
                "idle: {idle}"
            );
        }
        let open = finished.trim_end();
        assert_eq!(kept(open, true), Ok(finished.clone()));
    }

    #[test]
    fn a_log_with_no_header_is_refused() {
        assert!(kept(&log(&[said("user", None)]), false).is_err());
        assert!(kept("", true).is_err());
    }

    #[test]
    fn a_folder_is_named_as_pi_names_it() {
        assert_eq!(
            folder_of(Path::new("/s"), Path::new("/Users/j/src/github.com/a:b")),
            Path::new("/s/--Users-j-src-github.com-a-b--")
        );
    }

    #[test]
    fn a_log_is_found_by_its_id_where_it_began_or_anywhere() {
        let sessions = tempfile::tempdir().expect("a folder");
        let began = folder_of(sessions.path(), Path::new("/w"));
        let moved = sessions.path().join("--elsewhere--");
        for folder in [&began, &moved] {
            fs::create_dir_all(folder).expect("its folder");
        }
        fs::write(began.join("2026-11-28T20-00-00-000Z_a.jsonl"), HEADER).expect("a");
        fs::write(moved.join("2026-11-28T20-00-00-000Z_b.jsonl"), HEADER).expect("b");
        fs::write(moved.join(".2026-11-28T20-00-00-000Z_c.jsonl"), HEADER).expect("hidden");
        let found = |cwd: Option<&str>, id: &str| {
            log_of(sessions.path(), cwd.map(Path::new), id).expect("read")
        };
        assert_eq!(
            found(Some("/w"), "a"),
            Some(began.join("2026-11-28T20-00-00-000Z_a.jsonl"))
        );
        assert_eq!(
            found(Some("/w"), "b"),
            Some(moved.join("2026-11-28T20-00-00-000Z_b.jsonl"))
        );
        assert_eq!(found(None, "c"), None, "a hidden file is no session's log");
        assert_eq!(found(None, "z"), None);
    }

    // Where the folder the session began in holds no log of it and several
    // others do, which is its own can't be told, so none is taken.
    #[test]
    fn several_logs_of_one_id_are_refused() {
        let sessions = tempfile::tempdir().expect("a folder");
        for folder in ["--one--", "--two--"] {
            let folder = sessions.path().join(folder);
            fs::create_dir_all(&folder).expect("its folder");
            fs::write(folder.join("2026-11-28T20-00-00-000Z_d.jsonl"), HEADER).expect("d");
        }
        let found = log_of(sessions.path(), Some(Path::new("/w")), "d");
        assert!(
            matches!(&found, Err(why) if why.starts_with("several logs go by d: ")
                && why.contains("--one--") && why.contains("--two--")),
            "{found:?}"
        );
        let began = sessions.path().join("--one--");
        assert_eq!(
            log_of(sessions.path(), Some(Path::new("/one")), "d"),
            Ok(Some(began.join("2026-11-28T20-00-00-000Z_d.jsonl"))),
            "the one where it began"
        );
    }

    /// pi's sessions folder, canonical, with a session's log in one of
    /// its folders.
    fn sessions_with_a_log() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().expect("a folder");
        let sessions = fs::canonicalize(dir.path()).expect("canonical");
        let folder = sessions.join("--w--");
        fs::create_dir_all(&folder).expect("its folder");
        let file = folder.join("2026-11-28T20-00-00-000Z_s.jsonl");
        fs::write(
            &file,
            log(&[
                HEADER.to_owned(),
                said("assistant", Some("stop")),
                said("user", None),
            ]),
        )
        .expect("its log");
        (dir, sessions, file)
    }

    #[test]
    fn a_copy_is_cut_owned_alone_and_gone_once_let_go() {
        let (_dir, sessions, source) = sessions_with_a_log();
        let copy = Copied::of(&source, "n", false).expect("copied");
        let path = copy.path().to_owned();
        assert_eq!(path, source.with_file_name(".fork-n.jsonl"));
        assert_eq!(
            fs::read_to_string(&path).expect("read"),
            log(&[HEADER.to_owned(), said("assistant", Some("stop"))])
        );
        assert_eq!(fs::metadata(&path).expect("there").mode() & 0o777, 0o600);
        assert!(copied_here(&path, "n", &sessions));
        drop(copy);
        assert!(!path.exists(), "removed");
        assert!(
            !made().contains_key(&path),
            "forgotten, whatever inode a file there has next"
        );
        fs::write(&path, HEADER).expect("written again");
        fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600))
            .expect("owned alone");
        assert!(
            !copied_here(&path, "n", &sessions),
            "one let go of is forgotten"
        );
    }

    // A copy made through a link to pi's folder is named by its full path,
    // so it is still taken for the node's own.
    #[test]
    fn a_copy_through_a_link_is_named_by_its_full_path() {
        let (dir, sessions, source) = sessions_with_a_log();
        let linked = dir.path().join("linked");
        fs::create_dir(&linked).expect("a folder");
        std::os::unix::fs::symlink(&sessions, linked.join("sessions")).expect("a link");
        let through = linked
            .join("sessions")
            .join(source.strip_prefix(&sessions).expect("within"));
        let copy = Copied::of(&through, "n", true).expect("copied");
        assert_eq!(copy.path(), source.with_file_name(copy_name("n")));
        assert!(copied_here(copy.path(), "n", &linked.join("sessions")));
    }

    // A copy a node stopped mid-fork left is removed by the next fork in
    // its folder once an hour old; a younger one may be a fork's still.
    #[test]
    fn a_copy_left_an_hour_is_removed() {
        let (_dir, _sessions, source) = sessions_with_a_log();
        let left = source.with_file_name(copy_name("old"));
        let young = source.with_file_name(copy_name("young"));
        for copy in [&left, &young] {
            fs::write(copy, HEADER).expect("a copy");
        }
        let then = SystemTime::now() - LEFT_AFTER - Duration::from_secs(1);
        File::options()
            .write(true)
            .open(&left)
            .and_then(|file| file.set_modified(then))
            .expect("made old");
        let copy = Copied::of(&source, "n", true).expect("copied");
        assert!(!left.exists(), "the old one removed");
        assert!(young.exists() && copy.path().exists(), "the young kept");
        assert!(source.exists(), "the log kept");
    }

    #[test]
    fn a_copy_never_writes_over_a_file_there() {
        let (_dir, _sessions, source) = sessions_with_a_log();
        let there = source.with_file_name(copy_name("n"));
        fs::write(&there, "another's").expect("there");
        assert!(Copied::of(&source, "n", true).is_err());
        assert_eq!(fs::read_to_string(&there).expect("kept"), "another's");
    }

    #[test]
    fn only_a_copy_the_node_made_is_taken_for_one() {
        let (_dir, sessions, source) = sessions_with_a_log();
        let copy = Copied::of(&source, "n", true).expect("copied");
        let path = copy.path().to_owned();
        assert!(!copied_here(&path, "other", &sessions), "another id's name");
        assert!(!copied_here(&source, "n", &sessions), "a log of pi's own");
        let linked = source.with_file_name(copy_name("l"));
        std::os::unix::fs::symlink(&path, &linked).expect("a link");
        assert!(!copied_here(&linked, "l", &sessions), "a link to one");
        let roundabout = sessions.join("--w--/../--w--").join(copy_name("n"));
        assert!(
            !copied_here(&roundabout, "n", &sessions),
            "not its full path"
        );
        let outside = tempfile::tempdir().expect("elsewhere");
        let away = fs::canonicalize(outside.path())
            .expect("canonical")
            .join(copy_name("o"));
        fs::write(&away, HEADER).expect("written");
        fs::set_permissions(&away, std::os::unix::fs::PermissionsExt::from_mode(0o600))
            .expect("owned alone");
        assert!(!copied_here(&away, "o", &sessions), "outside pi's folder");
        let open = source.with_file_name(copy_name("p"));
        fs::write(&open, HEADER).expect("written");
        fs::set_permissions(&open, std::os::unix::fs::PermissionsExt::from_mode(0o644))
            .expect("readable by others");
        assert!(!copied_here(&open, "p", &sessions), "readable by others");
        let planted = source.with_file_name(copy_name("q"));
        fs::write(&planted, HEADER).expect("written");
        fs::set_permissions(
            &planted,
            std::os::unix::fs::PermissionsExt::from_mode(0o600),
        )
        .expect("owned alone");
        assert!(!copied_here(&planted, "q", &sessions), "one it never made");
        assert!(copied_here(&path, "n", &sessions), "its own, before");
        // Moved over its own, so the two are never one inode reused.
        fs::rename(&planted, &path).expect("put in its place");
        assert!(!copied_here(&path, "n", &sessions), "one put in its place");
        assert!(!copied_here(
            Path::new("/nowhere/.fork-n.jsonl"),
            "n",
            &sessions
        ));
    }

    #[test]
    fn a_new_id_is_a_version_7_uuid_of_its_time() {
        let id = new_id(0x0193_0000_0001, [0xff; 10]);
        assert_eq!(id, "01930000-0001-7fff-bfff-ffffffffffff");
        assert_eq!(&id[id.len() - 8..], "ffffffff", "its address is its tail");
    }
}
