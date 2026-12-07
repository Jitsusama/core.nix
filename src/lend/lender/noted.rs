//! Why each machine a lender lends to was last said to be handed
//! nothing, so the log says a reason once whichever link asks: of the
//! most [`NOTED_MOST`] machines at once, the one asked of longest ago
//! forgotten for another past that.

use std::collections::BTreeMap;

use super::NOTED_MOST;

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
