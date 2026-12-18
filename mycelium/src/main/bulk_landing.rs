//! The landing end of a bulk stream, as sshd starts it for a pinned
//! key that asked `mycelium bulk --realm REALM`: this process's input
//! and output are the stream, and where a part lies is asked of this
//! machine's node, never of a word the key said. That node is told
//! as the last part of a session's scratch lands, so it asks the
//! session's lay and no turn of the session's has to.

use std::io;
use std::path::Path;
use std::process::ExitCode;

use mycelium::bulk::ground::Machine;
use mycelium::bulk::landing::land;
use mycelium::bulk::told::Telling;
use mycelium::place;
use mycelium::wire::{BulkLanded, Request, Response};

/// Says to this machine's node at `socket`, where it runs as
/// `account`, that every part of `session`'s scratch landed from
/// `from` under `quest`.
///
/// # Errors
///
/// In the words of whatever took no such word: no node there, one
/// that runs as another account, one from before the word, or one
/// that refused it.
fn told(
    socket: &Path,
    account: u32,
    (quest, session, from): (&str, &str, &str),
) -> Result<(), String> {
    let said = |error: io::Error| error.to_string();
    let mut node = super::Client::connect_within(socket, super::HEALTH_WITHIN).map_err(said)?;
    super::runs_as(&node, account).map_err(said)?;
    let [quest, session, from] = [quest, session, from].map(str::to_owned);
    let landed = Request::BulkLanded(BulkLanded {
        quest,
        session,
        from,
    });
    match node.ask(&landed).map_err(said)? {
        Ok(Response::Noted) => Ok(()),
        Ok(_) => Err("its node answered a landing with something else".to_owned()),
        Err(why) => Err(why),
    }
}

/// Lands the bulk stream `from`'s key asked, over this process's
/// input and output, until it ends or is refused. The scratch its
/// parts lie under and the folder its streams are counted in are
/// those this machine's node at `socket` says it keeps, asked only
/// of what runs as `account`; a node that shares no quests, or one
/// from before it said where it keeps its folders, lands no part.
/// The same node is told as a session's last part lands ([`told`]),
/// and a word it doesn't take fails nothing of the stream.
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
    let shares = keeps.shares.ok_or_else(|| lands_none("shares no hyphae"))?;
    let state = here.state.unwrap_or(keeps.state);
    let ground = Telling {
        ground: Machine {
            here: place::machine(here.machine.as_deref(), &state)?,
            scratch: shares.scratch,
            state,
        },
        asks: |quest: &str, session: &str, from: &str| {
            told(socket, account, (quest, session, from))
        },
    };
    super::runtime()?.block_on(land(&ground, from, tokio::io::stdin(), tokio::io::stdout()))?;
    Ok(ExitCode::SUCCESS)
}
