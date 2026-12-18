//! A stamp at another's times: what a file given a new time, and
//! nothing else, is found at after.

use super::Stamp;

impl Stamp {
    /// This stamp at the times of `after`: what the file this is of
    /// is found at once it is given those times and nothing else of
    /// it moves. One replaced since, or given another length, mode
    /// or count of names, is found at another.
    #[must_use]
    pub fn at_times_of(self, after: &Self) -> Self {
        Self {
            modified: after.modified,
            changed: after.changed,
            ..self
        }
    }
}
