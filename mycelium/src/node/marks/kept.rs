//! The file a node keeps its marks in, so a node that starts again
//! answers of each mark it laid as it would have had it not stopped.
//!
//! It is one file of the node's own state folder, beside the carries
//! it ordered: `marks-<realm>.json`, every mark the store holds, oldest
//! first, less each laid ahead of a start that hasn't begun. It
//! holds what the store holds and no more: sums, sessions, addresses
//! and files' names, never words. The file is written whole, off the
//! node's thread, made beside itself and renamed, for the node's
//! account alone, and is not synced: a machine that stops may lose
//! the last of it, and a mark so lost reads as none. Writes take
//! turns, and each writes what is kept as its turn comes, so the
//! file never says less than one written before it.
//!
//! A mark laid is written once it is laid. A mark spent, a steer's
//! as it is answered and a start's as it is bound to the session it
//! is answered to, is written so before the answer that rests on it
//! is given ([`Marks::filed`]): where that write fails the answer is
//! none, the log says so once for as long as writes fail, and the
//! mark stands in memory as it stood. So no start of the node
//! vouches a second time for a steer's file copied back, or a second
//! session handed a start's first words.
//!
//! The file is read once, as the node starts, and believed only
//! where the folder it lies in is the node's own account's with no
//! group and no other account let to write it, and the file is that
//! account's with no group and no other let to read or write it. A
//! file that can't be read whole, that doesn't parse whole or that
//! holds more marks than the store keeps is no file this node wrote:
//! it keeps no mark of it, never half, and says so once. A node
//! whose folder isn't believed keeps its marks in memory alone and
//! says so once; one whose folder isn't there says nothing.
//!
//! Known wrong: on a machine whose sessions run as the node's own
//! account, an unfenced process of that account can write the file.
//! That is wider in whom a mark can name: the file names any session
//! by its id, where a mark in memory is laid only at the node's
//! sockets for a session its asker is proved to own. A kept mark
//! proves there against every fenced process and no more.

use std::collections::VecDeque;
use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use super::{MOST, Mark, Marks, written};

/// The longest file marks are read from, in bytes: more than
/// [`MOST`] marks come to, each named and said at its longest.
const LONGEST: u64 = 8 * 1024 * 1024;

/// The marks as their file holds them, oldest first.
#[derive(Deserialize)]
struct Read {
    marks: Vec<Mark>,
}

/// The marks as their file is written, oldest first.
#[derive(Serialize)]
struct Written<'a> {
    marks: Vec<&'a Mark>,
}

/// Where a node keeps its marks, and whose turn a write of them is.
#[derive(Debug, Default)]
pub(super) struct File {
    /// The file, where the node keeps one.
    at: Option<Arc<Path>>,
    /// The turn a write of the file takes.
    turn: Arc<Mutex<()>>,
    /// Whether the log was told the file can't be written, since it
    /// last was.
    unwritten: Arc<AtomicBool>,
    /// Held while a start's mark is bound, so no second ask reads a
    /// binding that isn't written.
    pub(super) binding: tokio::sync::Mutex<()>,
}

/// Why `folder` is not believed to be this node's account's alone,
/// where it isn't; none where it isn't there at all.
fn unbelieved(folder: &Path) -> Option<String> {
    let said = match fs::metadata(folder) {
        Ok(said) => said,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => return Some(error.to_string()),
    };
    let own = rustix::process::geteuid().as_raw();
    if !said.is_dir() {
        Some("it is no folder".to_owned())
    } else if said.uid() != own {
        Some(format!("account {} owns it", said.uid()))
    } else if said.mode() & 0o022 != 0 {
        let mode = said.mode() & 0o7777;
        Some(format!("its mode {mode:o} lets others write it"))
    } else {
        None
    }
}

/// The marks the file `file` holds, oldest first; none where there
/// is no such file, and why where it is none this node wrote whole.
fn held(file: &Path) -> Result<Vec<Mark>, String> {
    let said = match fs::symlink_metadata(file) {
        Ok(said) => said,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    if !said.is_file() {
        return Err("it is no plain file".to_owned());
    }
    if said.uid() != rustix::process::geteuid().as_raw() {
        return Err(format!("account {} owns it", said.uid()));
    }
    if said.mode() & 0o077 != 0 {
        let mode = said.mode() & 0o7777;
        return Err(format!("its mode {mode:o} lets others read or write it"));
    }
    if said.len() > LONGEST {
        let long = said.len();
        return Err(format!("it is {long} bytes, and no marks are so long"));
    }
    let bytes = fs::read(file).map_err(|error| error.to_string())?;
    let read: Read = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if read.marks.len() > MOST {
        let many = read.marks.len();
        return Err(format!("it holds {many} marks, and no node keeps so many"));
    }
    Ok(read.marks)
}

/// Writes `said` as the file `file`, in place of what it held: made
/// anew beside it and renamed, for the account that writes alone.
fn written(file: &Path, said: &[u8]) -> io::Result<()> {
    let laying = file.with_extension("laying");
    // One a write that stopped left is this account's and goes.
    match fs::remove_file(&laying) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut alone = fs::OpenOptions::new();
    let alone = alone.write(true).create_new(true).mode(0o600);
    alone.open(&laying)?.write_all(said)?;
    fs::rename(&laying, file)
}

impl File {
    /// The file a node of `realm` keeps its marks in beside the
    /// `carries` it ordered, with the marks it holds, oldest first.
    /// No file is kept, and so no mark, where the folder is not
    /// believed, said once, or isn't there.
    fn beside(carries: &Path, realm: &str) -> (Self, Vec<Mark>) {
        let file = carries.with_file_name(format!("marks-{realm}.json"));
        let folder = file.parent().map_or_else(PathBuf::new, Path::to_owned);
        if let Some(why) = unbelieved(&folder) {
            let folder = folder.display();
            said!(
                "the person's marks are kept in memory alone, as {folder} is no folder of this \
                 node's account's own: {why}"
            );
            return (Self::default(), Vec::new());
        }
        if !folder.is_dir() {
            return (Self::default(), Vec::new());
        }
        let marks = held(&file).unwrap_or_else(|why| {
            let at = file.display();
            said!("the person's marks begin anew, as {at} is not believed: {why}");
            Vec::new()
        });
        let kept = Self {
            at: Some(Arc::from(file)),
            ..Self::default()
        };
        (kept, marks)
    }

    /// What writes `marks` to the file as they stand when its turn
    /// comes, less each laid ahead of its start; none where the node
    /// keeps no file.
    fn writes(
        &self,
        marks: &Arc<Mutex<VecDeque<Mark>>>,
    ) -> Option<impl FnOnce() -> io::Result<()> + Send + 'static> {
        let file = self.at.clone()?;
        let (marks, turn) = (Arc::clone(marks), Arc::clone(&self.turn));
        Some(move || {
            let _turn = turn.lock().unwrap_or_else(PoisonError::into_inner);
            let said = {
                let marks = marks.lock().unwrap_or_else(PoisonError::into_inner);
                let marks = marks.iter().filter(|mark| !mark.ahead).collect();
                serde_json::to_vec(&Written { marks }).map_err(io::Error::other)
            };
            said.and_then(|said| written(&file, &said))
        })
    }

    /// What tells the log how a write `ended`: once that the file
    /// can't be written, for as long as it can't.
    fn tells(&self) -> impl Fn(&io::Result<()>) + Send + 'static {
        let (file, unwritten) = (self.at.clone(), Arc::clone(&self.unwritten));
        move |ended| match ended {
            Ok(()) => unwritten.store(false, Ordering::Relaxed),
            Err(error) => {
                if let (Some(file), false) = (&file, unwritten.swap(true, Ordering::Relaxed)) {
                    let at = file.display();
                    said!(
                        "the person's marks aren't kept in {at}, so a steer's and a start's \
                         are answered as none until they are: {error}"
                    );
                }
            }
        }
    }
}

impl Marks {
    /// The marks a node of `realm` keeps, in memory and in their
    /// file beside the `carries` it ordered, begun with what that
    /// file holds: each mark laid again in its order, so the bounds
    /// hold of them, and the starts numbered on from the last.
    pub(in crate::node) fn kept_beside(carries: &Path, realm: &str) -> Arc<Self> {
        let (file, held) = File::beside(carries, realm);
        let marks = Self(Arc::default(), written::Written::default(), file, 0.into());
        for mark in held {
            marks.numbers_past(&mark);
            marks.lay(mark);
        }
        Arc::new(marks)
    }

    /// Has what is kept written to the node's file, and answers
    /// whether the file holds it: always where the node keeps none.
    /// A write that fails is said in the log once.
    pub(super) async fn filed(&self) -> bool {
        let Some(writes) = self.2.writes(&self.0) else {
            return true;
        };
        // A write that stopped wrote nothing, and the next writes all.
        let ended = tokio::task::spawn_blocking(writes).await;
        let ended = ended.unwrap_or_else(|stopped| Err(io::Error::other(stopped)));
        (self.2.tells())(&ended);
        ended.is_ok()
    }

    /// Has what is kept written to the node's file once its turn
    /// comes, off the node's thread, waiting for none of it.
    pub(super) fn filed_later(&self) {
        let Some(writes) = self.2.writes(&self.0) else {
            return;
        };
        let tells = self.2.tells();
        let write = move || tells(&writes());
        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => drop(runtime.spawn_blocking(write)),
            // Nothing runs a node here, so no thread of one waits.
            Err(_) => write(),
        }
    }
}
