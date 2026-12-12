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
//! was made of it. No log ever lands at that name, and the name says
//! nothing of the session the snapshot was taken of, so what counts the
//! fork's copies is asked of the history: a turn it copied, held under
//! another session as that session's own (`twins`). Where one is, the
//! log the snapshot was taken of was read here and the fork is taken as
//! carried; until one is, it waits as any copy does and loses nothing,
//! its source's log read later or never. Once it is taken so, that is
//! kept for its session, so a log of it read again from its start, or
//! brought back from a machine it went on at, counts none of what it
//! copied again. Home's history held fourteen such forks of 1 December
//! 2026, waiting eleven days on, every turn each had copied held under
//! another session too.
//!
//! Nothing on the disk is asked. A spend-watch of 12 December 2026 took
//! a fork as made here where the folder its snapshot is named in was a
//! folder on this machine, which a folder made, cleared away or moved
//! afterwards turned over: a fork carried in lost what it copied once
//! such a folder was made, and a fork made here was counted twice on a
//! history built anew once its folder had gone. A log held from then is
//! settled by that rule once more, as it was read under it, and by the
//! history alone from then on (`folder_here`).

use serde_json::Value;
use std::path::{Path, PathBuf};

/// Whether a header is that of a log pi carried a session into, from a
/// parent whose log is still there to count what was copied. A log
/// brought from another machine names its parent by that machine's path,
/// so its parent is looked for where that machine's sessions are brought,
/// in the same project folder under the same name. `counted` says whether
/// what it copied is known to be counted already: the history holds any
/// of the parent's turns from before the fork, or the parent is a
/// snapshot taken for the fork and another session holds what it copied
/// (`for_itself`). The disk is still asked one thing, each pass a log
/// waits: whether a file is at the path its parent is named by. No
/// snapshot is ever there once its fork was made, so a file that came
/// to be at that name would be taken as the parent landed.
pub fn carried(header: &Value, brought: Option<&Path>, counted: bool) -> bool {
    parent(header).is_some_and(|parent| counted || here(Path::new(parent), brought).is_file())
}

/// Whether the parent a header names is a snapshot taken for the fork
/// itself, wherever it is named: a file named `.fork-` and the id the
/// header says is its own. A snapshot named for another fork is a log
/// that isn't here, waited on as any.
pub fn for_itself(header: &Value) -> bool {
    let own = header.get("id").and_then(Value::as_str).unwrap_or("");
    !own.is_empty()
        && parent(header)
            .map(Path::new)
            .and_then(Path::file_stem)
            .and_then(|stem| stem.to_str())
            .and_then(|stem| stem.strip_prefix(".fork-"))
            == Some(own)
}

/// Whether the folder a header's parent is named in is a folder on this
/// machine: what a spend-watch of 12 December 2026 took a fork of a
/// snapshot as made here by. It is asked once of a log held from then
/// and of no other, since a folder made or gone afterwards turns it
/// over.
pub fn folder_here(header: &Value) -> bool {
    parent(header)
        .map(Path::new)
        .and_then(Path::parent)
        .is_some_and(Path::is_dir)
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
