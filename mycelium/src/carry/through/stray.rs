//! A done file in a handover that nothing starts from, and what a
//! carry says of it.

use std::path::Path;

use super::{STRAY_NAMED, escaped_and_cut};

/// A done file nothing starts from.
pub(super) struct Stray {
    /// The file's name.
    pub(super) named: String,
    /// Why nothing of it starts.
    pub(super) why: String,
    /// The session it is filed as, where its name could be one's.
    pub(super) filed: Option<String>,
}

impl Stray {
    /// What is said of it, a done file in `handover`. Its name is
    /// another's words, so it is escaped and cut ([`escaped_and_cut`]).
    pub(super) fn line(&self, handover: &Path) -> String {
        format!(
            "{} in {} starts nothing, since {}: move it out of the handover",
            escaped_and_cut(&self.named, STRAY_NAMED),
            handover.display(),
            self.why
        )
    }
}
