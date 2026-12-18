//! Where a carry from here shares its quest from, and whether this
//! machine could share that quest at all: asked as a carry is judged,
//! since a session told to carry ends before its share step is tried.

use std::sync::Arc;

use super::super::Shared;
use crate::record::Session;
use crate::share::exchange::Places;
use crate::steer::Steer;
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
        quest.map_or(Ok(()), |quest| self.shares_the_quest(quest, (address, to)))
    }

    /// [`Self::shares_what_it_carries`] of a carry this node makes
    /// none of: one `steer` tells the `sessions` at its address, which
    /// the steps of the command that asked it make, the person's
    /// typed carry among them. That command asks whether the quest's
    /// record waits and never whether it has a folder here, so the
    /// node asks both as it is told to tell, of the quest the carry's
    /// line is kept in ([`Self::keep_persons_carry`]): the one whose
    /// record holds a session told here, else the one `claimed` for
    /// a session no record holds. It is asked before the carry is
    /// judged to leave, which writes a line of the day's record, and
    /// before anything is kept. A steer that tells no carry, a carry
    /// to this machine and one of sessions no quest is known of are
    /// asked nothing.
    pub(in crate::node) fn shares_what_it_tells_to_carry(
        &self,
        steer: &Steer,
        sessions: &[Session],
        claimed: Option<(&Session, &str)>,
    ) -> Result<(), String> {
        let said = |word: &str| steer.body.get(word).and_then(serde_json::Value::as_str);
        let (Some("carry"), Some(to)) = (said("act"), said("to")) else {
            return Ok(());
        };
        if to == self.machine {
            return Ok(());
        }
        let recorded = self.kept_of_a_tell(sessions, &self.served_quests());
        let quest = recorded
            .map(|(.., quest)| quest)
            .or_else(|| claimed.map(|(_, quest)| quest.to_owned()));
        quest.map_or(Ok(()), |quest| {
            self.shares_the_quest(&quest, (&steer.address, to))
        })
    }

    /// Whether this machine could share `quest`, for the carry to
    /// `to` of the session at `address`, as both of the above ask it.
    fn shares_the_quest(&self, quest: &str, (address, to): (&str, &str)) -> Result<(), String> {
        let Some(shares) = self.shares.as_deref() else {
            return Ok(());
        };
        if !shares.record(quest).is_dir() {
            return Err(no_folder_here(&self.machine, quest, address));
        }
        shares
            .shareable(quest)
            .map_err(|why| format!("{address} isn't carried to {to}: {why}"))
    }

    /// The quests' records the node serves, as a carry's quest is read
    /// of them; none where they can't be read.
    pub(in crate::node) fn served_quests(&self) -> Vec<serde_json::Value> {
        self.served
            .records("quest")
            .map(|records| records.values().map(crate::daemon::Record::value).collect())
            .unwrap_or_default()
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
