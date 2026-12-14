//! What a node says of its book of starts to whoever asks at its
//! socket.

use super::{Shared, claims};
use crate::declared::Kind;
use crate::store::Store;
use crate::wire::{ReadsAs, ReadsAsHere, Response};

impl<S: Store> Shared<S> {
    /// The cell this node's book says started each session held here
    /// under one of `held` ([`Request::StartedBy`]), shared starts
    /// left to whoever claims them; a hold it says no starter of is
    /// left out.
    pub(super) fn started_by(&self, held: Vec<String>) -> Response {
        let sessions = self.lock().state.sessions();
        let starters = self.starts.starters().but_shared(claims(&sessions));
        let by = |held: String| {
            let by = starters.of(&self.machine, &held)?.to_owned();
            Some((held, by))
        };
        Response::StartedBy(held.into_iter().filter_map(by).collect())
    }

    /// Whether a session in the hold `asked` names reads a quest here
    /// as it would here ([`crate::wire::Request::ReadsAsHere`]): by
    /// the starts this node's book let begin as that hold on that
    /// machine, or that brought in or back the session said to run
    /// in it, and by the strictest fence among them
    /// ([`super::starts::Starts::strictest`]). The book is this node's
    /// own writing; no word of the other machine's is weighed.
    pub(super) fn reads_as_here(&self, asked: &ReadsAsHere) -> Response {
        let ReadsAsHere {
            machine,
            held,
            session,
        } = asked;
        let here = &self.machine;
        let read = match self.starts.strictest(machine, held, session.as_deref()) {
            None => ReadsAs::No(format!("{here}'s book holds no start of that hold")),
            Some(fence) if fence >= Kind::Strict => {
                ReadsAs::No("that hold was started strict".to_owned())
            }
            Some(_) => ReadsAs::Yes,
        };
        Response::ReadsAsHere(read)
    }
}
