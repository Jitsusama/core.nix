//! The parks a harness marked whose holder runs no more.
//!
//! A session parked in a hold says so in its presence, and its
//! harness marks the park where the node's account reads it. A
//! holder killed where it stands takes neither away, and nothing is
//! left to read the wake file that marker names: a steer finds no
//! wake for such a session, and a start brings it back as one that
//! ended ([`crate::steer::wake_among`]). How the node says a session
//! stands goes by the same reading of the same holders, so no peer
//! is told of a park that nothing would wake.
//!
//! Nothing is written or taken away here: the marker and the
//! presence are the session's account's, and the reading is made
//! again at each telling.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use crate::hold::{self, Held};
use crate::steer;

/// The sessions the harness marked parked in `parked`
/// ([`crate::node::standing::parked`]), less each whose marker names
/// the wake file of a hold beside `held` that no holder this node
/// finds running reads. Every other marker keeps its session: one
/// that names any other file, as a host's, one not read as this
/// account's own word ([`crate::wake::parked`]), and one whose
/// folder of holds can't be listed, which says nothing of its
/// holders, where reading it as none running would say every park in
/// it closed at one failed listing. Each folder is listed once
/// however many markers name it, and none where no marker lies.
pub(super) fn marked(parked: &Path, held: &Path) -> HashSet<String> {
    let mut ids = crate::node::standing::parked(parked);
    if ids.is_empty() {
        return ids;
    }
    let mut folders: HashMap<&Path, Option<Vec<Held>>> = HashMap::new();
    let markers = crate::wake::parked(parked, None);
    for one in &markers {
        let Some((folder, id)) = steer::holder_of(&one.wake, held) else {
            continue;
        };
        let holders = folders
            .entry(folder)
            .or_insert_with(|| fs::read_dir(folder).is_ok().then(|| hold::held(folder)));
        let gone = (holders.as_ref())
            .is_some_and(|holders| steer::its_holder_among(id, holders).is_none());
        if gone && hold::is_an_id(id) && ids.remove(&one.session) {
            say(&one.session, &one.wake, id);
        }
    }
    ids
}

/// Says in the log that the park of `session` is read as ended, its
/// hold `id` having no holder found running, once for each wake file
/// while this process runs, since how sessions stand is told again
/// and again and nothing else says which hold lost its holder.
fn say(session: &str, wake: &Path, id: &str) {
    static SAID: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);
    let first = SAID
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(wake.to_owned());
    if first {
        said!(
            "{}'s park is read as ended: the hold it parked in, {id}, has no holder this node \
             finds running",
            session.escape_debug()
        );
    }
}
