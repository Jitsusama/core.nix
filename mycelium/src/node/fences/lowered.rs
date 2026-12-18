//! A session's fence lowered from the agent fence to none, and each
//! lowering kept beside what was seen.
//!
//! What was seen only rises by itself, since a fence that shows no
//! more proves nothing. A session seen in the agent fence by mistake
//! is returned to none only by a lowering its node was asked for
//! ([`super::asked`]), and here is what that does to what was seen:
//! the lowering is written first, to a file of its own beside what
//! was seen, and only then is the session kept as seen in none. So
//! a node stopped between the two says a fence still, and the next
//! ask lowers it. The session's id stays among what was seen, as in
//! none, which tells one lowered from one never seen; a later look
//! that sees a fence raises it as it raises any.
//!
//! The strict fence is never lowered: a session in it read what
//! strangers wrote by design, and a new session is its way back.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Seen, keep};
use crate::declared::Kind;
use crate::wire::Lowering;

/// The most lowerings kept, the newest: the file is written whole at
/// each, so it grows no further.
const KEPT_MOST: usize = 1024;

/// One lowering as its file keeps it: the session and what was done.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Kept {
    session: String,
    lowered: Lowering,
}

/// Why a session's fence wasn't lowered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unlowered {
    /// It was seen strictly fenced.
    Strict,
    /// What was seen can't be told, and why.
    Untold(String),
    /// The lowering, or what was seen after it, couldn't be kept,
    /// and why.
    Unkept(String),
}

impl Seen {
    /// The file the lowerings are kept in, beside what was seen.
    fn lowerings(&self) -> PathBuf {
        self.file.with_file_name("fences-lowered.json")
    }

    /// Whether `session` was never seen here: its id is not among
    /// what was seen, as that of one lowered is. False too where what
    /// was seen can't be told.
    pub fn unseen(&self, session: &str) -> bool {
        (self.lock().as_ref()).is_ok_and(|seen| !seen.contains_key(session))
    }

    /// Lowers `session` to none in what was seen, keeping `lowering`
    /// first, and keeps its id as seen in none.
    ///
    /// # Errors
    ///
    /// Where it was seen strictly fenced, where what was seen can't
    /// be told, and where the lowering or what was seen after it
    /// can't be kept: then what was seen stands as it was.
    pub fn lower(&self, session: &str, lowering: &Lowering) -> Result<(), Unlowered> {
        let mut held = self.lock();
        let seen = (held.as_mut()).map_err(|why| Unlowered::Untold(why.clone()))?;
        if seen.get(session) == Some(&Kind::Strict) {
            return Err(Unlowered::Strict);
        }
        let file = self.lowerings();
        let unkept = |error: io::Error| Unlowered::Unkept(error.to_string());
        let mut kept = read(&file).map_err(unkept)?;
        kept.push(Kept {
            session: session.to_owned(),
            lowered: lowering.clone(),
        });
        let from = kept.len().saturating_sub(KEPT_MOST);
        keep_lowerings(&file, &kept[from..]).map_err(unkept)?;
        let mut lowered = seen.clone();
        lowered.insert(session.to_owned(), Kind::None);
        keep(&self.file, &lowered).map_err(unkept)?;
        *seen = lowered;
        Ok(())
    }

    /// The newest lowering kept of `session`, where it is seen in
    /// none still: none where it was never lowered, where it was seen
    /// fenced since, and where either file can't be read.
    pub fn lowered(&self, session: &str) -> Option<Lowering> {
        let held = self.lock();
        let seen = held.as_ref().ok()?;
        if seen.get(session) != Some(&Kind::None) {
            return None;
        }
        let kept = read(&self.lowerings()).ok()?;
        let newest = kept.into_iter().rev().find(|one| one.session == session);
        newest.map(|one| one.lowered)
    }
}

/// The lowerings `file` keeps, oldest first: none where it doesn't
/// exist yet.
fn read(file: &Path) -> io::Result<Vec<Kept>> {
    match fs::read(file) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Writes `kept` to `file` whole, beside it first and renamed into
/// place, so a reader never finds it half written.
fn keep_lowerings(file: &Path, kept: &[Kept]) -> io::Result<()> {
    let beside = file.with_extension("json.new");
    fs::write(&beside, serde_json::to_vec(kept)?)?;
    fs::rename(&beside, file)
}
