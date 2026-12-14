//! The steers that wake a worker's parked session, told to the holder
//! of the hold it parks in.
//!
//! A parked program's holder wakes it as a steer lands in an inbox
//! the program named, in a file beside its hold
//! ([`crate::hold::steering`]). That watch is all that wakes a
//! session for a steer a link carried to its machine, since the far
//! end of a link writes the inbox and nothing else. A worker's
//! session can't write the file: the folder of holds is its node's
//! alone. So its node writes it, as it marks the hold parked for the
//! same reason ([`super::park`]): before the program quits, so its
//! holder reads it as the park begins.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::super::Shared;
use crate::hold::steering::Steers;
use crate::store::Store;

/// The steer inbox under `root` of each address `session` is judged
/// by, of those its presence `body` lists
/// ([`crate::forage::judged_by`]), as a steer is delivered to it
/// ([`crate::steer::Steer::deliver`]): in capitals. A presence is its
/// session's own word, so the one rule every reader of that list
/// keeps is kept here: what it passes over, a name of another shape,
/// which could lead out of `root`, or one past the most it keeps,
/// names no inbox.
fn inboxes(root: &Path, session: &str, body: &Value) -> Vec<PathBuf> {
    let listed = body.get("addresses").unwrap_or(&Value::Null);
    (crate::forage::judged_by(session, listed).iter())
        .map(|name| root.join(name.to_ascii_uppercase()))
        .collect()
}

/// Tells the holder of the hold `id` which steers wake the session
/// that presents in it, the one whose presence this node named that
/// hold's wake to: the inbox of each address it is judged by, and the
/// steers its harness would name ([`Steers::said_for`]). Where no
/// session presents there, or it lists no address, what an earlier
/// one left is taken away, so the hold is woken for no steer of
/// another's. A file
/// that can't be written or taken away is said in the log and holds
/// no park up: the session then wakes for a message alone.
pub(super) fn tell<S: Store>(shared: &Shared<S>, id: &str) {
    let file = crate::hold::steers(&shared.held, id);
    let wake = crate::hold::wake(&shared.held, id);
    let presents = (shared.store.presences().into_iter()).find(|one| {
        one.elsewhere.is_none()
            && one.body.get("ended").is_none_or(Value::is_null)
            && one.body.get("wake").and_then(Value::as_str) == wake.to_str()
    });
    let inboxes = presents.map_or_else(Vec::new, |one| {
        inboxes(&shared.steers, &one.session, &one.body)
    });
    let told = if inboxes.is_empty() {
        match fs::remove_file(&file) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    } else {
        Steers::said_for(inboxes).write(&file)
    };
    if let Err(error) = told {
        said!("{id}, held here, couldn't be told which steers wake its session: {error}");
    }
}
