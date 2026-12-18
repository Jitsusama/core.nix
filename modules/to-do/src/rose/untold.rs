//! A row of the folder's back for a raising alone, where nobody could
//! tell its session his done (DM2UB0, 2026-12-18: such a row says why,
//! and each such return is one line of the journal).
//!
//! His done on a to-do of the folder's is owed the session that says
//! it, and stands through a raising until a session took it
//! (acts/home.rs). Where nobody can be told, the daemon following no
//! node or the session giving no address and name, the row comes back
//! as it always did, and its record's `joel` says `untold`. That
//! return is a rising like any after his done, `again`, so a surface
//! rings for it as for one; its `rose` says `untold` beside, so the
//! row can say why a thing he did is asked again, and the journal is
//! told of each, once, so the returns can be counted.

use super::{Before, Entry};

/// The token of the rising a to-do told as `before` bore, where it
/// bore one: a rising it still bears after is no new return.
pub(super) fn borne(before: &Before) -> Option<String> {
    let (Before::Stood(was) | Before::Renamed(_, was)) = before else {
        return None;
    };
    was.rose.as_ref().map(|rose| rose.at.clone())
}

/// What the journal is told as `entry` rises for a raising nobody
/// could tell its session his done before; none where its rising is
/// no such one, or is the one it `bore` already.
pub(super) fn returned(entry: &Entry, bore: Option<&str>) -> Option<String> {
    let rose = entry.rose.as_ref().filter(|rose| rose.untold)?;
    (bore != Some(rose.at.as_str())).then(|| {
        format!(
            "<5>{} waits on the person again though the person marked it done: {} raised \
             it anew, and the to-do daemon had no way to tell that session the done, so \
             the done stands no longer",
            entry.named, entry.by
        )
    })
}
