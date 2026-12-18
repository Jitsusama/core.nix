//! Which machine each way a node keeps reaches now, read by the
//! machine's name: what may yet bring a link dialled out of its rest
//! counts by it, and so does whatever must know that a dial of the
//! machine is this node's to make before it takes a word of the
//! machine up, as a start said of it. What a node's turns hold is
//! every way kept since the node started, and a way kept no longer
//! dials nothing.

use super::{AtRest, Reaches};

impl AtRest {
    /// How many ways kept now ([`Self::kept`]) reach `machine`: each
    /// that names it at this look, and each that names none yet
    /// whose kept name is its
    /// ([`super::Counted::named_before`]). Each way is asked with
    /// the record let go, as [`Self::forget`] asks them.
    #[must_use]
    pub fn ways_to(&self, machine: &str) -> usize {
        let kept = self.of().ways.values().cloned().collect::<Vec<Reaches>>();
        let reaches = |way: &&Reaches| {
            let named = (way.0)().or_else(|| way.1.clone());
            named.as_deref() == Some(machine)
        };
        kept.iter().filter(reaches).count()
    }
}
