//! The names a machine that passed a way on may be said by, and
//! the membership of an end that was started naming one, which
//! `../membership.rs` keeps apart from itself for its length.

use super::{Hello, Membership, Pinned};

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

/// A membership whose far end's key was pinned from a way passed on
/// ([`super::FromAWay`]), where what started this end named the
/// machine that passed the way on, as the line of the file of keys
/// that lets a link in says it. The name is the word of whatever
/// wrote that line, read from whom the way was heard, and proves
/// nothing by itself: a reader holds it to the machine it trusts,
/// letter for letter ([`Membership::passed_on_by`]). All else it
/// admits, proves and pins as [`super::FromAWay`] does.
#[derive(Debug, Clone)]
pub struct PassedOnBy<M> {
    /// What it otherwise admits by.
    pub by: M,
    /// The machine said to have passed the way on.
    pub passer: String,
}

impl<M: Membership> Membership for PassedOnBy<M> {
    fn hello(&self) -> Hello {
        self.by.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.by.admit(other)
    }

    fn proves(&self) -> bool {
        self.by.proves()
    }

    fn pinned(&self) -> Pinned {
        Pinned::FromAWay
    }

    fn keyed_to(&self) -> Option<&str> {
        self.by.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        Some(&self.passer)
    }

    fn withdrawn(&self) -> Option<String> {
        self.by.withdrawn()
    }
}
