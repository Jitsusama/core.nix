//! The quests a worker names as shared, judged as it first names
//! each: one it began is taken up, and one this machine knows and
//! never gave it is named back to it, which stops its own share.
//!
//! A worker's node shares each quest it keeps that nothing there
//! says was ever shared ([`Exchange::shares_made_here`]), judged by
//! its own folders alone. A quests' folder that outlived its
//! machine's state reads so for every quest in it, and the machine
//! that made the worker may hold each of those as its own: it takes
//! up none it knows ([`Places::begin_for`]), and only it can say
//! so. So the end that made a worker names, with what it shares,
//! the quests that worker named which it knows and never gave it
//! ([`Say::Shares`], `known`), and the worker stops its own share
//! of each ([`Exchange::hears_known`]), kept as a share once
//! stopped, which no walk comes to again. The walk that first comes
//! to such a quest still shares it once, until that word is heard.
//!
//! [`Places::begin_for`]: super::Places::begin_for

use std::collections::BTreeSet;

use super::{Begun, Exchange, MOST_BEGUN, MOST_NAMED, Say, is_quest};

/// What a link keeps of the quests a worker named on it, and of
/// those one end knows and never gave the other.
#[derive(Debug, Default)]
pub(super) struct Known {
    /// The quests the other end, a worker, named as shared on this
    /// link ([`Exchange::begin_theirs`]), so one it names for the
    /// first time, which it says whole, is told from one it named
    /// before.
    named: BTreeSet<String>,
    /// The quests the other end, a worker, named as shared on this
    /// link that this machine knows and never gave it: as many as a
    /// link takes names of, since each is judged as it is first
    /// named.
    there: BTreeSet<String>,
    /// How many of those the last word of what this end shares
    /// named: they only grow while a link stands.
    said: usize,
    /// The quests this end, a worker, stopped its own share of on
    /// the other end's word that it knows them, each said once a
    /// link.
    stopped: BTreeSet<String>,
}

impl Known {
    /// Whether a quest was kept since those kept were last said, so
    /// the next look says what this end shares though none of that
    /// moved.
    pub(super) fn owed(&self) -> bool {
        self.there.len() != self.said
    }

    /// The quests kept, for a word of what this end shares, which
    /// says them all each time: kept as said from now.
    pub(super) fn says(&mut self) -> BTreeSet<String> {
        self.said = self.there.len();
        self.there.clone()
    }
}

impl Exchange {
    /// Takes up each quest the other end, a worker, names in `say` as
    /// shared that it began: one shaped as a quest's id that this
    /// machine doesn't know ([`Places::begin_for`]), saying once which
    /// worker began which. A lane on a worker makes quests, and one refused
    /// here was a quest no other machine could see. Only one named for
    /// the first time on this link is begun, and only as it is named
    /// shared: a worker says a quest whole only then, so one taken up
    /// later on the link, as its places free or this machine's record
    /// of it goes, would come in part. It is judged again at the next
    /// link. One this machine knows and never gave that worker is
    /// kept to be named back to it ([`Known`]), judged then too, so
    /// one given to it later in the link stays named: the worker
    /// heeds no such name of a quest the same word shares.
    ///
    /// [`Places::begin_for`]: super::Places::begin_for
    pub(super) fn begin_theirs(&mut self, say: &Say) {
        let Say::Shares { quests, .. } = say else {
            return;
        };
        for id in quests {
            if !is_quest(id) || self.known.named.contains(id) {
                continue;
            }
            if self.known.named.len() >= MOST_NAMED {
                said!(
                    "{}, a worker, named more than {MOST_NAMED} hyphae on this link, so \
                     none it began is taken up before the next",
                    self.other
                );
                return;
            }
            self.known.named.insert(id.clone());
            if !self.began_there(id) {
                if !self.places.given(&self.other, id) {
                    self.known.there.insert(id.clone());
                }
                continue;
            }
            match self.places.begin_for(&self.other, id) {
                Ok(Begun::Taken) => said!(
                    "{}, a worker, began {id}, so it is taken up here as a hypha given to it \
                     to write, and shared",
                    self.other
                ),
                Ok(Begun::Known) => {}
                Ok(Begun::Full) => said!(
                    "{}, a worker, began {id} past the {MOST_BEGUN} of its own that stand \
                     here at once, so it waits for the next link",
                    self.other
                ),
                Err(error) => said!(
                    "{}, a worker, began {id}, which couldn't be taken up here, so it waits \
                     for the next link: {error}",
                    self.other
                ),
            }
        }
    }

    /// Whether quest `id`, which the other end, a worker, speaks of, is
    /// one it began: an id shaped as a quest's that this machine doesn't
    /// know ([`Places::knows`]).
    ///
    /// [`Places::knows`]: super::Places::knows
    pub(super) fn began_there(&self, id: &str) -> bool {
        is_quest(id) && !self.places.knows(&self.other, id)
    }

    /// Stops this machine's own share of each quest in `known`, which
    /// the other end says it knows and never gave this machine, where
    /// that end made this machine: no other end is heeded, since the
    /// word takes a share away. A quest the same end shares with this
    /// machine is left, as one it gave since it judged the name; so is
    /// one not shared here, and an id shaped as no quest's, and one a
    /// carry on a machine's own word holds its end off
    /// ([`Places::carried_on_a_word`]), and one that hasn't ended
    /// here that this machine holds on the own word of a machine
    /// beside it, for as long as that word's mark stands
    /// ([`Places::holds_live_on_a_word`]). The share
    /// stops as one this machine decides to stop does
    /// ([`Ledgers::end`]), which keeps a line of a share once stopped,
    /// so no walk of the quests made here comes to it again
    /// ([`Ledgers::never_shared`]), and nothing of its record is
    /// written or moved. The log says each once a link. One whose
    /// share can't be stopped is said, and tried again as the word is
    /// next heard.
    ///
    /// [`Places::carried_on_a_word`]: super::Places::carried_on_a_word
    /// [`Places::holds_live_on_a_word`]: super::Places::holds_live_on_a_word
    /// [`Ledgers::end`]: crate::share::ledger::Ledgers::end
    /// [`Ledgers::never_shared`]: crate::share::ledger::Ledgers::never_shared
    pub(super) fn hears_known(&mut self, known: BTreeSet<String>) {
        if !self.made_by_the_other() {
            return;
        }
        let ledgers = self.places.ledgers();
        let shared_there = |id: &String| {
            let theirs = self.theirs.as_ref();
            theirs.is_some_and(|theirs| theirs.quests.contains(id))
        };
        let own: Vec<String> = known
            .into_iter()
            .take(MOST_NAMED)
            .filter(|id| is_quest(id) && !shared_there(id) && ledgers.shares(id))
            .filter(|id| !self.places.carried_on_a_word(id))
            .filter(|id| !self.places.holds_live_on_a_word(id))
            .collect();
        for id in own {
            match ledgers.end(&id) {
                Ok(()) if self.known.stopped.insert(id.clone()) => said!(
                    "{id} is kept here and {} holds it as its own, so it is not shared \
                     from here",
                    self.other
                ),
                Ok(()) => {}
                Err(error) => said!(
                    "{id} is kept here and {} holds it as its own, and this machine's \
                     share of it couldn't be stopped, which is tried again as {} next says \
                     what it shares: {error}",
                    self.other,
                    self.other
                ),
            }
        }
    }
}
