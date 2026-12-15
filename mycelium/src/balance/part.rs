//! How a part of a kept reading is read where a later build may have
//! written it.

use serde::Deserialize;

/// A part of a reading as a line kept says it, the pack or what is
/// held in it, or none where this build can't read it, as with a word
/// a later build wrote: it spoils its own part, never what is beside
/// it in the line.
pub(super) fn or_none<'de, D, Part>(said: D) -> Result<Option<Part>, D::Error>
where
    D: serde::Deserializer<'de>,
    Part: serde::de::DeserializeOwned,
{
    let part = serde_json::Value::deserialize(said)?;
    Ok(serde_json::from_value(part).ok())
}
