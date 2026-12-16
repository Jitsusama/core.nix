//! The end a holder keeps twice: as its program ends, its file saying
//! the program's last output unread, and again once the holder has
//! read that output, with the program's last words among it.

use super::{Holding, Shown, logs};
use crate::hold::outcome::{self, Outcome};

/// Keeps how the hold `holding` ended, saying on its log where it can't.
pub(super) fn keeps(holding: &Holding<'_>, ended: &Outcome) {
    if let Err(error) = outcome::write_unread(holding.dir, ended) {
        logs(&format!(
            "mycelium: {} ended, but how wasn't kept: {error}",
            holding.id.as_bytes().escape_ascii(),
        ));
    }
}

/// Keeps how the hold `holding` ended twice: as `ended` says, its
/// file saying the program's last output unread ([`keeps`]), and
/// again once `read` is over, with the last words `shown` holds by
/// then and whether a key was typed. `read` is the holder's wait
/// for that output, so nobody asking after the hold between the two
/// takes the tail as read so far for the program's last.
pub(super) async fn keeps_twice(
    holding: &Holding<'_>,
    mut ended: Outcome,
    shown: &Shown,
    read: impl Future<Output = ()>,
) {
    keeps(holding, &ended);
    read.await;
    let first = ended.clone();
    ended.tail = shown.last_words();
    ended.typed = shown.typed_in();
    // Only over what it kept first, as a hold started again as its id
    // since keeps its own; and whether or not the tail moved, since
    // the file then says it is whole.
    if let Err(error) = outcome::rewrite(holding.dir, &first, &ended) {
        logs(&format!(
            "mycelium: {} ended, but its last words weren't kept: {error}",
            holding.id.as_bytes().escape_ascii(),
        ));
    }
}
