//! The minding of a link as its machine's own addresses move: the
//! asking of the machine it reaches for a word at each move, and the
//! taking of its path as gone where none comes.

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::oneshot::error::TryRecvError;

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

/// How many reasons a link left unjudged says before it is judged
/// again: more than this end has, so only a far end that refuses
/// in other words each time is held to it.
const REASONS_MOST: usize = 8;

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
    /// unanswered is put once more and no third time, since a link
    /// that ends lets go of what it held and another may stand by
    /// then. One its end refuses is answered, and one still held
    /// [`WORD_WITHIN`] after its signal was let go is kept where
    /// nothing says when it is written, so neither is put again;
    /// the wait tells such an ask from one a link lets go as it
    /// ends, its signal first. What this end's own link refuses is
    /// refused as the signal is let go; an answer that comes in the
    /// wait after is the far machine's, a refusal among them, and a
    /// word as any is. A link whose ask is never said to be
    /// written is not judged here at all, and ends by its silence or
    /// by a write as it did: one held in a write the far end takes
    /// none of when the move comes, and one whose ask waits behind
    /// an ask said before it.
    ///
    /// The ask goes over the link this node keeps to the machine in
    /// its own process, the last still standing where it keeps two,
    /// though a link the machine dialled has taken the node's other
    /// asks of it ([`crate::link::starts::Asks::word`]). So a link
    /// stands as it did, to be given up by its silence or by what
    /// carries it, where no ask can be made: a link this node
    /// doesn't ask through (`starting` keeps no asks), a way that
    /// pins no name, a machine no link reaches yet, a far end too
    /// old to say how its take went, and an end nothing held to its
    /// name ([`crate::link::Dialled`]), which is asked nothing.
    /// Where the node keeps two links to one machine and the one
    /// asked through is dead, the other is ended with it unless it
    /// carries something in the ten seconds, which costs it a dial.
    /// A link asked and not judged says why in the log, once for
    /// each reason until it is judged again and for no more than
    /// [`REASONS_MOST`] of them, but one held in a write, which
    /// waits on that write.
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
            // Why the link was said to be left unjudged since it
            // was last judged: each reason once, not at every move.
            let mut unjudged: Vec<String> = Vec::new();
            while moves.changed().await.is_ok() {
                let Some(machine) = named.get() else {
                    continue;
                };
                let before = path.arrivals();
                match answers(&asks, machine).await {
                    Ok(true) => unjudged.clear(),
                    Ok(false) => {
                        path.taken_as_gone(
                            before,
                            format!(
                                "{machine} was asked for a word because this machine's own \
                                 addresses moved, and said nothing in the {WORD_WITHIN:?} after, \
                                 so the path to it is taken as gone"
                            ),
                        );
                        // Gone, or kept by what it carried: judged.
                        unjudged.clear();
                    }
                    Err(why) if unjudged.contains(&why) || unjudged.len() >= REASONS_MOST => {}
                    Err(why) => {
                        said!(
                            "the link to {machine} is not judged at this move of this \
                             machine's own addresses, and ends only as any link does: {why}"
                        );
                        unjudged.push(why);
                    }
                }
            }
        })))
    }
}

/// Asks `machine` for a word through `asks`, and says whether one
/// came within [`WORD_WITHIN`] of the ask being written; or why
/// nothing can be told of its link by this ask. An ask its link lets
/// go, written or not, is put once more; one whose signal alone was
/// let go is given that long to be answered or let go too, unless
/// its own link refused it by then, and any answer in that time is a
/// word.
async fn answers(asks: &Asks, machine: &str) -> Result<bool, String> {
    for _ in 0..2 {
        let (written, mut answered) = asks.word(machine).map_err(|unsent| unsent.why)?;
        // Until the link has written the ask, the far machine is
        // asked nothing: no silence of its own.
        let told = written.await.is_ok();
        if !told {
            // What this end's own link refuses is there as the
            // signal is let go; what comes after is the far end's.
            match answered.try_recv() {
                Ok(Err(refused)) => return Err(refused),
                Ok(Ok(_)) => return Ok(true),
                Err(TryRecvError::Closed) => continue,
                Err(TryRecvError::Empty) => {}
            }
        }
        match tokio::time::timeout(WORD_WITHIN, answered).await {
            Ok(Ok(_)) => return Ok(true),
            Ok(Err(_)) => {}
            Err(_) if told => return Ok(false),
            Err(_) => {
                return Err("its ask waits where nothing says when it is written".to_owned());
            }
        }
    }
    Err("its link let the ask go twice".to_owned())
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
