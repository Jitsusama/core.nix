//! A lane begun below its asker's hold on this machine, answered once
//! a session of it is present: the cell that sprouted it is told the
//! address it began, as one that sprouts beside is, and its answer
//! leaves no later than what asked gives the whole ask. The wait ends
//! nothing, and refuses only a lane whose hold ended first where how
//! it ended reads ([`super::ended_first`]).

use std::time::Duration;

use tokio::time::Instant;

use super::super::super::{Shared, shown_by};
use super::ended_first;
use crate::store::Store;
use crate::wire::Started;

/// How often a lane begun here is looked at for whether its hold
/// still stands, while its asker waits for a session of it
/// ([`present`]).
const STANDS_LOOKED_EVERY: Duration = Duration::from_millis(250);

/// How long after its ask was taken up the answer of a lane begun
/// below its asker's hold leaves at the latest, a session of it
/// present or not ([`present`]). A hundred seconds, since what asks
/// gives the whole ask, its start and this wait and the write back,
/// a hundred and thirty and reads silence past that as no answer,
/// after which a cell may ask again and begin a second lane for the
/// one ask: thirty are left for the write back. It counts from the
/// ask and not from the start's end, so a start that was slow leaves
/// that much less to wait, and none where it took it all. Under test
/// it is five seconds, since cases that keep a lane's hold standing
/// and say no session of it run on the real clock, and each waits
/// this out.
const ANSWERED_WITHIN: Duration = if cfg!(test) {
    Duration::from_secs(5)
} else {
    Duration::from_secs(100)
};

/// `started`, the lane begun below its asker's hold on this machine
/// for the cell at `address` whose ask was taken up at `asked`, under
/// a name where it was `named`, with the address a session of it is
/// present as, once one is, before its answer must leave ([`ANSWERED_WITHIN`]): the cell that
/// sprouted it is told whom it began, as one that sprouts beside is
/// ([`super::beside::present`]), and only where the sessions listed show one
/// alone in its hold ([`Shared::its_own`]). Where none is present by
/// then the lane is answered as it began, saying no address, and the
/// log says so: it is never refused for it and nothing is ended,
/// since a lane slow to say itself may live, and whatever read the
/// answer before the address reads it still. A lane nothing of whose
/// hold lies here, or whose program has ended, is answered at once,
/// since no session of it will be present: refused, saying how it
/// ended, where that reads ([`ended_first::refused`]), and as it
/// began where it doesn't.
pub(super) async fn present<S: Store>(
    shared: &Shared<S>,
    address: &str,
    mut started: Started,
    (asked, named): (Instant, bool),
) -> Result<Started, String> {
    // What its start took is taken off, so the answer leaves on time.
    let left = ANSWERED_WITHIN.saturating_sub(asked.elapsed());
    let stands = || {
        let (dir, id) = (shared.held.clone(), started.held.clone());
        // What can't be looked for is taken to stand: the wait is
        // bounded either way.
        tokio::task::spawn_blocking(move || {
            crate::hold::lies(&dir, &id).unwrap_or(true)
                && !crate::hold::outcome::path(&dir, &id).exists()
        })
    };
    let gone = async {
        while stands().await.unwrap_or(false) {
            tokio::time::sleep(STANDS_LOOKED_EVERY).await;
        }
    };
    // A session present is looked at first, so one present as its
    // hold goes is told the same way each time.
    let shown = {
        let of_it = shown_by(&started);
        tokio::select! {
            biased;
            shown = shared.present_within(&of_it, left) => Ok(shown),
            () = gone => Err(()),
        }
    };
    match shown {
        Ok(Some(shown)) => started.address = shared.its_own(&started, shown),
        Ok(None) => said!(
            "{address} sprouted {} here, and no session of it was present within {} \
             seconds of its ask, so it is answered no address: it may yet be",
            started.held,
            ANSWERED_WITHIN.as_secs()
        ),
        Err(()) => {
            let waited = (ANSWERED_WITHIN, named);
            if let Some(why) = ended_first::refused(shared, address, &started, waited).await {
                return Err(why);
            }
        }
    }
    Ok(started)
}
