//! The landing end of a bulk stream, as sshd starts it for a pinned
//! key that asked `mycelium bulk --realm REALM`: this process's input
//! and output are the stream, and where a part lies is asked of this
//! machine's node, never of a word the key said.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use mycelium::bulk::ground::Machine;
use mycelium::bulk::landing::land;
use mycelium::place;

/// Lands the bulk stream `from`'s key asked, over this process's
/// input and output, until it ends or is refused. The scratch its
/// parts lie under and the folder its streams are counted in are
/// those this machine's node at `socket` says it keeps, asked only
/// of what runs as `account`; a node that shares no quests, or one
/// from before it said where it keeps its folders, lands no part.
pub(super) fn run(
    here: super::Here,
    socket: &Path,
    from: &str,
    account: u32,
) -> io::Result<ExitCode> {
    let lands_none = |why: &str| {
        io::Error::other(format!(
            "this machine's node {why}, so no part of a scratch is landed here"
        ))
    };
    let keeps = super::kept_by_node(socket, super::REALM_AWAITED, account)?
        .ok_or_else(|| lands_none("is from before it said where it keeps its folders"))?;
    let shares = keeps.shares.ok_or_else(|| lands_none("shares no quests"))?;
    let state = here.state.unwrap_or(keeps.state);
    let ground = Machine {
        here: place::machine(here.machine.as_deref(), &state)?,
        scratch: shares.scratch,
        state,
    };
    super::runtime()?.block_on(land(&ground, from, tokio::io::stdin(), tokio::io::stdout()))?;
    Ok(ExitCode::SUCCESS)
}
