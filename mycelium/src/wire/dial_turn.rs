//! A node's answer to what asks its turn to dial a machine.

use serde::{Deserialize, Serialize};

/// A node's answer to what asks its turn to dial a machine
/// ([`super::Request::DialTurn`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DialTurn {
    /// Dial once this long has passed.
    In {
        /// How long from the answer, in milliseconds.
        millis: u64,
    },
    /// No dial yet. Either the node's own link to the machine is
    /// down, so a dial now would reach nothing the node could carry;
    /// or as many dials of the machine as may are not known to have
    /// reached their login, seven in fifteen seconds and five of
    /// them turns asked, so one more could shut its sshd to the
    /// address they come from. Ask again, held (`within`), to be
    /// told as the link stands and the count clears.
    NotYet,
}
