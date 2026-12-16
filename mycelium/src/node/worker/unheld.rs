//! The parks a harness marked whose holder runs no more.
//!
//! A session parked in a hold says so in its presence, and its
//! harness marks the park where the node's account reads it. A
//! holder killed where it stands takes neither away, and nothing is
//! left to read the wake file that marker names: a steer finds no
//! wake for such a session, and a start brings it back as one that
//! ended ([`crate::steer::wake_among`]). How the node says a session
//! stands goes by the one judge of a hold that lost its holder
//! ([`crate::hold::unheld`]), so no peer is told of a park that
//! nothing would wake.
//!
//! Nothing is written or taken away here: the marker and the
//! presence are the session's account's, and the reading is made
//! again whenever the parks are read ([`super::parks`]).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

use crate::hold::unheld::Listed;

/// The sessions the harness marked parked in `parked`
/// ([`crate::node::standing::parked`]), less each whose marker names
/// the wake file of a hold beside `held` that has lost its holder
/// ([`Listed::lost`]). Every other marker keeps its session: one
/// that names any other file, as a host's, one not read as this
/// account's own word ([`crate::wake::parked`]), and one whose
/// folder of holds can't be read. Each folder is listed once in
/// `listed` however many markers name it, and none where no marker
/// lies.
pub(super) fn marked(parked: &Path, held: &Path, listed: &mut Listed) -> HashSet<String> {
    let mut ids = crate::node::standing::parked(parked);
    if ids.is_empty() {
        return ids;
    }
    let markers = crate::wake::parked(parked, None);
    let mut ended = Vec::new();
    for one in &markers {
        if let Some(id) = listed.lost(&one.wake, held)
            && ids.remove(&one.session)
            && unsaid(&one.wake)
        {
            ended.push((one.session.as_str(), id));
        }
    }
    say(ended);
    ids
}

/// Whether the park `wake` would wake has not been said in the log
/// as ended: so only of its first asking while this process runs,
/// since how sessions stand is told again and again.
fn unsaid(wake: &Path) -> bool {
    static SAID: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);
    SAID.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(wake.to_owned())
}

/// How many parks the log names of those one reading finds ended.
const NAMED_MOST: usize = 4;

/// Says in the log that each park of `ended`, a session and the hold
/// it parked in, is read as ended, its hold having no holder found
/// running, since nothing else says which hold lost its holder. The
/// parks one reading finds are one line: a node that starts among
/// many left by holders long gone said a line for each, forty-four
/// on one machine. More than one are counted, the first
/// [`NAMED_MOST`] by session named.
fn say(mut ended: Vec<(&str, &str)>) {
    ended.sort_unstable();
    match ended.as_slice() {
        [] => {}
        [(session, id)] => said!(
            "{}'s park is read as ended: the hold it parked in, {id}, has no holder this node \
             finds running",
            session.escape_debug()
        ),
        many => {
            let named: Vec<String> = (many.iter().take(NAMED_MOST))
                .map(|(session, id)| format!("{}'s in {id}", session.escape_debug()))
                .collect();
            let more = match many.len() - named.len() {
                0 => String::new(),
                more => format!(" and {more} more"),
            };
            said!(
                "{} parks are read as ended, each parked in a hold with no holder this node \
                 finds running: {}{more}",
                many.len(),
                named.join(", ")
            );
        }
    }
}
