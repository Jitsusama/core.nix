//! What a run, a lend or a session's entries said, sent to the other
//! end: each piece the link's loop is told of framed and written,
//! with what an end lets go of as one ends.

use crate::link::frames::turns::jumps_shares;
use crate::link::runs::RunSaid;
use crate::link::tally::Counted;
use crate::link::{End, Frame, send};
use crate::store::Store;
use std::io;
use tokio::io::AsyncWrite;

impl<S: Store> End<S> {
    /// Sends the other end what a run said.
    pub(in crate::link) async fn run_said(
        &mut self,
        said: RunSaid,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let mut wrote = None;
        let frame = match said {
            RunSaid::Ran(ask, ran) => {
                if ran.ends() {
                    self.runs.here.remove(&ask);
                }
                Frame::Ran { ask, ran }
            }
            RunSaid::Taken(ask) => Frame::Taken { ask },
            RunSaid::Feed(ask, feed) => Frame::Feed { ask, feed },
            RunSaid::Unfed(ask, sent) => {
                // One that ended or was let go meanwhile is told nothing.
                if !self.unfed(ask, sent) {
                    return Ok(());
                }
                Frame::Unrun { ask }
            }
            RunSaid::FeedTaken(ask) => {
                self.runs.takes_a_feed(ask);
                Frame::FeedTaken { ask }
            }
            RunSaid::Entered(ask, entered) => {
                if entered.ends() {
                    self.runs.entering.let_go(ask);
                }
                Frame::Entered { ask, entered }
            }
            RunSaid::Unrun(ask) => {
                self.runs.asked.remove(&ask);
                self.runs.feeding.remove(&ask);
                Frame::Unrun { ask }
            }
            RunSaid::Unentries(ask) => {
                self.runs.entered.remove(&ask);
                Frame::Unentries { ask }
            }
            RunSaid::Lent(ask, lent, told) => {
                let (frame, held) = self.runs.lending_said(ask, lent, told);
                wrote = Some(held);
                frame
            }
            RunSaid::Unlend(ask) => {
                self.runs.borrowed.remove(&ask);
                Frame::Unlend { ask }
            }
            RunSaid::Hands(handed) => Frame::Hands(handed),
        };
        // What stops a run or a lend follows the ask that began it,
        // which may still wait behind a start or a carry.
        let sent = if jumps_shares(&frame) {
            send(writing, &frame).await
        } else {
            self.say(frame, writing).await
        };
        // Told only once it went through: one that didn't, or that a stop
        // dropped still queued, lets its sender go untold.
        if sent.is_ok()
            && let Some(wrote) = wrote
        {
            wrote.wrote();
        }
        sent
    }
}
