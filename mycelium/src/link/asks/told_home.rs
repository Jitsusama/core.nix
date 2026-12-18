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
//! (`crate::node::carried::told_beside`). Beside those of its last
//! day, which its node tells every link, it tells those its node
//! lays apart as owed that machine past their day
//! ([`kept::owed_home`]), and keeps for its node which it told as
//! left, and when, so the node can read them as heard.
//!
//! The word is a worker's. It is kept only over a link whose far
//! end this node held to its name before it said one: a make of
//! this node's own booked the name, or its own dial by a provider's
//! program is at a place that is the name. So no end's hello
//! chooses whose carries these are. And it is kept only where every
//! line names that machine as where its session left: a worker
//! tells of what left it and of no other machine's. All told under
//! a worker's name is let go as its link opens, so none an earlier
//! end told under that name reads as the worker's.
//!
//! A node dials each machine a line of its ways names at a place
//! that is the machine's name, and books none of them. Kept by a
//! make alone, the telling of such a worker was dropped: the node
//! gave no hypha to the worker a session landed on, and the worker
//! it left, which keeps what its maker gave, refused it back.

use std::io;

use serde_json::Value;
use tokio::io::AsyncWrite;

use crate::carry::kept;
use crate::link::tally::Counted;
use crate::link::{Arrivals, Dialled, End, Frame, Refused, now, refusal, send};
use crate::store::Store;

impl<S: Store> End<S> {
    /// Whether the other end is a worker this node made, by a name
    /// a make of its own booked ([`Connection::booked`]), where both
    /// ends show carries: the one end whose key to swear its carries
    /// by is of the way its make booked it over, since the node
    /// judges its sworn lines by the makes its book holds. Its word
    /// of its own carries is kept too ([`Self::keeps_carries_told`]).
    ///
    /// [`Connection::booked`]: crate::link::dial::Connection::booked
    pub(in crate::link) fn keeps_made(&self) -> bool {
        self.arrivals == Arrivals::Tells && self.worker && self.carrying_back.booked
    }

    /// Whether the other end is a worker whose word of its own
    /// carries this end keeps ([`Self::keep_made`]), which it says
    /// a key to swear its carries by and whose sworn lines it keeps
    /// (`sworn.rs`), where both ends
    /// show carries: one this node held to its name before it said
    /// one, by a make of its own that booked the name
    /// ([`Self::keeps_made`]) or by its own dial by a provider's
    /// program at a place that is the name ([`Dialled::Placed`]).
    /// A program's way at any other place, a line of the SSH file,
    /// a key and a hello hold a worker to no name ahead of what it
    /// says, and its telling is dropped.
    pub(in crate::link) fn keeps_carries_told(&self) -> bool {
        let placed = self.arrivals == Arrivals::Tells && self.dialled == Dialled::Placed;
        self.keeps_made() || (self.worker && placed)
    }

    /// Whether what was told of carries under the other end's name
    /// over an earlier link is let go as this one opens: what the
    /// end that made this machine told, whichever end is kept as
    /// that, and all that stands under the name of a worker. Either
    /// of the first tells again at once of what stands, and says
    /// nothing where nothing does, and so does a worker this node
    /// held to its name ([`Self::keeps_carries_told`]). Any other
    /// worker's telling is dropped, so what stands under a worker's
    /// name while its link does is only ever what such a worker
    /// told over that link: lines an end let in as no worker told
    /// under the name, which may name any machine, are never read
    /// as such a worker's word
    /// (`crate::node::carried::told_beside`).
    pub(in crate::link) fn lets_told_go_as_it_opens(&self) -> bool {
        matches!(self.arrivals, Arrivals::Keeps | Arrivals::Unsaid) || self.worker
    }

    /// Why a worker may not tell of carries, if it may not: quest
    /// ids and reasons aren't work, so any worker's are dropped but
    /// those of one this node held to its name
    /// ([`Self::keeps_carries_told`]), which are judged as they are
    /// kept ([`Self::keep_made`]).
    pub(in crate::link) fn carries_refused_of_worker(&self) -> Option<Refused> {
        let dropped = || {
            let other = &self.other;
            Refused::Dropped(format!(
                "{other}, a worker, told of carries, which aren't work"
            ))
        };
        (!self.keeps_carries_told()).then(dropped)
    }

    /// Tells the end that made this machine of the carries this
    /// machine's node told that leave it, and after them of those
    /// its node owes that machine past their day
    /// ([`Self::owed_home`]), the newest that fit what a machine
    /// tells at once ([`kept::bounded`]), where they differ from
    /// what it last told over this link: so it says nothing while
    /// none does, and tells of none once those it told have aged
    /// out. What it told over an earlier link that end lets go as
    /// this one opens ([`Self::lets_told_go_as_it_opens`]). Carries
    /// that can't be read are said here and not told as none: what
    /// was last told stands until they read. An end from before
    /// this drops what it is told and says so once a telling, which
    /// is once a change. What it told as left it keeps for its node
    /// once the telling is written ([`Self::keep_told_home`]).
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
        let Some(owed) = self.owed_home() else {
            return Ok(());
        };
        let leaves = |carry: &Value| carry.get("from").and_then(Value::as_str) == Some(&self.here);
        let own: Vec<Value> = own.into_iter().filter(leaves).collect();
        // One that left its day between two looks of the node's may
        // stand in both for a moment, and is told once.
        let owed = owed
            .into_iter()
            .filter(|carry| leaves(carry) && !own.contains(carry));
        let owed: Vec<Value> = owed.collect();
        let carries = kept::bounded(own.into_iter().chain(owed).collect());
        if carries == self.told_there {
            return Ok(());
        }
        self.told_there.clone_from(&carries);
        send(writing, &Frame::Carries { carries }).await?;
        self.keep_told_home();
        Ok(())
    }

    /// The carries this machine's node laid apart as owed the
    /// machine that made it ([`kept::owed_home::owed`]), in mycelium's
    /// own folder as this link's shares name it: none where the link
    /// shares nothing, and nothing, said, where they can't be read.
    fn owed_home(&self) -> Option<Vec<Value>> {
        let Some(exchange) = self.exchange.as_ref() else {
            return Some(Vec::new());
        };
        let owed = kept::owed_home::owed(&exchange.places().state);
        let unread = |error| {
            said!(
                "the carries {} owes {}, which made it, can't be told it: {error}",
                self.here,
                self.other
            );
        };
        owed.map_err(unread).ok()
    }

    /// Keeps for this machine's node which carries this end last
    /// told the machine that made it as left, when, and the mark
    /// this link was let in at ([`kept::owed_home::keep_told`]): by
    /// them the node reads each as heard once the link has stood
    /// past its telling. Where it can't be kept the log says so,
    /// and the node reads none of them as heard, so each is told
    /// for as long as it stands unheard.
    fn keep_told_home(&self) {
        let state = self
            .exchange
            .as_ref()
            .map(|exchange| &exchange.places().state);
        let link = self.store.admitted_at(&self.other);
        let Some((state, link)) = state.zip(link) else {
            return;
        };
        if let Err(error) = kept::owed_home::keep_told(state, link, &self.told_there, now()) {
            said!(
                "what {} told {}, which made it, of its carries couldn't be kept for its \
                 node, which reads none of it as heard: {error}",
                self.here,
                self.other
            );
        }
    }

    /// Keeps `carries`, which a worker this node held to its name
    /// told of its own ([`Self::keeps_carries_told`]), under that
    /// machine's name in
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
