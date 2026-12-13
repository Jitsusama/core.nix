//! How the hold a presence stood for went, as the log says it where
//! a look lets that presence go ([`super::stands`]).
//!
//! A holder killed where it stands writes nothing, so this line is
//! where whoever keeps the machine reads that a park lost its holder,
//! and which hold it was. It names the hold and says which of five
//! it was, by what the look read and what lies beside the hold
//! after: one of them, that what the hold left couldn't be looked
//! for, so that nothing is said of a hold that nothing read.

use std::collections::HashSet;
use std::path::Path;
use std::{fs, io};

/// Says in the log that the presence of `session`, which stood since
/// its connection closed, is let go, and how the hold `wake` wakes
/// went: one kept in `held` that a look found neither living nor,
/// among `parked`, keeping that presence.
pub(super) fn say(session: &str, held: &Path, wake: Option<&str>, parked: &HashSet<String>) {
    let how = how(held, wake, parked);
    said!(
        "a worker's presence of {session}, which stood since its connection closed, is let \
         go: {how}"
    );
}

/// How the hold `wake` wakes went. It parked, where the look read it
/// among `parked`: its session's last word was not that it parked,
/// so nothing kept the presence. Else it is said by what it left in
/// `held` ([`left`]), and where that can't be looked for, by that
/// and the cause. A presence stands only for a hold its wake names,
/// so the words for a wake that names none are said of no presence
/// this module stands.
fn how(held: &Path, wake: Option<&str>, parked: &HashSet<String>) -> String {
    let id = wake.and_then(|wake| Path::new(wake).file_stem()?.to_str());
    let Some((wake, id)) = wake.zip(id) else {
        return "the hold it ran in has ended or parked".to_owned();
    };
    if parked.contains(wake) {
        return format!("the hold it ran in, {id}, has parked");
    }
    match left(held, id) {
        Ok(Left::EndAsked) => format!("an end was asked of the hold it ran in, {id}"),
        Ok(Left::Nothing) => format!("the hold it ran in, {id}, has ended"),
        Ok(Left::Unheld) => {
            format!("the hold it ran in, {id}, has no holder this node finds running")
        }
        Err(error) => format!("what the hold it ran in, {id}, left can't be looked for: {error}"),
    }
}

/// What a hold no look found living left where it was kept.
enum Left {
    /// The mark of an end asked of it.
    EndAsked,
    /// Neither its record nor its socket, as a holder leaves the hold
    /// it ends.
    Nothing,
    /// Its record or its socket and no holder the node finds running
    /// for it, as after its holder was killed.
    Unheld,
}

/// What the hold `id` left in `held`, the mark of an end asked read
/// first. Any of the three that can't be looked for, as where `held`
/// can't be searched, is the error: what is absent and what is
/// unread are told apart, since they say different things of a
/// holder.
fn left(held: &Path, id: &str) -> io::Result<Left> {
    match fs::symlink_metadata(crate::hold::ending(held, id)) {
        Ok(_) => return Ok(Left::EndAsked),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    Ok(if crate::hold::lies(held, id)? {
        Left::Unheld
    } else {
        Left::Nothing
    })
}
