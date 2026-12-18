//! The hour's moves a worker machine's session asks for, on the
//! worker socket, since such a session runs as an account whose
//! folders hold none of what `mycelium timings --moves` reads
//! ([`crate::moves::asked`]).
//!
//! The node asks the machine that made this one, over the link
//! that reaches it now, which holds every machine's lines and
//! answers them written. Where that machine can't be asked (it
//! runs a build from before the ask, no link reaches it, it
//! answers nothing in time, or this node reads no machine as its
//! maker) the node answers the moves it holds itself and says in
//! one sentence that they are its own and why, so a session never
//! reads silence as an hour in which nothing moved.
//!
//! It is a read of the realm, so a hold is weighed as for any
//! other ([`reads::reader`]) before anything is asked or read: a
//! strict hold is told nothing here it couldn't read before. The
//! node asks only as a session asks, and keeps nothing between
//! asks.

use tokio::net::unix::OwnedWriteHalf;

use super::super::{Shared, write};
use super::reads;
use crate::link::starts::Asks;
use crate::moves::asked::{Asked, is_from_before};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// What an ask of the hour's moves is refused with on a connection
/// that holds a presence: it is kept for its session's lines, and
/// an answer of every move would come between them.
pub(super) const OPENS: &str = "the hour's moves are asked on a connection of their own";

/// Answers on `writing` a connection whose first ask is `asked`, of
/// the hour's moves, for the process `client` ([`moves`]).
pub(super) async fn answer<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Asked,
    mut writing: OwnedWriteHalf,
) {
    let reply = moves(shared, client, asked).await;
    // A session that hung up already hears nothing either way.
    let _ = write(&mut writing, &reply).await;
}

/// The moves of the hours `asked` says, for the session in the hold
/// the process `client` runs in: what the machine that made this
/// one answers, held to what an answer of this build holds
/// ([`crate::moves::asked::Said::bounded`]), or this node's own
/// where that machine can't be asked, saying so. A refusal of that
/// machine's that says more than that it is from before the ask is
/// passed on as it said it.
async fn moves<S: Store>(shared: &Shared<S>, client: (i32, Option<u64>), asked: Asked) -> Reply {
    let here = &shared.machine;
    let (hold, _) = reads::reader(shared, client)?;
    if asked.from.is_some() {
        return Err(format!(
            "{here}'s worker socket takes an ask of the hour's moves from a session, and \
             this one says the machine it comes from, which only a link's end says; ask \
             again leaving `from` out"
        ));
    }
    if !asked.within() {
        return Err(asked.past(here));
    }
    let hours = asked.hours;
    let own = "so these are the moves";
    let maker = match shared.reads_its_maker() {
        Ok(maker) => maker,
        Err(why) => {
            let why = format!(
                "{here} reads no machine as the one that made it, {own} its own node holds \
                 and no other machine's: {why}"
            );
            return alone(shared, hours, why).await;
        }
    };
    said!("{hold} asks {maker}, which made {here}, of the moves it holds over {hours} hours");
    let began = tokio::time::Instant::now();
    let unasked = match shared.asks.moves_of(&maker, hours).await {
        Ok(Ok(Response::Moves(mut said))) if said.bounded() => {
            said!("{maker} said {} moves to {hold}", said.moves.len());
            said.by.clone_from(&maker);
            (said.alone, said.why) = (false, None);
            return Ok(Response::Moves(said));
        }
        Ok(Ok(_)) => {
            said!("{maker} answered {hold}'s ask of its moves with what is passed on to none");
            return Err(format!(
                "{maker}, which made {here}, answered an ask of the moves it holds with \
                 something else, or with more than an answer holds, so none of it is \
                 printed; ask again"
            ));
        }
        Ok(Err(why)) if is_from_before(&maker, &why) => format!(
            "{maker}, which made {here}, runs a node from before this ask, {own} {here}'s \
             own node holds and no other machine's"
        ),
        Ok(Err(why)) => {
            said!("{maker} refused {hold}'s ask of the moves it holds: {why}");
            return Err(why);
        }
        Err(unsent) if unsent.sent && began.elapsed() >= Asks::MOVES_ANSWERED_WITHIN => format!(
            "{maker}, which made {here}, was asked and answered nothing in {} s, {own} \
             {here}'s own node holds and no other machine's",
            Asks::MOVES_ANSWERED_WITHIN.as_secs()
        ),
        Err(unsent) => format!(
            "{maker}, which made {here}, wasn't reached, {own} {here}'s own node holds and \
             no other machine's: {}",
            unsent.why
        ),
    };
    said!("{hold}'s ask of the moves {maker} holds is answered with this node's own: {unasked}");
    alone(shared, hours, unasked).await
}

/// The moves this node itself holds over the last `hours`, said as
/// its own and no other machine's, for the reason `why`.
async fn alone<S: Store>(shared: &Shared<S>, hours: u16, why: String) -> Reply {
    let mut said = shared.moves_held(hours).await?;
    (said.alone, said.why) = (true, Some(why));
    Ok(Response::Moves(said))
}
