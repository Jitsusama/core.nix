//! The sending of the messages the other end lacks: which of them
//! a catch-up judges, which may cross this link, where each one's
//! readers live, and the sending itself.

use crate::link::messages::sent::got::say_got;
use crate::link::messages::sent::held_back::HELD_FOR;
use crate::link::messages::sent::leaves::Leaves;
use crate::link::messages::sent::theirs::LeftToTheirs;
use crate::link::tally::Counted;
use crate::link::{
    End, Frame, HEARD_FROM, Passing, heard_over_a_link, is_filed, millis, now, said_on, send,
    unmarked, usable,
};
use crate::mesh;
use crate::store::Store;
use crate::store::folders::sent_since;
use crate::wire::Fare;
use serde_json::Value;
use std::collections::HashSet;
use std::io;
use tokio::io::AsyncWrite;

impl<S: Store> End<S> {
    /// Sends the messages a catch-up judges: those within reach and
    /// sent no more than a week before now ([`REACH`]), and those
    /// held back from before that, however long ago they were sent,
    /// and nothing else older. What is held back waits on where its
    /// peers live, which moves with no word from the other end, as
    /// when a machine has been out of reach long enough to count no
    /// more. The week is from now and not from when the link began:
    /// a link whose reach is the week before it began read lines
    /// older than a week by as long as it had stood. Now is the
    /// link's own clock's, what the wall clock read as it began and
    /// how long it has stood ([`FarHas::reads_from`]), so a wall
    /// clock that jumps has no catch-up read nothing, and one set
    /// back has none read what was forgotten. What this end noted
    /// from before that week, and what it noted that says no time,
    /// is forgotten behind the sending ([`FarHas::forget`]), but
    /// what was set aside past its hour, which is judged again
    /// however old it is, and what the other end said in the last
    /// ten minutes. The first catch-up of the first link to a
    /// worker this end reached judges, of the two hours before it,
    /// what names peers alone ([`Self::owed_from_before`]). A
    /// minute's keep within ten minutes of a catch-up that read the
    /// week reads from an hour before that one, with those held
    /// back, and forgets nothing ([`FarHas::reads_near`]).
    ///
    /// [`REACH`]: crate::link::messages::sent::have::REACH
    /// [`FarHas::forget`]: crate::link::messages::sent::far_has::FarHas::forget
    /// [`FarHas::reads_from`]: crate::link::messages::sent::far_has::FarHas::reads_from
    /// [`FarHas::reads_near`]: crate::link::messages::sent::far_has::FarHas::reads_near
    pub(in crate::link) async fn send_reached_or_held(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let week = self.has.reads_from();
        let near = self.has.reads_near(now());
        let from = near.map_or(week, |near| near.max(week));
        // Listed ahead of all this takes from the end, so a keep
        // let go of while it lists, as that of a link taken over
        // is, has taken nothing the link's end would keep.
        let listed = self.listed_away(self.reach.max(from)).await?;
        let first = self.held_back.take_first_from();
        let mut ids = first.map_or_else(Vec::new, |from| self.owed_from_before(from.max(week)));
        ids.extend(listed);
        let within: HashSet<&str> = ids.iter().map(String::as_str).collect();
        // And what waited a minute for the other end's word that
        // it got it, which may be stamped before the reach.
        let due = self.held_back.awaited.due();
        let kept: Vec<String> = (self.held_back.ids())
            .chain(due.iter().map(String::as_str))
            .filter(|id| !within.contains(id))
            .map(str::to_owned)
            .collect();
        ids.extend(kept);
        self.send_messages(ids, writing, true).await?;
        // What a link is handed stays in hand past its first catch-up
        // where the other machine may yet say a reach that holds it.
        if !self.opens_unheard() {
            self.held_back.caught_up();
        }
        if near.is_none() {
            let aged = &self.held_back.aged;
            self.has.forget(week, |id| aged.contains(id));
        }
        Ok(())
    }

    /// The ids of the messages held that were sent at or after
    /// `since`, listed away from the node's one thread, which the
    /// node's loop and every link share: the folders are listed from
    /// the disk and their names sorted, tens of thousands of them on
    /// a busy machine, and nothing that crosses the node waits on
    /// that. A listing whose task is lost is an error and no empty
    /// list: the catch-up it was for sends nothing and counts
    /// nothing as read, and its link ends on it.
    async fn listed_away(&mut self, since: i64) -> io::Result<Vec<String>> {
        let store = self.store.clone();
        tokio::task::spawn_blocking(move || store.message_ids(since))
            .await
            .map_err(io::Error::other)
    }

    /// The lines sent since `from` and before this link's reach
    /// that a session come to live at the other end may be owed
    /// ([`usable::Aim::owed_from_before`]): an answer, or a line
    /// sent within the hour a line is held ([`HELD_FOR`]), that
    /// names peers alone. Each line sent since `from` is read from
    /// its file for it, and each it takes again as it is judged
    /// and as it goes; a link does so once
    /// ([`HeldBack::kept_for`]).
    ///
    /// [`HeldBack::kept_for`]: crate::link::messages::sent::held_back::HeldBack::kept_for
    fn owed_from_before(&self, from: i64) -> Vec<String> {
        let hour = now() - millis(HELD_FOR);
        let owed = |id: &String| {
            let body = self.store.message(id);
            body.is_some_and(|body| usable::Aim::owed_from_before(&body, sent_since(id, hour)))
        };
        let mut ids = self.store.message_ids(from);
        ids.retain(|id| !sent_since(id, self.reach) && owed(id));
        ids
    }

    /// Holds, as the link ends, what its first catch-up would have
    /// taken from before its reach ([`Self::owed_from_before`]),
    /// where no catch-up of its own took it: each as a word the
    /// link after is handed ([`HeldBack::hand_on`]), named in the
    /// record this one leaves. The first link to a worker marks its
    /// machine linked as it is let in, so the link after one that
    /// ended before its catch-up reaches ten minutes back and reads
    /// no two hours: unnamed, what a session come to live there is
    /// owed was sent it by no link. Only an end that leaves in
    /// order keeps them, as it does all it holds.
    ///
    /// [`HeldBack::hand_on`]: crate::link::messages::sent::held_back::HeldBack::hand_on
    pub(super) fn hand_on_what_is_owed(&mut self) {
        let Some(from) = self.held_back.take_first_from() else {
            return;
        };
        let owed = self.owed_from_before(from.max(self.has.reads_from()));
        for id in self.lines_that_cross(owed) {
            self.held_back.hand_on(id);
        }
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

    /// The message `id` as its file reads, with whether it stays on
    /// this machine; nothing where no file holds it, or where it
    /// waits on the judge of what leaves a machine ([`leaves`]): one
    /// not marked yet, and one marked to stay, which is passed over
    /// with nothing noted of it, since its mark is one run of a
    /// node's answer and an end that outlives that node may be told
    /// another. One
    /// filed here is told to nobody, so it goes by no link either,
    /// whose reach may be before its stamp, and stays as one said to
    /// go no further does, whatever the judge marked. A line held
    /// back as one the other end can't use was read here and judged
    /// to go before it was held, and is read here again as it turns
    /// usable, so one whose mark turned meanwhile is never sent.
    fn read_to_cross(&self, id: &str) -> Option<(Value, Leaves)> {
        let body = self.store.message(id)?;
        if is_filed(&body) || mesh::stays_here(&body, |earlier| self.store.message(earlier)) {
            return Some((body, Leaves::Stays));
        }
        let leaves = self.line_leaves(id, &body);
        matches!(leaves, Leaves::Goes | Leaves::Stays).then_some((body, leaves))
    }

    /// Sends the messages among `ids` the other end doesn't hold yet,
    /// except those that stay on this machine and, when `judged`, those
    /// it can't use, which are held back until it can, or until an
    /// answer judges a machine a reach holds
    /// ([`Self::holds_lines_for_a_hold`]), from which one whose
    /// sayer it has yet to be told of is held too. None goes to
    /// the machine that keeps copies ([`Self::lines_that_cross`]).
    pub(in crate::link) async fn send_messages(
        &mut self,
        ids: Vec<String>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
        judged: bool,
    ) -> io::Result<()> {
        let mut lives = None;
        let mut linked = None;
        let mut untold_alone = None;
        let mut left = LeftToTheirs::default();
        let says_got = self.says_got();
        let mut got = Vec::new();
        // What is held moves the record as it moves, so a send that fails
        // after it still leaves it to be kept as the link ends.
        for id in self.lines_that_cross(ids) {
            if self.held_back.aged.contains(id.as_str()) {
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
                    if self.holds_lines_for_a_hold() {
                        self.held_back.turn_to_a_hold(&id);
                    }
                    continue;
                }
            }
            // One that waits on the judge of what leaves is passed
            // over with nothing noted of it, so the change its
            // mark's landing tells is read as a line not sent yet.
            let Some((body, leaves)) = self.read_to_cross(&id) else {
                continue;
            };
            if leaves == Leaves::Stays {
                self.has.insert(id);
                continue;
            }
            // A line kept with no word of a link, said under a name
            // a session of another machine holds and none here
            // answers to, is no line of this machine's own sessions:
            // it is judged as one heard over a link is
            // ([`Self::left_to_theirs`]).
            let passing = self.passing();
            let heard = heard_over_a_link(&body);
            let theirs = !heard && self.left_to_theirs(passing, &body, &mut left, &mut lives);
            match passing {
                Passing::EachOn => {}
                _ if !(heard || theirs) => {}
                Passing::NoneOn => {
                    self.leave_to_another_way(&id, &body, theirs.then_some(&mut left));
                    // Its maker is told this machine holds it, and
                    // sends no copy of its own ([`got`]).
                    if says_got && heard {
                        got.push(id.clone());
                    }
                    self.has.insert(id);
                    continue;
                }
                Passing::Unsettled => {
                    // Held as one the other end can't use yet is, with
                    // nothing kept of it: each minute's catch-up reads
                    // it again until each machine is known for a
                    // worker or none, and an hour sets it aside until
                    // then ([`Self::retell`]), as does coming while as
                    // many wait as a minute reads again.
                    self.held_back.wait(id);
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
                    if self.holds_lines_for_a_hold() {
                        self.held_back.hold_for_a_hold(id, aim);
                    } else if !self.leaves_in_hand(&id) {
                        // One handed on stays in hand, under no hour,
                        // at a link's opening.
                        self.held_back.hold(id, aim);
                    }
                    continue;
                }
            }
            // One whose sayer a held machine has yet to be told of
            // would be let go there for want of that presence, and
            // the few a hold tells may leave its sayer out. So may
            // those a machine yet to say itself is told as a link
            // opens, of a line the last link handed on: it is left
            // in hand.
            let held = own && self.holds_lines_for_a_hold();
            let unsaid = (held || (own && self.opens_unheard())) && self.sayer_is_unsaid(&body);
            if unsaid && (held || self.held_back.leave_in_hand(&id)) {
                self.fared(&id, Fare::Held);
                if held {
                    self.held_back.hold_for_a_hold(id, None);
                }
                continue;
            }
            // A copy of a line the worker that said it sends there
            // itself waits a minute for the far end's word of it.
            if heard && self.awaits_its_got(&id) {
                continue;
            }
            self.held_back.release(&id);
            self.has.insert(id.clone());
            if own {
                self.went_ahead(&id, &body, &mut untold_alone);
            }
            // Where this machine heard it is its own to know, and
            // that its sender was proved is said on only where this
            // machine's node keeps that it was, which an end apart
            // from that node asks it.
            let body = self.as_its_node_proved(&id, unmarked(body)).await;
            // Noted as sent before it is written, since a far end slow
            // to read it is no reason to tell its sender it went
            // nowhere; a write that fails ends the link, and the next
            // sends it again. One that only follows its sender is
            // noted as held there: it reached nobody it was for. An
            // end that follows is one its node keeps, which says to no
            // node how a line fared: of such a line the note stands.
            let sent = !self.only_follows(lives.as_ref(), &body);
            self.store.note_far_has(&self.other, &id, sent);
            self.fared(&id, if sent { Fare::Sent } else { Fare::There });
            let path = self.path_of(own, &body, &mut linked);
            send(writing, &Frame::Message { id, body, path }).await?;
        }
        self.says_left(&left);
        say_got(&got, writing).await
    }

    /// Notes `id`, a line never this end's to send, as held back no
    /// more and judged no more, and counts it in `left` where it is
    /// another machine's session's. It is the far end's by another
    /// way, its home's link, its maker's or the sibling's that said
    /// it, so it is noted as one held there: the node, which can't
    /// see that link, tells its sender nothing. Not so one kept as
    /// the word of a machine this node reached as a worker, and
    /// heard from no other: it is taken to stop here, so it is noted
    /// at none and its sender is told, but where that machine says it
    /// links the far end itself, which sends it there: the node reads
    /// that word and tells nobody ([`crate::node`]'s
    /// `past_its_worker`). One too old to say what it links is told
    /// all the same. Judged no more while its id is noted, that is:
    /// one whose id the link forgot is judged anew as its file
    /// changes (`FarHas::forget`).
    fn leave_to_another_way(&mut self, id: &str, body: &Value, left: Option<&mut LeftToTheirs>) {
        let stops = body.get(HEARD_FROM).is_none()
            && said_on(body).is_some_and(|machine| self.store.is_worker(machine));
        if !stops {
            self.store.note_far_has(&self.other, id, false);
        }
        self.fared(id, if stops { Fare::Held } else { Fare::There });
        self.held_back.let_go(id);
        if let Some(left) = left {
            left.leave(id, body);
        }
    }

    /// Whether `body`, kept here with no word of a link, is left to
    /// the machine its sender lives on, by an end that passes words
    /// on as `passing` says: it was said under a name only a session
    /// of another machine holds ([`Self::said_by_anothers`], which
    /// counts it in `left`), and is no answer that goes after its
    /// sayer to a proved worker beside
    /// ([`Self::goes_after_its_sayer`]). An end that passes each
    /// word on leaves none.
    fn left_to_theirs(
        &self,
        passing: Passing,
        body: &Value,
        left: &mut LeftToTheirs,
        lives: &mut Option<usable::Lives>,
    ) -> bool {
        passing != Passing::EachOn
            && self.said_by_anothers(body, left)
            && !self.goes_after_its_sayer(body, lives)
    }

    /// Whether `body`, kept here with no word of a link, is an answer
    /// that goes after its sayer to the other end, a worker beside
    /// that the link proved ([`usable::Lives::follows_its_sender`]),
    /// as `lives` says, built here where its batch judged none yet.
    /// The session that gave it lived here then and lives there now,
    /// so no machine but this one holds it: left as one its sender's
    /// machine says ([`Self::said_by_anothers`]), it reached nobody.
    fn goes_after_its_sayer(&self, body: &Value, lives: &mut Option<usable::Lives>) -> bool {
        self.hears_a_proven_sibling()
            && (lives.get_or_insert_with(|| self.lives())).follows_its_sender(body)
    }

    /// Whether `body`, a message this end sends, goes only after its
    /// own sender ([`usable::Lives::for_its_sender_alone`]), as
    /// `lives` says where its batch judged any: such a one is noted
    /// as held at the far end and not as sent there, so the node
    /// still tells its sender where it reached nobody it was for.
    fn only_follows(&self, lives: Option<&usable::Lives>, body: &Value) -> bool {
        lives.is_some_and(|lives| {
            lives.for_its_sender_alone(body, |earlier| self.store.message(earlier))
        })
    }

    /// Where the sessions the other end sent and every machine known
    /// live now, as a message is judged by ([`usable::Lives`]), the
    /// other end a worker or not as this end sends to it
    /// ([`Self::sends_to_a_worker`]), and a machine a reach holds as
    /// one ([`Self::holds_lines_for_a_hold`]); an answer follows its
    /// sender there where this end reached the other as a worker, or
    /// the other is a worker beside this one that the link proved
    /// ([`usable::Lives::following`]). The reading is asked of the store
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
    /// lately it was held; two hours for an answer that may yet go
    /// after its sender): the keep after a minute's own catch-up,
    /// or the one as the link ends, sets it aside, and a link that
    /// follows judges it only within its own reach. And what it
    /// sends that a judging then would hold back, for a peer gone
    /// from the far end since or come to live on another machine, is
    /// sent once, noted as sent so its sender is told nothing of it,
    /// and judged no more on this link while its id is noted
    /// ([`FarHas::forget`]).
    ///
    /// [`HELD_FOR`]: crate::link::messages::sent::held_back::HELD_FOR
    /// [`FarHas::forget`]: crate::link::messages::sent::far_has::FarHas::forget
    fn lives(&self) -> usable::Lives {
        let worker = self.sends_to_a_worker() || self.holds_lines_for_a_hold();
        let known = usable::known(&self.store.reading(), now());
        usable::Lives::among(known, &self.other, worker)
            .hearing(self.spoken.values())
            .following(self.worker || self.hears_a_proven_sibling())
    }
}
