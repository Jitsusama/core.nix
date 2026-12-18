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
//! name the link knows it by ([`elsewhere`]). No document crosses to
//! be searched here: the words go, and rows come back. While that
//! machine answers no other is asked; where it says nothing, what
//! this node kept of the quests it read from that machine is read
//! for the words too (`kept_read`), and said under this machine's
//! name after that machine's silence, and the workers beside this
//! one are asked ([`beside`]). A machine asked passes the ask on
//! to none.
//!
//! A node that hangs from no machine holds no worker's records but
//! those shared with it, so one a worker alone keeps is no file
//! there. It asks each machine its links reach the same words,
//! once, at the same time as its own records are read
//! ([`beside`]), and only for a session the node proved: one in a
//! hold on the worker socket, and on the node's own, where sessions
//! ask that one, one in a hold or the one session a process in no
//! hold is proved to ask as ([`own_asker`], [`beside_own`]). No
//! other process starts such a round, so the end of a link, which
//! asks its node on that socket for another machine, is answered of
//! this machine alone.
//!
//! Who asks is judged as a read of the quests is ([`reads::reader`]),
//! by the hold the kernel's word names and the fence the node said it
//! started that hold in, before the ask's bounds are looked at or the
//! store is. A hold in the strict fence is answered none: a passage is
//! a quest's own text, and what a strict session reads a stranger may
//! be told. A hold is answered so many a minute and no more
//! ([`crate::node::document`]'s `paced`), counted by the hold the
//! node proved, or by the session where it proved one in no hold,
//! so a session asking in a loop costs the node that
//! many readings; and the node answers one ask at a time, whichever
//! socket it came on.

use std::sync::Arc;
use std::time::Duration;

use tokio::net::unix::OwnedWriteHalf;

use super::super::super::{Shared, write};
use super::super::reads::{self, Asker};
use super::super::{Reply, Said};
use super::own_socket::{self, Own};
use super::{kept_read, reader_in, session_in};
use crate::link::starts::Reader;
use crate::link::starts::chemosense::Sought;
use crate::store::Store;
use crate::wire::{Chemosense, Chemosensed, OneMachine};

mod beside;

/// How long the machine this node hangs from is waited on for its
/// answer: the 25 seconds its link's end waits on its node, and 20
/// for the ask and the answer to cross. It is asked once, and one
/// that says nothing inside it is said to be silent (RETRIES.md).
/// What is left of it once that machine is silent is all the
/// workers beside this one are waited on. Where this node hangs
/// from none, it is how long the machines its links reach are
/// waited on, all of them together.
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
    let far = elsewhere(shared, reader_in(shared, &held), by, asking);
    let (own, far) = tokio::join!(own, far);
    let mut machines = vec![OneMachine::said(shared.machine.clone(), own?)];
    machines.extend(far);
    Ok(Said::Chemosense(Chemosensed { machines }))
}

/// The session the client of this node's own socket is, where its
/// chemosense `asking` is asked of other machines too
/// ([`beside_own`]), its ask counted toward what it is answered in
/// a minute, a hold's on either socket: this node hangs from no
/// machine, the ask isn't one a link's end puts for another
/// machine's session (`of_realm`), and the asker is a session
/// here, judged as that socket judges one a hypha is asked round
/// for ([`own_socket::asking`]). None for any other asker, whose
/// ask is counted as nothing.
///
/// # Errors
///
/// Where it was answered as many as it is in a minute, in the
/// words the worker socket refuses one more in.
pub(in crate::node) async fn own_asker<S: Store>(
    shared: &Shared<S>,
    asking: &Chemosense,
) -> Result<Option<Own>, String> {
    if shared.lends_from.is_some() || asking.of_realm {
        return Ok(None);
    }
    let Some(own) = own_socket::asking(shared).await else {
        return Ok(None);
    };
    shared.documents.paced(&own.counted())?;
    Ok(Some(own))
}

/// What the machines this node's links reach say of their own
/// records to `asking`, asked on this node's own socket by the
/// session `own` ([`own_asker`]), as [`elsewhere`] has them.
pub(in crate::node) async fn beside_own<S: Store>(
    shared: &Shared<S>,
    own: &Own,
    asking: Chemosense,
) -> Vec<OneMachine> {
    elsewhere(shared, own.reader(shared), own.by(), asking).await
}

/// What the machine this node hangs from says of its own records to
/// `asking`, for the session that runs where `reader` says, or why
/// it says nothing and,
/// after that, what this node kept of that machine's quests says
/// ([`kept_read::chemosensed`]), where it keeps any, and what the
/// workers beside this one say ([`beside::asked`]). Where this node hangs from no machine, what
/// each machine its links reach says, all asked at once; and none
/// for an ask that reads only this realm's named quests, which a
/// link's end puts and no machine passes on.
/// Each is told what `reader` says, a hold and the one session
/// this node lists there or a session proved in none, by which its
/// own book of starts judges whether that session reads its
/// quests, and what it answers is held to an answer's bounds
/// before any of it is said
/// ([`crate::link::starts::Asks::chemosense_within`]).
async fn elsewhere<S: Store>(
    shared: &Shared<S>,
    reader: Reader,
    by: String,
    asked: Chemosense,
) -> Vec<OneMachine> {
    if asked.of_realm {
        return Vec::new();
    }
    let sought = Sought { asked, by, reader };
    let Some(maker) = shared.lends_from.clone() else {
        return beside::asked(&shared.asks, None, &sought, MAKER_WITHIN).await;
    };
    let began = tokio::time::Instant::now();
    let said = (shared.asks)
        .chemosense_within(&maker, sought.clone(), MAKER_WITHIN)
        .await;
    let why = match said {
        Ok(said) => return vec![OneMachine::said(maker.to_string(), said)],
        Err(why) => why,
    };
    let left = MAKER_WITHIN.saturating_sub(began.elapsed());
    let beside = beside::asked(&shared.asks, Some(&*maker), &sought, left);
    let kept = kept_read::chemosensed(shared, &sought);
    let (kept, beside) = tokio::join!(kept, beside);
    let mut machines = vec![OneMachine::silent(maker.to_string(), why)];
    machines.extend(kept.map(|said| OneMachine::said(shared.machine.clone(), said)));
    machines.extend(beside);
    machines
}
