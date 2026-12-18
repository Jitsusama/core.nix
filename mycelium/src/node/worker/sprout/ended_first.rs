//! A lane whose hold ended before a session of it was present, as its
//! asker is answered it: refused, in the words a person's sprout is
//! ([`Shared::ended_early`]), where how it ended reads.
//!
//! A start is answered the moment its holder holds, so a lane whose
//! program left a moment later was answered as begun: below its
//! asker's hold with no address, and beside it only once the whole
//! wait for its session was spent, saying that one may yet be. The
//! node knows the end by then, of a hold here by what its holder kept
//! and of one on another machine by what its book of starts keeps,
//! so the answer the asker is waiting on says it.

use std::time::Duration;

use super::super::super::{Shared, shown_by, sprouted};
use crate::store::Store;
use crate::wire::Started;

/// How often the book of starts is looked at for the end of a lane's
/// hold on another machine, while its asker waits for a session of it
/// ([`present_before`]).
const LOOKED_EACH: Duration = Duration::from_millis(250);

/// The address a session of `started`, a lane begun on another
/// machine, is present as within `patience`; none where none is by
/// then, or where this node's book of starts comes to keep the end
/// of its hold first, as the end of the link with that machine tells
/// it ([`Shared::ended_there`]). A session present is looked at
/// first, so one present as its hold goes is told the same way each
/// time.
pub(super) async fn present_before<S: Store>(
    shared: &Shared<S>,
    started: &Started,
    patience: Duration,
) -> Option<String> {
    let ended = async {
        while shared.ended_there(started).is_none() {
            tokio::time::sleep(LOOKED_EACH).await;
        }
    };
    let of_it = shown_by(started);
    tokio::select! {
        biased;
        shown = shared.present_within(&of_it, patience) => shown,
        () = ended => None,
    }
}

/// What the cell at `address` is answered of `started`, the lane it
/// sprouted, waited on for `patience`, where its hold ended before a
/// session of it was present and how reads: why, then what its asker
/// can do, under a name where the sprout was `named`, and the one
/// last line its program drew where it ended here and its asker may
/// be told one. The log says why, and never the line. None where no
/// such end reads, so the lane is answered as it was.
pub(super) async fn refused<S: Store>(
    shared: &Shared<S>,
    address: &str,
    started: &Started,
    (patience, named): (Duration, bool),
) -> Option<String> {
    let early = shared.ended_early(started, patience).await?;
    said!(
        "{address} sprouted a lane, and {}",
        early.why.escape_debug()
    );
    Some(sprouted::told(early, named))
}
