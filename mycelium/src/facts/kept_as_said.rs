//! The words a machine's record keeps as its node said them, each
//! read under its own key, so one kept as none is noted by the key
//! it was said under.

use serde_json::Value;

/// How a machine's last update ended, as another node said it
/// ([`crate::heard::kept`]).
pub(super) fn updated<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Value>, D::Error> {
    crate::heard::kept("updated", said)
}

/// How a machine's last take of a signed build ended, as another
/// node said it ([`crate::heard::kept`]).
pub(super) fn taken<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Value>, D::Error> {
    crate::heard::kept("taken", said)
}
