//! Why each machine a lender lends to was last said to be handed
//! nothing, so the log says a reason once whichever link asks: of the
//! most [`NOTED_MOST`] machines at once, the one noted longest ago
//! forgotten for another past that.

use std::collections::BTreeMap;

use super::NOTED_MOST;

/// The reasons a lender notes, and in what order it noted them.
#[derive(Default)]
pub(super) struct Reasons {
    /// Each machine's reason, and how many were noted up to it.
    of: BTreeMap<String, (String, u64)>,
    /// How many were noted.
    noted: u64,
}

impl Reasons {
    /// Whether `why` is another reason than the one noted of
    /// `machine`, which it notes. Past the most, a machine not among
    /// them takes the place of the one noted longest ago: so a machine
    /// that never links again holds no place for good, and the reasons
    /// kept are those said latest.
    pub(super) fn anew(&mut self, machine: &str, why: &str) -> bool {
        if self.of.get(machine).is_some_and(|(said, _)| said == why) {
            return false;
        }
        if self.of.len() >= NOTED_MOST && !self.of.contains_key(machine) {
            let longest_ago = self
                .of
                .iter()
                .min_by_key(|(_, (_, at))| *at)
                .map(|(machine, _)| machine.clone());
            if let Some(machine) = longest_ago {
                self.of.remove(&machine);
            }
        }
        self.noted = self.noted.saturating_add(1);
        self.of
            .insert(machine.to_owned(), (why.to_owned(), self.noted));
        true
    }

    /// Forgets the reason noted of `machine`.
    pub(super) fn none(&mut self, machine: &str) {
        self.of.remove(machine);
    }
}
