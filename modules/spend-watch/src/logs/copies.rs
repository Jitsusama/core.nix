//! Whether a log is a copy pi carried a session into, and whether its
//! parent is here to count what was copied. A copy's turns before its
//! header are its parent's, so they're counted once, by the parent, when
//! the parent's log is found where this machine would read it or the
//! history already holds any of the parent's turns from before the fork,
//! read from any machine's logs; a parent the history knows only by its
//! header isn't enough, since that says nothing was spent. Which is
//! decided for the session, not for one log of it: two copies of a
//! session, or one gone on elsewhere without its parent, would otherwise
//! each count the parent's turns again.
//!
//! One parent is no session's log at all: a snapshot taken for the fork
//! itself, named `.fork-` and the fork's own id, and gone once the fork
//! was made of it. No log ever lands at that name. Where the snapshot is
//! named in the folder this machine's own log of the fork lies in, the
//! fork was made here: the snapshot was taken of a log here, which is
//! read as any is, so what the fork copied is counted there and the fork
//! is taken as carried. Home's history held fourteen such forks of
//! 1 December 2026, waiting eleven days on, every turn each had copied
//! held under another session too. A log of the same session brought
//! back from a machine it went on at takes what this machine's own log
//! decided, so what it copied isn't counted again. A fork whose snapshot
//! is named in another folder was made elsewhere and carried in: the log
//! it was taken of was never read here, so it waits as any copy does and
//! loses nothing. Two machines that keep their sessions under one path
//! can't be told apart this way: a fork carried from one to the other
//! reads as made there, and what was spent before it is lost; none is
//! known.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// Whether a header is that of a log pi carried a session into, from a
/// parent whose log is still there to count what was copied. A log
/// brought from another machine names its parent by that machine's path,
/// so its parent is looked for where that machine's sessions are brought,
/// in the same project folder under the same name. `counted` says whether
/// what it copied is known to be counted already: the history holds any
/// of the parent's turns from before the fork, or the parent is a
/// snapshot taken for the fork on this machine (`taken_beside`).
pub fn carried(header: &Value, brought: Option<&Path>, counted: bool) -> bool {
    parent(header).is_some_and(|parent| counted || here(Path::new(parent), brought).is_file())
}

/// Whether the parent a header names is a snapshot taken for the fork
/// itself, in the folder one of `logs` lies in: a file named `.fork-` and
/// the id the header says is its own, beside a log this machine wrote for
/// that session. A snapshot named for another fork is a log that isn't
/// here, and one named in another folder was taken on another machine.
pub fn taken_beside<'a>(header: &Value, logs: impl IntoIterator<Item = &'a Path>) -> bool {
    let own = header.get("id").and_then(Value::as_str).unwrap_or("");
    let Some(snapshot) = parent(header).map(Path::new) else {
        return false;
    };
    let named_for_it = !own.is_empty()
        && snapshot
            .file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(|stem| stem.strip_prefix(".fork-"))
            == Some(own);
    let folder = snapshot.parent();
    named_for_it && folder.is_some() && logs.into_iter().any(|log| log.parent() == folder)
}

/// The session a header names as its parent, by its log's name: pi names
/// a log for when it began and the session it holds, joined by an
/// underscore.
pub fn parent_id(header: &Value) -> Option<String> {
    let stem = Path::new(parent(header)?).file_stem()?.to_str()?;
    let id = stem.rsplit_once('_').map_or(stem, |(_, id)| id);
    (!id.is_empty()).then(|| id.to_owned())
}

/// Whether a log names a parent that isn't here or held yet. Logs arrive
/// in whatever order whatever brings them keeps, so a copy can land before
/// its parent, and one of this machine's can be a fork of a session whose
/// log is only ever brought; it's read whole meanwhile and checked again
/// on each pass, to be read again for its own turns once the parent lands.
pub fn awaits_parent(header: &Value, brought: Option<&Path>, counted: bool) -> bool {
    parent(header).is_some() && !carried(header, brought, counted)
}

/// The parent a session's header names, if it names one.
fn parent(header: &Value) -> Option<&str> {
    if header.get("type").and_then(Value::as_str) != Some("session") {
        return None;
    }
    header.get("parentSession").and_then(Value::as_str)
}

/// Where a parent a log names is on this machine: where it says, or, for
/// a brought log, its project folder and name under the brought sessions.
fn here(parent: &Path, brought: Option<&Path>) -> PathBuf {
    let Some(brought) = brought else {
        return parent.to_path_buf();
    };
    let name = parent.file_name().unwrap_or_default();
    match parent.parent().and_then(Path::file_name) {
        Some(project) => brought.join(project).join(name),
        None => brought.join(name),
    }
}
