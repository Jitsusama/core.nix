//! Why each machine a lender lends to was last said to be handed
//! nothing, so the log says a reason once whichever link asks: of the
//! most [`NOTED_MOST`] machines at once, the one asked of longest ago
//! forgotten for another past that.

use std::collections::BTreeMap;

use super::Lender;

/// What ends a reason a lender notes of a machine, short of a budget
/// handed it or another reason said in its place. Whoever notes a
/// reason says which, so none is forgotten at a look for want of a
/// mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndedBy {
    /// A look that finds the machine's budget standing, whichever
    /// link's: such a look read the lend and found one lend naming the
    /// machine, a budget to hand it and no cut, so each reason that
    /// says otherwise is over.
    ALook,
    /// A key had, and no look: a look that finds the budget standing
    /// asks no key, so it can't tell a key not had is over.
    AKeyHad,
}

/// The reason kept of one machine.
struct Kept {
    why: String,
    /// How many askings came up to the last of this machine.
    at: u64,
    /// What ends it, as whoever noted it last said.
    ended_by: EndedBy,
}

/// The reasons a lender notes, and in what order it was asked of them.
#[derive(Default)]
pub(super) struct Reasons {
    of: BTreeMap<String, Kept>,
    /// How many askings there were.
    asked: u64,
}

impl Reasons {
    /// Whether `why` is another reason than the one noted of
    /// `machine`, which it notes as ended by what `ended_by` says,
    /// whatever it was noted as before.
    /// Past the most, a machine not among them takes the place of the
    /// one asked of longest ago, and each asking counts, the reason
    /// new or not: so a machine that never links again holds no place
    /// for good, and the reasons kept are those of the machines asked
    /// of latest.
    pub(super) fn anew(&mut self, machine: &str, why: &str, ended_by: EndedBy) -> bool {
        self.asked = self.asked.saturating_add(1);
        if let Some(kept) = self.of.get_mut(machine)
            && kept.why == why
        {
            kept.at = self.asked;
            kept.ended_by = ended_by;
            return false;
        }
        if self.of.len() >= NOTED_MOST && !self.of.contains_key(machine) {
            let longest_ago = self
                .of
                .iter()
                .min_by_key(|(_, kept)| kept.at)
                .map(|(machine, _)| machine.clone());
            if let Some(machine) = longest_ago {
                self.of.remove(&machine);
            }
        }
        let kept = Kept {
            why: why.to_owned(),
            at: self.asked,
            ended_by,
        };
        self.of.insert(machine.to_owned(), kept);
        true
    }

    /// Counts an asking of `machine` whose reason stands as a link
    /// last found it, so a machine a link looks at keeps its place
    /// ahead of those no link asks of. One forgotten stays so.
    pub(super) fn still(&mut self, machine: &str) {
        if let Some(kept) = self.of.get_mut(machine) {
            self.asked = self.asked.saturating_add(1);
            kept.at = self.asked;
        }
    }

    /// Forgets the reason noted of `machine`.
    pub(super) fn none(&mut self, machine: &str) {
        self.of.remove(machine);
    }

    /// Forgets the reason noted of `machine` where a look ends it:
    /// what one that found its budget standing does.
    pub(super) fn none_a_look_sees(&mut self, machine: &str) {
        let a_look_ends = |kept: &Kept| kept.ended_by == EndedBy::ALook;
        if self.of.get(machine).is_some_and(a_look_ends) {
            self.of.remove(machine);
        }
    }
}

/// How many machines' reasons a lender notes ([`Lender::notes_anew`]).
pub const NOTED_MOST: usize = 1024;

impl Lender {
    /// Whether `why` is another reason `machine` is handed nothing than
    /// the one last said of it here, which it notes: so the log says a
    /// reason once for this lender, whichever link asks, and not again
    /// at each link-up. Past [`NOTED_MOST`] machines the one asked of
    /// longest ago is forgotten for another, so the reasons kept never
    /// grow without end and a machine that never links again holds no
    /// place among them. One forgotten is said anew when next asked:
    /// its link keeps what its own look last found, said or not, so
    /// that is once a link-up and never once a look. Whoever asks says what the
    /// reason is `ended_by`: a look that finds the budget standing
    /// forgets one a look ends and leaves a key not had
    /// ([`Self::notes_none_a_look_sees`]).
    pub fn notes_anew(&self, machine: &str, why: &str, ended_by: EndedBy) -> bool {
        self.noted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .anew(machine, why, ended_by)
    }

    /// Counts a look at `machine` whose reason stands as its link last
    /// found it, which says nothing and keeps the machine's place among
    /// those noted: so past the most a machine whose link stands is
    /// never forgotten before one no link looks at.
    pub fn notes_still(&self, machine: &str) {
        self.noted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .still(machine);
    }

    /// Forgets why `machine` was last handed nothing where a look that
    /// finds its budget standing sees that reason over, whichever link
    /// noted it: each noted as one a look ends ([`EndedBy::ALook`]),
    /// which is that it is cut off, its lend not read, more than one
    /// lend naming it or none, a lend naming no budget to hand it, or
    /// a budget refused it. A key not had is kept, since such a look
    /// asks no key.
    pub fn notes_none_a_look_sees(&self, machine: &str) {
        self.noted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .none_a_look_sees(machine);
    }

    /// Forgets why `machine` was last handed nothing, as it is handed a
    /// budget or nothing is to be said of it, so a reason that comes
    /// back is said again.
    pub fn notes_none(&self, machine: &str) {
        self.noted
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .none(machine);
    }
}
