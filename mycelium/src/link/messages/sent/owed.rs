//! The lines sent ahead of their sayer's presence, which are owed
//! again once it is said: the remembering of one, and the saying
//! again, a keep's worth at a time.

use crate::link::messages::sent::leaves::Leaves;
use crate::link::tally::Counted;
use crate::link::{
    End, Frame, Here, ahead, is_filed, names, said_by_a_node, send, stubs, unmarked,
};
use crate::store::Store;
use crate::{mesh, store};
use serde_json::Value;
use std::collections::HashSet;
use std::io;
use tokio::io::AsyncWrite;

impl<S: Store> End<S> {
    /// Remembers the line `id`, which says `body` and is this
    /// machine's own, as one sent ahead of its sayer ([`ahead`]):
    /// this machine isn't known to be lasting
    /// ([`Homed::marks_heard`]), so a far end may take a line only
    /// from a sender holding a presence through the link, and this
    /// link stands by the presence of no session answering to this
    /// one's sender: it has said none, or said it ended since.
    /// Whether such a session lives here is not asked: a link says
    /// a line as the store's watch tells of it, and a presence the
    /// watch told nothing of at its next keep, so the line of a
    /// session that lives may cross a minute ahead of its
    /// presence, and the far end lets the oldest that waits so go
    /// where too many do. Such a line goes twice, which a far end
    /// that kept it answers unsaid. A link says the presences it
    /// tells ahead of its words as it opens, so a line goes twice
    /// for the opening only where that pass missed its sayer. A
    /// line a node said under its name is no session's, and none
    /// will answer to it; and one said under a name of
    /// `untold_alone` is left out, which is read as the first line
    /// of those sent together asks it and serves them all
    /// ([`Self::answered_by_the_untold_alone`]). Where no more is
    /// remembered the log says so, once a link.
    ///
    /// [`Homed::marks_heard`]: crate::link::Homed::marks_heard
    pub(super) fn went_ahead(
        &mut self,
        id: &str,
        body: &Value,
        untold_alone: &mut Option<HashSet<String>>,
    ) {
        if !self.homed.marks_heard() || said_by_a_node(body) {
            return;
        }
        let Some(from) = body.get("from").and_then(Value::as_str) else {
            return;
        };
        if self.said_answering(from) {
            return;
        }
        let alone = untold_alone.get_or_insert_with(|| self.answered_by_the_untold_alone());
        if alone.contains(&from.to_ascii_uppercase()) {
            return;
        }
        if self.ahead.is_full() {
            if self.ahead.went_past() {
                said!(
                    "{} remembers no more than the {} lines it sent {} ahead of their sayer, so \
                     one sent ahead past these goes once and is said again behind no presence",
                    self.here,
                    ahead::MOST,
                    self.other
                );
            }
            return;
        }
        self.ahead.went(from, id);
    }

    /// Whether `body` names a sayer, no node, whose presence this
    /// link hasn't said or has said ended, living here or not: a far
    /// end that hears this one as a worker lets such a line go, its
    /// time waited out, for want of that presence. A reading of who
    /// lives is asked nothing, since one that comes up short would
    /// have a living sayer's line sent and lost. A line that names
    /// no sayer, and one a node's name signs, whichever machine's,
    /// waits on none.
    pub(super) fn sayer_is_unsaid(&self, body: &Value) -> bool {
        let from = body.get("from").and_then(Value::as_str);
        from.is_some_and(|from| !said_by_a_node(body) && !self.said_answering(from))
    }

    /// Whether this link has said, and not said ended since, the
    /// presence of a session of this machine's own that answers to
    /// `from`.
    fn said_answering(&self, from: &str) -> bool {
        (self.sent.iter()).any(|(session, said)| {
            said.body.get(stubs::RELAYED_FROM).is_none()
                && (names(session, &said.body).iter()).any(|its| its.eq_ignore_ascii_case(from))
        })
    }

    /// The names, each in upper case, that of this machine's
    /// living sessions only ones this link leaves the other end,
    /// a worker heard as one, untold of answer to, being past the
    /// most a worker tells another ([`Self::fewer`]), as its last
    /// pass over presence left them. No presence of such a
    /// session is said while it
    /// is left so, for its line to go behind, and each line
    /// remembered of it would take a place of those kept for the
    /// lines that are owed ([`ahead::MOST`]), an hour long. Its
    /// line goes once, then, as it did before any was said again,
    /// also where the session comes to be told after. A name that
    /// a living session the link doesn't leave so answers to as
    /// well is that one's as much, where the store's reading holds
    /// that session, and so is the name of a session started since
    /// that pass, which is none of those left untold yet: neither
    /// is named here, and a line said under either is remembered.
    /// A session that has ended answers to nothing, its presence
    /// still read or not, and neither does another machine's.
    ///
    /// A reading of presence that came up short, or that read a
    /// file still there as none, names none: it may lack the very
    /// session that shares a name with one left untold, and a line
    /// left out for want of it would be the one lost, where one
    /// remembered for want of it costs a place. A file that stays
    /// read as none has every reading say so, and each line of a
    /// session left untold take a place, until the file changes.
    ///
    /// A reading that is whole may lack a living session all the
    /// same. The folders' store keeps one for a minute at most, or
    /// until its watch tells of a change of presence, so a session
    /// whose start the watch missed is in none until the first of
    /// those. Its own name is none of the untold's, and its line
    /// is remembered; a line under a name it shares with a session
    /// left untold is left out until then, and goes once, as it
    /// did before a living sayer's line was said again.
    ///
    /// Until the other end is heard a worker none is named. One
    /// yet to say its machine, and one held by its reach, is told
    /// no more than [`stubs::MOST_FROM`], and its next word says
    /// how many it is told after: up to what it takes where it is
    /// a worker, and every one where it is neither a worker nor
    /// held ([`Self::retell`]). Nothing says before that word
    /// which of those left untold it will have told, so a line of
    /// any is remembered, and goes again behind its presence
    /// where that follows inside the hour. Where none does, as
    /// where the word never comes, a hold never lifts or the
    /// session stays past what the end is told, the line keeps
    /// its place until the hour is up.
    fn answered_by_the_untold_alone(&self) -> HashSet<String> {
        if self.untold.is_empty() {
            return HashSet::new();
        }
        if !self.homed.both_work() {
            return HashSet::new();
        }
        let reading = self.store.reading();
        if !reading.whole || reading.left_out {
            return HashSet::new();
        }
        let boot = store::folders::boot_id();
        let (mut alone, mut told) = (HashSet::new(), HashSet::new());
        for presence in &reading.presences {
            if !self.lives_here(presence, boot.as_deref()) {
                continue;
            }
            let of = if self.untold.contains(&presence.session) {
                &mut alone
            } else {
                &mut told
            };
            of.extend(
                (names(&presence.session, &presence.body).iter())
                    .map(|name| name.to_ascii_uppercase()),
            );
        }
        alone.retain(|name| !told.contains(name));
        alone
    }

    /// Says again the next lines owed so ([`ahead`]): each went
    /// ahead of its sayer ([`Self::went_ahead`]), and this link has
    /// since said the presence of a session answering to its
    /// sender. The far end may have let it go, at its time for a
    /// presence or where too many waited, and judges it afresh now.
    /// Each goes as it went the first time and is judged here no
    /// more: it stays counted as sent, and is held back by nothing,
    /// so one whose reader has left the far end since isn't told of
    /// as held. They go [`ahead::A_KEEP`] a keep. The log says how
    /// many went, since nothing else tells a line said twice from
    /// one the far end asked for.
    ///
    /// Only a machine that has said it is a worker says any: one
    /// whose node has yet to answer waits for a keep after it has,
    /// the log saying once that lines wait so, and one known to be
    /// lasting forgets them all, since what it kept unmarked
    /// meanwhile was not all its own.
    ///
    /// A line owed past a keep's worth goes at a later keep, and
    /// its sayer may have ended by then: the far end would hold no
    /// presence for it and let it go again, this time for good. So
    /// one whose sender no presence this link stands by answers to
    /// goes not, and is remembered anew for the next that does,
    /// its hour running on and its place in the keep's worth given
    /// to another (councils 000143 and 000144).
    pub(in crate::link) async fn say_again(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !self.homed.marks_heard() {
            self.ahead.forget();
            return Ok(());
        }
        if !matches!(self.homed.here, Here::Worker) {
            if let Some(held) = self.ahead.held_first() {
                said!(
                    "{here} holds {held} of its own sessions' lines it owes {} again until {here}'s \
                     node has said whether {here} is a worker: one known to be a worker \
                     says them, and one known to be lasting forgets them",
                    self.other,
                    here = self.here
                );
            }
            return Ok(());
        }
        // Said whether or not each went: a link that ends on a
        // write says how many had gone before it.
        let mut went = 0_usize;
        let said = self.say_owed(writing, &mut went).await;
        if went == 0 {
            return said;
        }
        let left = match self.ahead.left() {
            0 => String::new(),
            left => format!("; {left} still to go, {} a keep", ahead::A_KEEP),
        };
        said!(
            "{} says {went} of its own sessions' lines to {} again, behind the presence of a \
             session that answers to their sender: each went while this link stood by \
             none, and a far end that held no presence for its sender may have let it go{left}",
            self.here,
            self.other
        );
        said
    }

    /// Says a keep's worth of the lines owed again, adding to `went`
    /// as each goes ([`Self::say_again`]). Each is settled as it
    /// goes, or as it is found one not to say again, so where a
    /// write fails those left of that worth are counted among what
    /// the link forgets ([`ahead::Ahead::forgotten`]).
    async fn say_owed(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
        went: &mut usize,
    ) -> io::Result<()> {
        let mut linked = None;
        for id in self.ahead.next() {
            // One the judge of what leaves has yet to mark is settled
            // as one that stays is, which is right only because the
            // mark's landing is told as the line's own change, and
            // the end sends it then as a line not sent yet.
            let body = (self.store.message(&id)).filter(|body| {
                !is_filed(body)
                    && !mesh::stays_here(body, |earlier| self.store.message(earlier))
                    && self.line_leaves(&id, body) == Leaves::Goes
            });
            let Some(body) = body else {
                self.ahead.settled(&id);
                continue;
            };
            let from = body.get("from").and_then(Value::as_str);
            if let Some(from) = from.filter(|from| !self.said_answering(from)) {
                self.ahead.put_back(from, &id);
                continue;
            }
            let body = self.as_its_node_proved(&id, unmarked(body)).await;
            let path = self.path_of(true, &body, &mut linked);
            let said = id.clone();
            send(writing, &Frame::Message { id, body, path }).await?;
            self.ahead.settled(&said);
            *went += 1;
        }
        Ok(())
    }
}
