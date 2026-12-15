//! A session's entries asked at the worker socket, by a session
//! that runs as another account than its node and so opens no
//! socket of the node's own: it is read the entries of a session
//! it started, as one that asks at the node's own socket is
//! ([`crate::node::entries`]), and of no other.
//!
//! The node takes no word of the asker's for which session asks.
//! The kernel names the process, the node's record of holds names
//! the hold that process runs in, the node lists one session in
//! that hold, and the node's own record of which session each hold
//! is for must keep that session alone there: a presence says its
//! own id, so a hold that has said two is read to neither. The
//! session so proved is judged by the book of starts and takes the
//! turns a session that asks at the node's own socket takes. The
//! fence its hold was started in is not weighed: a strict hold is
//! read what a session it began anew wrote.

use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::Shared;
use super::{own, reads, sprout};
use crate::store::Store;
use crate::wire::Entries;

/// The hold the process `client` runs in and the one session this
/// node proves asks from it.
///
/// # Errors
///
/// What [`own::asker_record`] refuses an asker in no hold with;
/// that the node lists no session in that hold, or more than one;
/// or that its own record doesn't keep the one listed alone there.
/// Each of the three ends on whose quest to ask.
fn asking<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
) -> Result<(String, String), String> {
    let hold = own::asker_record(&shared.held, client, &shared.processes)?.id;
    let session = sprout::listed_in(shared, &hold).map_err(|several| {
        if several {
            format!(
                "more than one session is listed in {hold}, so which of them reads can't be \
                 told; ask that session's quest for them"
            )
        } else {
            format!(
                "no session is listed in {hold}, so none is there to read a session's \
                 entries; ask that session's quest for them"
            )
        }
    })?;
    if !shared.in_holds.sits_alone(&session.id, &hold) {
        return Err(format!(
            "this node's record doesn't say session {} stands alone in {hold}, so it reads no \
             session's entries here; ask that session's quest for them",
            session.id
        ));
    }
    Ok((hold, session.id))
}

/// Answers the entries `asked` names on the connection they were
/// asked on, to its end: a refusal where no session is proved to
/// ask ([`asking`]), and else what the node's own socket answers
/// that session, line for line. The log says which hold asks for
/// which session's entries once the ask is begun, each line about
/// once a minute, and nothing of an ask refused: a session names
/// what it likes, so a line for each name would be the asker's to
/// fill the log by, where one begun names a session in an id's
/// shape that the book or the record knows.
pub(super) async fn keep<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Entries,
    lines: Lines<BufReader<OwnedReadHalf>>,
    writing: OwnedWriteHalf,
) {
    let asking = asking(shared, client);
    let line = asking.as_ref().ok().map(|(hold, _)| {
        format!(
            "the session in {hold} asks for session {}'s entries",
            asked.session
        )
    });
    let asking = asking.map(|(_, session)| session);
    let begun = || line.into_iter().for_each(reads::told);
    crate::node::entries::hand_on_as(shared, asking, asked, (lines, writing), begun).await;
}
