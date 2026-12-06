//! A stand-in, for tests, for the far end of a link: what another
//! module's test asks through [`Asks`] is answered here as the test
//! says, with no link dialled and no other machine.

use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{mpsc, oneshot};

use crate::lend::{Lend, Lent};
use crate::link::starts::{Ask, Asked, Asks, There};
use crate::wire::{Reply, Response};

impl Asks {
    /// Stands in for a link reaching `machine` that is handed each
    /// quest asked of it: what this answers yields the quest's id and
    /// where its answer goes, answered or not as the test says. The
    /// link stands until what this answers is dropped and one more
    /// ask comes.
    pub(crate) fn quests_asked_of(
        &self,
        machine: &str,
    ) -> mpsc::UnboundedReceiver<(String, oneshot::Sender<Reply>)> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let (hand, handed) = mpsc::unbounded_channel();
        tokio::spawn(async move {
            while let Some(Ask { asked, answer }) = asked.recv().await {
                let Asked::Hypha { quest, .. } = asked else {
                    let _ = answer.send(Err("only a quest is asked here".to_owned()));
                    continue;
                };
                if hand.send((quest, answer)).is_err() {
                    break;
                }
            }
            drop(reaching);
        });
        handed
    }

    /// Stands in for a link reaching `machine`, whose far end answers
    /// each lend asked of it with the next of `answers`, the pieces of
    /// one lend's answer each, as a link's end does: that it is under
    /// way first, then the pieces. The link goes once the last is said,
    /// between two asks, as the link to a lender stopping its node
    /// does; with one lend asked of it at a time, it never goes with a
    /// lend asked and unanswered. What this answers holds each lend it
    /// was asked, in order.
    pub(crate) fn lending_as(
        &self,
        machine: &str,
        answers: Vec<Vec<Lent>>,
    ) -> Arc<Mutex<Vec<Lend>>> {
        let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let (mut asked, reaching) = self.reach(machine, there);
        let lends = Arc::new(Mutex::new(Vec::new()));
        let (kept, machine) = (lends.clone(), machine.to_owned());
        tokio::spawn(async move {
            for pieces in answers {
                let pieces_to = loop {
                    let Some(Ask { asked, answer }) = asked.recv().await else {
                        return;
                    };
                    let Asked::Lend(lend, pieces_to) = asked else {
                        let _ = answer.send(Err("only a lend is answered here".to_owned()));
                        continue;
                    };
                    // Kept before it is answered, so the asker never
                    // reads an answer to a lend not kept yet.
                    kept.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(lend);
                    let running = Response::Running {
                        machine: machine.clone(),
                    };
                    let _ = answer.send(Ok(running));
                    break pieces_to;
                };
                for piece in pieces {
                    let _ = pieces_to.send(piece).await;
                }
            }
            drop(reaching);
        });
        lends
    }
}
