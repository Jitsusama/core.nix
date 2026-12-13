//! A follow that stands, held to its session's own machine: what
//! it asks the node's record after each beat, and what cuts it
//! once the record shows its session on another machine.
//!
//! Whether a follow stands is judged once, as its ask begins, by
//! the record showing its session on no other machine
//! ([`Shared::entries`]). A session carried since writes its log
//! where it was carried to, so this machine's reader has no more
//! to say of it, and no clock ends the answer: left so, its asker
//! is said [`crate::wire::Entered::Quiet`] for as long as it
//! stays, of a session that writes elsewhere. So each time the
//! node has said so it asks the record again, by the judgment the
//! ask began with ([`Shared::runs_elsewhere`]), and cuts the follow
//! where that names a machine. The asker that asks again as the
//! cut says is asked of that machine, over the link that reaches
//! it, as any ask made after the carry is. The beat is said before
//! the cut, never in its place: `mycelium entries --follow` asks
//! again at a cut that passed it no entry only where its answer
//! said the beat, so a session carried before a follow's first
//! beat would end that command where it should ask again.

use super::Shared;
use crate::store::Store;

/// What a follow that stands asks after each beat: whether the record
/// shows its session on another machine than the one whose reader
/// answers it, and which.
pub(super) struct Carried(Box<dyn Fn() -> Option<String> + Send>);

impl Carried {
    /// Of a follow of `session` that `shared`'s own reader answers.
    pub(super) fn of<S: Store>(shared: &Shared<S>, session: &str) -> Self {
        let (shared, session) = (shared.clone(), session.to_owned());
        Self(Box::new(move || shared.runs_elsewhere(&session)))
    }

    /// The machine the record shows its session on now, where that
    /// is another than this one.
    pub(super) fn to(&self) -> Option<String> {
        (self.0)()
    }
}

/// The bound a follow that stands reached once its session was
/// carried to `machine`, said whole.
pub(super) fn bound(machine: &str) -> String {
    format!("that session runs on {machine} now")
}
