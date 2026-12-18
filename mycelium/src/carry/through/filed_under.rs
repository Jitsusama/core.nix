//! Which machine's name a carry's hands read their sessions'
//! handover under: the one the machine goes by in the realm.

use std::path::PathBuf;

use super::{Places, Through, handover, looks};

/// Where this machine's sessions of `quest` hand over under `shares`,
/// as their harness names the folder: for the name the machine's node
/// recorded where it keeps its things, which it goes by in the realm,
/// else for the system's, where no node recorded one or its record
/// can't name a machine.
pub(super) fn recorded(shares: &Places, quest: &str) -> PathBuf {
    let here = crate::place::machine(None, &shares.state).unwrap_or_else(|_| {
        rustix::system::uname()
            .nodename()
            .to_string_lossy()
            .into_owned()
    });
    handover(&shares.scratch, quest, &here)
}

impl Through {
    /// These hands, reading their sessions' handover under `here`, the
    /// name a node that makes them goes by, whatever is recorded where
    /// it keeps its things, with their looks' watch kept on that
    /// handover.
    #[must_use]
    pub fn filed_under(mut self, here: &str) -> Self {
        self.handover = handover(&self.shares.scratch, &self.quest, here);
        self.looks = looks::Looks::over(&self.shares.scratch, &self.handover);
        self
    }
}
