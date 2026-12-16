//! The bound a record's part holds a word it keys or keeps by, and
//! what is shown of words another machine wrote.

use serde::de;

/// `said`, where it is 1 to `most` letters; refused, naming the field
/// `what` and its bound, where it is empty or longer.
pub(super) fn within<E: de::Error>(said: String, most: usize, what: &str) -> Result<String, E> {
    if said.is_empty() || said.chars().count() > most {
        return Err(E::custom(format_args!("`{what}` is 1 to {most} letters")));
    }
    Ok(said)
}

/// `said`, where it is [`within`] `most` letters and a reader spells it
/// again as it was written: no letter of it one that doesn't show, and
/// no blank at either end. Refused, naming the field `what` and what
/// is wrong with it. Nothing is folded or cut, since a word a record
/// keys or is judged by is the word whole and as given.
pub(super) fn spelled<E: de::Error>(said: String, most: usize, what: &str) -> Result<String, E> {
    let said = within(said, most, what)?;
    if said.chars().any(crate::declared::escaped) {
        return Err(E::custom(format_args!(
            "`{what}` holds a letter that doesn't show"
        )));
    }
    if said.trim() != said {
        return Err(E::custom(format_args!(
            "`{what}` begins or ends with a blank"
        )));
    }
    Ok(said)
}

/// The first `most` letters of `said`, each one a log's line would
/// escape ([`crate::declared::escaped`]) a blank: what a refusal or a
/// log's line shows of words another machine wrote, which may run to
/// any length and hold a letter that ends a line or doesn't show.
pub(crate) fn shown(said: &str, most: usize) -> String {
    let shown = said.chars().take(most);
    shown
        .map(|c| if crate::declared::escaped(c) { ' ' } else { c })
        .collect()
}
