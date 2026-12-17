//! A session's entries asked at the worker socket, by a session
//! that runs as another account than its node and so opens no
//! socket of the node's own: it is read as one that asks at the
//! node's own socket is ([`crate::node::entries`]), by the fence
//! its hold was started in.
//!
//! The node takes no word of the asker's for which session asks
//! or how it is fenced. The kernel names the process, the node's
//! record of holds names the hold that process runs in, and the
//! node lists one session in that hold. Where the node itself says
//! it started that hold looser than strict
//! ([`sprout::said_looser`]), that session is read the entries of
//! any session this node's record keeps: a worker machine's
//! sessions are the person's, of one realm, and a cell that reads
//! no other's talk can judge none of its work. Which of two
//! sessions a hold has said asks then changes nothing but whose
//! turns the ask takes. A hold the node says is strict, and one it
//! said no fence of, is read what a session it began anew wrote
//! and no more, as before: there the node's own record of which
//! session each hold is for must keep that session alone in its
//! hold, since a presence says its own id and a hold that has
//! said two is read to neither, and the session so proved is
//! judged by the book of starts. Either takes the turns a session
//! that asks at the node's own socket takes.
//!
//! The log says which hold asks for whose entries of an ask begun,
//! and of one refused the hold alone, counted
//! ([`crate::node::entries::Turns`]): a session names what it
//! likes, so no name it asks for is written there unless the book
//! or the record knows it.

use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::Shared;
use super::{own, reads, sprout};
use crate::node::entries::Reads;
use crate::store::Store;
use crate::wire::Entries;

/// The one session this node proves asks from `hold`, the hold
/// its asker's process runs in, and which sessions' entries it is
/// read: any session's where this node says it started `hold`
/// looser than strict, and else those of a session it started.
///
/// # Errors
///
/// That the node lists no session in that hold, or more than one;
/// or, of a hold it doesn't say it started looser than strict,
/// that its own record doesn't keep the one listed alone there.
/// Each of the three ends on whose quest to ask.
fn asking<S: Store>(shared: &Shared<S>, hold: &str) -> Result<(String, Reads), String> {
    let session = sprout::listed_in(shared, hold).map_err(|several| {
        if several {
            format!(
                "more than one session is listed in {hold}, so which of them reads can't be \
                 told; ask that session's hypha for them"
            )
        } else {
            format!(
                "no session is listed in {hold}, so none is there to read a session's \
                 entries; ask that session's hypha for them"
            )
        }
    })?;
    if sprout::said_looser(shared, hold).is_ok() {
        return Ok((session.id, Reads::Any));
    }
    if !shared.in_holds.sits_alone(&session.id, hold) {
        return Err(format!(
            "this node's record doesn't say session {} stands alone in {hold}, so it reads no \
             session's entries here; ask that session's hypha for them",
            session.id
        ));
    }
    Ok((session.id, Reads::ItsStarts))
}

/// Answers the entries `asked` names on the connection they were
/// asked on, to its end: what [`own::asker_record`] refuses an
/// asker in no hold with, a refusal where no session is proved to
/// ask from its hold ([`asking`]), and else what the node's own
/// socket answers that session, line for line. The log says which
/// hold asks for which session's entries once the ask is begun,
/// each line about once a minute. Of an ask refused it names the
/// hold alone and counts
/// ([`crate::node::entries::Turns`]), so a name a session makes up
/// is never written there and no hold fills the log by asking; of
/// an asker in no hold, or in one whose id is in no id's shape, it
/// says nothing.
pub(super) async fn keep<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Entries,
    lines: Lines<BufReader<OwnedReadHalf>>,
    writing: OwnedWriteHalf,
) {
    let hold = own::asker_record(&shared.held, client, &shared.processes).map(|held| held.id);
    let asking = hold.clone().and_then(|hold| asking(shared, &hold));
    let session = asked.session.clone();
    let ended = |begun: bool| match (hold, begun) {
        (Ok(hold), true) => reads::told(format!(
            "the session in {hold} asks for session {session}'s entries"
        )),
        (Ok(hold), false) => shared.entering.refused.count(&hold),
        (Err(_), _) => {}
    };
    crate::node::entries::hand_on_as(shared, asking, asked, (lines, writing), ended).await;
}
