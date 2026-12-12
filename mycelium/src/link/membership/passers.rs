//! The names a machine that passed a way on may be said by, which
//! `../membership.rs` keeps apart from itself for its length.

/// Whether `word`, as the line of a file of keys says a way in it,
/// is one a machine may be named by: an ASCII letter, then ASCII
/// letters, digits and `-`. What writes such a line says the name
/// of the machine the way was heard from, or the word `1` where it
/// names none, as each line did before any named one.
#[must_use]
pub fn names_a_passer(word: &str) -> bool {
    let mut letters = word.chars();
    letters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && letters.all(|letter| letter.is_ascii_alphanumeric() || letter == '-')
}
