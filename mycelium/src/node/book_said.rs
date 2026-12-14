//! What a node says of its book of starts to whoever asks at its
//! socket.

use super::{Shared, claims};
use crate::store::Store;
use crate::wire::Response;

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
}
