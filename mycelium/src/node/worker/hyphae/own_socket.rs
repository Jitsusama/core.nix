//! A hypha this node's index doesn't hold, asked for at the node's
//! own socket by a session in a hold here. Where a machine's node
//! serves no worker socket, a laptop's among them, its sessions ask
//! the node's own socket, and the realm bounds a read there as it
//! does at a worker's. So a node that hangs from no machine asks
//! the machines a link of its reaches by the round a worker
//! socket's reader has asked ([`beside_alone`]): the same machines,
//! the same bounds and the same minute's memory of a round that
//! found none, and the answer says which machine's copy was read.
//!
//! Who asks is judged as this socket judges any asker
//! ([`held_asker`]), and never by the fence the node said it started
//! a hold in alone: where sessions run as the node's own account,
//! that account may write what says it. Every other asker is
//! answered as it always was, from this node's own store alone: the
//! person's own login, a strict agent, a process in no hold, and the
//! end of a link, which names who asked and whose ask no machine
//! passes on.

use super::super::super::Shared;
use super::super::super::hyphae::Holding;
use super::super::{Said, own};
use super::{Hung, One, beside_alone, hung_for};
use crate::declared::Kind;
use crate::store::Store;
use crate::wire::{By, Hypha, Reply, Response};

/// The hold here that the process asking at this node's own socket
/// runs in, where other machines are asked for it: it is judged an
/// agent in a fence looser than the strict one, as any asker at
/// this socket is, by the sessions that claim it
/// ([`Shared::judged_noting`]); it is still the process that
/// connected, and runs in one hold the node keeps and no more
/// ([`own::asker_hold`]); and the node said no strict fence it
/// started that hold in. None for any other asker, and where who
/// asks can't be told.
pub(super) async fn held_asker<S: Store>(shared: &Shared<S>) -> Option<String> {
    let pid = shared.client?;
    let ((by, ..), _) = shared.judged_noting().await.ok()?;
    if !matches!(by, By::Agent(fence) if fence < Kind::Strict) {
        return None;
    }
    let client = (pid, shared.client_started);
    let held = own::asker_hold(&shared.held, client, &shared.processes).ok()?;
    (crate::hold::fenced_in(&shared.held, &held) != Some(Kind::Strict)).then_some(held)
}

/// What the machines beside this node answer for the hypha `quest`,
/// and its `document` where one is named, asked for at the node's
/// own socket: for a session in a hold here ([`held_asker`]), of a
/// hypha the node's index doesn't hold, where the node hangs from
/// no machine and a link reaches one ([`hung_for`]). The index is
/// read before anyone is judged, so a hypha it holds costs its
/// asker no look at who asks. None where this node answers as it
/// always did, which every other ask is.
pub(in crate::node) async fn asked_beside<S: Store>(
    shared: &Shared<S>,
    quest: &str,
    document: Option<&str>,
) -> Option<Reply> {
    if matches!(shared.hyphae.holding(quest), Holding::Held(_)) {
        return None;
    }
    let Ok(Some(Hung::FromNone)) = hung_for(shared, quest).await else {
        return None;
    };
    let held = held_asker(shared).await?;
    let by = format!("the session in {held}");
    let said = match beside_alone(shared, (&held, &by), quest, document).await? {
        Ok(said) => said,
        Err(why) => return Some(Err(why)),
    };
    // A round says a hypha and the machine that answered it, and
    // nothing else.
    let Said::Hypha(One {
        record,
        document,
        from: Some(from),
        ..
    }) = said
    else {
        return None;
    };
    Some(Ok(Response::hypha_from(Hypha { record, document }, from)))
}
