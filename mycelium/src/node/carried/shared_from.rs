//! Where a carry from here shares its quest from, and whether this
//! machine could share that quest at all: asked as a carry is judged,
//! since a session told to carry ends before its share step is tried.

use std::sync::Arc;

use super::super::Shared;
use crate::share::exchange::Places;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The places this machine shares quests from, which a carry it
    /// carries on reads its handover in; refused where it shares none.
    pub(in crate::node) fn shares_to_carry(&self) -> Result<Arc<Places>, String> {
        self.shares.clone().ok_or_else(|| {
            format!(
                "{} shares no hypha, so it carries no session's work",
                self.machine
            )
        })
    }

    /// Refuses the carry to `to` of the session at `address`, handed
    /// the words `extra` to keep, where this machine couldn't share
    /// the quest those name: one with no folder here, and one whose
    /// record waits for another machine's copy
    /// ([`Places::shareable`]). A carry's share step refuses both,
    /// and by then its session was told, carried its work into the
    /// handover and ended. What it gives: such a carry is refused
    /// as it is judged, with nothing kept and nobody told, so its
    /// session stands. Words that name no quest are asked nothing,
    /// and so is every carry of a node that shares no quests, which
    /// reads no folder: the command that carries the rest shares
    /// from places of its own.
    pub(in crate::node) fn shares_what_it_carries(
        &self,
        extra: &serde_json::Value,
        (address, to): (&str, &str),
    ) -> Result<(), String> {
        let quest = extra.get("quest").and_then(serde_json::Value::as_str);
        let (Some(shares), Some(quest)) = (self.shares.as_deref(), quest) else {
            return Ok(());
        };
        if !shares.record(quest).is_dir() {
            return Err(no_folder_here(&self.machine, quest, address));
        }
        shares
            .shareable(quest)
            .map_err(|why| format!("{address} isn't carried to {to}: {why}"))
    }
}

/// Why the session at `address` isn't carried from `here`, which
/// keeps no folder of the `quest` it runs.
fn no_folder_here(here: &str, quest: &str, address: &str) -> String {
    format!(
        "{here} keeps no folder of {quest}, so a carry would end {address} and share nothing; \
         none is made. Share the hypha with {here} from a machine that keeps it, then ask again"
    )
}
