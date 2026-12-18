//! A share of a quest made on a worker that a session there asks of its own
//! node, on the worker socket, since a worker's session has no node socket
//! to ask one through and may open none of its node's state. A quest a
//! session makes on a worker is a folder nobody shared: its node says
//! nothing of it to the machine that made the worker, so that machine never
//! takes it up, can give it to no other machine, and the session that made
//! it can be carried nowhere.
//!
//! The machine is trusted as one: a process in any one hold here may ask
//! it, of any quest whose record is a folder of this node's own quests. The
//! ask carries the quest's id and nothing else, and the node reads the
//! record itself. It shares the quest as its own account's `mycelium share`
//! does, with its handover alone of its scratch, gives it to no machine,
//! lifts no stop of a person's, shares no quest above it, changes nothing
//! of one shared already and tries nothing again
//! ([`Places::offer_for_a_session`]).
//!
//! [`Places::offer_for_a_session`]: crate::share::exchange::Places::offer_for_a_session

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::net::unix::OwnedWriteHalf;

use super::super::{Shared, write};
use super::own;
use crate::share::exchange::{How, SessionShared};
use crate::store::Store;

/// A session's share of a quest made on its machine as the worker socket
/// takes it: the quest, nothing else. Any other field refuses the
/// ask, so nothing a session adds names a folder, a machine or a
/// gift.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Sharing {
    /// The quest it asks its node to share.
    quest: String,
}

/// What a session is answered where a file of the node's own can't be read
/// or kept: the log alone says why, as it may name them.
const FAULT: &str =
    "this node couldn't share that hypha now, as its log says why, so nothing is known shared";

/// What the node answers a share it made, or found made.
#[derive(Debug, Serialize)]
enum Said {
    /// How `quest` stands shared here: in a sentence, and in one
    /// word for a program to read.
    Shared {
        quest: String,
        said: String,
        how: How,
    },
}

/// Answers on `writing` a connection whose first ask is the share
/// `asked` of a quest made on this machine, for the process `client`
/// ([`judged`]).
pub(super) async fn answer<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Sharing,
    mut writing: OwnedWriteHalf,
) {
    // A session that hung up already hears nothing either way.
    let said = judged(shared, client, asked.quest).await;
    let _ = write(&mut writing, &said).await;
}

/// What a connection whose first ask is the share of `quest` is
/// answered, for the process `client`: the node shares the quest
/// where its record is a folder of its own quests
/// ([`crate::share::exchange::Places::offer_for_a_session`]), on a
/// thread that may wait for a ledger, and says how it stands. The
/// log says each quest so shared, once, since one shared already
/// is only answered.
///
/// # Errors
///
/// In one line, with nothing changed: where the process runs in no
/// hold here or in more than one, or can't be told from one that
/// took its number ([`own::asker_hold`]); where this node shares no
/// quests; where this machine keeps none as having made it, where the
/// node's own account shares a quest; and wherever the share is refused, a
/// mark of a person's stop that can't be told and a ledger of a
/// quest above that can't be looked at among those that refuse it
/// with no line said. Where a file
/// of the node's own can't be read or kept, the record of its maker
/// among them, the log alone says why, with the quest once its id
/// is judged one, as it may name this node's files, and the quest's
/// ledger may stand kept by then. Where the share ends before it
/// answers, as one that panicked does, the answer says that and the
/// node says no line of its own of it.
async fn judged<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    quest: String,
) -> Result<Said, String> {
    let hold = own::asker_hold(&shared.held, client, &shared.processes)?;
    let no_worker_machine = || {
        format!(
            "{machine} keeps no machine as having made it, so its node takes it for no \
             room, and no ask through its worker socket shares a hypha here: its node's own \
             account shares one by name. That isn't the person's to do by hand: tell your \
             orchestrator, as a finding, that {machine} keeps no machine as having made it, \
             so its node takes no seat's share of a hypha",
            machine = shared.machine
        )
    };
    let Some(places) = shared.shares.as_ref() else {
        return Err(format!(
            "{machine}'s node shares no hyphae, so no ask through its worker socket shares \
             one here: tell your orchestrator, as a finding, that {machine}'s node shares no \
             hyphae",
            machine = shared.machine
        ));
    };
    let maker = match places.maker() {
        Ok(maker) => maker.ok_or_else(no_worker_machine)?,
        Err(error) => {
            said!(
                "a share of a hypha that a seat in {hold} asked of this node failed: which \
                 machine made this one can't be read: {error}"
            );
            return Err(FAULT.to_owned());
        }
    };
    let (places, id, made) = (Arc::clone(places), quest.clone(), maker.clone());
    let asked = tokio::task::spawn_blocking(move || places.offer_for_a_session(&id, &made));
    let stands = match asked.await {
        Ok(Ok(stands)) => stands?,
        Ok(Err(error)) => {
            said!("a share of {quest} that a seat in {hold} asked of this node failed: {error}");
            return Err(FAULT.to_owned());
        }
        Err(_) => {
            return Err(
                "this node's share of that hypha ended before it answered, so \
                        nothing is known shared"
                    .to_owned(),
            );
        }
    };
    let said = stands.said(&quest, &maker);
    if matches!(stands, SessionShared::Now(_)) {
        said!("a seat in {hold} asked this node to share a hypha made here: {said}");
    }
    let how = stands.how();
    Ok(Said::Shared { quest, said, how })
}
