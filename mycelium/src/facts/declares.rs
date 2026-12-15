//! What a machine declares of itself, as another machine's node
//! reads it off the machine's record.

use serde::Deserialize as _;

use crate::declared::Declared;

/// What another node said a machine declares, or none where it says
/// none or a word past reading. None too where the word is or holds
/// a map keyed by the name `serde_json` keeps to itself, or nests
/// deeper than a kept word may ([`crate::heard::passed_on`]). A
/// record says what its machine declares again, each name and each
/// probe of a kind unknown here as it was said: such a word said
/// again fails the reader of a value, or lies too deep for any
/// reader of an answer, and so costs it every machine the answer
/// holds. The record is kept, and its machine reads as one that
/// declares nothing for now, which one that leaves the word out
/// reads as already, and the key is noted for the end of the
/// machine's link to tell ([`super::misread`]). A word in another
/// shape this build doesn't read costs its record, as it did: the
/// node that hears it first drops the record, so none says it
/// again.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Declared>, D::Error> {
    let said = crate::heard::misread::word("declared", said)?;
    if said.is_null() {
        return Ok(None);
    }
    if !crate::heard::passed_on(&said) {
        crate::heard::misread::note("declared");
        return Ok(None);
    }
    (Declared::deserialize(said).map(Some)).map_err(serde::de::Error::custom)
}
