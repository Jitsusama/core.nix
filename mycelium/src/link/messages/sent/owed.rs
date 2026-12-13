//! The lines sent ahead of their sayer's presence, which are owed
//! again once it is said: the remembering of one, what the sessions
//! here answer to, and the saying again, a keep's worth at a time.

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
    /// from a sender holding a presence through the link, and no
    /// session answering to this one's sender has had its presence
    /// said over this link or lives here now, by `answered`, the
    /// names such sessions answer to as the store last read, read
    /// once for all the lines sent together. One whose sayer lives
    /// is left out, though the link has yet to say its presence: a
    /// link sends its words ahead of its presences as it opens, and
    /// each line within reach would else go twice at every opening.
    /// A line a node said under its name is no session's, and none
    /// will answer to it. Where no more is remembered the log says
    /// so, once a link.
    ///
    /// A reading that came up short names fewer than live, so a
    /// line of a living sayer it left out is remembered and goes
    /// twice, which the far end answers unsaid: a reading is short
    /// as a node comes back from a start, when a line taken for
    /// sent ahead and not remembered would be the one lost.
    ///
    /// [`Homed::marks_heard`]: crate::link::Homed::marks_heard
    pub(super) fn went_ahead(
        &mut self,
        id: &str,
        body: &Value,
        answered: &mut Option<HashSet<String>>,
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
        if answered.is_none() {
            *answered = Some(self.answered_here());
        }
        let lives =
            (answered.as_ref()).is_some_and(|names| names.contains(&from.to_ascii_uppercase()));
        if lives {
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

    /// Whether `body` is a line of a session living here, by
    /// `answered` as [`Self::went_ahead`] reads it, whose presence
    /// this link hasn't said or has said ended: a far end that hears
    /// this one as a worker lets such a line go, its time waited out,
    /// for want of that presence.
    pub(super) fn sayer_is_unsaid(
        &self,
        body: &Value,
        answered: &mut Option<HashSet<String>>,
    ) -> bool {
        let Some(from) = body.get("from").and_then(Value::as_str) else {
            return false;
        };
        if said_by_a_node(body) || self.said_answering(from) {
            return false;
        }
        let answered = answered.get_or_insert_with(|| self.answered_here());
        answered.contains(&from.to_ascii_uppercase())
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

    /// What the sessions of this machine's own that live answer to,
    /// as the store last read, each in upper case.
    fn answered_here(&self) -> HashSet<String> {
        let boot = store::folders::boot_id();
        (self.store.reading().presences.iter())
            .filter(|presence| self.lives_here(presence, boot.as_deref()))
            .flat_map(|presence| names(&presence.session, &presence.body))
            .map(|name| name.to_ascii_uppercase())
            .collect()
    }

    /// Says again the next lines owed so ([`ahead`]): each went
    /// ahead of its sayer ([`Self::went_ahead`]), and this link has
    /// since said the presence of a session answering to its
    /// sender. The far end let it go if it waited its time out for
    /// a presence, and judges it afresh now. Each goes as it went
    /// the first time and is judged here no more: it stays counted
    /// as sent, and is held back by nothing, so one whose reader
    /// has left the far end since isn't told of as held. They go
    /// [`ahead::A_KEEP`] a keep. The log says how many went, since
    /// nothing else tells a line said twice from one the far end
    /// asked for.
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
             session that answers to their sender: each went while none lived here, and an \
             end that waited its time out for a presence let it go{left}",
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
            let body = (self.store.message(&id)).filter(|body| {
                !is_filed(body) && !mesh::stays_here(body, |earlier| self.store.message(earlier))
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
            let body = unmarked(body);
            let path = self.path_of(true, &body, &mut linked);
            let said = id.clone();
            send(writing, &Frame::Message { id, body, path }).await?;
            self.ahead.settled(&said);
            *went += 1;
        }
        Ok(())
    }
}
