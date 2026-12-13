//! The harness's notes of each session's jobs: which sessions they
//! show with jobs out, and what the log is told of a note unread.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;

use super::{quoted, why_unread};
use crate::forage;

/// The most a harness's note of a session's jobs may hold and be read:
/// a mebibyte. The harness is not in this tree; where its notes were
/// looked at, each was a plain file of a few hundred bytes, one line
/// for each job out.
const NOTE_MOST: u64 = 1 << 20;

/// The most notes one read names unread in the log; past it, the rest
/// are counted, and named at the reads after.
const SAID_MOST: usize = 8;

/// The notes, and the notes' folder, that the log was told are unread
/// and that the last read still found so, each by its path, kept for
/// the node's life so the log says each as it is first found unread
/// and not at every read.
#[derive(Debug, Default)]
pub struct Unreads {
    said: Mutex<HashSet<PathBuf>>,
}

impl Unreads {
    /// The lines to say of `unread`, what a read of the folder
    /// `running` just found unread ([`with_jobs`]): one for each not
    /// said since it was last read, in the order of their paths,
    /// [`SAID_MOST`] at most and then how many more, which the reads
    /// after name. One read since and unread once more is said again.
    /// A folder that can't be listed tells nothing of its notes, so
    /// what was said of them stands. Two reads at once are taken in
    /// the order they end, so the one begun first may forget what the
    /// other said, which the read after then says once more, or say
    /// a note mended since.
    pub fn newly(&self, running: &Path, unread: &[(PathBuf, String)]) -> Vec<String> {
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let found: HashSet<&PathBuf> = unread.iter().map(|(path, _)| path).collect();
        let listed = !found.iter().any(|path| *path == running);
        said.retain(|path| found.contains(&path) || !listed);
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

/// Why the note at `path` wasn't read, as the log says it: looked at
/// again once the read failed, which gives no reason. None where it
/// is gone since the folder listed it, as the harness takes a note
/// away when its session's jobs end, which is no fault to say.
pub(super) fn unread_why(path: &Path) -> Option<String> {
    why_unread(path, (NOTE_MOST, "a mebibyte"))
}

/// The sessions of this machine with jobs out, by id: each whose note in
/// `running`, the folder where the harness notes the jobs each session has
/// out, lists one and names as its owner a pi that `runs` says still runs
/// as started at the second the note says. A note covers what no lease
/// does, as a plain wait, a fleet or a review round, and it outlives no
/// pi, as a pid reused started at another second. A note that can't be
/// read counts as waiting, and a folder that can't be read, though there,
/// is none at all, so a lane at work is never told idle for want of a
/// read; a machine whose harness notes nothing has no jobs out. A note
/// is read only where it is a plain file of at most [`NOTE_MOST`],
/// never through a link and never waiting on a pipe's writer, since a
/// session's harness writes the folder and no one note there may hold
/// its reader or flood it: any other is unread. The notes are not
/// counted, so a folder of very many still costs a read of each. Each
/// note unread, and a folder that can't be listed, is added to `unread`
/// by its path with the line the log says of it ([`Unreads`]), its
/// path within quotes ([`quoted`]); but not a note gone since it was
/// listed ([`unread_why`]).
pub fn with_jobs(
    running: &Path,
    runs: impl Fn(i64, Option<i64>) -> bool,
    unread: &mut Vec<(PathBuf, String)>,
) -> Option<HashSet<String>> {
    let folder = match fs::read_dir(running) {
        Ok(folder) => folder,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(HashSet::new()),
        Err(error) => {
            let said = format!(
                "the job notes' folder {} can't be listed ({error}), so no lane is told idle \
                 and no orphan still standing is ended",
                quoted(running)
            );
            unread.push((running.to_owned(), said));
            return None;
        }
    };
    let mut waiting = HashSet::new();
    // An entry the folder can't list names no session to count.
    for entry in folder.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let Some(session) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let note = match forage::read_at_most(&path, NOTE_MOST) {
            Some(text) => {
                serde_json::from_slice::<Value>(&text).map_err(|_| Some("isn't JSON".to_owned()))
            }
            None => Err(unread_why(&path)),
        };
        let note = match note {
            Ok(note) => note,
            Err(why) => {
                waiting.insert(session.to_owned());
                if let Some(why) = why {
                    let follows = "so its session counts as waiting on a job";
                    let said = format!("the job note {} {why}, {follows}", quoted(&path));
                    unread.push((path, said));
                }
                continue;
            }
        };
        let out = note["jobs"].as_array().is_some_and(|jobs| !jobs.is_empty());
        let owner = note["owner"].as_i64().filter(|owner| *owner > 0);
        if out && owner.is_some_and(|owner| runs(owner, note["started"].as_i64())) {
            waiting.insert(session.to_owned());
        }
    }
    Some(waiting)
}
