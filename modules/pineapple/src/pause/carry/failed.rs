//! Why a machine couldn't take what it was given, and what that says
//! of what the try left there.

use super::{Gift, node};

/// Why a machine couldn't take what it was given: said plainly, whether
/// mycelium never ran it there at all, or never put the act to its
/// node, as on a machine out of reach,
/// rather than failing here or once it began, and whether the failure
/// is this stop's alone and not its machine's: it couldn't even start
/// here, so nothing was sent, or the machine's node refused the record,
/// which is said apart, since a node that refused did answer.
pub(in crate::pause) struct Failed {
    pub(in crate::pause) why: String,
    pub(super) never_ran: bool,
    pub(super) alone: bool,
    pub(super) refused: bool,
    pub(super) road: node::Road,
}

impl Failed {
    /// Whether what was asked may have landed there all the same, so
    /// that its undoing is owed: not where mycelium never ran it or put
    /// it to no node, nor where the failure is the stop's alone, which
    /// leaves there what was there. What that is can't be said here of
    /// an end a node refused, which its caller notes so (`take_away`).
    /// Of a run that mycelium says never ran this is the reading the
    /// press's road and an end go by, and it isn't certain
    /// ([`Failed::left_nothing`]): mycelium ends the same way a run
    /// no machine was handed, as each on a room another machine made
    /// is, and one whose link dropped as it began. Until its ending
    /// tells the two apart, reading each as landed would have a
    /// resume ask every such room for as long as it is listed.
    pub(in crate::pause) fn may_have_landed(&self) -> bool {
        !(self.never_ran || self.alone)
    }

    /// Whether what was asked left nothing there for certain, and
    /// changed nothing: it can't have landed, and no node answered
    /// that it refused it, which says its machine holds something
    /// else of the stop. An act that never ran is certain, by its
    /// builder's reading of mycelium's source on 11 Dec: its 69 is
    /// made where no link took the ask, or where the machine's end
    /// of the link couldn't open its node, each before anything is
    /// written to that node, which alone writes its stops. It says
    /// nothing of an earlier give. A run that never ran isn't certain, though
    /// it waits as one: where its link dropped as it began, its word
    /// that it did may be lost and the stop written (`reach.rs`).
    pub(super) fn left_nothing(&self) -> bool {
        !self.refused && (self.alone || (self.never_ran && self.road == node::Road::Act))
    }

    /// Whether mycelium never ran what was asked there, or never put
    /// the act to its node. Of an act's answer that is a machine out
    /// of reach alone, which asking again mends nothing of until it
    /// is back, so an undo waits longer on it (src/pause/beyond.rs).
    /// Of a run it is also a mycelium too old to run one and a link
    /// not yet proven, which a minute may mend: whoever lengthens a
    /// wait by this asks it of an act's answer only, but for the
    /// press's later road, which can't tell such a run from one on a
    /// room another machine made and says what that costs
    /// (`Carrier::slowed`).
    pub(in crate::pause) fn never_ran(&self) -> bool {
        self.never_ran
    }
}

/// What is known of a machine holding what a give that failed was
/// of. A give by the press's road, of Joel's stop on everything,
/// says which ask it may hold it from (`every.rs`); the carrier's
/// own, of a stop, its resume or its end, says only whether that
/// give may have landed (`Landed::of_give`). Only the journal's
/// line goes by it (`look.rs`): the press's record names the
/// machine as asked and not as holding all the while, so Joel's
/// row says its agents may not have stopped until how it took the
/// stop is noted, and the carrier's note says what its machine is
/// taken to hold, which its next give goes by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landed {
    /// Nothing says it holds the stop: no ask before this one is on
    /// record, and this one sent nothing or is read as one that
    /// can't have landed. Of a run mycelium says never ran that is
    /// a reading and no certainty: one whose link dropped as it
    /// began ends the same way (`Failed::left_nothing`). Of the
    /// carrier's own give it says less: that this give can't have
    /// landed, was refused by its node, or worked, whatever was
    /// asked before it (`Landed::of_give`).
    No,
    /// It may, from this ask: it failed where it may have landed all
    /// the same (`Took::reached`), and the press's record named the
    /// machine as asked by none before it. Of the carrier's own
    /// give, whichever of a stop, its resume or its end it is of,
    /// it means no more than that the give may have landed,
    /// whatever was asked before.
    MayThis,
    /// It may, from an ask before this one: the press's record named
    /// the machine as asked already (`later.rs`), and this look sent
    /// it nothing, or asked it by a run read as one that can't have
    /// landed, which says nothing of the one before. The record
    /// names more machines than were reached: a press
    /// cut off part way named each as asked before it asked any
    /// (`beyond.rs`); a press's last note took no write; or the note
    /// after an ask that never ran was never made, whatever kept it
    /// from being, a daemon stopped mid-ask among it. Nothing here can mend
    /// those, so this errs toward a machine said as one that may
    /// hold a stop no ask put there, which is asked again all the
    /// same.
    MayBefore,
    /// It may, from this ask or one before it, each as above.
    MayEither,
    /// It does: it answered that it holds the stop, and only how it
    /// took it couldn't be noted in the press's record, for want of
    /// a lock or a write (`UNNOTED` in `later.rs`). Known at that
    /// look alone: nothing keeps it in mind, so the look after goes
    /// by the record, which names the machine as asked and no more,
    /// and one that fails then tells of it as one that may hold the
    /// stop from an ask before, or from either where the failing
    /// ask may have landed too.
    Now,
}

impl Landed {
    /// What is known of a machine whose ask failed: whether `this`
    /// ask may have landed all the same, and whether the press's
    /// record named the machine as asked `before` it.
    pub(super) fn may(this: bool, before: bool) -> Self {
        match (this, before) {
            (false, false) => Self::No,
            (true, false) => Self::MayThis,
            (false, true) => Self::MayBefore,
            (true, true) => Self::MayEither,
        }
    }

    /// What is known of a machine the carrier's own give `failed`
    /// at, of a stop, its resume or its end: that it may hold what
    /// was given from this ask, where the failure reads as one that
    /// may have landed all the same ([`Failed::may_have_landed`]),
    /// which an end's note is kept by as well, and nothing
    /// where it reads as one that can't have, where its node
    /// refused it, or where the give worked. A give that this
    /// machine's own node, being down, never took reads as one
    /// that may have landed too, though nothing left here:
    /// mycelium's client ends any error of its own the same way,
    /// so nothing tells it from a run that failed there
    /// (`tests/pause/again.rs`). Of an ask before it
    /// says nothing, though one may have landed: what that left is
    /// the note's to say, a copy of the stop or of its resume or
    /// something no record equals, and a clause of "an ask before"
    /// would say of a resume what was a stop's.
    pub(super) fn of_give(failed: Option<&Failed>) -> Self {
        Self::may(failed.is_some_and(Failed::may_have_landed), false)
    }

    /// What a line that couldn't give `gift` says after the stop's
    /// name. Of a stop, which ask the machine may hold it from. Of
    /// a resume or an end, that the ask may have landed: "which it
    /// may hold" there would read as the stop named just before
    /// it, which a resume or an end that landed let go. Nothing
    /// where none says it may or it holds it for certain, which
    /// its line says another way. A resume or an end reaches none
    /// of the words of an ask before: the carrier's give is read
    /// by `of_give` alone, which answers of this ask or of none,
    /// and the press's road, which reads of the ask before, gives
    /// stops alone (`every.rs`).
    pub(super) fn said(self, gift: Gift) -> &'static str {
        match self {
            Self::MayThis if gift != Gift::Stop => ", though this ask may have landed",
            Self::MayThis => ", which it may hold from this ask",
            Self::MayBefore => ", which it may hold from an ask before",
            Self::MayEither => ", which it may hold from this ask or one before",
            Self::No | Self::Now => "",
        }
    }
}
