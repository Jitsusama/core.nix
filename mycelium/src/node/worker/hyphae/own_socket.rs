//! A hypha this node's index doesn't hold, asked for at the node's
//! own socket by a session here. Where a machine's node serves no
//! worker socket, a laptop's among them, its sessions ask the node's
//! own socket, and the realm bounds a read there as it does at a
//! worker's. So a node that hangs from no machine asks the machines
//! a link of its reaches by the round a worker socket's reader has
//! asked ([`beside_alone`]): the same machines, the same bounds and
//! the same minute's memory of a round that found none, and the
//! answer says which machine's copy was read.
//!
//! Who asks is judged as this socket judges any asker ([`asking`]),
//! and never by the fence the node said it started a hold in alone:
//! where sessions run as the node's own account, that account may
//! write what says it. A session in a hold is one ([`Own::Held`]),
//! and so is one that runs in none, as a conversation a pi host runs
//! does, where the node proves it the one session that asks
//! ([`Own::Alone`]). Every other asker is answered as it always
//! was, from this node's own store alone: the person's own login, a
//! strict agent, a process no one session is proved to ask as, and
//! the end of a link, which names who asked and whose ask no
//! machine passes on.
//!
//! The end of a link is answered one thing more, of a node that
//! hangs from a machine: what the node kept of the quests it read
//! from that machine ([`kept_for_a_link`], [`sensed_with_kept`]),
//! so a session on a machine beside reads them while that machine
//! gives no answer. Its link judged who reads which before it
//! asked.

use super::super::super::asker::host::named;
use super::super::super::hyphae::Holding;
use super::super::super::{Shared, runs_in};
use super::super::{Said, own};
use super::{Hung, One, beside_alone, hung_for, kept_read, reader_in, session_in};
use crate::declared::Kind;
use crate::link::starts::Reader;
use crate::store::Store;
use crate::wire::{By, Chemosense, Hypha, OneSaid, Reply, Response};

/// A session that asks at this node's own socket and for which
/// other machines are asked.
pub(in crate::node) enum Own {
    /// One in the hold of this id, which the node keeps.
    Held(String),
    /// The one of this id, which runs in no hold here and which the
    /// node proves asks: by its own process, or by the spawner its
    /// pi host said for it.
    Alone(String),
}

impl Own {
    /// Who the node's log says asked.
    pub(super) fn by(&self) -> String {
        match self {
            Self::Held(held) => format!("the session in {held}"),
            Self::Alone(session) => format!("the session {}, in no hold here", named(session)),
        }
    }

    /// What its chemosenses are counted under: a hold's as the
    /// worker socket counts them, so one hold has one count.
    pub(super) fn counted(&self) -> String {
        match self {
            Self::Held(held) => session_in(held),
            Self::Alone(_) => self.by(),
        }
    }

    /// Where it runs, as this node says it to a machine it asks:
    /// its hold and the session listed there, or, of one in no hold,
    /// the session alone.
    pub(super) fn reader<S: Store>(&self, shared: &Shared<S>) -> Reader {
        match self {
            Self::Held(held) => reader_in(shared, held),
            Self::Alone(session) => Reader {
                session: Some(session.clone()),
                ..Reader::default()
            },
        }
    }
}

/// The session the process asking at this node's own socket is,
/// where other machines are asked for it: it is judged an agent in
/// a fence looser than the strict one, as any asker at this socket
/// is, by the sessions that claim it ([`Shared::judged_noting`]),
/// and it is still the process that connected. In one hold the node
/// keeps and no more ([`own::asker_hold`]), it is that hold's, where
/// the node said no strict fence it started the hold in. In no hold
/// here, it is the one session the node proves it asks as
/// ([`Shared::session_alone`]), never the nearest that claims it nor
/// one it names. None for any other asker, and where who asks can't
/// be told.
pub(super) async fn asking<S: Store>(shared: &Shared<S>) -> Option<Own> {
    let pid = shared.client?;
    let ((by, ..), _) = shared.judged_noting().await.ok()?;
    if !matches!(by, By::Agent(fence) if fence < Kind::Strict) {
        return None;
    }
    let client = (pid, shared.client_started);
    if let Ok(held) = own::asker_hold(&shared.held, client, &shared.processes) {
        let strict = crate::hold::fenced_in(&shared.held, &held) == Some(Kind::Strict);
        return (!strict).then_some(Own::Held(held));
    }
    let holds = crate::hold::held(&shared.held);
    let held = |one: &crate::hold::Held| runs_in(&holds, &one.id, pid, &shared.processes).is_ok();
    if holds.iter().any(held) {
        return None;
    }
    own::still_the_asker(client, &shared.processes).ok()?;
    shared.session_alone().await.ok().map(Own::Alone)
}

/// What this node kept of the hypha `quest` names, and its
/// `document` where one is named, for `by`, the end of a link that
/// asks at the node's own socket ([`kept_read::for_a_link`]): only
/// of a hypha the node's index holds none of, which its own store
/// has refused. None where it keeps none of it.
pub(in crate::node) async fn kept_for_a_link<S: Store>(
    shared: &Shared<S>,
    by: &str,
    quest: &str,
    document: Option<&str>,
) -> Option<Hypha> {
    if !matches!(shared.hyphae.named(quest), Holding::Unheld) {
        return None;
    }
    kept_read::for_a_link(shared, by, quest, document).await
}

/// `own`, what this node says of its own records to the recall
/// `asked`, with what it says of the hyphae it kept, as one answer
/// ([`OneSaid::with`]): for `by`, the end of a link, which lets one
/// answer cross and that of this machine alone. `own` as it is
/// where the node keeps none.
pub(in crate::node) async fn sensed_with_kept<S: Store>(
    shared: &Shared<S>,
    by: String,
    asked: Chemosense,
    own: OneSaid,
) -> OneSaid {
    let most = asked.most;
    match kept_read::sensed(shared, by, asked).await {
        Some(kept) => own.with(kept, most),
        None => own,
    }
}

/// What the machines beside this node answer for the hypha `quest`,
/// and its `document` where one is named, asked for at the node's
/// own socket: for a session here that other machines are asked for
/// ([`asking`]), of a hypha the node's index doesn't hold, where
/// the node hangs from no machine and a link reaches one
/// ([`hung_for`]). The index is read before anyone is judged, so a
/// hypha it holds costs its asker no look at who asks. None where
/// this node answers as it always did, which every other ask is.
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
    let own = asking(shared).await?;
    let (reader, by) = (own.reader(shared), own.by());
    let said = match beside_alone(shared, (&reader, &by), quest, document).await? {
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
