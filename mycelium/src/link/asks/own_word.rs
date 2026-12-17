//! A session's own arrival let on the word of the worker machine that
//! asks it, the machine that made both having said nothing of that
//! machine and the session's quest.
//!
//! A worker machine's session carries itself to a worker machine
//! beside it over the link the two hold between them. Until this the
//! landing end let it only on the kept word of the machine that made
//! it, so with that machine silent only a quest it had given both
//! could move. Here the landing end lets it on the asking machine's
//! own word, held to what follows:
//!
//! - the arrival is judged as every session's own is before this is
//!   reached: over a link a pinned key proved, shaped as a session's
//!   own and never marked the person's carry, so this machine's node
//!   starts it as an agent's, counted as a start of a machine beside;
//! - this machine holds nothing of the quest, or holds it on that
//!   machine's word already ([`Places::takes_on_its_word`]): a
//!   quest it holds any of goes by its maker's word alone;
//! - it holds so many quests on one machine's word and so many in
//!   all, and no more;
//! - a quest a person took back from that machine here is held on
//!   that machine's word no more.
//!
//! Each refusal here is by what this machine keeps, so it goes to
//! the log alone: the asking machine is answered as it is where the
//! maker said nothing and no such word is weighed.

use crate::link::End;
use crate::share::exchange::{Marking, OnNoWord, Places};
use crate::store::Store;

impl<S: Store> End<S> {
    /// The word that lets a session's own arrival of `quest` from the
    /// machine at the other end, which says `cell` ordered it, where
    /// the machine that made this one never said that machine was
    /// given the quest: that machine's own, where this one would
    /// take the quest on it and never took it back from that machine
    /// (`taken_back`).
    ///
    /// # Errors
    ///
    /// Why not, for this machine's log alone: that its maker said no
    /// such thing, as it read before this, and what else holds
    /// against that machine's own word where anything but this
    /// machine's own hold of the quest does.
    pub(super) fn let_on_its_word(
        &self,
        places: &Places,
        quest: &str,
        cell: &str,
        taken_back: Option<jiff::Timestamp>,
    ) -> Result<String, String> {
        let (machine, here) = (&self.other, &self.here);
        let unsaid = format!(
            "{here} keeps no word of the machine that made it that {machine} was given {quest}"
        );
        if let Some(at) = taken_back {
            return Err(format!(
                "{unsaid}, and {machine}'s own word lets none of a quest taken back from it \
                 here, as that one was at {at}"
            ));
        }
        match places.takes_on_its_word(machine, quest) {
            Ok(()) => Ok(format!(
                "its session's own, which it says {cell} ordered, on {machine}'s own word, \
                 the machine that made this one having said nothing of that machine and quest"
            )),
            Err(OnNoWord::Held(_)) => Err(unsaid),
            Err(OnNoWord::Kept(why)) => Err(format!(
                "{unsaid}, and {machine}'s own word lets it no more: {why}"
            )),
        }
    }

    /// The mark to make for an arrival of `quest` from the machine at
    /// the other end that was judged let, against `taken_back`, a
    /// session's `own` or a told carry's
    /// ([`Places::marking`]): for a session's own that the maker's
    /// kept word doesn't let, one that keeps as it is made that the
    /// quest is held on that machine's own word
    /// ([`Marking::on_its_word`]), since only that word can have let
    /// it. A word that can't be read is read as unsaid, and the mark
    /// then judges again as it is made.
    pub(super) fn marking_let(
        &self,
        places: &Places,
        quest: &str,
        taken_back: Option<jiff::Timestamp>,
        own: bool,
    ) -> Marking {
        let machine = &self.other;
        let marking = places.marking(machine, quest, taken_back, own);
        if own && !places.sibling_given(machine, quest).unwrap_or(false) {
            return marking.on_its_word();
        }
        marking
    }
}
