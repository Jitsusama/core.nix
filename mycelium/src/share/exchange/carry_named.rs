//! What a carry's done file names beside it: its session's file, the
//! log that file was rolled from where it was, the bundle and patch
//! of each of its trees, and the archive of its quest's scratch. A
//! worker is sent a large file of a handover only where a carry it
//! needs names it so.

use std::collections::BTreeSet;
use std::io;

use serde::Deserialize;
use serde_json::Value;

use super::{DONE_LARGEST, Quest, Shared, read_short};

/// What a carry's done file says is beside it, of all it says.
#[derive(Deserialize)]
struct Carried {
    #[serde(default, rename = "sessionFile")]
    session_file: Option<String>,
    #[serde(default)]
    trees: Vec<CarriedTree>,
    /// The file it says holds its quest's scratch ([`file_said`]).
    #[serde(default, deserialize_with = "file_said")]
    scratch: Option<String>,
    /// The log it says its session's file was rolled from
    /// ([`file_said`]): a session leaves with a short log holding what
    /// it needs to go on, and the whole one follows it.
    #[serde(default, rename = "sessionParent", deserialize_with = "file_said")]
    session_parent: Option<String>,
}

/// The `file` that `said`, a done file's word of its quest's scratch
/// or of its session's parent, names, where that is text: none for a
/// word of any other shape, so a done file that says either otherwise
/// still names what its trees need.
fn file_said<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let said = crate::heard::word(said)?;
    Ok(said.get("file").and_then(Value::as_str).map(str::to_owned))
}

/// What a done file says of one tree is beside it.
#[derive(Deserialize)]
struct CarriedTree {
    #[serde(default)]
    bundle: Option<String>,
    #[serde(default)]
    patch: Option<String>,
}

/// The files the done file `done` of `quest` names beside it, or why it
/// names none: it is longer than [`DONE_LARGEST`], can't be read or
/// isn't a done file's JSON. It is read as a start's mark is, opened
/// without waiting and only where what was opened is a plain file that
/// short ([`read_short`]): a pipe under a done file's name, or one
/// grown since it was looked at, holds no read for a writer with the
/// ledger held, and names nothing. Each name is kept as the done file
/// says it, and a file is asked after by its own name alone, so one
/// said as a path names no file.
pub(super) fn names_read(quest: &Quest, done: &Shared) -> Result<BTreeSet<String>, String> {
    let unread = |error: io::Error| format!("can't be read ({error})");
    let seen = quest.seen_of(done).map_err(unread)?;
    if seen.is_some_and(|seen| seen.len > DONE_LARGEST) {
        return Err(format!(
            "is longer than the {DONE_LARGEST} bytes read of one"
        ));
    }
    // One that isn't here, or is reached through a link, reads as empty.
    let read = match seen {
        Some(_) => {
            let path = quest.path_of(done).map_err(unread)?;
            read_short(&path, DONE_LARGEST).ok_or_else(|| {
                format!("isn't a plain file of {DONE_LARGEST} bytes or fewer as it is read")
            })?
        }
        None => Vec::new(),
    };
    let carried: Carried = serde_json::from_slice(&read).map_err(|error| {
        let error = crate::declared::controls_escaped(&error.to_string());
        format!("isn't a done file's JSON ({error})")
    })?;
    let trees = carried.trees.into_iter();
    let named = trees.flat_map(|tree| [tree.bundle, tree.patch]);
    let beside = [
        carried.session_file,
        carried.session_parent,
        carried.scratch,
    ];
    Ok(named.chain(beside).flatten().collect())
}
