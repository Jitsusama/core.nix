//! A row of the folder's back for a raising alone, where nobody could
//! tell its session his done (DM2UB0, 2026-12-18: such a row says why,
//! and each such return is one line of the journal).
//!
//! His done on a to-do of the folder's is owed the session that says
//! it, and stands through a raising until a session took it
//! (acts/home.rs). Where nobody can be told, the daemon following no
//! node, the session giving no address and name or running without
//! the to-do's hypha loaded, the row comes back as it always did, and
//! its record's `joel` says `untold`. That
//! return is a rising like any after his done, `again`, so a surface
//! rings for it as for one; its `rose` says `untold` beside, so the
//! row can say why a thing he did is asked again, and the journal is
//! told of each, once, so the returns can be counted: a row back so
//! that leaves now and rises again under that raising, as one not
//! ready for a while, is the return it was.

use super::{Before, Entry};

/// When the to-do told as `before` was raised, where it was back
/// from his done already: no word of his stood on it. Rising again
/// under that raising, as one that was not ready and is, it is the
/// return it was and no new one.
pub(super) fn borne(before: &Before) -> Option<String> {
    let (Before::Stood(was) | Before::Renamed(_, was)) = before else {
        return None;
    };
    was.word.is_none().then(|| was.raised.clone())
}

/// What the journal is told as `entry` rises for a raising nobody
/// could tell its session his done before; none where its rising is
/// no such one, or it was back for that raising already (`bore`).
pub(super) fn returned(entry: &Entry, bore: Option<&str>) -> Option<String> {
    entry.rose.as_ref().filter(|rose| rose.untold)?;
    (bore != Some(entry.raised.as_str())).then(|| {
        format!(
            "<5>{} waits on the person again though the person marked it done: {} raised \
             it anew, and the to-do daemon had no way to tell that session the done, so \
             the done stands no longer",
            entry.named, entry.by
        )
    })
}
