//! What a node tells of the sessions it keeps a line of
//! ([`crate::wire::Request::HoldsKept`]).
//!
//! The lines a node keeps of its holds ([`super::comes_back`]) say
//! what a boot would bring back, and after one what it ended that is
//! not back yet. Until 10 December 2026 they were read by nothing
//! but the node: on a room their folder is its account's alone, so a
//! hand about to put a boot to the person could not say which
//! sessions would come back by themselves. So the node says each,
//! with how it stands in one of four words a shell acts on
//! ([`KeptHold`]), and asking begins, keeps and takes away nothing.

use super::Shared;
use super::comes_back::{Again, Line};
use crate::hold;
use crate::store::Store;
use crate::wire::KeptHold;

/// What `line` tells one that asks which holds this node keeps
/// ([`Shared::holds_kept_told`]), in `boot`, with `lying` the holds
/// that lie here: none for a line of this boot whose hold lies here
/// no more, which a look takes away or marks as ended. A line an
/// earlier boot left is told by what it keeps of this boot's ask:
/// begun where that ask says no why, with the hold here whose
/// command resumes its session; refused for good where it says a
/// why and counts no wait; and waiting where it was not asked in
/// this boot or its refusal may pass.
fn told(line: Line, boot: &str, lying: &[hold::Held]) -> Option<KeptHold> {
    let again = (line.again.as_ref()).and_then(|again| serde_json::to_value(again).ok());
    let (state, hold, was) = if line.boot == boot {
        if !lying.iter().any(|one| one.id == line.id) {
            return None;
        }
        (KeptHold::STANDS, Some(line.id.clone()), None)
    } else {
        let resumes = |one: &&hold::Held| hold::turn::resumes(&one.command, &line.session);
        let (state, hold) = match line.again.as_ref().filter(|again| again.boot == boot) {
            Some(Again { why: None, .. }) => {
                let begun = lying.iter().find(resumes).map(|one| one.id.clone());
                (KeptHold::ASKED, begun)
            }
            Some(Again { waits: 0, .. }) => (KeptHold::FAILED, None),
            _ => (KeptHold::WAITS, None),
        };
        (state, hold, Some(line.id.clone()))
    };
    Some(KeptHold {
        session: line.session,
        address: line.address,
        quest: line.quest,
        hold,
        was,
        folder: line.folder,
        parked: line.parked,
        boot: line.boot,
        again,
        state: state.to_owned(),
    })
}

impl<S: Store> Shared<S> {
    /// Each session this node keeps a line of and how it stands now
    /// ([`KeptHold`]), in the order their holds began. Asking it
    /// begins, keeps and takes away nothing.
    ///
    /// What it gives: a hand, or a shell, reads what a boot would
    /// bring back, and what the boot before this one ended that is
    /// not back yet, without reading the folder, which on a room is
    /// the node's account's alone.
    ///
    /// # Errors
    ///
    /// In words, where this boot's id or the lines can't be read, so
    /// that no empty answer is read as nothing being kept.
    pub(super) fn holds_kept_told(&self) -> Result<Vec<KeptHold>, String> {
        let folder = self.kept_holds();
        let boot = crate::store::folders::boot_id().ok_or_else(|| {
            "this boot's id can't be read, so a line kept in this boot can't be told from one \
             an earlier boot left"
                .to_owned()
        })?;
        let (mut lines, _) = (folder.read()).map_err(|error| {
            format!("the lines kept in {} can't be read: {error}", folder.name())
        })?;
        lines.sort_by(|one, other| (&one.since, &one.id).cmp(&(&other.since, &other.id)));
        let lying = hold::held(&self.held);
        let tells = |line| told(line, &boot, &lying);
        Ok(lines.into_iter().filter_map(tells).collect())
    }
}
