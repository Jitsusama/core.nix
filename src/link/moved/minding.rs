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
/// has to say anything at all before it is ended, from when the link
/// has written the ask: long enough for a far node at its work to
/// answer over a path that stands, and short beside the
/// [`crate::link::SILENT_AFTER`] a path that died stood for. A far node
/// whose link is held longer behind its other work answers too late,
/// and its living link is ended and dialled again.
pub const WORD_WITHIN: Duration = Duration::from_secs(10);

impl Moved {
    /// Minds the link `connection` is about to carry, until what is
    /// returned is dropped. Each time this machine's addresses move
    /// to where it has one to send from, the machine the link reaches
    /// is asked for a word, by the ask a link already carries of how
    /// its take went ([`crate::link::starts::Asks::word`]). Where no
    /// answer comes within [`WORD_WITHIN`] of the link having
    /// written that ask, and nothing else has come over the link
    /// since the move, the path is taken as gone: the link's next
    /// read that finds nothing waiting fails as a path that timed
    /// out, and with it a write that can't go on, so the link ends
    /// as any that failed does and its node dials again.
    ///
    /// The ten seconds wait for the ask to be written because it
    /// lies in the link's queue until its loop takes it, and a loop
    /// may be held minutes behind its other work, writing all the
    /// while: until the ask is written, the far machine has been
    /// asked nothing. An ask the link lets go unwritten or
    /// unanswered is put once more, as another link to the machine
    /// may have taken over. So a link that never says its ask was
    /// written is not judged here at all, and ends by its silence
    /// or by a write as it did: one held in a write the far end
    /// takes none of when the move comes, one whose ask waits behind
    /// an ask said before it, and one that runs in a process of its
    /// own ([`crate::link::carried`]).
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
    ///
    /// A move that leaves the kernel an address counts though the
    /// network behind it is gone a while, as one whose every way far
    /// was lost just after a move was counted, or that lost one kind
    /// of address while the other stands: a link asked then and
    /// unanswered ends, though its path might have come back, and is
    /// dialled again.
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
        let mut moves = self.moves();
        Minding(Some(tokio::spawn(async move {
            while moves.changed().await.is_ok() {
                let Some(machine) = named.get() else {
                    continue;
                };
                let before = path.arrivals();
                for _ in 0..2 {
                    let Ok((written, answered)) = asks.word(machine) else {
                        break;
                    };
                    // Until the link has written the ask, the far
                    // machine is asked nothing: no silence of its own.
                    if written.await.is_err() {
                        continue;
                    }
                    match tokio::time::timeout(WORD_WITHIN, answered).await {
                        Ok(Ok(_)) => {}
                        Ok(Err(_)) => continue,
                        Err(_) => path.taken_as_gone(
                            before,
                            format!(
                                "{machine} was asked for a word because this machine's own \
                                 addresses moved, and said nothing in the {WORD_WITHIN:?} \
                                 after, so the path to it is taken as gone"
                            ),
                        ),
                    }
                    break;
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
