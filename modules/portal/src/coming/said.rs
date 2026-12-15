//! What a wait tells of the shows it answered itself. No window is
//! there to say on its line that a cell was asked for from outside,
//! so whoever the wait is given to tell is the one place it is
//! said which process asked, for which cell, and what it heard.

use std::sync::Arc;

/// What a wait did that is worth telling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// A show asked of it from outside, which it answered itself.
    Show {
        /// The cell asked for.
        address: String,
        /// The process that asked, where the socket said which.
        by: Option<u32>,
        /// Whether its caller was told the cell is opening here, as
        /// one that asks for the very cell waited for is; any other
        /// was let go, to ask elsewhere.
        opening: bool,
    },
}

/// Whom a wait tells, from whichever thread heard the show.
pub(super) type Tells = Arc<dyn Fn(Said) + Send + Sync>;
