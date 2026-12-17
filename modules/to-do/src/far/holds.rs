//! Which session has each hypha loaded, as the node's sessions say it
//! in their presence, so his done on a to-do whose session has ended is
//! owed the one that took its hypha up (acts/passed.rs).
//!
//! A session holds the hypha its presence says it has loaded, on this
//! machine or another, while it hasn't ended and its machine is in
//! reach. A parked one holds it too, since it only sleeps, but one
//! that runs comes before it, and of two alike the first by the node's
//! key. The hypha's name and the address are the session's own words,
//! held to a name's and an address's shape, so this tells apart
//! sessions that say different ones and no more: one that says
//! another's hypha is handed a done on a to-do it never held, which
//! its harness tells it of and which settles nothing there.
//!
//! Only a session whose presence names the to-dos it still holds
//! (`toDosHeld`, far/kept.rs) holds a hypha here, whatever it names. A
//! harness from before that naming may be one from before it took a
//! done on a to-do it doesn't hold, which it marks lost at his side,
//! and every harness that names them takes one. So a session that
//! doesn't is passed nothing, and his done rests on for the next.

use serde_json::Value;

use super::{NAME_MOST, ended, loaded, names, shaped, text_at};
use crate::acts::Holds;

/// Which of `sessions`, the node's records, has each hypha loaded: the
/// address it goes by, by the hypha's name.
pub(super) fn of<'a>(sessions: impl Iterator<Item = &'a Value>) -> Holds {
    let held = |session: &'a Value| {
        let (address, hypha) = (text_at(session, "/address"), loaded(session));
        let reached = !ended(session) && text_at(session, "/state") != "unreachable";
        let takes = session
            .pointer("/presence/toDosHeld")
            .is_some_and(Value::is_array);
        let said = takes && shaped(address) && !hypha.is_empty() && names(hypha, NAME_MOST);
        let parked = text_at(session, "/presence/state") == "parked";
        (reached && said).then_some((parked, hypha, address))
    };
    let mut held: Vec<(bool, &str, &str)> = sessions.filter_map(held).collect();
    // Stable, so of two that run alike the first by key stays first.
    held.sort_by_key(|(parked, _, _)| *parked);
    let mut holds = Holds::new();
    for (_, hypha, address) in held {
        holds
            .entry(hypha.to_owned())
            .or_insert_with(|| address.to_owned());
    }
    holds
}
