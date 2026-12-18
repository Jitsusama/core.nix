//! The words that join, from a terminal here, a session a list
//! names: a stand-in until the row of a session held on a machine
//! that dialled this one's link says the word that asks its window
//! joined back.

/// `joins` as they are: the stand-in says no word.
pub(super) fn asking_back(joins: Vec<String>, _held: (&str, &str), _dials: bool) -> Vec<String> {
    joins
}
