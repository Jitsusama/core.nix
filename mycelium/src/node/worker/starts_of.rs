//! A machine's starts a worker machine's session asks stopped,
//! resumed or listed, on the worker socket, since such a session has
//! no node socket of its own account to ask one at
//! ([`crate::starts_of`]).
//!
//! Where the person works, their own login or an agent shown
//! unfenced has this done at a machine that one made. A worker
//! machine starts every session in a fence, so none there is shown
//! unfenced: what stands for it is the node's own word that it
//! started the asking hold looser than strict, its sessions an
//! account apart ([`sprout::said_looser`]), which is what lets that
//! hold ask a run or a sprout beside. The node hands the ask to the
//! link with the machine that made this one, naming the machine
//! whose starts they are, and that machine's node takes it as an
//! agent's: it lifts no stop the person laid.
//!
//! Who asks is never what the ask says, as for a run
//! ([`super::run`]): the kernel names the asking process and the
//! node's own record names the hold it runs in. The ask carries a
//! machine and an act, and nothing else.

use tokio::net::unix::OwnedWriteHalf;

use super::super::starts_of::from_before;
use super::super::{Shared, write};
use super::{own, sprout};
use crate::starts_of::{Answered, Asked, Ended, Of, word};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// What an ask of a machine's starts is refused with on a connection
/// that holds a presence, which is kept for its session's lines.
pub(super) const OPENS: &str = "a machine's starts are asked on a connection of their own";

/// Answers on `writing` a connection whose first ask is `asked`, of
/// a machine's starts, for the process `client` ([`starts_of`]).
pub(super) async fn answer<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Asked,
    mut writing: OwnedWriteHalf,
) {
    let reply = starts_of(shared, client, asked).await;
    // A session that hung up already hears nothing either way.
    let _ = write(&mut writing, &reply).await;
}

/// Has the starts of the machine `asked` names stopped, resumed or
/// listed, for the session in the hold the process `client` runs in,
/// by asking the machine that made this one, and answers how that
/// ended as the node's own socket answers it. An ask not taken here
/// is ended [`Ended::Unasked`], with no machine asked.
async fn starts_of<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Asked,
) -> Reply {
    let Asked { machine, act, from } = asked;
    let ended = match asking(shared, client, from.as_deref()) {
        Err(why) => {
            said!(
                "starts asked of {machine:?} through the worker socket: to {}, unasked: {why}",
                word(act)
            );
            Ended::Unasked { why }
        }
        Ok((hold, maker)) => {
            said!(
                "{hold} asks {maker}, which made {}, to {} agents' starts on {machine:?}",
                shared.machine,
                word(act)
            );
            let of = Of {
                act,
                machine: Some(machine.clone()),
            };
            let ended = asked_of(shared, &maker, of).await;
            said!(
                "starts {hold} asked of {machine:?} through {maker} ended: {}",
                ended.word()
            );
            ended
        }
    };
    Ok(Response::StartsOf(Answered { machine, ended }))
}

/// The hold that asks and the machine that made this one, which is
/// asked.
///
/// # Errors
///
/// In one line, with no machine asked: where the ask says a machine
/// it comes from, which only a link's end says; where the process
/// runs in no hold here; where that hold is none this node itself
/// says it started looser than strict; where this node reads no
/// machine as the one that made it.
fn asking<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    from: Option<&str>,
) -> Result<(String, String), String> {
    let here = &shared.machine;
    if from.is_some() {
        return Err(format!(
            "{here}'s worker socket takes an ask of a machine's starts from a session, and \
             this one says the machine it comes from, which only a link's end says; ask \
             again leaving that out"
        ));
    }
    let hold = own::asker_hold(&shared.held, client, &shared.processes)?;
    sprout::said_looser(shared, &hold).map_err(|why| {
        format!(
            "{why}, so {hold} has no machine's starts stopped, resumed or listed: only a \
             hold its node says it started looser than strict asks that"
        )
    })?;
    let maker = shared.reads_its_maker().map_err(|why| {
        format!(
            "{here} reads no machine as the one that made it, which is where a machine's \
             starts are asked from here: {why}"
        )
    })?;
    Ok((hold, maker))
}

/// Puts `of` to the link that reaches `maker` now and says how that
/// ended, as the node of a machine that made one says it of its own
/// ask.
async fn asked_of<S: Store>(shared: &Shared<S>, maker: &str, of: Of) -> Ended {
    match shared.asks.starts_of(maker, of).await {
        Ok(Ok(Response::StartsOf(Answered { ended, .. }))) => ended,
        Ok(Ok(_)) => Ended::Unknown {
            why: format!(
                "{maker} answered something other than how a machine's starts stand, so \
                 they may be stopped or allowed or as they were"
            ),
        },
        Ok(Err(why)) if from_before(maker, &why) => Ended::TooOld { why },
        Ok(Err(why)) => Ended::Refused { why },
        Err(unsent) if unsent.sent => Ended::Unknown {
            why: unsent.of_an_end(),
        },
        Err(unsent) => Ended::Unreached { why: unsent.why },
    }
}
