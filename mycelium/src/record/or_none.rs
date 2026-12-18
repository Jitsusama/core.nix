//! The words of a session's record that are read as none where
//! they can't be read, so that one costs a reader the word and not
//! the record.

use super::Returning;

/// Who a record says asked for its session's cell, read as a start
/// reads it ([`crate::wire::Maker::or_none`]).
pub(super) fn maker<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<crate::wire::Maker>>, D::Error> {
    crate::wire::Maker::or_none(said).map(|maker| maker.map(Box::new))
}

/// What a record says of its session's return, read so that one a
/// later build says in a shape this one can't read is read as none:
/// it costs a reader the word and not the record.
pub(super) fn returning<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<Returning>>, D::Error> {
    let said = crate::heard::word(said)?;
    Ok(serde_json::from_value(said).ok())
}
