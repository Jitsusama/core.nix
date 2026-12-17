//! A lane a worker machine beside this one sprouts here, of a quest
//! that machine says it gives this one on its own word.
//!
//! A worker machine's session sprouts a second session of its quest
//! on a worker machine beside it. The start crossed as any start of
//! a machine beside does and named no quest to this end, so the
//! lane began at a quest this machine held no record of. Here the
//! asking machine's node says the quest it gave (`gives` in the
//! start's `asked`, [`crate::wire::Asked`]), and this end keeps that
//! it holds the quest on that machine's word before its node is
//! handed the start, so the quest's record crosses from that machine
//! ([`crate::share::exchange`]). It is held to what follows:
//!
//! - the start is one this end hands its node whole as it is: asked
//!   over a link a pinned key proved, by a worker machine beside this
//!   one, and never marked the person's carry;
//! - where this machine shares the quest in its own right, as one
//!   the machine that made it gave it does, the lane starts as it
//!   did before this, with no mark made and nothing taken on any
//!   word: a session here can load its quest;
//! - else this machine keeps a machine as having made it, never took
//!   the quest back from the asking machine, and holds nothing of
//!   the quest or holds it on that machine's word already
//!   ([`Places::takes_on_its_word`]), inside the counts a carry's
//!   quests are held to and drawn from the same places;
//! - a quest held on that machine's word already is let again, its
//!   mark left as it stands and no second place drawn.
//!
//! The mark is the one a session's own arrival makes on that word
//! ([`Marking::on_its_word_alone`]), made holding this machine's
//! gifts and judged again as it is made, and no handover is marked
//! as taken, since a lane brings none. A start that fails any of
//! these is refused before this machine's node is handed anything,
//! in one sentence that reads the same whatever this machine holds;
//! why goes to its log alone.

use std::sync::Arc;

use super::starting::MARKS_IN_HAND;
use crate::link::{End, hyphae};
use crate::share::exchange::{Exchange, Marking, OnNoWord, Places};
use crate::store::Store;
use crate::wire::Start;

/// How a lane that says the quest it is given is let.
enum Let {
    /// As any start of a machine beside is, with no mark made: this
    /// machine shares the quest in its own right.
    AsItStands,
    /// On the asking machine's own word, once this mark is made.
    OnItsWord(Marking),
}

impl<S: Store> End<S> {
    /// Answers a start the other end asks that is no arrival of a
    /// carry, where that end is a worker machine beside this one that
    /// a pinned key proved ([`Self::starts_for_a_sibling`]): handed to
    /// this machine's node whole and never as the person's carry, as
    /// before this; and, where it says the quest its node gives this
    /// machine on its own word, only once that word is weighed and
    /// its mark made ([`Self::lets_given`]).
    pub(super) fn answer_beside(&self, ask: u64, mut start: Start) {
        start.carries = false;
        let given = start.asked.as_ref().and_then(|asked| asked.gives.clone());
        let Some(quest) = given else {
            return self.hand_on(ask, start);
        };
        match self.lets_given(&quest) {
            Ok(Let::AsItStands) => self.hand_on(ask, start),
            Ok(Let::OnItsWord(marking)) => self.hand_on_given(ask, start, quest, marking),
            Err(why) => self.refuse_given(ask, &quest, &why),
        }
    }

    /// How a lane of `quest`, which the machine at the other end says
    /// it gives this one on its own word, is let: as it stands where
    /// this machine shares the quest in its own right, and else on
    /// that machine's word, with the mark to make of it.
    ///
    /// # Errors
    ///
    /// Why that word lets no lane of it, for this machine's log
    /// alone: told, it would say to a machine beside what this one
    /// holds.
    fn lets_given(&self, quest: &str) -> Result<Let, String> {
        let (machine, here) = (&self.other, &self.here);
        let shares = self.exchange.as_ref().map(Exchange::places);
        let places = shares.ok_or_else(|| "this link shares no quests".to_owned())?;
        let own = hyphae::shared_in_its_own_right(&places.ledgers(), quest)
            .map_err(|error| format!("{quest}'s ledger can't be read: {error}"))?;
        if own {
            return Ok(Let::AsItStands);
        }
        let made = places
            .maker()
            .map_err(|error| format!("which end made {here} can't be read: {error}"))?;
        if made.is_none() {
            return Err(format!("{here} keeps no end as the one that made it"));
        }
        let taken_back = places.taken_back(machine, quest).map_err(|error| {
            format!("when {quest} was taken back from {machine} here can't be read: {error}")
        })?;
        if let Some(at) = taken_back {
            return Err(format!(
                "{quest} was taken back from {machine} here at {at}"
            ));
        }
        let word = |places: &Places| places.marking(machine, quest, None, true);
        match places.takes_on_its_word(machine, quest) {
            Ok(()) => Ok(Let::OnItsWord(word(places).on_its_word_alone())),
            Err(OnNoWord::Held(what)) => Err(format!("this machine holds {what} already")),
            Err(OnNoWord::Kept(why)) => Err(why),
        }
    }

    /// Makes `marking`, the mark a lane of `quest` is let on, and then
    /// hands `start` to this machine's node, away from this link's
    /// own work, among the marks an end makes of arrivals and in
    /// their turns ([`Self::hand_on`], [`MARKS_IN_HAND`]): the mark
    /// is made holding this machine's gifts, which may be another's
    /// for as long as a person's word waits on them. One that can't
    /// be made, or that finds as many in hand as this end keeps,
    /// refuses the lane as one never handed on.
    fn hand_on_given(&self, ask: u64, start: Start, quest: String, marking: Marking) {
        let Ok(place) = Arc::clone(&self.marks_in_hand).try_acquire_owned() else {
            let waiting = format!(
                "{MARKS_IN_HAND} starts {} asked already wait for their marks here, as many \
                 as this end keeps in hand",
                self.other
            );
            return self.refuse_given(ask, &quest, &waiting);
        };
        let (handing, turns) = (self.handing(), Arc::clone(&self.marks));
        let refusing = self.refusing_given(ask, &quest);
        let machine = self.other.clone();
        tokio::spawn(async move {
            // Its turn comes as an earlier mark is made or refused.
            let turn = turns.acquire_owned().await;
            let marked = tokio::task::spawn_blocking(move || marking.make()).await;
            drop((turn, place));
            let marked = match marked {
                Ok(marked) => marked.map_err(|error| error.to_string()),
                Err(stopped) => Err(format!("the marking stopped: {stopped}")),
            };
            match marked {
                Ok(()) => {
                    said!(
                        "sprout: let {machine}, a worker machine beside this one, ask a lane \
                         of {quest}, which this machine holds on {machine}'s own word"
                    );
                    handing.hand(ask, start).await;
                }
                Err(why) => refusing(&why),
            }
        });
    }

    /// Refuses the lane of `quest` that `ask` asked, for `why`
    /// ([`Self::refusing_given`]).
    fn refuse_given(&self, ask: u64, quest: &str, why: &str) {
        self.refusing_given(ask, quest)(why);
    }

    /// What refuses the lane of `quest` that `ask` asked, read off
    /// this link now so it can be refused later, away from it: the
    /// machine that asked is answered that nothing started, in a
    /// sentence that says the same whatever this machine holds, and
    /// the log says why, which is what it is given. The words that
    /// promise nothing started open it only to an end that says it
    /// reads them ([`Self::opens_unstarted`]), as an arrival's refusal
    /// is opened.
    fn refusing_given(&self, ask: u64, quest: &str) -> impl FnOnce(&str) + Send + 'static {
        let opens = self.opens_unstarted();
        let (here, machine) = (self.here.clone(), self.other.clone());
        let (quest, answering) = (quest.to_owned(), self.answering.clone());
        move |why: &str| {
            said!(
                "sprout: refused a lane of {quest} that {machine}, a worker machine beside \
                 this one, asked, giving the quest on its own word: {why}"
            );
            let refused = Err(format!(
                "{opens}{here} starts no lane of {quest} for {machine}, since it keeps no \
                 word of the machine that made it that {machine} was given it"
            ));
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, refused));
        }
    }
}
