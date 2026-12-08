//! The minding of a link as its machine's own addresses move: the
//! asking of the machine it reaches for a word at each move, and the
//! taking of its path as gone where none comes.

use std::sync::Arc;
use std::time::Duration;

use super::Moved;
use super::path::{Heard, Path, Said};
use crate::link::dial::Connection;
use crate::link::starts::{Asking, Asks, Starting};

/// How long a link asked for a word as its machine's addresses moved
/// has to say anything at all before it is ended, from the link's
/// first write after the ask: long enough for a far node at its work
/// to answer over a path that stands, and short beside the
/// [`crate::link::SILENT_AFTER`] a path that died stood for.
pub const WORD_WITHIN: Duration = Duration::from_secs(10);

impl Moved {
    /// Minds the link `connection` is about to carry, until what is
    /// returned is dropped. Each time this machine's addresses move
    /// to where it has one to send from, the machine the link reaches
    /// is asked for a word, by the ask a link already carries of how
    /// its take went ([`crate::link::starts::Asks::stood`]). Where no
    /// answer comes within [`WORD_WITHIN`] of the link's next write,
    /// and nothing else has come over the link since the move, the
    /// path is taken as gone: the link's next read that finds
    /// nothing waiting, or write that can't go on, fails as a path
    /// that timed out, so the link ends as any that failed does and
    /// its node dials again.
    ///
    /// The ten seconds wait for a write because the ask lies in the
    /// link's queue until its loop frames it, and a loop may be held
    /// a long while behind its other work: until it writes, the far
    /// machine has been asked nothing. Any write starts them, the
    /// ask's own or another's, since a loop that writes is one that
    /// takes what waits for it.
    ///
    /// The ask goes by whichever link reaches the machine, and an
    /// answer over any is one. So a link stands as it did, to be
    /// given up by its silence or by what carries it, where no ask
    /// can be made: a link this node doesn't ask through (`starting`
    /// keeps no asks), a way that pins no name, a machine no link
    /// reaches yet, a far end too old to say how its take went, and
    /// an end nothing held to its name ([`crate::link::Dialled`]), which is
    /// asked nothing. An ask an end refuses is answered. Where two
    /// links reach one machine and the one asked through is dead, the
    /// other is ended with it unless it carries something in the ten
    /// seconds, which costs it a dial.
    #[must_use]
    pub fn minds(&self, connection: &mut Connection, starting: &Starting) -> Minding {
        match &starting.asking {
            Some(Asking::Kept(asks, _)) => self.minds_by(connection, asks.clone()),
            _ => Minding(None),
        }
    }

    /// Minds `connection`'s link as [`Self::minds`] says, its machine
    /// asked for a word through `asks`.
    pub(super) fn minds_by(&self, connection: &mut Connection, asks: Asks) -> Minding {
        let Some(named) = connection.named.clone() else {
            return Minding(None);
        };
        let path = Arc::new(Path::default());
        let reading = std::mem::replace(&mut connection.reading, Box::new(tokio::io::empty()));
        connection.reading = Box::new(Heard {
            reading,
            path: Arc::clone(&path),
        });
        let writing = std::mem::replace(&mut connection.writing, Box::new(tokio::io::sink()));
        connection.writing = Box::new(Said {
            writing,
            path: Arc::clone(&path),
        });
        let (mut moves, mut writes) = (self.moves(), path.writes());
        Minding(Some(tokio::spawn(async move {
            while moves.changed().await.is_ok() {
                let Some(machine) = named.get() else {
                    continue;
                };
                let before = path.arrivals();
                writes.mark_unchanged();
                let asking = asks.stood(machine);
                tokio::pin!(asking);
                // Until the link writes, its loop is at other work and
                // the ask lies unframed: no silence of the far machine's.
                tokio::select! {
                    biased;
                    _ = &mut asking => continue,
                    _ = writes.changed() => {}
                }
                if tokio::time::timeout(WORD_WITHIN, &mut asking)
                    .await
                    .is_err()
                {
                    path.taken_as_gone(
                        before,
                        format!(
                            "{machine} said nothing in the {WORD_WITHIN:?} after this \
                             machine's own addresses moved, though asked for a word, so the \
                             path to it is taken as gone"
                        ),
                    );
                }
            }
        })))
    }
}

/// The minding of a link ([`Moved::minds`]), which ends as this is
/// dropped; nothing where the link is one no ask crosses.
#[derive(Debug)]
pub struct Minding(Option<tokio::task::JoinHandle<()>>);

impl Drop for Minding {
    fn drop(&mut self) {
        if let Some(minding) = &self.0 {
            minding.abort();
        }
    }
}
