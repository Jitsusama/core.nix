//! What a guard's own thread does at each beat: its status's heartbeat,
//! and for the account's guard the read of swap that keeps each day's
//! most (`crate::swap`). One keeper is enough for a machine, and the
//! account's guard is the one whose state its own account can read.

use super::{Guard, wall_now};
use crate::config::Scope;
use crate::swap::Keeper;

impl Guard {
    /// The beat `beat_always`'s thread makes every `HEARTBEAT_EVERY`.
    pub(super) fn beats(&self) -> Box<dyn FnMut() + Send> {
        let mut beat = self.beating();
        if self.config.scope != Scope::User {
            return beat;
        }
        let meminfo = self.processes.join("meminfo");
        let mut swap = Keeper::new(self.state().to_owned(), meminfo);
        Box::new(move || {
            beat();
            swap.beat(wall_now());
        })
    }
}
