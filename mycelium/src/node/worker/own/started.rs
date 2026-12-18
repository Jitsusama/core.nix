//! Who started the hold a worker's session runs in, as its node's
//! book of starts keeps it: what a session is answered that asks, so
//! it can tell an agent's start from another's by nothing its
//! starter handed it.

use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::{Reply, Said};
use super::asker_hold;
use crate::store::Store;

/// Who started a hold, as its node's book of starts keeps it
/// ([`started`]).
#[derive(Debug, serde::Serialize)]
pub(in crate::node::worker) struct Started {
    /// The hold its asker runs in.
    held: String,
    /// Who asked its start.
    by: Starter,
    /// Whether the book keeps its start as one nobody attends
    /// ([`crate::node::starts::Kept::unattended`]): left out where
    /// it doesn't, and said whatever marks the hold. Of a hold the
    /// book keeps no line of yet it is the word the hold's id was
    /// minted under ([`crate::node::starts::Starts::says`]), as
    /// `rehearsal` is.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    unattended: bool,
    /// Whether the book keeps its start as a rehearsal's
    /// ([`crate::node::starts::Kept::rehearsal`]): left out where
    /// it doesn't, and said whatever marks the hold. A session
    /// learns it is a rehearsal here and nowhere else.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    rehearsal: bool,
    /// When it was asked, in milliseconds since the epoch: none where
    /// the book holds no start of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<i64>,
    /// The machine whose node relayed it here, where one did.
    #[serde(skip_serializing_if = "Option::is_none")]
    relayed_from: Option<String>,
    /// Who the node that counted it says asked it, where the book
    /// keeps that of it with the hash of a seed: the node that
    /// relayed it, its maker's or a worker's beside, or this one of
    /// a start whose surface it proved.
    #[serde(skip_serializing_if = "Option::is_none")]
    asked: Option<SaidAsked>,
    /// What this node was fed that it asked the start for by itself,
    /// a cell for a desk that had none, as the book keeps it
    /// ([`crate::node::starts::Kept::fed`]): what its session was
    /// told first is of this change. Left out of every other start.
    #[serde(skip_serializing_if = "Option::is_none")]
    fed: Option<crate::node::starts::Fed>,
    /// What the book keeps of its asking ([`super::super::sprout::told`]).
    #[serde(flatten)]
    asking: super::super::sprout::Told,
}

/// Who asked a start at the socket of the node that counted it, as
/// that node said relaying it here and this node's book keeps
/// ([`crate::node::starts::Kept::asked`]): of a start this node
/// took as its maker's, on the word of the machine that made this
/// one, over a link whose key proved it; and of one a worker beside
/// relayed, taken as an agent's, the cell alone and never the
/// person, on the word of that machine's node, over a link whose
/// key proved the relay as its own end's, where this node listed
/// the session said to ask on that machine, answering to that cell
/// ([`crate::node::starts::Kept::asked_told_its_session`]). It is
/// there for a session to tell the seed it was handed by, so none
/// is said of a start whose line keeps no hash of one: how its
/// asker's hold stood says who asked that one
/// ([`super::super::sprout::told`]). Of a start this node counted
/// itself it is said only with the surface this node proved asked
/// it, and names no machine.
#[derive(Debug, serde::Serialize)]
struct SaidAsked {
    /// Who asked: `"person"`, or `{"cell": ADDRESS}`.
    by: crate::wire::Maker,
    /// When that node counted it, in milliseconds since the epoch.
    at: i64,
    /// The SHA-256 of its seed's words and link as that node received
    /// them ([`crate::sprout::seed_hash`]), in lowercase hex.
    words: String,
    /// The surface that node proved asked it, where it proved one.
    #[serde(skip_serializing_if = "Option::is_none")]
    surface: Option<String>,
    /// The machine whose node said so, the one that made this one
    /// or a worker beside it: left out of a start this node counted
    /// itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
}

/// Who asked a start, as far as this node may say.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum Starter {
    /// A session of this cell, by its address: the one the book counted
    /// the start toward, by a claim that proves nothing.
    Cell(String),
    /// Nobody this node may name.
    Unknown,
}

/// What a connection that asks who started its own hold is answered:
/// the newest start this node's book keeps of the hold the process
/// `client` runs in on this machine, while it is still the one that
/// connected ([`asker_hold`]). A session reads it to tell an agent's
/// start from another's, so nothing it is handed as it starts, which
/// its starter chose, is asked. An agent's start names the cell the
/// book counted it toward. Every other is unknown: one the book holds
/// none of, an agent's no session claimed, and any it keeps as the
/// person's, relayed or asked here. The book's word for the person is
/// what a node read of its asker's process, taken where nothing said
/// otherwise: enough to count a start by, too little to tell a session
/// the person asked it, which only a node on a machine of the person's
/// own may say, on proof (the desk's ruling of 7 December); and the node
/// that relays a start says who asked it at its own socket, which this
/// one tells of its maker's relay, and as a cell alone of a worker
/// beside's that a link's key proved, and answers as `asked`, as it
/// does a start it counted itself for a surface it proved, until
/// the node marks the hold for a process below its program that
/// asked to name what it starts next, other than its own session
/// again ([`Shared::is_marked`], [`super::resumes_its_own`]), beside
/// a `by` that says of such a start what it always did. Whether
/// nobody attends the hold's session is answered as the book's line
/// keeps it (`unattended`), marked or not: a naming gives no hold a
/// person to ask. It writes nothing, and the log says nothing of a
/// read.
pub(in crate::node::worker) fn started<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
) -> Reply {
    let held = asker_hold(&shared.held, client, &shared.processes)?;
    let kept = shared.starts.started(&held, &shared.machine);
    let by = kept
        .as_ref()
        .filter(|one| matches!(one.by, crate::wire::By::Agent(_)))
        .and_then(|one| one.started_by.clone())
        .map_or(Starter::Unknown, Starter::Cell);
    // A hold's line is of its first start. A program named for it to
    // start next is a held process's own word, any session's, and
    // the book writes no line for it, so nobody vouched who asked
    // that one. The hold is marked once it and its agent fence are
    // found for a naming, before the command is judged as pi's or
    // anything is written, and no ask unmarks it: which naming
    // began another program is not this node's to tell. Only a
    // naming of the hold's own session again, and nothing more,
    // marks none ([`super::resumes_its_own`]).
    let marked = shared.is_marked(&held);
    let asked = kept.as_ref().filter(|_| !marked).and_then(|one| {
        let said = one.asked_told_its_session()?.clone();
        let from = one.relayed_from.clone();
        // Of a start this node counted, only a surface it proved is
        // its to say: who asked alone is its asker's word.
        if from.is_none() && said.surface.is_none() {
            return None;
        }
        Some(SaidAsked {
            by: said.by,
            at: said.at,
            words: said.words?,
            surface: said.surface,
            from,
        })
    });
    // What the node was fed is its own word of a start it asked
    // itself, and of the hold's first program alone.
    let fed = kept.as_ref().filter(|_| !marked);
    let fed = fed.and_then(|one| one.fed.clone());
    // Both words from the moment the hold's id was minted, so a
    // program that asks before its start's line is kept reads them.
    let said = shared.starts.says(&held, &shared.machine);
    Ok(Said::StartedOwn(Box::new(Started {
        held,
        by,
        fed,
        unattended: said.unattended,
        rehearsal: said.rehearsal,
        at: kept.as_ref().map(|one| one.at),
        asking: super::super::sprout::told(kept.as_ref().filter(|_| !marked)),
        relayed_from: kept.and_then(|one| one.relayed_from),
        asked,
    })))
}

/// Answers `writing`, a connection whose first and only ask is who
/// started its own hold, what [`started`] says of `client`.
pub(in crate::node::worker) async fn tell_started<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    mut writing: OwnedWriteHalf,
) {
    let _ = write(&mut writing, &started(shared, client)).await;
}
