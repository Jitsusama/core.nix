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
//! the log holds before the turn after it began is kept as it is, so a
//! session that is idle is copied whole.

use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use serde_json::Value;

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
/// moved folders since. None where there is none.
///
/// # Errors
///
/// When `sessions` can't be read.
pub fn log_of(sessions: &Path, cwd: Option<&Path>, id: &str) -> io::Result<Option<PathBuf>> {
    let ending = format!("_{id}.jsonl");
    let within = |folder: &Path| -> Option<PathBuf> {
        fs::read_dir(folder)
            .ok()?
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.ends_with(&ending) && !name.starts_with('.'))
            })
            .find(|path| path.is_file())
    };
    if let Some(found) = cwd.and_then(|cwd| within(&folder_of(sessions, cwd))) {
        return Ok(Some(found));
    }
    for entry in fs::read_dir(sessions)?.flatten() {
        if let Some(found) = within(&entry.path()) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// `log`, a pi session's file, cut at its last finished turn: its header
/// and every line before the first message to come after the last
/// finished assistant message, or before its first message where none
/// has finished yet. A line that isn't whole JSON, as one pi is still
/// writing, is cut too, as a message would be.
///
/// # Errors
///
/// When `log` doesn't open with a pi session's header.
pub fn cut(log: &str) -> Result<String, String> {
    let lines: Vec<&str> = log.split_inclusive('\n').collect();
    let opens = lines
        .first()
        .and_then(|first| serde_json::from_str::<Value>(first).ok())
        .is_some_and(|header| header["type"] == "session");
    if !opens {
        return Err("its log doesn't open with a pi session's header".to_owned());
    }
    let read: Vec<Option<Value>> = lines
        .iter()
        .map(|line| serde_json::from_str(line).ok())
        .collect();
    let finished = read.iter().rposition(|entry| {
        entry
            .as_ref()
            .is_some_and(|entry| entry["type"] == "message" && finishes(&entry["message"]))
    });
    let after = finished.map_or(1, |at| at + 1);
    let kept = read[after..]
        .iter()
        .position(|entry| entry.as_ref().is_none_or(begins_a_turn))
        .map_or(lines.len(), |at| after + at);
    let mut cut = lines[..kept].concat();
    if !cut.ends_with('\n') {
        cut.push('\n');
    }
    Ok(cut)
}

/// Whether `message` is an assistant's that ended its turn: any whose
/// `stopReason` isn't `toolUse`.
fn finishes(message: &Value) -> bool {
    message["role"] == "assistant" && message["stopReason"] != "toolUse"
}

/// Whether `entry` is a message of a turn or one that begins one: any
/// message, or a message an extension put in the conversation.
fn begins_a_turn(entry: &Value) -> bool {
    entry["type"] == "message" || entry["type"] == "custom_message"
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

impl Copied {
    /// Copies `log`, cut at its last finished turn, for the session `id`,
    /// into the folder `log` is in, made anew with mode 0600, never over
    /// a file already there.
    ///
    /// # Errors
    ///
    /// When `log` can't be read or cut, or the copy can't be written.
    pub fn of(log: &Path, id: &str) -> Result<Self, String> {
        let folder = log.parent().ok_or("its log is in no folder")?;
        let read = fs::read_to_string(log)
            .map_err(|error| format!("its log {} couldn't be read: {error}", log.display()))?;
        let kept = cut(&read)?;
        let path = folder.join(copy_name(id));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(|error| format!("its copy {} wasn't made: {error}", path.display()))?;
        // Only once it made the file is it this copy's to remove, so one
        // there already is never let go of.
        let copy = Self { path };
        file.write_all(kept.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| format!("its copy {} wasn't written: {error}", copy.path.display()))?;
        Ok(copy)
    }

    /// Where the copy is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Removes the copy, now.
    pub fn remove(&self) {
        let _ = fs::remove_file(&self.path);
    }
}

impl Drop for Copied {
    fn drop(&mut self) {
        self.remove();
    }
}

/// Whether `path` is a copy the node made for forking into the session
/// `id`, as [`Copied::of`] makes one, within pi's `sessions` folder: named
/// by its full path, with no link at any step of it, so it is the very
/// file it names; a regular file named [`copy_name`] of `id`, in one of
/// the folders `sessions` holds; and this account's own, readable by it
/// alone. A start forking any other file is pi reading what an agent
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

    #[test]
    fn an_idle_session_is_copied_whole() {
        let whole = log(&[
            HEADER.to_owned(),
            entry("model_change"),
            said("user", None),
            said("assistant", Some("toolUse")),
            said("toolResult", None),
            said("assistant", Some("stop")),
            entry("label"),
        ]);
        assert_eq!(cut(&whole), Ok(whole));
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
        assert_eq!(cut(&whole), Ok(log(&finished)));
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
            assert_eq!(cut(&whole), Ok(log(&finished)), "{stop}");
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
        assert_eq!(cut(&whole), Ok(log(&finished)));
    }

    #[test]
    fn a_session_with_no_finished_turn_keeps_only_what_came_before_its_first() {
        let before = [HEADER.to_owned(), entry("model_change")];
        let whole = log(&[before.as_slice(), &[said("user", None)]].concat());
        assert_eq!(cut(&whole), Ok(log(&before)));
    }

    #[test]
    fn a_line_still_being_written_is_cut() {
        let finished = log(&[HEADER.to_owned(), said("assistant", Some("stop"))]);
        assert_eq!(cut(&format!("{finished}{{\"type\":\"mess")), Ok(finished));
    }

    #[test]
    fn a_log_with_no_header_is_refused() {
        assert!(cut(&log(&[said("user", None)])).is_err());
        assert!(cut("").is_err());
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
        fs::write(moved.join(copy_name("c")), HEADER).expect("a copy");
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
        assert_eq!(found(None, "c"), None, "a copy is no session's log");
        assert_eq!(found(None, "z"), None);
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
        let copy = Copied::of(&source, "n").expect("copied");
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
    }

    #[test]
    fn a_copy_never_writes_over_a_file_there() {
        let (_dir, _sessions, source) = sessions_with_a_log();
        let there = source.with_file_name(copy_name("n"));
        fs::write(&there, "another's").expect("there");
        assert!(Copied::of(&source, "n").is_err());
        assert_eq!(fs::read_to_string(&there).expect("kept"), "another's");
    }

    #[test]
    fn only_a_copy_the_node_made_is_taken_for_one() {
        let (_dir, sessions, source) = sessions_with_a_log();
        let copy = Copied::of(&source, "n").expect("copied");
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
