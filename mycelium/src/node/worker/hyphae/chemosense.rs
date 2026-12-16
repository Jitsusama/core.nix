//! Which of its node's quests say a need's words, as a worker
//! machine's session asks where it can't open the node's own socket:
//! a chemosense ([`crate::wire::Chemosense`]), the first and only ask
//! of a connection of its own. It is the node's own answer
//! ([`crate::node::document`]), of this machine's records and under
//! its name, so what is matched, what is only counted and every bound
//! hold here unchanged, and it starts, ends and steers nothing.
//!
//! Where this node hangs from a machine, that machine is asked the
//! same words at once, over the link it dialled, and what its node
//! says of its own records stands second in the answer under the
//! name the link knows it by ([`of_maker`]). No document crosses to
//! be searched here: the words go, and rows come back. No other
//! machine is asked, and the machine asked passes the ask on to
//! none.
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
use std::time::Duration;

use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::reads::{self, Asker};
use super::super::{Reply, Said};
use super::{reader_in, session_in};
use crate::link::starts::chemosense::Sought;
use crate::store::Store;
use crate::wire::{Chemosense, Chemosensed, OneMachine};

/// How long the machine this node hangs from is waited on for its
/// answer: the 25 seconds its link's end waits on its node, and 20
/// for the ask and the answer to cross. It is asked once, and one
/// that says nothing inside it is said to be silent (RETRIES.md).
const MAKER_WITHIN: Duration = Duration::from_secs(45);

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
    let by = session_in(&held);
    shared.documents.paced(&by)?;
    let own = Arc::clone(&shared.documents).chemosensed(by.clone(), asking.clone());
    let (own, maker) = tokio::join!(own, of_maker(shared, &held, by, asking));
    let mut machines = vec![OneMachine::said(shared.machine.clone(), own?)];
    machines.extend(maker);
    Ok(Said::Chemosense(Chemosensed { machines }))
}

/// What the machine this node hangs from says of its own records to
/// `asking`, for the session in `held`, or why it says nothing; none
/// where this node hangs from no machine. It is told the hold and the
/// one session this node lists there, by which its own book of
/// starts judges whether that session reads its quests, and what it
/// answers is held to an answer's bounds before any of it is said
/// ([`crate::link::starts::Asks::chemosense_within`]).
async fn of_maker<S: Store>(
    shared: &Shared<S>,
    held: &str,
    by: String,
    asked: Chemosense,
) -> Option<OneMachine> {
    let maker = shared.lends_from.clone()?;
    let reader = reader_in(shared, held);
    let sought = Sought { asked, by, reader };
    let said = (shared.asks)
        .chemosense_within(&maker, sought, MAKER_WITHIN)
        .await;
    Some(match said {
        Ok(said) => OneMachine::said(maker.to_string(), said),
        Err(why) => OneMachine::silent(maker.to_string(), why),
    })
}
