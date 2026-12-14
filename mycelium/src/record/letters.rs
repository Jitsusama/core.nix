//! The bound a record's part holds a word it keys or keeps by.

use serde::de;

/// `said`, where it is 1 to `most` letters; refused, naming the field
/// `what` and its bound, where it is empty or longer.
pub(super) fn within<E: de::Error>(said: String, most: usize, what: &str) -> Result<String, E> {
    if said.is_empty() || said.chars().count() > most {
        return Err(E::custom(format_args!("`{what}` is 1 to {most} letters")));
    }
    Ok(said)
}
