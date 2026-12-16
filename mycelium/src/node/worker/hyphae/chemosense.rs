//! Which of its node's quests say a need's words, as a worker
//! machine's session asks where it can't open the node's own socket:
//! a chemosense ([`crate::wire::Chemosense`]), the first and only ask
//! of a connection of its own. It is the node's own answer
//! ([`crate::node::document`]), of this machine's records and under
//! its name, so what is matched, what is only counted and every bound
//! hold here unchanged, and it starts, ends and steers nothing.
//!
//! Who asks is judged as a read of the quests is ([`reads::reader`]),
//! by the hold the kernel's word names and the fence the node said it
//! started that hold in, before the ask's bounds are looked at or the
//! store is. A hold in the strict fence is answered none: a passage is
//! a quest's own text, and what a strict session reads a stranger may
//! be told. A hold is answered so many a minute and no more
//! ([`crate::node::document`]'s `paced`), counted by the hold the
//! node proved, so a session asking in a loop costs the node that
//! many readings; and the node answers one ask at a time, whichever
//! socket it came on.

use std::sync::Arc;

use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::reads::{self, Asker};
use super::super::{Reply, Said};
use crate::store::Store;
use crate::wire::{Chemosense, Chemosensed, OneMachine};

/// Answers a connection whose first ask is `asking` on `writing`, and
/// ends it ([`asked`]). An asker that hung up already hears nothing
/// either way.
pub(in super::super) async fn answer<S: Store>(
    shared: &Shared<S>,
    asker: Asker,
    asking: Chemosense,
    mut writing: OwnedWriteHalf,
) {
    let _ = write(&mut writing, &asked(shared, asker, asking).await).await;
}

/// The answer to `asking`, for the process `asker` names, where the
/// hold it runs in reads the realm; else why it doesn't. The log says
/// which hold asked, how many words and how many rows, never a word.
async fn asked<S: Store>(shared: &Shared<S>, asker: Asker, asking: Chemosense) -> Reply {
    let (held, _) = reads::reader(shared, asker)?;
    asking.bounded()?;
    let by = format!("the worker's session in {held}");
    shared.documents.paced(&by)?;
    let said = Arc::clone(&shared.documents)
        .chemosensed(by, asking)
        .await?;
    let machines = vec![OneMachine::said(shared.machine.clone(), said)];
    Ok(Said::Chemosense(Chemosensed { machines }))
}
