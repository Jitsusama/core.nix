//! A regrow a worker's session asks of its node: another session of
//! its machine, gone, begun again on its own conversation under a
//! new hold ([`crate::node::regrown`]).
//!
//! The ask names the session and nothing else, so what it can do is
//! what the node's own record says of that session: where it began,
//! and that a hold of it runs a program the one judge found not
//! presenting. Any hold here may ask it of any session here, but one
//! this node says it started strictly fenced, or says no fence of:
//! a session that reads strangers' text ends nobody's hold. The hold
//! is the one the asking process runs in, as the kernel names it,
//! and the cell said to the session regrown is the one session the
//! node lists in that hold, where it lists one. It is no sprout, and
//! is kept with a sprout's parts because it is asked as one is: from
//! a hold the node started, judged by that hold's fence.

use crate::declared::Kind;
use crate::node::Shared;
use crate::node::regrown::{Asks, STRICT};
use crate::store::Store;
use crate::wire::{Regrew, Regrow};

use super::super::super::write;
use super::super::{Said, own, reads};

/// Regrows the session `asked` names for the process `client`, as
/// this file opens by saying.
///
/// # Errors
///
/// Where the asker's hold can't be told, or this node says it runs
/// strictly fenced, says no fence of it or can't read its word of
/// it; and as [`Shared::regrow`] refuses.
async fn regrow<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Regrow,
) -> Result<Regrew, String> {
    let hold = own::asker_hold(&shared.held, client, &shared.processes)?;
    let fence = match reads::nodes_word(shared, &hold) {
        Ok(Some(fence @ (Kind::None | Kind::Fence))) => fence,
        Ok(Some(Kind::Strict) | None) => return Err(STRICT.to_owned()),
        Err(why) => {
            said!("the fence this node started {hold} in can't be read as it asks a regrow: {why}");
            return Err(format!(
                "the fence this node started {hold} in can't be read now, as this node's \
                 log says why, so it regrows none"
            ));
        }
    };
    let cell = super::listed_in(shared, &hold).ok();
    let by = Asks::Cell(fence, cell.map(|session| session.address));
    shared.regrow(&asked.session, None, by).await
}

/// Answers the regrow `asked` on the connection it was asked on:
/// the session regrown, or why none was.
pub(in crate::node::worker) async fn tell<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Regrow,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let reply = regrow(shared, client, asked)
        .await
        .map(|regrew| Said::Regrew(Box::new(regrew)));
    // An asker that hung up hears nothing.
    let _ = write(&mut writing, &reply).await;
}
