//! The carry a program asks of its machine's node with a reason, and
//! its taking back of the order that carry left standing: each one
//! ask of the daemon interface ([`crate::daemon`]), as `mycelium
//! carry --why` and `mycelium carry --withdrawn` put it.

use std::path::Path;

use serde_json::{Value, json};

use super::asked_of_its_node;
use crate::carry::Standing;

/// Asks the node at `socket` to have `quest`'s sessions carried to
/// the machine `to` from the one they run on, for the reason `why`,
/// over the daemon interface: [`super::asked_back`]'s ask said with
/// `why`, as a program asks it, and with how many seconds its order
/// stands through a refusal where `standing` says. The node judges
/// who asks: it carries them itself where they stand on its machine,
/// and else asks their machine once and answers what its node
/// answered. Ending this wait stops no carry a node began.
///
/// # Errors
///
/// As [`super::asked_back`] says.
pub fn asked_for_a_reason(
    socket: &Path,
    (quest, to): (&str, &str),
    (why, standing): (&str, Standing),
) -> Result<Value, String> {
    let mut carry = json!({"ask": "carry", "why": why});
    if let Some(stands) = standing.stands {
        carry["stands"] = stands.into();
    }
    asked_of_its_node(socket, (quest, to), carry)
}

/// Asks the node at `socket` to take back the order of `quest`'s
/// sessions to the machine `to` that a program asked and that stands
/// yet, over the daemon interface: an ask of its own, which a node
/// from before this answers as one it doesn't know, and so carries
/// nothing for.
///
/// # Errors
///
/// As [`super::asked_back`] says.
pub fn asked_withdrawn(socket: &Path, (quest, to): (&str, &str)) -> Result<Value, String> {
    asked_of_its_node(socket, (quest, to), json!({"ask": "carry-withdrawn"}))
}
