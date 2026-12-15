//! Which node stops and starts machines, judged of what each says
//! of itself. A stand-in: its cases come first, and what they ask
//! for is laid after them.

use std::time::Duration;

use tokio::time::Instant;

use super::Machine;

/// How long a node's word of when it last looked may stand unchanged
/// before the node that judges takes it as silent.
pub const HEARD_WITHIN: Duration = Duration::from_secs(180);

/// How another node that says it stops and starts machines stands to
/// the node that judges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// Its word was seen to change inside [`HEARD_WITHIN`].
    Heard,
    /// Its word has stood unchanged for [`HEARD_WITHIN`] or longer.
    Silent,
    /// Its word was met and not yet seen to change, [`HEARD_WITHIN`]
    /// not yet over.
    Unknown,
}

/// What a node has seen of each machine that says it stops and
/// starts machines.
#[derive(Debug, Default)]
pub struct Looks;

impl Looks {
    /// Takes in `machines`, as the node's store holds them at a look
    /// made at `now`.
    pub fn see(&mut self, _machines: &[Machine], _now: Instant) {
        todo!("each word met, and when it was seen to change")
    }

    /// How each machine that says the word stands at `now`.
    #[must_use]
    pub fn seen(&self, _now: Instant) -> Vec<(String, Seen)> {
        todo!("heard, silent or unknown, by name")
    }
}

/// Whether the node on `own` is the one to act.
#[must_use]
pub fn acts(_own: &str, _seen: &[(String, Seen)]) -> bool {
    todo!("none unknown, and first by name among itself and the heard")
}
