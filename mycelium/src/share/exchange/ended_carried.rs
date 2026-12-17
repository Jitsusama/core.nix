//! A quest that ended on a machine while a session of it rests
//! there, carried with that session to a worker machine beside it.
//!
//! A quest's end takes its scratch away where it ended, so a link
//! carries an ended quest's record and none of its scratch
//! ([`Places::quest_as`]). A session that rests on the machine when
//! its quest ends is still carried off it, and writes its handover
//! into that scratch after the end: carried as any ended quest is,
//! the handover never crossed, and the session started on the
//! machine beside with nothing to start from.
//!
//! So an ended quest keeps its handover, and nothing else of its
//! scratch, on the link between the two machines of such a carry
//! and on no other: the machine left gave the other end the quest
//! to write, as a carry's share step does, and the machine landed
//! on took the handover from the other end for a carry, by the mark
//! its arrival made. Each is read from what this machine keeps, so
//! no word crosses for it.
//!
//! A handover that crossed so was taken away a look later: the
//! machine landed on holds a README that says the quest ended, and
//! the machine that made it names the quest no more, which stops an
//! ended quest's share and takes its scratch; the machine left
//! stops its own as soon as nothing works in the handover; and the
//! machine that made both, told of a quest it never gave, names it
//! back as one it knows, which ends the share of a quest carried on
//! a machine's own word, ended or live. So neither stop is made on
//! a machine of a carry on a machine's own word for
//! [`END_HELD_OFF`] from that carry's mark
//! ([`Places::carried_on_a_word`]). The hold is that long and no
//! longer: the quest's end stops its share and takes its scratch
//! at the first look after, and its maker's next word that it
//! knows the quest ends the share, but for a quest that hasn't
//! ended on the machine landed on, whose share there stands for as
//! long as that machine holds it on the other's own word
//! ([`Places::holds_live_on_a_word`]).

use std::collections::BTreeSet;
use std::fs;
use std::time::Duration;

use super::on_its_word::ON_ITS_WORD;
use super::{Exchange, HANDOVER, Ledger, Places, TAKEN_HOME_FOR, is_quest, sibling_name};
use crate::share::ledger::clock;
use crate::share::tree::Quest;

/// How long a carry on a machine's own word holds the end of its
/// quest's share off on the two machines of it, from the mark that
/// carry made on each ([`Places::carried_on_a_word`]): as long as a
/// mark of such a word stands for a quest none of which is held
/// ([`TAKEN_HOME_FOR`]), six hours, past the longest a carry runs
/// by reading its steps.
const END_HELD_OFF: Duration = TAKEN_HOME_FOR;

impl Exchange {
    /// Where this machine keeps quest `id` ([`Self::quest`]), for a
    /// look that has asked already whether it has `ended` here: one
    /// that ended with its handover where this link carries it for
    /// a carry ([`Self::carries_ended`]).
    pub(super) fn quest_as(&self, id: &str, ledger: &Ledger, ended: bool) -> Quest {
        let mut quest = self.places.quest_as(id, ledger, ended);
        if ended && self.carries_ended(id, ledger) {
            let handed = BTreeSet::from([HANDOVER.to_owned()]);
            quest = quest.sharing(self.places.scratch.join(id), handed);
        }
        if self.whole(id, ledger) {
            quest
        } else {
            quest.readme_alone()
        }
    }

    /// Whether this link carries the handover of quest `id`, ended
    /// here, for a carry of a session of it: `ledger` names the
    /// handover, the other end is a worker machine beside this one,
    /// and this machine gave it the quest to write or takes the
    /// quest's handover from it for a carry. A mark that can't be
    /// looked for is none.
    fn carries_ended(&self, id: &str, ledger: &Ledger) -> bool {
        let gave = || self.places.given_to_write(&self.other, id);
        ledger.scratch.contains(HANDOVER) && self.sibling() && (gave() || self.takes_carry(id))
    }
}

impl Places {
    /// Whether a carry of quest `id` on a machine's own word holds
    /// the end of its share off on this machine, one of the two of
    /// that carry, by a mark of it no older than [`END_HELD_OFF`].
    /// The machine landed on holds the quest on the own word of a
    /// machine beside it ([`Self::held_on_its_word`]), and its mark
    /// says when it was made. The machine left was made by another
    /// and gave a machine the quest to write, of which the machine
    /// that made it said nothing ([`Self::sibling_given`]), as the
    /// share step of such a carry gives it; its gift was written
    /// then. A mark that says no time or can't be read holds
    /// nothing off, and one ahead of this machine's clock counts as
    /// made now. A gift or a word that stood already as a later
    /// carry came is as old as it was.
    pub(super) fn carried_on_a_word(&self, id: &str) -> bool {
        is_quest(id) && (self.landed_on_a_word(id) || self.left_on_its_word(id))
    }

    /// Whether this machine holds quest `id` on the own word of a
    /// machine beside it by a mark made within [`END_HELD_OFF`].
    fn landed_on_a_word(&self, id: &str) -> bool {
        let made = |from: &String| {
            let mark = self.carry_from(from, id).join(ON_ITS_WORD);
            // No mark is no word made here, and one that can't be
            // read holds nothing off: the end then stops as it did.
            let said = fs::read_to_string(mark).ok();
            said.and_then(|said| said.trim().parse::<u128>().ok())
        };
        let held = |from: &String| self.held_on_its_word(from, id).unwrap_or(false);
        let mut beside = machines_in(&self.state.join("siblings")).into_iter();
        beside.any(|from| held(&from) && made(&from).is_some_and(within))
    }

    /// Whether this machine, which another made, gave a machine
    /// quest `id` to write within [`END_HELD_OFF`], the machine
    /// that made this one having said nothing of the two.
    fn left_on_its_word(&self, id: &str) -> bool {
        let unsaid = |to: &String| matches!(self.sibling_given(to, id), Ok(false));
        let gave = |to: &String| self.given_to_write(to, id) && within(self.marked_at(to, id));
        let mut given = machines_in(&self.state.join("given")).into_iter();
        matches!(self.maker(), Ok(Some(_))) && given.any(|to| gave(&to) && unsaid(&to))
    }
}

/// Whether a mark `made` then, in nanoseconds since the epoch, is
/// one made within [`END_HELD_OFF`] of now: never one that says no
/// time.
fn within(made: u128) -> bool {
    made != 0 && clock().saturating_sub(made) <= END_HELD_OFF.as_nanos()
}

/// The names in `folder` that may each be a machine beside this
/// one; none where the folder can't be read.
fn machines_in(folder: &std::path::Path) -> Vec<String> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let named = entries.filter_map(|entry| entry.file_name().into_string().ok());
    named.filter(|name| sibling_name(name)).collect()
}
