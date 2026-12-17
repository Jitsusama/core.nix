//! A bidding this machine's node keeps, told over a link the node
//! keeps in its own process for the other end's node to keep beside
//! its own: what wakes such an end, what its node hands it to tell,
//! which end is told and which biddings.
//!
//! The node hands its links every bidding bid at it that stands, as
//! it starts and each time those change ([`Asks::biddings_told`]),
//! never for one another machine told it, and an end tells the
//! other end each of them it hasn't told as it stands now: all of
//! them as the link opens, and after that the ones kept since. One
//! that stands no more is told to nobody, since each node lets its
//! own lapse by its own clock. A link the other machine dialled runs
//! apart from the node, which hands it none, so it tells none.
//!
//! An arrangement its node keeps is told the same way and after the
//! biddings ([`Asks::arrangements_told`]), to an end whose hello says
//! it takes one: each made at this machine, an ended one as any.
//!
//! What this machine's viewers show wakes an end the same way, and
//! the end names it after the arrangements ([`End::say_shown`]).
//!
//! A move of what the machine says of itself wakes an end too,
//! with what the node read: the word of whether the person is here
//! ([`Asks::machine_moved`]) and what its queue's record sums to
//! ([`Asks::lacks_moved`]). An end says its machine anew only where
//! either is another than it said last ([`SaidLast`]). The end of a
//! link the other machine dialled is woken with the same, by the
//! line its node writes it (`carried/moved.rs`).

use super::ForNode;
use crate::facts::{Here, Machine};
use crate::link::asks::measured::Measured;
use crate::link::asks::relayed_ends::Handed;
use crate::link::frames::read_and_sent::send;
use crate::link::frames::tally::Counted;
use crate::link::lacks_watch::sum_said;
use crate::link::membership::Hello;
use crate::link::presence::told::shown::Shown;
use crate::link::starts::{self, Asking, Asks, Starting};
use crate::link::{End, Frame};
use crate::store::Store;
use serde_json::Value;
use std::collections::HashSet;
use std::io;
use std::sync::Arc;
use tokio::io::AsyncWrite;
use tokio::sync::watch;

/// What wakes each link's end the node keeps in its own process, as
/// the node last said it: that what this machine says of itself
/// moved ([`Asks::machine_moved`], [`Asks::lacks_moved`]), and the
/// biddings its node keeps ([`Asks::biddings_told`]), and its book
/// of starts, where it handed one ([`Asks::ends_read_of`]). One
/// value the node writes over, never a queue: an end that wakes
/// late reads the latest of each. The end of a link the other
/// machine dialled holds one of its own, which the line its node
/// writes it says the moves in ([`Self::heard`]).
#[derive(Debug, Clone, Default)]
pub(in crate::link) struct Woke {
    /// The word the file that marks whether the person is here held
    /// as the node last read it for a move.
    here: Option<Here>,
    /// Whether the node has read that file for a move at all: it
    /// reads it at a change, so until one a word an end said is
    /// held against nothing.
    here_read: bool,
    /// What the queue's record that says what a session started
    /// here would lack summed to as the node last read it: none
    /// where it has read none.
    lacks_sum: Option<u64>,
    /// How many moves the node has said. Each is heard as another,
    /// the same word said again too.
    pub(in crate::link) moves: u64,
    /// The last measure of this machine one of the node's links
    /// took, which stands a while for them all ([`Measured`]).
    pub(in crate::link) measured: Measured,
    /// Every bidding the node keeps that stands, as it last handed
    /// them: none until it hands any.
    told: Option<Arc<Vec<Value>>>,
    /// Every arrangement made at the node that it keeps, as it last
    /// handed them: none until it hands any.
    arranged: Option<Arc<Vec<Value>>>,
    /// The node's book of starts, for how the holds of relayed
    /// starts ended: none until it hands one.
    pub(in crate::link::asks) ends: Option<Handed>,
    /// What the programs that draw for this machine's viewers said
    /// they show ([`Asks::shown_told`]).
    pub(in crate::link) shown: Shown,
}

impl Woke {
    /// Notes that the node said this machine moved, with `here`.
    pub(in crate::link) const fn moved(&mut self, here: Option<Here>) {
        self.here = here;
        self.here_read = true;
        self.moves = self.moves.wrapping_add(1);
    }

    /// Notes that the node read its queue's record as summing to
    /// another than before, `sum`.
    const fn lacks_moved(&mut self, sum: u64) {
        self.lacks_sum = Some(sum);
        self.moves = self.moves.wrapping_add(1);
    }

    /// Notes what the node of an end it doesn't keep in its own
    /// process wrote that end: a move, with all its node read. It
    /// writes no word where it read none, which this end can't tell
    /// from a file that holds none, so the word is weighed either
    /// way: at the cost of one measure, once ([`SaidLast::owes`]).
    pub(in crate::link) const fn heard(&mut self, here: Option<Here>, lacks_sum: Option<u64>) {
        self.lacks_sum = lacks_sum;
        self.moved(here);
    }

    /// What the node read as it last said a move: the word of
    /// whether the person is here and what its queue's record
    /// summed to, none of either where it read none.
    pub(in crate::link) const fn read(&self) -> (Option<Here>, Option<u64>) {
        (self.here, self.lacks_sum)
    }
}

/// What tells a link begun with `starting` that its node woke it:
/// as [`starts::moves_of`] gives it for an end the node keeps in
/// its own process, marked as having something to read, so an end
/// wakes once as it opens and tells the biddings that stood before
/// it did; and for the end of a link the other machine dialled,
/// what the line its node writes it wakes, as `handed_on` holds it.
pub(in crate::link) fn wakes_of(
    starting: Option<&Starting>,
    handed_on: &ForNode,
) -> Option<watch::Receiver<starts::Moved>> {
    if matches!(starting?.asking.as_ref()?, Asking::Dialled) {
        return Some(handed_on.woken.clone());
    }
    let mut wakes = starts::moves_of(starting)?;
    wakes.mark_changed();
    Some(wakes)
}

/// What an end last said with its machine of what its node wakes it
/// for, and what it last weighed a wake against.
#[derive(Debug, Default)]
pub(in crate::link) struct SaidLast {
    /// The word of whether the person is here and the sum of what
    /// its machine says a session started there would lack
    /// ([`sum_said`]), as this end last said them with a machine
    /// its node answered: none until it says one.
    said: Option<(Option<Here>, u64)>,
    /// What the node had read as this end last measured for a wake
    /// ([`Woke::read`]).
    weighed: Option<(Option<Here>, Option<u64>)>,
}

impl SaidLast {
    /// Whether this end has said a machine its node answered.
    pub(in crate::link) const fn opened(&self) -> bool {
        self.said.is_some()
    }

    /// Holds what `machine` says as said, where its node answered:
    /// a frame the node did not answer says nothing of the person
    /// or of what is lacked, so it moves nothing.
    pub(in crate::link) fn says(&mut self, machine: &Machine) {
        if machine.declares_nothing || machine.declared.is_some() {
            self.said = Some(of(machine));
        }
    }

    /// Whether a wake with what `woke` holds has this end measure
    /// its machine: where it has said none, or the node read a word
    /// or a sum that is another than this end said last. Not where
    /// this end measured for just that reading already: a machine
    /// may say another than its node read for good, as one within
    /// another says nothing lacked, and a wake is the node's to say for
    /// more than one reason, so each reading costs one measure.
    fn owes(&self, woke: &Woke) -> bool {
        let Some((here, sum)) = self.said else {
            return true;
        };
        let moved =
            (woke.here_read && woke.here != here) || woke.lacks_sum.is_some_and(|read| read != sum);
        moved && self.weighed != Some(woke.read())
    }
}

/// What `machine` says of what a node wakes its links for.
fn of(machine: &Machine) -> (Option<Here>, u64) {
    let here = machine.here_mark.as_ref().map(|mark| mark.mark);
    (here, sum_said(machine))
}

/// What one end of a link holds of telling the other end its node's
/// biddings.
#[derive(Debug, Default)]
pub(super) struct Telling {
    /// Whether the other end's hello says it takes one (`biddings`).
    takes: bool,
    /// Whether this end made the other end's machine: its way in
    /// releases that machine, and that end's doesn't this one.
    pub(super) made: bool,
    /// How many moves the node had said as this end last looked.
    moves: u64,
    /// What this end told last: every bidding that stood then.
    told: Option<Arc<Vec<Value>>>,
    /// Whether the other end's hello says it takes an arrangement
    /// (`arrangements`).
    takes_arranged: bool,
    /// The arrangements this end told last: every one kept then.
    arranged: Option<Arc<Vec<Value>>>,
}

impl Telling {
    /// What an end holds as it opens, the other end having said
    /// `other` and this end's way in releasing that end's machine or
    /// not (`releases`): nothing told yet and no move seen. So an end
    /// that opens after its node said a move weighs that move's word
    /// once, as it first wakes, and says its machine again only where
    /// that word is another than the one it said as it opened.
    pub(super) const fn opening(other: &Hello, releases: bool) -> Self {
        Self {
            takes: other.biddings,
            made: releases && !other.releases,
            moves: 0,
            told: None,
            takes_arranged: other.arrangements,
            arranged: None,
        }
    }

    /// Whether the node said a move since this end last looked, which
    /// counts it as seen.
    pub(super) const fn moved(&mut self, woke: &Woke) -> bool {
        let seen = self.moves;
        self.moves = woke.moves;
        seen != woke.moves
    }

    /// The biddings of `standing`, what the node handed last, that
    /// this end is yet to tell the other, which it then holds as
    /// told. None where the other end takes none, nor where it would
    /// believe none of this one: an end takes a bidding only from a
    /// machine it tells its carries with (`shows`) or the one that
    /// made it. One is told again only as it stands differently, and
    /// one told that stands no more is told to nobody.
    fn owed(&mut self, shows: bool, standing: Option<&Arc<Vec<Value>>>) -> Vec<Value> {
        let Some(standing) = standing else {
            return Vec::new();
        };
        if !(self.takes && (shows || self.made)) {
            return Vec::new();
        }
        untold(&mut self.told, standing)
    }

    /// The arrangements of `kept`, what the node handed last, that
    /// this end is yet to tell the other, as [`Self::owed`] has a
    /// bidding: none where the other end's hello says it takes none.
    fn owed_arranged(&mut self, shows: bool, kept: Option<&Arc<Vec<Value>>>) -> Vec<Value> {
        let Some(kept) = kept else {
            return Vec::new();
        };
        if !(self.takes_arranged && (shows || self.made)) {
            return Vec::new();
        }
        untold(&mut self.arranged, kept)
    }
}

/// Each of `standing` that `told`, what an end told last, doesn't
/// hold as it stands now: all of them where it told none yet. What
/// stands is then held as told.
fn untold(told: &mut Option<Arc<Vec<Value>>>, standing: &Arc<Vec<Value>>) -> Vec<Value> {
    let last = told.replace(Arc::clone(standing));
    let Some(last) = last else {
        return standing.to_vec();
    };
    if Arc::ptr_eq(&last, standing) {
        return Vec::new();
    }
    let told: HashSet<String> = last.iter().map(Value::to_string).collect();
    let untold = |one: &&Value| !told.contains(&one.to_string());
    standing.iter().filter(untold).cloned().collect()
}

impl Asks {
    /// Tells each link of the node that what its queue's record
    /// says a session started on this machine would lack moved, so
    /// each says its machine again now rather than at its next
    /// keep: one frame a link, and a line to the end of each link
    /// another machine dialled that reads one (`carried/moved.rs`).
    /// The node says it as the record changes
    /// ([`crate::link::lacks_watch`]), which paces it and reads the
    /// record once for them all: `sum` is what it sums to now, and
    /// a link that last said a machine of that sum measures
    /// nothing.
    pub fn lacks_moved(&self, sum: u64) {
        self.moves_said().send_modify(|woke| woke.lacks_moved(sum));
    }

    /// Hands each link the node keeps in its own process every
    /// bidding its node keeps that stands, `standing`, so each tells
    /// the other end those it hasn't: the node says it as it starts
    /// and each time those bid at it change, and never for one
    /// another machine told it. A link the other machine dialled
    /// hears nothing of it.
    pub fn biddings_told(&self, standing: Arc<Vec<Value>>) {
        self.moves_said()
            .send_modify(|woke| woke.told = Some(standing));
    }

    /// What the node last handed its links to tell.
    #[cfg(test)]
    pub(crate) fn biddings_handed(&self) -> Option<Arc<Vec<Value>>> {
        self.moves_said().borrow().told.clone()
    }

    /// Hands each link the node keeps in its own process every
    /// arrangement made at its node that the node keeps, `kept`,
    /// ended ones among them, so each tells the other end those it
    /// hasn't: the node says it as it starts and each time those
    /// change. A link the other machine dialled hears nothing of it.
    pub fn arrangements_told(&self, kept: Arc<Vec<Value>>) {
        self.moves_said()
            .send_modify(|woke| woke.arranged = Some(kept));
    }
}

impl ForNode {
    /// The biddings this end is yet to tell, as [`Telling::owed`]
    /// has it.
    fn owed(&mut self, shows: bool, woke: &Woke) -> Vec<Value> {
        self.telling.owed(shows, woke.told.as_ref())
    }

    /// The arrangements this end is yet to tell, as
    /// [`Telling::owed_arranged`] has it.
    fn owed_arranged(&mut self, shows: bool, woke: &Woke) -> Vec<Value> {
        self.telling.owed_arranged(shows, woke.arranged.as_ref())
    }
}

impl<S: Store> End<S> {
    /// Acts on what the node woke this end with: tells the other end
    /// each bidding its node keeps that it hasn't told
    /// ([`Telling::owed`]), then each arrangement
    /// ([`Telling::owed_arranged`]), then the sessions this machine's
    /// viewers show that the other end runs, where those moved
    /// ([`Self::say_shown`]), then, where the node said a move since
    /// this end last looked, says its machine again
    /// ([`Self::say_moved`]). A bidding is sent at once, ahead of
    /// the shares that wait: it reads nothing a share brings.
    pub(in crate::link) async fn woken(
        &mut self,
        woke: Woke,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        for bidding in self.handed_on.owed(self.shows, &woke) {
            send(writing, &Frame::Bidding { bidding }).await?;
        }
        for arrangement in self.handed_on.owed_arranged(self.shows, &woke) {
            send(writing, &Frame::Arrangement { arrangement }).await?;
        }
        self.say_shown(woke.shown.all(), writing).await?;
        if self.handed_on.telling.moved(&woke) {
            self.say_moved(&woke, writing).await?;
        }
        Ok(())
    }

    /// Says this end's machine anew, as its node woke it to, where
    /// the node answered and the machine says another word of
    /// whether the person is here, or another sum of what it
    /// lacks, than this end said last. A file written again with
    /// what it held says nothing, so nothing of the machine is
    /// rewritten where it is heard; nor does a node too slow to
    /// answer, whose end reads neither: the next keep says it.
    /// `woke` holds what the node read as it woke its links, once
    /// for them all: an end that said just that last measures
    /// nothing ([`SaidLast::owes`]), since a measure reads the
    /// whole machine and a file written again each second with what
    /// it held would cost one a link a second for nothing.
    async fn say_moved(
        &mut self,
        woke: &Woke,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !self.said_last.owes(woke) {
            return Ok(());
        }
        let machine = self.measured().await?;
        let answered = machine.declares_nothing || machine.declared.is_some();
        if !answered {
            return Ok(());
        }
        self.said_last.weighed = Some(woke.read());
        if self.said_last.said == Some(of(&machine)) {
            return Ok(());
        }
        self.say_machine(machine, writing).await
    }
}
