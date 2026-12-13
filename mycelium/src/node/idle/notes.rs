//! The harness's notes of each session's jobs: which sessions they
//! show with jobs out, and what the log is told of a note unread.

use std::collections::HashSet;
use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rustix::fs::{Mode, OFlags};
use serde_json::Value;

use super::quoted;
use crate::node::recall::plain;

/// The most a harness's note of a session's jobs may hold and be read:
/// a mebibyte. The harness is not in this tree; where its notes were
/// looked at, each was a plain file of a few hundred bytes, one line
/// for each job out.
const NOTE_MOST: u64 = 1 << 20;

/// The most notes one read names unread in the log; past it, the rest
/// are counted, and named at the reads after.
const SAID_MOST: usize = 8;

/// The notes that the log was told are unread and that the last read
/// still found so, each by its path, kept for the node's life so the
/// log says each as it is first found unread and not at every read.
#[derive(Debug, Default)]
pub struct Unreads {
    said: Mutex<HashSet<PathBuf>>,
}

impl Unreads {
    /// The lines to say of `unread`, what a read of the folder
    /// `running` just found unread ([`with_jobs`]): one for each not
    /// said since it was last read, in the order of their paths,
    /// [`SAID_MOST`] at most and then how many more, which the reads
    /// after name. One read since and unread once more is said again,
    /// as is one whose session left the node's book and came back.
    /// Two reads at once are taken in the order they end, so the one
    /// begun first may forget what the other said, which the read
    /// after then says once more, or say a note mended since.
    pub fn newly(&self, running: &Path, unread: &[(PathBuf, String)]) -> Vec<String> {
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let found: HashSet<&PathBuf> = unread.iter().map(|(path, _)| path).collect();
        said.retain(|path| found.contains(&path));
        let mut new: Vec<_> = unread
            .iter()
            .filter(|(path, _)| !said.contains(path))
            .collect();
        new.sort();
        let mut lines = Vec::new();
        for (path, line) in new.iter().take(SAID_MOST) {
            said.insert(path.clone());
            lines.push(line.clone());
        }
        if new.len() > SAID_MOST {
            let more = new.len() - SAID_MOST;
            lines.push(format!(
                "and {more} more of the job notes in {} can't be read, to be named at the \
                 reads after",
                quoted(running)
            ));
        }
        lines
    }
}

/// How a note is opened: to read, with no link followed at its name
/// and without waiting on a pipe's writer.
const OPENED_AS: OFlags = OFlags::RDONLY
    .union(OFlags::NOFOLLOW)
    .union(OFlags::NONBLOCK)
    .union(OFlags::CLOEXEC);

/// What the note at `path` holds: none where no note is there, or no
/// folder for one to lie in, as the harness takes a note away when
/// its session's jobs end. What was opened is what is judged, so a
/// note swapped in meanwhile can neither hold nor flood its reader.
/// The folders above the note are followed by name.
///
/// # Errors
///
/// Why a note there wasn't read, as the log says it, with the
/// system's own words wherever it gave any ([`unopened`]).
fn held(path: &Path) -> Result<Option<Vec<u8>>, String> {
    let note = match rustix::fs::open(path, OPENED_AS, Mode::empty()) {
        Ok(opened) => fs::File::from(opened),
        Err(fault) => return unopened(path, &fault.into()).map_or(Ok(None), Err),
    };
    let looked = note
        .metadata()
        .map_err(|error| format!("is there and can't be looked at once opened ({error})"))?;
    if !looked.is_file() {
        return Err("is no plain file".to_owned());
    }
    let mut bytes = Vec::new();
    note.take(NOTE_MOST + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("is there and can't be read ({error})"))?;
    if u64::try_from(bytes.len()).is_ok_and(|held| held <= NOTE_MOST) {
        Ok(Some(bytes))
    } else {
        Err("holds over a mebibyte".to_owned())
    }
}

/// Why the note at `path` didn't open, the system having said
/// `fault`: none where it isn't there. The fault alone doesn't say
/// whether the note shut the node out or a folder above it did, so
/// the name is looked at once more: one that can't so much as be
/// looked at is shut by what lies above it, and one that can is
/// shut itself.
fn unopened(path: &Path, fault: &io::Error) -> Option<String> {
    if fault.kind() == io::ErrorKind::NotFound {
        return None;
    }
    let why = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            format!("can't be looked at ({error}), the fault being of a folder above it")
        }
        Ok(found) if found.file_type().is_symlink() => "is a link".to_owned(),
        Ok(_) => format!("is there and can't be opened ({fault}), the fault being its own"),
    };
    Some(why)
}

/// The sessions among `sessions` with jobs out, by id: each whose note
/// in `running`, the folder where the harness notes the jobs each
/// session has out, lists one and names as its owner a pi that `runs`
/// says still runs as started at the second the note says. A note
/// covers what no lease does, as a plain wait, a fleet or a review
/// round, and it outlives no pi, as a pid reused started at another
/// second.
///
/// The folder is never listed. One note is sought for each of
/// `sessions`, at its id and `.json`, and no other file there is
/// opened: what a read costs is set by how many sessions it is asked
/// of, [`NOTE_MOST`] a note at most, and by nothing the notes' writer
/// lays there. A note that isn't there is no job out, and so is a
/// folder that isn't. One there and unread counts its session as
/// waiting, so a lane at work is never told idle for want of a read,
/// and so does a session whose id is no plain name ([`plain`]),
/// which names no note. A note is read only where it is a plain file
/// of that size, never through a link at its name and never waiting
/// on a pipe's writer ([`held`]), since a session's harness writes
/// the folder and no one note there may hold its reader or flood it.
/// Each note unread, and each session that names none, is added to
/// `unread` by the note's path with the line the log says of it
/// ([`Unreads`]), its path or id within quotes ([`quoted`]).
pub fn with_jobs<'a>(
    running: &Path,
    sessions: impl IntoIterator<Item = &'a str>,
    runs: impl Fn(i64, Option<i64>) -> bool,
    unread: &mut Vec<(PathBuf, String)>,
) -> HashSet<String> {
    let follows = "so its session counts as waiting on a job";
    let mut waiting = HashSet::new();
    for session in sessions {
        let path = running.join(format!("{session}.json"));
        if !plain(session) {
            waiting.insert(session.to_owned());
            let said = format!(
                "the session {} has an id that is no plain name, so no job note is sought \
                 for it and it counts as waiting on a job",
                quoted(Path::new(session))
            );
            unread.push((path, said));
            continue;
        }
        let note = match held(&path) {
            Ok(None) => continue,
            Ok(Some(text)) => {
                serde_json::from_slice::<Value>(&text).map_err(|_| "isn't JSON".to_owned())
            }
            Err(why) => Err(why),
        };
        let note = match note {
            Ok(note) => note,
            Err(why) => {
                waiting.insert(session.to_owned());
                let said = format!("the job note {} {why}, {follows}", quoted(&path));
                unread.push((path, said));
                continue;
            }
        };
        let out = note["jobs"].as_array().is_some_and(|jobs| !jobs.is_empty());
        let owner = note["owner"].as_i64().filter(|owner| *owner > 0);
        if out && owner.is_some_and(|owner| runs(owner, note["started"].as_i64())) {
            waiting.insert(session.to_owned());
        }
    }
    waiting
}
