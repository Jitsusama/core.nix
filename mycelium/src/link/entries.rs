//! A session's entries across a link. Those the other end asks of
//! this machine are handed to this machine's own node, for the
//! machine at the link's other end, and what that node's reader says
//! is sent back a piece at a time, no faster than the asker takes it
//! ([`RUN_WINDOW`]); a refusal names this machine, since the asker
//! would otherwise read it as its own node's.
//!
//! What a session wrote is the person's, and this machine's node is
//! the one that judges who is answered it
//! ([`crate::wire::EntriesFor`]): this end tells it which machine the
//! link reaches, that the link's key proved it, and whether this
//! machine's record names it as its maker
//! ([`End::vouches_for_its_maker`]). It hands on nothing for an end
//! weighed as a worker, a room beside this one among them, nor over
//! a link no key proved, and says so in its log, once for each
//! reason as it changes.
//!
//! No more than [`AT_ONCE`] are answered over one link at a time;
//! the next is refused, never held to wait. The end keeps no clock
//! of its own over an answer: its node ends its reader at a bound of
//! its own, and an ask is let go as the other end says so
//! ([`super::Frame::Unentries`]) or the link ends. One whose asker
//! takes nothing and lets go of nothing keeps its place for as long
//! as the link stands, which costs that asker its own asks alone.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{Semaphore, mpsc, oneshot};

use super::runs::{RUN_WINDOW, RunSaid, RunningHere};
use super::{End, Frame, Refused};
use crate::store::Store;
use crate::wire::{Entered, Entries, EntriesFor, Reply, Request, Response};

/// How many asks for entries one link has answered at once.
pub(super) const AT_ONCE: usize = 2;

/// The most letters of a reader's bytes one frame carries: those of
/// [`crate::run::PIECE`] bytes in base64, the most a node says in
/// one piece.
pub(super) const PIECE_MOST: usize = crate::run::PIECE.div_ceil(3) * 4;

/// The entries the other end asked of this machine, while they are
/// read.
#[derive(Default)]
pub(super) struct Entering {
    /// Each ask being answered, by its number.
    here: HashMap<u64, RunningHere>,
    /// Why the last ask refused before its node was asked was, as
    /// the log last said it.
    refused: Option<String>,
}

impl Entering {
    /// Whether no entries the other end asked for are being sent.
    pub(super) fn idle(&self) -> bool {
        self.here.is_empty()
    }

    /// Lets the entries asked as `ask` send one more piece, where
    /// they are being read, widening their window by one the other
    /// end took, never past [`RUN_WINDOW`]: an end that says it took
    /// what it was never sent has no more sent ahead of it.
    pub(super) fn taken(&self, ask: u64) {
        if let Some(reading) = self.here.get(&ask)
            && reading.window.available_permits() < RUN_WINDOW
        {
            reading.window.add_permits(1);
        }
    }

    /// Lets go of the entries asked as `ask`, which hangs up on the
    /// node that reads them and so ends its reader.
    pub(super) fn let_go(&mut self, ask: u64) {
        self.here.remove(&ask);
    }
}

impl<S: Store> End<S> {
    /// Refuses the entries an end weighed as a worker asks as `ask`,
    /// as all else such an end asks is refused, in a line that ends
    /// them, and says so in this end's log.
    pub(super) fn entries_refused(&mut self, ask: u64) -> Refused {
        let why = self.does_nothing("says no session's entries for");
        self.says_entries_refused(&why);
        Refused::Answered(Box::new(Frame::Entered {
            ask,
            entered: Entered::Failed(why),
        }))
    }

    /// Has this end's log say that the other end's ask for entries
    /// was refused for `why`, where it didn't say so of the ask
    /// refused before it.
    fn says_entries_refused(&mut self, why: &str) {
        if self.runs.entering.refused.as_deref() == Some(why) {
            return;
        }
        let (here, other) = (&self.here, &self.other);
        said!("{other} asked {here} for a session's entries, refused: {why}");
        self.runs.entering.refused = Some(why.to_owned());
    }

    /// Hands the entries the other end asks as `ask` to this
    /// machine's node, for that end's machine, and sends back what
    /// its reader says until it ends, the other end lets go of it or
    /// the link drops. It is handed on only over a link its key
    /// proved, and said `made` where this machine's record names
    /// that machine as its maker; the node judges whom it answers.
    /// While [`AT_ONCE`] are being answered the next is refused.
    pub(super) fn entries_here(&mut self, ask: u64, asked: Entries) {
        let here = self.here.clone();
        let unhanded = if !self.proven {
            Some(format!(
                "{here} says a session's entries only when asked over a link its key proved, \
                 which this one isn't"
            ))
        } else if self.node.is_none() {
            Some(format!("{here} says no session's entries over this link"))
        } else {
            None
        };
        if let Some(why) = &unhanded {
            self.says_entries_refused(why);
        }
        let busy = || {
            format!(
                "{here} answers {AT_ONCE} asks for a session's entries over one link at once, \
                 the most: ask again once one has ended"
            )
        };
        let full = self.runs.entering.here.len() >= AT_ONCE;
        let node = match (unhanded, self.node.clone()) {
            (None, Some(node)) if !full => node,
            (why, _) => {
                let why = why.unwrap_or_else(busy);
                // The link outlives this call, so its loop is there to send it.
                let failed = RunSaid::Entered(ask, Entered::Failed(why));
                let _ = self.runs.saying.send(failed);
                return;
            }
        };
        let asked = EntriesFor {
            from: self.other.clone(),
            asked,
            proven: true,
            made: self.vouches_for_its_maker(),
        };
        let window = Arc::new(Semaphore::new(RUN_WINDOW));
        let (stop, stopped) = oneshot::channel();
        self.runs.entering.here.insert(
            ask,
            RunningHere {
                window: window.clone(),
                _stop: stop,
                fed: None,
            },
        );
        let back = (ask, self.runs.saying.clone());
        tokio::spawn(read((node, here), asked, back, window, stopped));
    }
}

/// Asks this machine's node at `node` for the entries `asked`, and
/// sends what it says to `back` as `ask`'s, a piece of what its
/// reader wrote only once `window` lets it, until they end or `stop`
/// is dropped, which hangs up on the node and so ends its reader. A
/// refusal names `here`, as does a node that answers amiss: one
/// that can't be asked, answers what is no answer to this, says a
/// line that is no entry's or a piece past [`PIECE_MOST`] letters,
/// or stops answering before the entries ended.
async fn read(
    (node, here): (PathBuf, String),
    asked: EntriesFor,
    (ask, back): (u64, mpsc::UnboundedSender<RunSaid>),
    window: Arc<Semaphore>,
    mut stop: oneshot::Receiver<()>,
) {
    let reading = async {
        let unanswered = |error| format!("{here}'s node didn't answer: {error}");
        let (reading, mut writing) = tokio::net::UnixStream::connect(&node)
            .await
            .map_err(unanswered)?
            .into_split();
        let mut line = serde_json::to_string(&Request::EntriesFor(asked))
            .map_err(|error| error.to_string())?;
        line.push('\n');
        writing
            .write_all(line.as_bytes())
            .await
            .map_err(unanswered)?;
        let mut lines = BufReader::new(reading).lines();
        let stopped = || format!("{here}'s node stopped answering before the entries ended");
        let first = lines.next_line().await.ok().flatten().ok_or_else(stopped)?;
        match serde_json::from_str::<Reply>(&first) {
            Ok(Ok(Response::Entering { .. })) => {}
            Ok(Err(why)) => return Err(format!("{here} refused the entries: {why}")),
            _ => {
                return Err(format!(
                    "{here}'s node answered an ask for entries with what is no answer to one"
                ));
            }
        }
        loop {
            let line = lines.next_line().await.ok().flatten().ok_or_else(stopped)?;
            let entered = serde_json::from_str::<Entered>(&line)
                .map_err(|error| format!("{here}'s node said what is no entry's: {error}"))?;
            if let Entered::Out(piece) = &entered {
                if piece.len() > PIECE_MOST {
                    return Err(format!(
                        "{here}'s node said a piece of {} letters, past the {PIECE_MOST} one \
                         frame of entries carries",
                        piece.len()
                    ));
                }
                // The window is never closed while the reading holds it.
                if let Ok(piece) = window.acquire().await {
                    piece.forget();
                }
            }
            let ends = entered.ends();
            if back.send(RunSaid::Entered(ask, entered)).is_err() || ends {
                return Ok(());
            }
        }
    };
    tokio::select! {
        read = reading => if let Err(why) = read {
            // A link that dropped meanwhile has nobody to tell.
            let _ = back.send(RunSaid::Entered(ask, Entered::Failed(why)));
        },
        // Hanging up on the node ends its reader.
        _ = &mut stop => {}
    }
}
