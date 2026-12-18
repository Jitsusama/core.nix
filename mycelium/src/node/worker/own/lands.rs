//! Whether a carry would land, as the session of a hold asks of the
//! machine that carry is bound for, on the worker socket, since a
//! worker machine's session has no node socket to ask one through.
//!
//! Who asks is never what the ask says, which names a machine, a
//! quest and trees. The kernel names the asking process,
//! the node's own record of the holds names the one it runs below,
//! the node's own listing names the one session in that hold, and
//! the node took that session's presence through this socket from a
//! process in that hold ([`Holdings::presented_in`]). So a session
//! asks of its own carry alone. The fence asked of is the node's
//! word too: no looser than the one it said it started that hold in
//! ([`reads::nodes_word`]), and strict where it can't say. The
//! machine asked judges the rest for itself
//! ([`Shared::lands_asked`]).

use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::{Holdings, Reply, Said, reads, sprout};
use crate::declared::Kind;
use crate::store::Store;
use crate::wire::{Lands, WouldLand};

/// What an ask whether a carry would land is answered on a
/// connection that holds a presence: it is the first and only ask
/// of a connection of its own.
pub(in crate::node::worker) const OPENS: &str =
    "an ask whether a carry would land opens a connection of its own";

impl Holdings {
    /// Answers on `writing` a connection whose first ask is `asked`,
    /// whether its session's carry would land on the machine it
    /// names, for the process `client`, by the presences held here
    /// ([`judged`]).
    pub(in crate::node::worker) async fn lands_there<S: Store>(
        &self,
        shared: &Shared<S>,
        client: (i32, Option<u64>),
        asked: Lands,
        mut writing: OwnedWriteHalf,
    ) {
        // A session that hung up already hears nothing either way.
        let said = judged(shared, (client, self), asked).await;
        let _ = write(&mut writing, &said).await;
    }
}

/// What a connection whose first ask is `asked` is answered, for
/// the process `client`: the machine it names is asked, for the one
/// session listed in the hold that process runs in, whether that
/// session's carry would land there ([`Shared::lands_there`]), in
/// no looser a fence than this node said it started that hold in
/// and strict where it says none it can read, and each thing it
/// says would refuse it is answered.
///
/// # Errors
///
/// As no answer, in one line, with no machine asked: where the
/// process runs in no hold here or can't be told from one that took
/// its number ([`super::asker_hold`]); where the node lists no one
/// session in that hold; and where it took that session's presence
/// from no process in that hold. And wherever
/// [`Shared::lands_there`] says none came.
async fn judged<S: Store>(
    shared: &Shared<S>,
    (client, holdings): ((i32, Option<u64>), &Holdings),
    asked: Lands,
) -> Reply {
    let here = &shared.machine;
    let hold = super::asker_hold(&shared.held, client, &shared.processes)
        .map_err(|why| WouldLand::unsaid(here, &why))?;
    let listed = sprout::listed_in(shared, &hold).map_err(|several| {
        let listed = if several { "more than one" } else { "no" };
        let why = format!(
            "it lists {listed} session in {hold}, so it can't tell whose carry is asked of \
             and asks no machine"
        );
        WouldLand::unsaid(here, &why)
    })?;
    let wake = crate::hold::wake(&shared.held, &hold);
    let presented = holdings.presented_in(&listed.id);
    if wake.to_str().is_none() || presented.as_deref() != wake.to_str() {
        let why = format!(
            "it can't prove the session listed in {hold} is that hold's own, so it asks no \
             machine"
        );
        return Err(WouldLand::unsaid(here, &why));
    }
    // A hold whose fence this node can't say is asked of as strict.
    let started = reads::nodes_word(shared, &hold).ok().flatten();
    let started = started.unwrap_or(Kind::Strict);
    let would = shared.lands_there((&listed.id, started), asked).await?;
    Ok(Said::WouldLand(would))
}
