//! A membership whose end was started with the word that its far
//! machine keeps copies of the quests shared with it, and what such
//! an end's log says as it opens, which `../membership.rs` keeps
//! apart from itself for its length.

use super::{Hello, Membership, Pinned};

/// A membership whose far end a key proves ([`Proven`]), where what
/// started this end said its machine keeps copies of the quests
/// shared with it. No machine says that in its hello or in what it
/// declares: it is the word of whoever started this end as that
/// machine's, in the words it was started with, as the line of the
/// file of keys that lets a link in is. So it holds only of an end
/// started as one machine's, by no way passed on: a way is the word
/// of whichever machine passed it on, and says this of no machine.
/// All else it admits and proves as `by` does.
///
/// [`Proven`]: super::Proven
#[derive(Debug, Clone)]
pub struct KeepsCopies<M>(pub M);

impl<M: Membership> Membership for KeepsCopies<M> {
    fn hello(&self) -> Hello {
        self.0.hello()
    }

    fn admit(&self, other: &Hello) -> Result<(), String> {
        self.0.admit(other)
    }

    fn proves(&self) -> bool {
        self.0.proves()
    }

    fn pinned(&self) -> Pinned {
        self.0.pinned()
    }

    fn keeps_copies(&self) -> bool {
        self.0.proves() && self.0.pinned() == Pinned::ByAHand
    }

    fn keyed_to(&self) -> Option<&str> {
        self.0.keyed_to()
    }

    fn passed_on_by(&self) -> Option<&str> {
        self.0.passed_on_by()
    }

    fn withdrawn(&self) -> Option<String> {
        self.0.withdrawn()
    }
}

/// What `here`'s end of a link says as it opens, where it was
/// started with the word that `other` keeps copies of the quests
/// shared with it ([`KeepsCopies`]), so which link was started so,
/// and whose word that is, is read from the log.
#[must_use]
pub fn said_to_keep_copies(here: &str, other: &str) -> String {
    format!(
        "{other}'s link here was started with the word that {other} keeps copies of the \
         hyphae shared with it: the word of whoever started this end as {other}'s, as a \
         line of {here}'s file of keys does"
    )
}
