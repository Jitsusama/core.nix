//! Why each machine a lender lends to was last said to be handed
//! nothing, so the log says a reason once whichever link asks: of the
//! most [`NOTED_MOST`] machines at once, the one asked of longest ago
//! forgotten for another past that.

use std::collections::BTreeMap;

use super::NOTED_MOST;

/// The reasons a lender notes, and in what order it was asked of them.
#[derive(Default)]
pub(super) struct Reasons {
    /// Each machine's reason, and how many askings came up to its last.
    of: BTreeMap<String, (String, u64)>,
    /// How many askings there were.
    noted: u64,
}

impl Reasons {
    /// Whether `why` is another reason than the one noted of
    /// `machine`, which it notes. Past the most, a machine not among
    /// them takes the place of the one asked of longest ago, and each
    /// asking counts, the reason new or not: so a machine
    /// that never links again holds no place for good, and the reasons
    /// kept are those of the machines that linked latest.
    pub(super) fn anew(&mut self, machine: &str, why: &str) -> bool {
        self.noted = self.noted.saturating_add(1);
        if let Some((said, at)) = self.of.get_mut(machine)
            && said.as_str() == why
        {
            *at = self.noted;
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
        self.of
            .insert(machine.to_owned(), (why.to_owned(), self.noted));
        true
    }

    /// Forgets the reason noted of `machine`.
    pub(super) fn none(&mut self, machine: &str) {
        self.of.remove(machine);
    }
}
