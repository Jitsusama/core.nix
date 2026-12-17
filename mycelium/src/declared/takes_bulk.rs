//! Whether a machine's node takes a bulk stream, as the machine
//! declares it, read by itself, so a shape this build can't read
//! spoils nothing else declared.

use super::Declared;

/// Whether a machine says its node takes a bulk stream, as declared
/// ([`Declared::takes_bulk`]): in no shape but `true`. A word this
/// build doesn't read, as a later build may write, says none, since
/// read as said it is a scratch packed in parts for a road that ends
/// in a refusal; and all else the machine declares is still read.
pub(super) fn said_true<'de, D: serde::Deserializer<'de>>(said: D) -> Result<bool, D::Error> {
    Ok(crate::heard::word(said)? == serde_json::Value::Bool(true))
}

/// Whether the machine whose own record is `there` takes a bulk
/// stream ([`Declared::takes_bulk`]), as a node asks of the machine
/// it would carry a session to: only where that machine is known and
/// says so. One nothing is known of takes none, as one from before
/// the word does.
#[must_use]
pub fn takes_bulk(there: Option<&Declared>) -> bool {
    there.is_some_and(|said| said.takes_bulk)
}
