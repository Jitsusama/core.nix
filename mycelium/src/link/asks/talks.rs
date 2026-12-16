//! The talks one end follows and the other carries on with, as the
//! end sees to them: which talks a link opens telling of, the replies
//! kept of one, the talks asked for again once they can be, whether a
//! talk is a worker's own to reply in, a steer delivered to a session
//! here, and the following that waited on what the other end declares.

use std::collections::BTreeMap;
use std::io;
use std::sync::Arc;

use serde_json::Value;
use tokio::io::AsyncWrite;

use crate::link::presence::heard::unkept::looks_after;
use crate::link::steers::{self, Replies};
use crate::link::tally::Counted;
use crate::link::{End, Frame, LOOK_EVERY, send};
use crate::steer::Crossed;
use crate::store::{Reading, Store};
use crate::wire::Response;

/// How many talks a worker replied in that weren't its own as it did
/// are kept to be asked for again ([`End::follow_again`]). One past
/// them takes the place of the one kept longest, which is then
/// carried on with at the next link, so talks that never become the
/// worker's own don't end the asking for as long as the link stands.
/// As many are counted while the writing in them fails
/// ([`End::keep_replies`]), one past them taking the place of the one
/// whose wait is up soonest.
pub(in crate::link) const UNFOLLOWED_MOST: usize = 64;

/// What a worker is yet to be told of the talks this end follows
/// ([`End::follow_again`]).
#[derive(Default)]
pub(in crate::link) struct Unfollowed {
    /// The talks, by address and id, the worker replied in that
    /// weren't its own as it did, whose replies were dropped, the one
    /// kept longest first. Each is a talk this machine has open, so
    /// what a worker has this end keep is held to names of files
    /// here, whatever it says.
    talks: Vec<(String, String)>,
    /// The reading these were last judged by.
    judged: Option<u64>,
    /// Whether the telling that opens a link is still owed
    /// ([`End::send_follow`]): the reading of presence as this one
    /// opened came up short or failed, or the other end, no worker by
    /// its way in, had yet to say what would have it told
    /// ([`Homed::tells_talks`]).
    ///
    /// [`Homed::tells_talks`]: crate::link::Homed::tells_talks
    opening: bool,
    /// Whether the last reading a look asked for to judge these by
    /// failed outright, which the log says once.
    unread: bool,
    /// Of each talk this end couldn't write a reply in, how many
    /// running, and when it is next asked for at the soonest
    /// ([`End::keep_replies`]). Each is a talk this machine has open,
    /// as those kept are.
    unwritten: BTreeMap<(String, String), (u32, tokio::time::Instant)>,
}

impl Unfollowed {
    /// Keeps the talk `id` of `address` to ask the worker for again,
    /// letting go of the one kept longest where they are
    /// [`UNFOLLOWED_MOST`], and has them judged at the next look.
    pub(in crate::link) fn keep(&mut self, address: &str, id: &str) {
        if !(self.talks.iter()).any(|(kept, talk)| kept == address && talk == id) {
            if self.talks.len() >= UNFOLLOWED_MOST {
                self.talks.remove(0);
            }
            self.talks.push((address.to_owned(), id.to_owned()));
        }
        self.judged = None;
    }
}

impl<S: Store> End<S> {
    /// Why a talk of `address` isn't the other end's, a worker's, to
    /// reply in or be told of, if it isn't: judged as a word it signs
    /// is ([`Self::speaks_as`]), by `presences` as they stand now, so
    /// a session kept through its machine answers to `address`, by an
    /// address it is kept listing or its id, and none standing
    /// elsewhere does. An id as the mesh writes one is no address, so
    /// by its sessions' ids alone no talk was a worker's own. A
    /// reading that came up short says nothing of the sessions it
    /// leaves out, one elsewhere that answers to `address` among
    /// them, so by it no talk is the worker's.
    pub(in crate::link) fn talk_refused(
        &self,
        address: &str,
        reading: &Reading,
    ) -> Option<&'static str> {
        if !reading.whole {
            return Some("which a reading of presence that came up short can't judge its own");
        }
        match self.speaks_as(address, &reading.presences) {
            (true, false) => None,
            (_, true) => Some("which a session living elsewhere answers to"),
            (false, false) => Some("which isn't a session of its own"),
        }
    }

    /// Keeps what the other end carried of a talk in this end's copy
    /// ([`steers::keep`]), and has the talk asked for again
    /// ([`Self::follow_again`]) where the copy still ends short of
    /// what came: the reply began past its end, or couldn't be
    /// written. The other end has moved on past what it sent, so the
    /// talk would else go silent for as long as the link stood, and
    /// where the reply was its last the person would never see how it
    /// ended. While the writing in a talk fails, the next ask for it
    /// waits a look, then two, doubling to [`UNSETTLED_LOOKS_MOST`], so
    /// a disk that stays full costs no ask and no line each second.
    /// Counted by the talk, so one that writes neither clears another's
    /// wait nor is held back by it, for [`UNFOLLOWED_MOST`] talks: one
    /// past them takes the place of the one whose wait is up soonest,
    /// which has the least of its wait to lose and is asked for at
    /// the next look. So while the writing fails in more talks than
    /// are counted, a look still asks for one or two of them.
    ///
    /// [`UNSETTLED_LOOKS_MOST`]: crate::link::presence::heard::unkept::UNSETTLED_LOOKS_MOST
    pub(in crate::link) fn keep_replies(&mut self, replies: &Replies) {
        let Some(inboxes) = self.inboxes.as_deref() else {
            return;
        };
        let kept = steers::keep(inboxes, replies);
        // One this machine never opened, or has open no more, is no
        // talk to ask for.
        let has = crate::steer::replies(inboxes, &replies.address, &replies.id)
            .filter(|talk| talk.is_file())
            .and_then(|talk| std::fs::metadata(talk).ok())
            .map(|meta| meta.len());
        let came = u64::try_from(replies.lines.len()).unwrap_or(u64::MAX);
        let short = has.is_some_and(|has| has < replies.from.saturating_add(came));
        let talk = (replies.address.clone(), replies.id.clone());
        if short {
            self.unfollowed.keep(&replies.address, &replies.id);
            if kept.is_err() {
                let now = tokio::time::Instant::now();
                let unwritten = &mut self.unfollowed.unwritten;
                // As many as are kept at the most: one past them
                // takes the place of the one up soonest.
                if unwritten.len() >= UNFOLLOWED_MOST && !unwritten.contains_key(&talk) {
                    let soonest = (unwritten.iter())
                        .min_by_key(|(_, (_, next))| *next)
                        .map(|(talk, _)| talk.clone());
                    if let Some(soonest) = soonest {
                        unwritten.remove(&soonest);
                    }
                }
                let (failed, next) = unwritten.entry(talk).or_insert((0, now));
                *next = now + LOOK_EVERY * looks_after(*failed);
                *failed = failed.saturating_add(1);
            }
        } else {
            self.unfollowed.unwritten.remove(&talk);
        }
        self.kept(&replies.id, kept);
    }

    /// The reading a worker's talks are judged by, or none where it
    /// failed outright, as one whose task is lost does. A reply that
    /// comes by such a one is only dropped, so neither does the link
    /// end by it here: a link made again would meet the same store,
    /// and what waited through this one would go with it. The log
    /// says it once, until a reading is made. A reading made to say
    /// presence ([`Self::read_living`]), as a change, a keep and a
    /// link's opening make, ends the link still.
    async fn reading_of_talks(&mut self) -> Option<Arc<Reading>> {
        match self.reading().await {
            Ok(reading) => {
                self.unfollowed.unread = false;
                Some(reading)
            }
            Err(error) => {
                if !std::mem::replace(&mut self.unfollowed.unread, true) {
                    said!(
                        "{}'s talks wait to be judged its own until presence reads: {error}",
                        self.other
                    );
                }
                None
            }
        }
    }

    /// Whether the talk of `address` is the other end's to be told of:
    /// a worker's by `reading` ([`Self::talk_refused`]), and any talk
    /// where the other end is no worker by its way in, whose talks no
    /// reading judges.
    fn tells_of(&self, address: &str, reading: Option<&Reading>) -> bool {
        reading.is_none_or(|reading| self.talk_refused(address, reading).is_none())
    }

    /// Tells an end that carries steers which talks this end follows, so
    /// it carries on with those whose sessions run on its machine. An
    /// end no worker by its way in is told only where the word is sure
    /// to be wanted ([`Homed::tells_talks`]); where it isn't yet, the
    /// telling is owed to a look ([`Self::follow_again`]).
    ///
    /// [`Homed::tells_talks`]: crate::link::Homed::tells_talks
    pub(in crate::link) async fn send_follow(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Some(inboxes) = self.inboxes.clone().filter(|_| self.said.steers) else {
            return Ok(());
        };
        if !self.worker && !self.homed.tells_talks(self.said.facts) {
            self.unfollowed.opening = true;
            return Ok(());
        }
        let mut talks = tokio::task::spawn_blocking(move || crate::steer::open_talks(&inboxes))
            .await
            .map_err(io::Error::other)?;
        if talks.is_empty() {
            return Ok(());
        }
        // A worker hears only of its own sessions' talks, never which
        // talks this machine's sessions have open. This is said as the
        // link opens, before the worker has said a session over it, so
        // its own are those the store keeps through its machine, as an
        // earlier link left them: the talks a dropped link left open.
        if self.worker {
            // By a reading that came up short none can be judged its
            // own, nor by one that failed, so the telling is owed
            // until a look reads a whole one, rather than left for the
            // next link. The talks are listed again then: however many
            // are open, none is kept meanwhile.
            let reading = self.reading_of_talks().await;
            let Some(reading) = reading.filter(|reading| reading.whole) else {
                self.unfollowed.opening = true;
                self.unfollowed.judged = None;
                return Ok(());
            };
            talks.retain(|talk| self.talk_refused(&talk.address, &reading).is_none());
            if talks.is_empty() {
                return Ok(());
            }
        }
        send(writing, &Frame::Follow { talks }).await
    }

    /// Asks a worker again for each talk it replied in while the talk
    /// wasn't its own ([`Self::talk_refused`]), once it is, from where
    /// this end's copy ends. The worker's end moves on past what it
    /// sends, and this end writes nothing that would leave a gap, so
    /// without this one reply dropped would silence its talk for as
    /// long as the link stood. Judged again only by a reading made
    /// since, so a talk that is never the worker's costs a look
    /// nothing while presence stands still. The telling a link opens
    /// with is made here too where a short reading left it owed, by
    /// the first whole one. A reading that fails outright ends no
    /// link from here ([`Self::reading_of_talks`]).
    ///
    /// An end no worker by its way in is asked the same way for a
    /// talk this end's copy fell short in ([`Self::keep_replies`]),
    /// and told the talks its link opened without once it has said
    /// what has it told ([`Homed::tells_talks`]), each unjudged. One
    /// that isn't told them is asked for none: it would drop the
    /// word.
    ///
    /// [`Homed::tells_talks`]: crate::link::Homed::tells_talks
    pub(in crate::link) async fn follow_again(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !self.worker && !self.homed.tells_talks(self.said.facts) {
            return Ok(());
        }
        let Some(inboxes) = self
            .inboxes
            .as_ref()
            .filter(|_| self.unfollowed.opening || !self.unfollowed.talks.is_empty())
        else {
            return Ok(());
        };
        let inboxes = inboxes.clone();
        let reading = if self.worker {
            let Some(reading) = self.reading_of_talks().await else {
                return Ok(());
            };
            if self.unfollowed.judged.replace(reading.id) == Some(reading.id) {
                return Ok(());
            }
            Some(reading)
        } else {
            None
        };
        let reading = reading.as_deref();
        // One whose writing failed waits its while, and is judged
        // again by this reading once that is up.
        let now = tokio::time::Instant::now();
        let unwritten = &self.unfollowed.unwritten;
        let waits = |talk: &(String, String)| unwritten.get(talk).is_some_and(|(_, at)| now < *at);
        let held = self.unfollowed.talks.iter().any(waits);
        let mut own: Vec<(String, String)> = (self.unfollowed.talks.iter())
            .filter(|talk| !waits(talk) && self.tells_of(&talk.0, reading))
            .cloned()
            .collect();
        if held {
            self.unfollowed.judged = None;
        }
        if self.unfollowed.opening && reading.is_none_or(|reading| reading.whole) {
            self.unfollowed.opening = false;
            let folder = inboxes.clone();
            let open = tokio::task::spawn_blocking(move || crate::steer::open_talks(&folder))
                .await
                .map_err(io::Error::other)?;
            for talk in open {
                let named = (talk.address, talk.id);
                if !own.contains(&named) && self.tells_of(&named.0, reading) {
                    own.push(named);
                }
            }
        }
        let mut talks = Vec::new();
        for (address, id) in own {
            let has = crate::steer::replies(&inboxes, &address, &id)
                .and_then(|path| std::fs::metadata(path).ok())
                .map(|meta| meta.len());
            (self.unfollowed.talks).retain(|(kept, talk)| (kept, talk) != (&address, &id));
            // One whose file is gone is a talk no more.
            match has {
                Some(has) => talks.push(crate::steer::Talk { address, id, has }),
                None => drop(self.unfollowed.unwritten.remove(&(address, id))),
            }
        }
        if talks.is_empty() {
            return Ok(());
        }
        send(writing, &Frame::Follow { talks }).await
    }

    /// Delivers a steer the other end carries to the session it names here,
    /// saying it reached this machine, where this end carries steers. A
    /// line it says the person typed is written so only where that end
    /// made this machine, by the proof its here-mark is kept by.
    pub(in crate::link) fn steered(
        &mut self,
        address: &str,
        steer: &Value,
        checked: bool,
    ) -> Result<Response, String> {
        let here = self.here.clone();
        let makers = self.homed.made && self.proven;
        let from = Crossed { checked, makers };
        match self.following.as_mut() {
            Some(following) => {
                following
                    .deliver(address, steer, from)
                    .map(|()| Response::Steered {
                        machine: here,
                        by: None,
                        carries_on: false,
                        carries_with: false,
                        surface: None,
                    })
            }
            None => Err(format!("{here} carries no steers over this link")),
        }
    }

    /// Follows the talks the other end asked to while what it asks was
    /// refused ([`Homed::refuses_asks`]), once it has said what it
    /// declares and isn't heard as a worker. A worker's are let go, as
    /// they are refused where it says them declared.
    ///
    /// [`Homed::refuses_asks`]: crate::link::Homed::refuses_asks
    pub(in crate::link) fn follow_awaited(&mut self) {
        if self.homed.refuses_asks() {
            return;
        }
        let Some(talks) = self.awaited_follow.take() else {
            return;
        };
        if !self.hears_a_worker()
            && let Some(following) = self.following.as_mut()
        {
            following.follow(talks);
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::link::steers::Following;

    // A look on the person's list is answered from the machine the
    // person is at, so its answer crosses a link to its session, and
    // this end writes it there: the showing it names must be in what
    // the session reads, or it refuses the answer as naming none.
    #[test]
    fn an_answer_the_other_end_carries_is_written_with_the_showing_it_names() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let seen = json!({"act": "answer", "look": "look-1", "value": "seen", "raised": 3,
                          "from": "joel", "at": "2026-12-13T00:56:57.024Z"});

        following
            .deliver("SAK9FZ", &seen, crate::steer::Crossed::seen(true))
            .expect("an answer the other end checked is delivered");

        let inbox = std::fs::read_dir(dir.path().join("SAK9FZ")).expect("its inbox is made");
        let written: Vec<Value> = inbox
            .flatten()
            .filter(|entry| entry.path().extension().is_some_and(|it| it == "json"))
            .map(|entry| std::fs::read_to_string(entry.path()).expect("a steer reads"))
            .map(|steer| serde_json::from_str(&steer).expect("a steer is JSON"))
            .collect();
        assert_eq!(
            written,
            [seen],
            "the one steer written says all the answer said, its showing too"
        );
    }
}
