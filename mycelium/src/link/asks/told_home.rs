//! What a machine tells the machine that made it of the carries that
//! left it, and what that machine's end keeps of them.
//!
//! Two ends tell each other of their nodes' carries only where
//! neither made the other ([`End::send_carries`]), and the end that
//! made a machine tells it only what arrives there
//! ([`End::tell_arriving`]). So the machine that made two workers
//! held no word of a session one of them carried to the other over
//! their own link, and took nothing that session wrote where it
//! landed. A made machine's end tells the end that made it of its
//! own node's carries that leave it, and that end keeps them under
//! the machine's name, where its node reads them
//! (`crate::node::carried::told_beside`).
//!
//! The word is a worker's. It is kept only over a link whose far
//! name a make of this node's own booked, so no end's hello chooses
//! whose carries these are, and only where every line names that
//! machine as where its session left: a worker tells of what left
//! it and of no other machine's. And all told under a worker's name
//! is let go as its link opens, so none an earlier end told under
//! that name reads as the worker's.

use std::io;

use serde_json::Value;
use tokio::io::AsyncWrite;

use crate::carry::kept;
use crate::link::tally::Counted;
use crate::link::{Arrivals, End, Frame, Refused, refusal, send};
use crate::store::Store;

impl<S: Store> End<S> {
    /// Whether the other end is a worker this node made, by a name
    /// a make of its own booked ([`Connection::booked`]), where both
    /// ends show carries: the one end whose word of its own carries
    /// this end keeps ([`Self::keep_made`]).
    ///
    /// [`Connection::booked`]: crate::link::dial::Connection::booked
    pub(in crate::link) fn keeps_made(&self) -> bool {
        self.arrivals == Arrivals::Tells && self.worker && self.carrying_back.booked
    }

    /// Whether what was told of carries under the other end's name
    /// over an earlier link is let go as this one opens: what the
    /// end that made this machine told, whichever end is kept as
    /// that, and all that stands under the name of a worker. Either
    /// of the first tells again at once of what stands, and says
    /// nothing where nothing does, and so does a worker this node
    /// made ([`Self::keeps_made`]). Any other worker's telling is
    /// dropped, so what stands under a worker's name while its link
    /// does is only ever what a made worker told over that link:
    /// lines an end let in as no worker told under the name, which
    /// may name any machine, are never read as a made worker's word
    /// (`crate::node::carried::told_beside`).
    pub(in crate::link) fn lets_told_go_as_it_opens(&self) -> bool {
        matches!(self.arrivals, Arrivals::Keeps | Arrivals::Unsaid) || self.worker
    }

    /// Why a worker may not tell of carries, if it may not: quest
    /// ids and reasons aren't work, so any worker's are dropped but
    /// those of one this node made ([`Self::keeps_made`]), which
    /// are judged as they are kept ([`Self::keep_made`]).
    pub(in crate::link) fn carries_refused_of_worker(&self) -> Option<Refused> {
        let dropped = || {
            let other = &self.other;
            Refused::Dropped(format!(
                "{other}, a worker, told of carries, which aren't work"
            ))
        };
        (!self.keeps_made()).then(dropped)
    }

    /// Tells the end that made this machine of the carries this
    /// machine's node told that leave it, where they differ from
    /// what it last told over this link: so it says nothing while
    /// none does, and tells of none once those it told have aged
    /// out. What it told over an earlier link that end lets go as
    /// this one opens ([`Self::lets_told_go_as_it_opens`]). Carries
    /// that can't be read are said here and not told as none: what
    /// was last told stands until they read. An end from before
    /// this drops what it is told and says so once a telling, which
    /// is once a change.
    pub(in crate::link) async fn tell_its_maker(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let own = match self.store.told_carries_of(&self.here) {
            Ok(own) => own,
            Err(error) => {
                said!(
                    "the carries that left {} can't be told {}, which made it: {error}",
                    self.here,
                    self.other
                );
                return Ok(());
            }
        };
        let leaves = |carry: &Value| carry.get("from").and_then(Value::as_str) == Some(&self.here);
        let carries: Vec<Value> = own.into_iter().filter(leaves).collect();
        if carries == self.told_there {
            return Ok(());
        }
        self.told_there.clone_from(&carries);
        send(writing, &Frame::Carries { carries }).await
    }

    /// Keeps `carries`, which a worker this node made told of its
    /// own ([`Self::keeps_made`]), under that machine's name in
    /// place of what it told before, where they are no more than a
    /// machine may tell at once and every one names that machine as
    /// where its session left.
    ///
    /// # Errors
    ///
    /// Where one names another machine, or no machine, as where it
    /// left: it is refused with all told beside it, and what was
    /// kept stays. Where they are more than a machine may tell, or
    /// the store can't keep them.
    pub(in crate::link) fn keep_made(&self, carries: &[Value]) -> io::Result<()> {
        let other = &self.other;
        let leaves = |carry: &Value| carry.get("from").and_then(Value::as_str) == Some(other);
        if !carries.iter().all(leaves) {
            return Err(refusal(format!(
                "{other} told of a carry that left another machine, where it tells this one, \
                 which made it, only of those that left it"
            )));
        }
        kept::fits(carries).map_err(refusal)?;
        self.put_told(carries)
    }
}
