//! A settling the session of a hold asks of the machine it was
//! carried from, on the worker socket, since a worker machine's
//! session has no node socket to ask one through: that the trees
//! its carry left there be let go now, or one of them.
//!
//! Who asks is never what the ask says, which names a machine and
//! at most a tree. The kernel names the asking process, the node's
//! own record of the holds names the one it runs below, the node's
//! own listing names the one session in that hold, and the node
//! took that session's presence through this socket from a process
//! in that hold ([`Holdings::presented_in`]). So a session has let
//! go only the trees its own carry left, and the machine asked
//! judges the rest for itself ([`Shared::settle_asked`]).

use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::{Holdings, Reply, Said, sprout};
use crate::store::Store;
use crate::wire::Settle;

/// What an ask to settle is answered on a connection that holds a
/// presence: it is the first and only ask of a connection of its
/// own.
pub(in crate::node::worker) const OPENS: &str =
    "an ask to settle a carry opens a connection of its own";

impl Holdings {
    /// Answers on `writing` a connection whose first ask is the
    /// settling `asked` of the machine its session was carried from,
    /// for the process `client`, by the presences held here
    /// ([`judged`]).
    pub(in crate::node::worker) async fn settle_there<S: Store>(
        &self,
        shared: &Shared<S>,
        client: (i32, Option<u64>),
        asked: Settle,
        mut writing: OwnedWriteHalf,
    ) {
        // A session that hung up already hears nothing either way.
        let said = judged(shared, (client, self), asked).await;
        let _ = write(&mut writing, &said).await;
    }
}

/// What a connection whose first ask is the settling `asked` is
/// answered, for the process `client`: the machine it names is
/// asked, for the one session listed in the hold that process runs
/// in, to let go the trees that session's carry left there
/// ([`Shared::settle_there`]), and what it says became of each is
/// answered.
///
/// # Errors
///
/// In one line, with no machine asked: where the process runs in no
/// hold here or can't be told from one that took its number
/// ([`super::asker_hold`]); where the node lists no one session in
/// that hold; and where it took that session's presence from no
/// process in that hold. And wherever [`Shared::settle_there`]
/// refuses.
async fn judged<S: Store>(
    shared: &Shared<S>,
    (client, holdings): ((i32, Option<u64>), &Holdings),
    asked: Settle,
) -> Reply {
    let here = &shared.machine;
    let hold = super::asker_hold(&shared.held, client, &shared.processes)?;
    let listed = sprout::listed_in(shared, &hold).map_err(|several| {
        let listed = if several { "more than one" } else { "no" };
        format!(
            "{here} lists {listed} session in {hold}, so it can't tell whose trees are asked \
             let go and asks no machine; ask from the session's own hold"
        )
    })?;
    let wake = crate::hold::wake(&shared.held, &hold);
    let presented = holdings.presented_in(&listed.id);
    if wake.to_str().is_none() || presented.as_deref() != wake.to_str() {
        return Err(format!(
            "{here} can't prove the session listed in {hold} is that hold's own, so it asks \
             no machine to let its trees go; ask from the session's own hold"
        ));
    }
    let settled = shared.settle_there(&listed.id, asked).await?;
    Ok(Said::Settled(settled))
}
