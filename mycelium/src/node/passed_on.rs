//! A hand as this machine's node takes it: its lend, and the tokens
//! fed with it, from the machine it borrows from; and, until that
//! machine's first hand since this node started, the tokens a machine
//! beside this one passes on of what the same lender fed that machine,
//! so a machine just started holds them as its nearest link comes up.

use crate::lend::lender::Heard;
use crate::lend::lender::feeds::Hand;
use crate::lend::{Fed, Hands};
use crate::store::Store;
use crate::wire::Response;

use super::Shared;

impl<S: Store> Shared<S> {
    /// Lends this machine's own sessions from now on as `hands` says, as
    /// the link reaching `from` carried it, where `from` is the machine
    /// this one borrows from; refused from any other. Only a link's end
    /// asks it ([`Self::take_hands_asked`]): a key and the budget it came
    /// with are taken together, and never said back. The tokens fed with
    /// them are written where this node is told to, and kept in memory
    /// only for the machines beside this one that its lender would feed
    /// ([`crate::lend::lender::Lender::passes_on`]).
    ///
    /// A hand of any other machine is taken only where it is what a
    /// machine beside this one passed on to it, as the link's end that took it
    /// judged ([`Hands::is_passed_on`]).
    pub(super) fn take_hands(&self, from: &str, hands: Hands) -> Result<Response, String> {
        let now = jiff::Timestamp::now().as_second();
        if self.lends_from.as_deref() != Some(from) {
            if hands.is_passed_on() {
                self.take_passed_on(from, &hands.feeds, now);
                return Ok(Response::Handed);
            }
            // A machine that hands nothing here takes nothing back, so its
            // lender's end saying so as a link comes up is let pass unsaid.
            if hands.is_taken_back() {
                return Ok(Response::Handed);
            }
            return Err(format!(
                "{from} isn't the machine this one borrows from, so it hands nothing here"
            ));
        }
        // A hand carried for a link the other machine dialled can come
        // before any link of this node's starts, and a lender not told
        // how its hander is seen ends nothing and says no lapse.
        self.sees_its_lender();
        let fed = hands.feeds.clone();
        // A take-back to a machine a lend names carries its tokens, as
        // a budget does: only one that carries none, as a cut
        // machine's does, ends each token fed before it.
        let hand = if hands.is_taken_back() && fed.is_empty() {
            Hand::TakenBack
        } else {
            Hand::Feeds(&fed)
        };
        // The lender says what the hand changed in the log itself, in
        // its turn, so two hands that come together are said in the
        // order they were taken; the tokens fed with a hand are taken
        // within that turn, so they are the ones that came with the
        // lend that stands. What a machine beside passed on before this
        // lender's first hand goes first where the hand carries none
        // of its name, so from here on the lender alone says what this
        // machine holds.
        let feeds = |ended: Vec<String>| {
            if !ended.is_empty() {
                said!(
                    "mycelium: {from}'s hand carries no {}, which a machine beside this one \
                     passed on, so they are taken away",
                    ended.join(" or ")
                );
                self.feeds_to.take(Hand::TakenBack, now);
            }
            self.feeds_to.take(hand, now);
        };
        match self.handed.heard_after(hands, feeds) {
            Heard::NoLend { why, .. } => Err(why),
            _ => Ok(Response::Handed),
        }
    }

    /// Writes the tokens `from`, a machine beside this one, passed on,
    /// `fed`,
    /// where this machine borrows from one that hasn't handed it
    /// anything since this node started; once it has, its hands alone
    /// write or end a token, and what a machine beside passes on is let
    /// pass unsaid, as it is said again at each of that machine's
    /// paces. The log says the feeds' names once, never a token.
    fn take_passed_on(&self, from: &str, fed: &[Fed], now: i64) {
        let Some(lender) = self.lends_from.as_deref() else {
            return;
        };
        let Some(anew) = self.handed.takes_passed_on(fed) else {
            return;
        };
        if anew {
            let names: Vec<&str> = fed.iter().map(|one| one.name.as_str()).collect();
            said!(
                "mycelium: {from}, a machine beside this one, passed on {} to this one before \
                 {lender}'s first hand",
                names.join(" and ")
            );
        }
        self.feeds_to.take(Hand::Feeds(fed), now);
    }
}
