//! What asks a node its turn to dial a machine, and its answer.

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

/// A turn to dial `machine`, asked by what dials it otherwise than
/// as the node's own link: a window's join, after its connection
/// dropped and before it dials again. The node answers how long
/// from now the dial starts ([`DialTurn::In`]), counted against
/// its one budget of dials (RETRIES.md); or
/// [`DialTurn::NotYet`], where it keeps a way to the machine and
/// its own link there is down, or where the machine's count of
/// dials not known to have reached their login is spent: seven
/// in fifteen seconds, five of them at the most turns asked so.
/// With `within` over nothing the ask is held while either
/// stands, for that many seconds at the most and no more than a
/// minute: answered as the link stands and the count clears, its
/// turn after the link's, so the asker waits on the node's word
/// and not on a tick. An asker that hangs up leaves the wait. It
/// changes nothing but the budget's count and that the machine
/// is one a window watches, whose link goes ahead of others as
/// the network returns; a machine the node keeps no way to is
/// watched nowhere, and counted with every other such as one.
/// The session's own turn to resume is [`super::Request::Turn`], which
/// this is no kin of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialTurnFor {
    /// The machine to dial.
    pub machine: String,
    /// How long to hold the ask while the node's link to the
    /// machine is down, in seconds; left out or nothing for an
    /// answer at once.
    #[serde(default)]
    pub within: u32,
}
