//! How many sessions a machine carried off that no settling says
//! whole elsewhere, as the machine's own node says it: how the word
//! is read.
//!
//! A session carried off a machine leaves a record there once its
//! carry is settled, saying whether anything it needs is only on
//! that machine. The machine's node keeps what each settling said
//! and counts, of the sessions it carried that left, those not said
//! whole (`crate::node::stops_starts::carried_unwhole`). It is the
//! machine's own word, as all it says of itself is: a count of none
//! says the machine's disks hold nothing a session it carried still
//! needs, and any holds a node back from stopping it and nothing
//! else. Measuring leaves it unsaid, and so does a node too old to
//! say and one that settles no carries, which is no count of none.

/// How many sessions a machine carried that no settling says whole,
/// as its own node said it ([`super::Machine::carried_unwhole`]), or
/// none where the word is no count: so a newer node's word costs
/// its record only this, and what can't be read is never taken as a
/// count of none.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<u32>, D::Error> {
    let word = crate::heard::misread::word("carried_unwhole", said)?;
    let count = word.as_u64().and_then(|count| u32::try_from(count).ok());
    if count.is_none() {
        crate::heard::misread::lost("carried_unwhole", &word);
    }
    Ok(count)
}
