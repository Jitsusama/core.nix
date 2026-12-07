//! Why each machine a lender lends to was last said to be handed
//! nothing, so the log says a reason once whichever link asks: of the
//! most [`NOTED_MOST`] machines at once, the one asked of longest ago
//! forgotten for another past that.

use std::collections::BTreeMap;

use super::NOTED_MOST;

/// The reason kept of one machine.
struct Kept {
    why: String,
    /// How many askings came up to the last of this machine.
    at: u64,
    /// Whether it is a key not had, which no look at the lend sees
    /// and only a key had ends.
    keyless: bool,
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
    /// `machine`, which it notes, as a key not had where `keyless`.
    /// Past the most, a machine not among them takes the place of the
    /// one asked of longest ago, and each asking counts, the reason
    /// new or not: so a machine that never links again holds no place
    /// for good, and the reasons kept are those of the machines asked
    /// of latest.
    pub(super) fn anew(&mut self, machine: &str, why: &str, keyless: bool) -> bool {
        self.asked = self.asked.saturating_add(1);
        if let Some(kept) = self.of.get_mut(machine)
            && kept.why == why
        {
            kept.at = self.asked;
            kept.keyless = keyless;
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
            keyless,
        };
        self.of.insert(machine.to_owned(), kept);
        true
    }

    /// Counts an asking of `machine` whose reason stands as a link
    /// last said it, so a machine a link looks at keeps its place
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

    /// Forgets the reason noted of `machine` unless it is a key not
    /// had: what a look that found its budget standing ends.
    pub(super) fn none_a_look_sees(&mut self, machine: &str) {
        if self.of.get(machine).is_some_and(|kept| !kept.keyless) {
            self.of.remove(machine);
        }
    }
}
