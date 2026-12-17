//! What a machine's node does with what a client of the daemon
//! interface says its viewers show (`shows`): it hands the sessions
//! to the links it keeps in its own process, each of which names to
//! the other end those that end's machine runs
//! ([`crate::link::starts::Asks::shown_told`]).
//!
//! The node holds nothing of it beside what its links are handed:
//! no record says what is shown, nothing is written, and a node
//! that starts again knows none of it until a client says it again.
//! A client's word stands while its connection does.

use super::super::Shared;
use crate::daemon::{Refusal, SHOWS_MOST, Shown, Shows};
use crate::store::Store;

/// Why `machine`'s node takes nothing of a `shows` that named `said`
/// keys, more than [`SHOWS_MOST`].
fn past_most(machine: &str, said: usize) -> String {
    format!(
        "{machine}'s node takes {SHOWS_MOST} keys at most of what one program's viewers show, \
         and this ask names {said}: none is taken and what the program said before stands; \
         say {SHOWS_MOST} or fewer."
    )
}

impl<S: Store + Clone + Send + Sync + 'static> Shows for Shared<S> {
    fn shows(&self, program: u64, shown: Option<Shown>) -> Result<usize, Refusal> {
        let Some(shown) = shown else {
            self.asks.shown_told(program, None);
            return Ok(0);
        };
        if shown.keys > SHOWS_MOST {
            return Err(Refusal::Refused(past_most(&self.machine, shown.keys)));
        }
        let taken = shown.sessions.len();
        self.asks.shown_told(program, Some(shown.sessions));
        Ok(taken)
    }
}
