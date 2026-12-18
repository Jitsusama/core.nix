//! A send as a client asks it of the node's own socket: where it
//! goes, and whether the process that asks is the session the line
//! names as its sender.
//!
//! A line's `from` is what the asking process says, and a program
//! that is no session says a line under a session's name. So the
//! node proves who asks as it proves the asker of an act
//! ([`Shared::session_alone`]): the one session whose own process
//! the asker is or runs below, or whose pi host said the spawner it
//! runs below. Where that session stands here and answers to the
//! line's `from`, the line is kept saying so
//! ([`crate::store::leaves::FROM_PROVED`]). Any other line goes as
//! it did, without the key: nothing is refused for want of a proof.
//!
//! A node whose sessions run as an account of their own proves
//! none here: none of them reaches this socket, each says its
//! lines at the worker socket, which holds a line to the session
//! its connection presents or its hold names, and the node writes
//! each presence itself, so no session's own process claims one.
//! Nothing is kept or read for it between asks.

use super::answers;
use crate::node::Shared;
use crate::store::Store;
use crate::wire::{Answer, Saying};

impl<S: Store> Shared<S> {
    /// Answers a client's send. A receptor's cell is named
    /// `<source>@<machine>`, and only the node holding it speaks as
    /// it, so no client is a name with `@`. A line for another
    /// realm is sent across by a flow. Any other is sent here
    /// ([`Self::sent_as`]), marked where its asker is proved to be
    /// the session it names ([`Self::asks_as`]): a program's line,
    /// which names no session, is asked of nothing.
    pub(in crate::node) async fn send_asked(&self, said: Saying) -> Answer {
        if said.draft.from.contains('@') {
            return Answer::Err(
                "only the node speaks as a name with @ in it, such as a receptor's".to_owned(),
            );
        }
        if said.crosses(&self.realm) {
            return self.send_across(said.draft).await;
        }
        let proved = said.program.is_none() && self.asks_as(&said.draft.from).await;
        self.sent_as(&said, proved).into()
    }

    /// Whether the process that asks is proved to be the session
    /// that answers to `from`: the one session the node proves it
    /// asks as, standing on this machine and answering to that
    /// name. Never where its sessions run as an account of their
    /// own, and never where no one session is proved, whatever the
    /// reason.
    async fn asks_as(&self, from: &str) -> bool {
        if self.starts_apart {
            return false;
        }
        let Ok(session) = self.session_alone().await else {
            return false;
        };
        let reading = self.store.reading();
        let here = (reading.presences.iter()).filter(|one| one.elsewhere.is_none());
        here.filter(|one| one.session == session)
            .any(|one| answers(one, from))
    }
}
