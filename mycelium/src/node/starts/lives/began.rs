//! Whether one session asked the start that began another, as the
//! book's lines say it.
//!
//! A start's line keeps the sessions that named the hold it landed
//! as ([`super::names`]). Where the node that counted the start
//! proved which session asked it, the line says that session's id
//! among who asked ([`crate::wire::Asked`]), and a line relayed
//! here says the machine whose node counted it
//! ([`Kept::relayed_from`]). Two machines may each hold a session
//! of one id, so who asked is the machine and the id together.
//!
//! So the book says of two sessions whether the one asked the start
//! that began the other for as long as it holds that start's line:
//! within its bound, or past it while the hold lives. A line that
//! says no asking session says nothing of who asked it, and is
//! never read as a yes.

use crate::node::starts::{Kept, Starts};

/// What the book says of whether a session asked the start that
/// began another ([`Starts::began_by`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Began {
    /// The book holds a start that began it, and each one it
    /// holds says that session asked it.
    ByIt,
    /// A start that began it says another session asked it.
    ByAnother,
    /// The book holds no start that began it, or holds one that
    /// says no asking session and none that says another.
    NotKnown,
}

/// The session `start` says asked it, with the machine whose node
/// counted the start where it was relayed here; none where its
/// line says no asking session.
fn asked_as(start: &Kept) -> Option<(Option<&str>, &str)> {
    let asked = start.asked.as_ref()?;
    let session = asked.asking_session.as_deref()?;
    Some((start.relayed_from.as_deref(), session))
}

/// What the starts that began some work say of whether `pair`
/// asked it, `said` holding what each of them says asked it
/// ([`asked_as`]): [`Began::ByAnother`] where any says another
/// session or another machine; else [`Began::NotKnown`] where
/// there is none, or one says no asking session; else
/// [`Began::ByIt`].
fn answered(said: &[Option<(Option<&str>, &str)>], pair: (Option<&str>, &str)) -> Began {
    if said.iter().flatten().any(|one| *one != pair) {
        Began::ByAnother
    } else if said.is_empty() || said.contains(&None) {
        Began::NotKnown
    } else {
        Began::ByIt
    }
}

impl Starts {
    /// Whether the session `asker` asked the start that began the
    /// session `begun`. `from` is the machine whose node says
    /// `asker` asks, none where it asks at this node's own
    /// sockets: a line says `asker` asked it only where it says
    /// that session and was relayed from that machine, or from
    /// none where `from` is none. The starts that began `begun`
    /// are those that keep it among the sessions naming their
    /// hold and say they began new work ([`Kept::began_anew`]),
    /// so one that brought it in or back is none of them.
    /// [`Began::ByAnother`] where any of them says another
    /// session or another machine; else [`Began::NotKnown`] where
    /// there is none, or one says no asking session; else
    /// [`Began::ByIt`].
    #[must_use]
    pub fn began_by(&self, (from, asker): (Option<&str>, &str), begun: &str) -> Began {
        let anew = |one: &&Kept| one.began_anew() && one.session.iter().any(|kept| kept == begun);
        let book = self.lock();
        let said: Vec<_> = book.lines().filter(anew).map(asked_as).collect();
        answered(&said, (from, asker))
    }
}
