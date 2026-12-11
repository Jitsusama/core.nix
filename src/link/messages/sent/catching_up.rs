//! The sending of the messages the other end lacks: a catch-up of
//! all within reach, which of them may cross this link, where each
//! one's readers live, and the sending itself.

use crate::link::messages::sent::theirs::LeftToTheirs;
use crate::link::tally::Counted;
use crate::link::{
    Arrivals, End, Frame, HEARD_FROM, Passing, heard_over_a_link, is_filed, now, said_on, send,
    unmarked, usable,
};
use crate::mesh;
use crate::store::Store;
use crate::wire::Fare;
use std::collections::HashSet;
use std::io;
use tokio::io::AsyncWrite;

impl<S: Store> End<S> {
    /// Sends every message within reach the other end lacks, and what the
    /// last link held back that it can use now, and this machine's living
    /// sessions, once each unkept presence is put again, as a watch that
    /// missed a session ending here tells no presence change, only a
    /// rescan or the next keep. What the other end can't use is held back
    /// as ever, so a link opening again after a drop holds back again, as
    /// its Have is answered, what the last held back, until the first
    /// presences there, or a later minute's catch-up, judge it. The
    /// names held are read first, as at a change in presence: a watch
    /// may lose a holder's machine being marked out of reach and tell
    /// nothing of it, not even a rescan, and the minute's keep is then
    /// all that reads when its names are held no longer
    /// ([`Self::names_back`]).
    pub(in crate::link) async fn catch_up(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        self.names_back(writing).await?;
        self.put_unkept().await;
        let ids = self.reached_or_held();
        self.send_messages(ids, writing, true).await?;
        self.hearing.caught_up.get_or_insert_with(now);
        // What its own sessions said before this link's reach goes
        // behind what is within it, once.
        self.read_its_own_back(writing).await?;
        // A watch may have missed this node's carries changing too.
        if self.arrivals == Arrivals::Tells {
            self.tell_arriving(writing).await?;
        }
        // Every session is judged again, whatever stood: whether a
        // quest is kept home, and whether the person gave it, are
        // read from files that tell a link nothing as they change.
        self.judging.anew = None;
        self.send_presence(writing).await
    }

    /// The messages a catch-up judges: those within reach, and those the
    /// last link held back from before it, however long ago they were
    /// sent, and nothing else older. What is held back waits on where
    /// its peers live, which moves with no word from the other end, as
    /// when a machine has been out of reach long enough to count no more.
    fn reached_or_held(&self) -> Vec<String> {
        let mut ids = self.store.message_ids(self.reach);
        let within: HashSet<&String> = ids.iter().collect();
        let kept: Vec<String> = (self.held_back.ids())
            .filter(|id| !within.contains(id))
            .cloned()
            .collect();
        ids.extend(kept);
        ids
    }

    /// `ids` where a line may cross this link, and none where the
    /// other end is the machine that keeps copies ([`copies`]): the
    /// writer would hold each back, so none is judged for it, noted
    /// as sent there or held back under its name, and the node's
    /// word that a line reached nobody stands.
    ///
    /// [`copies`]: crate::link::copies
    fn lines_that_cross(&self, ids: Vec<String>) -> Vec<String> {
        if self.copies().is_some() {
            return Vec::new();
        }
        ids
    }

    /// Sends the messages among `ids` the other end doesn't hold yet,
    /// except those that stay on this machine and, when `judged`, those
    /// it can't use, which are held back until it can. None goes to
    /// the machine that keeps copies ([`Self::lines_that_cross`]).
    pub(in crate::link) async fn send_messages(
        &mut self,
        ids: Vec<String>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
        judged: bool,
    ) -> io::Result<()> {
        let mut lives = None;
        let mut linked = None;
        let mut answered = None;
        let mut left = LeftToTheirs::default();
        // What is held moves the record as it moves, so a send that fails
        // after it still leaves it to be kept as the link ends.
        for id in self.lines_that_cross(ids) {
            if self.held_back.aged.contains(&id) {
                continue;
            }
            if self.has.contains(&id) {
                // The far end holds it, so it is held back no more.
                self.held_back.let_go(&id);
                continue;
            }
            // One held back is judged by what was kept of it, so its
            // file is read only once the other end can use it.
            if judged && self.held_back.holds(&id) {
                let lives = lives.get_or_insert_with(|| self.lives());
                let store = &self.store;
                let usable = self
                    .held_back
                    .usable(&id, lives, |earlier| store.message(earlier));
                if usable == Some(false) {
                    self.fared(&id, Fare::Held);
                    continue;
                }
            }
            let Some(body) = self.store.message(&id) else {
                continue;
            };
            // One filed here is told to nobody, so it goes by no
            // link either, whose reach may be before its stamp.
            let stays = is_filed(&body);
            if stays || mesh::stays_here(&body, |earlier| self.store.message(earlier)) {
                self.has.insert(id);
                continue;
            }
            // A line kept with no word of a link, said under a name
            // a session of another machine holds and none here
            // answers to, is no line of this machine's own sessions:
            // it is judged as one heard over a link is
            // ([`Self::said_by_anothers`]).
            let passing = self.passing();
            let heard = heard_over_a_link(&body);
            let theirs =
                !heard && passing != Passing::EachOn && self.said_by_anothers(&body, &mut left);
            match passing {
                Passing::EachOn => {}
                _ if !(heard || theirs) => {}
                Passing::NoneOn => {
                    // Never this end's to send, so it is held back no
                    // more and judged no more. It is the far end's by
                    // another way, its home's link, its maker's or
                    // the sibling's that said it, so it is noted as
                    // one held there: the node, which can't see that
                    // link, tells its sender nothing. Not so one kept
                    // as the word of a machine this node reached as a
                    // worker, and heard from no other: it is taken to
                    // stop here, so it is noted at none and its sender
                    // is told, but where that machine says it links
                    // the far end itself, which sends it there: the
                    // node reads that word and tells nobody
                    // ([`crate::node`]'s `past_its_worker`). One too
                    // old to say what it links is told all the same.
                    let stops = body.get(HEARD_FROM).is_none()
                        && said_on(&body).is_some_and(|machine| self.store.is_worker(machine));
                    if !stops {
                        self.store.note_far_has(&self.other, &id, false);
                    }
                    self.fared(&id, if stops { Fare::Held } else { Fare::There });
                    self.held_back.let_go(&id);
                    if theirs {
                        left.leave(&id, &body);
                    }
                    self.has.insert(id);
                    continue;
                }
                Passing::Unsettled => {
                    // Held as one the other end can't use yet is, with
                    // nothing kept of it: each minute's catch-up reads
                    // it again until both ends have said what they
                    // declare, and an hour sets it aside until they
                    // do ([`Self::retell`]).
                    self.held_back.hold(id, None);
                    continue;
                }
            }
            // A worker's own sessions' words go whole to a machine
            // a person works at, whoever they are aimed at.
            let own = !heard_over_a_link(&body);
            let whole = own && self.tells_its_own_whole();
            if judged && !whole {
                let lives = lives.get_or_insert_with(|| self.lives());
                let (usable, aim) = lives.judged(&body, |earlier| self.store.message(earlier));
                if !usable {
                    self.fared(&id, Fare::Held);
                    self.held_back.hold(id, aim);
                    continue;
                }
            }
            self.held_back.release(&id);
            self.has.insert(id.clone());
            if own {
                self.went_ahead(&id, &body, &mut answered);
            }
            // Where this machine heard it is its own to know.
            let body = unmarked(body);
            // Noted as sent before it is written, since a far end slow
            // to read it is no reason to tell its sender it went
            // nowhere; a write that fails ends the link, and the next
            // sends it again.
            self.store.note_far_has(&self.other, &id, true);
            self.fared(&id, Fare::Sent);
            let path = self.path_of(own, &body, &mut linked);
            send(writing, &Frame::Message { id, body, path }).await?;
        }
        self.says_left(&left);
        Ok(())
    }

    /// Where the sessions the other end sent and every machine known
    /// live now, as a message is judged by ([`usable::Lives`]), the
    /// other end a worker or not as this end sends to it
    /// ([`Self::sends_to_a_worker`]). The reading is asked of the store
    /// at each use and never kept across a wait, so what was built of
    /// it is the one every link on this thread shares
    /// ([`usable::known`]). What comes of it is kept across waits: a
    /// batch of messages is judged by the one the first of them to be
    /// judged took, held across each send, so a far end that reads
    /// slowly is judged for the rest of its batch by where sessions
    /// lived then. That costs two things. What it holds back is
    /// judged again at the next catch-up, unless a keep comes first
    /// that finds the message sent over an hour before ([`HELD_FOR`],
    /// counted from when it was sent and read at the keep, however
    /// lately it was held): the keep after a minute's own catch-up,
    /// or the one as the link ends, sets it aside, and a link that
    /// follows judges it only within its own reach. And what it
    /// sends that a judging then would hold back, for a peer gone
    /// from the far end since or come to live on another machine, is
    /// sent once, noted as sent so its sender is told nothing of it,
    /// and judged no more on this link.
    ///
    /// [`HELD_FOR`]: crate::link::messages::sent::held_back::HELD_FOR
    pub(in crate::link) fn lives(&self) -> usable::Lives {
        let worker = self.sends_to_a_worker();
        let known = usable::known(&self.store.reading(), now());
        usable::Lives::among(known, &self.other, worker).hearing(self.spoken.values())
    }
}
