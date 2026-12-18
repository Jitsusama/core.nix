//! How a steer's words are read whatever shape an end says them
//! in, which `../kinds.rs` keeps apart from itself for its length.

use serde_json::Value;

/// The text `said` is, and none where it is anything else, so a
/// word an end says in another shape costs its frame nothing.
pub(super) fn text_said<'de, D>(said: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    crate::heard::word(said).map(|said| said.as_str().map(str::to_owned))
}

/// The word `said` is, whatever its shape, so one an end says as
/// null reads as said and never as one left out.
pub(super) fn as_said<'de, D>(said: D) -> Result<Option<Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    crate::heard::word(said).map(Some)
}
