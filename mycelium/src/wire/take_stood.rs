//! The ask how the take of the build a machine runs went.

use serde::{Deserialize, Serialize};

/// How the take of the build `machine` runs went, as the machine
/// itself kept it ([`crate::take::stood`]): the build and the
/// commit it says it is of, when it was taken and proved, how
/// often its node started on it since, how many sessions it held
/// before and holds now, and the build it went back from, if it
/// did. It changes nothing. A node answers it of its own machine
/// to whoever asks at its socket, and asks another machine over
/// the link reaching it, whose end hands it to that machine's
/// node where the link proved who asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeStood {
    /// The machine asked.
    pub machine: String,
}
