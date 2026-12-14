//! A session's entries asked as a session ([`EntriesAs`]): what a
//! node answers the end of a link that asks them for a session on
//! the machine at the link's other end.

use tokio::net::unix::OwnedWriteHalf;
use tokio::sync::mpsc;

use super::{Asking, Begun, Shared, say_on, unasked};
use crate::store::Store;
use crate::wire::{Entered, EntriesAs};

impl<S: Store> Shared<S> {
    /// The entries `asked` asks for as the session it names, as
    /// their reader says them. This node judges no ask made as a
    /// session, so it reads none.
    ///
    /// # Errors
    ///
    /// Where the entries asked are in no ask's shape ([`unasked`]),
    /// in that shape's words; and of every other ask, that this
    /// machine's node judges none made as a session, naming the
    /// session that asked and the session asked for, each held to
    /// an id's shape before it is said, and whose quest to ask.
    fn entries_as(&self, asked: &EntriesAs) -> Result<mpsc::Receiver<Entered>, String> {
        unasked(&asked.asked, &self.realm)?;
        Err(format!(
            "entries asked as session {} aren't judged by {}'s node, so none were read; ask \
             session {}'s quest for them",
            asked.asker, self.machine, asked.asked.session
        ))
    }
}

/// Answers `asked` on the connection it came by, as an ask for
/// entries made for the person is answered ([`say_on`]): its
/// refusal, or which machine's reader reads them and then what that
/// reader says.
pub(super) async fn hand_on<S: Store>(
    shared: &Shared<S>,
    asked: &EntriesAs,
    lines: Asking,
    writing: OwnedWriteHalf,
) {
    let begun = shared.entries_as(asked).map(|said| Begun {
        machine: shared.machine.clone(),
        said,
        turn: None,
        stands: None,
    });
    say_on(begun, lines, writing).await;
}
