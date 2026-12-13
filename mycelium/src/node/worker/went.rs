//! How the hold a presence stood for went, as the log says it where
//! a look lets that presence go ([`super::stands`]).
//!
//! The log said one line for every such end, that the hold had
//! «ended or parked», and named no hold. A holder killed where it
//! stands writes nothing, so whoever keeps the machine read that a
//! presence went, and not that a park had lost its holder nor which
//! hold it was. The line names the hold and says which of four it
//! was, by what the look read and what lies beside the hold after.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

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
/// so nothing kept the presence. Else an end was asked of it, where
/// the mark of one lies beside it. Else it ended, where neither its
/// record nor its socket lies in `held`, as a holder leaves the
/// hold it ends; and where one of them does, or can't be looked
/// for, no holder the node finds runs for it, as after its holder
/// was killed. A wake that names no hold is said as every end was.
fn how(held: &Path, wake: Option<&str>, parked: &HashSet<String>) -> String {
    let id = wake.and_then(|wake| Path::new(wake).file_stem()?.to_str());
    let Some((wake, id)) = wake.zip(id) else {
        return "the hold it ran in has ended or parked".to_owned();
    };
    if parked.contains(wake) {
        return format!("the hold it ran in, {id}, has parked");
    }
    if fs::symlink_metadata(crate::hold::ending(held, id)).is_ok() {
        return format!("an end was asked of the hold it ran in, {id}");
    }
    match crate::hold::lies(held, id) {
        Ok(false) => format!("the hold it ran in, {id}, has ended"),
        Ok(true) | Err(_) => {
            format!("the hold it ran in, {id}, has no holder this node finds running")
        }
    }
}
