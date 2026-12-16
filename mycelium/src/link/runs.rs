//! Runs across a link. A run the other end asks of this machine is
//! handed to this machine's own node, pinned to this machine, and what it
//! says is sent back a piece at a time, no faster than the asker takes
//! it; a refusal names this machine, since the asker would otherwise read
//! it as its own node's.
//!
//! A run that is fed ([`crate::run::fed`]) takes its asker's input
//! over the link a piece at a time: the end that runs it says when
//! it takes one, first once its node has answered the run as
//! running and again as each piece is written to that node, and the
//! asking end says no piece but against that word. So a run its node
//! refuses was sent none of its input, and one piece at most waits
//! at this end. A run's input is written to its node while what the
//! run says is read from it, neither waiting on the other.

use std::path::PathBuf;
use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::unix::OwnedWriteHalf;
use tokio::sync::{Semaphore, mpsc, oneshot};

use crate::lend::{Hands, Lent};
use crate::placement::Need;
use crate::run::fed::{self, Feed};
use crate::wire::{Ran, Reply, Request, Response, Run};

/// How many pieces of a run's output the end running it sends before the
/// asking end says it has taken one, so a run writing faster than its
/// asker reads waits rather than filling the link.
pub(super) const RUN_WINDOW: usize = 8;

/// What a link's runs tell its loop, to be sent to the other end.
pub(super) enum RunSaid {
    /// What a run asked of this machine says.
    Ran(u64, Ran),
    /// A piece of a run or a lend asked of the other machine has been
    /// taken.
    Taken(u64),
    /// A run asked of the other machine has been let go.
    Unrun(u64),
    /// A piece of the input of a fed run asked of the other machine,
    /// or that it ended.
    Feed(u64, Feed),
    /// The other end said no word in time that it takes a piece of
    /// the input of a fed run asked of it, and whether a piece of
    /// that input went before.
    Unfed(u64, bool),
    /// A fed run asked of this machine takes one more piece of its
    /// input.
    FeedTaken(u64),
    /// What the entries asked of this machine say.
    Entered(u64, crate::wire::Entered),
    /// An ask for entries made of the other machine has been let go.
    Unentries(u64),
    /// What this machine's lender answers a lend the other end asked,
    /// and for the piece that ends it, what is told once the loop has
    /// written it to the other end.
    Lent(u64, Lent, Option<oneshot::Sender<()>>),
    /// A lend asked of the other machine has been let go.
    Unlend(u64),
    /// What this machine hands the other to lend itself from.
    Hands(Hands),
}

/// A run the other end asked of this machine, while it runs.
pub(super) struct RunningHere {
    /// How many more pieces of its output may be sent before the other
    /// end takes one.
    pub(super) window: Arc<Semaphore>,
    /// Dropped to stop it.
    pub(super) _stop: oneshot::Sender<()>,
    /// Where its input goes, where it is fed.
    pub(super) fed: Option<Fed>,
}

/// The input of a fed run the other end asked of this machine, as
/// this end holds it: one piece at most, and whose turn it is.
pub(super) struct Fed {
    /// Where a piece heard goes, to be written to this machine's
    /// node. There is room for one.
    feeds: mpsc::Sender<Feed>,
    /// Whether this end said it takes a piece and none has come
    /// since: the only time one may.
    takes: bool,
}

impl Fed {
    /// Somewhere for one piece, the turn not yet this end's to
    /// give, and where [`run`] takes each piece from.
    pub(super) fn new() -> (Self, mpsc::Receiver<Feed>) {
        let (feeds, fed) = mpsc::channel(1);
        let takes = false;
        (Self { feeds, takes }, fed)
    }

    /// This end said it takes one more piece.
    pub(super) const fn took(&mut self) {
        self.takes = true;
    }

    /// Takes `feed`, heard from the other end, without waiting.
    ///
    /// # Errors
    ///
    /// When it came out of turn, before this end said it takes one:
    /// in the words that stop its run.
    pub(super) fn hear(&mut self, feed: Feed) -> Result<(), String> {
        if !std::mem::take(&mut self.takes) {
            return Err(fed::out_of_turn());
        }
        // In turn there is room; a run that ended takes no more.
        let _ = self.feeds.try_send(feed);
        Ok(())
    }
}

/// Hands a run the other end asks of `here` to this machine's node at
/// `node`, pinned to this machine, and sends what it says to `back` as
/// `ask`'s, a piece of output only once `window` lets it, until it ends or
/// `stop` is dropped, which hangs up on the node and so stops it. A
/// refusal names `here`, since the asker reads it as its own node's
/// otherwise, and the person's run sent to a room as an agent's would
/// read as refused by the machine that sent it. A run that is fed
/// has each piece of its input from `fed` written to the node
/// meanwhile ([`feed`]); a node from before the word, which refuses
/// it as naming no command, is said to be one.
pub(super) async fn run(
    (node, here): (PathBuf, String),
    mut run: Run,
    (ask, back): (u64, mpsc::UnboundedSender<RunSaid>),
    (window, fed): (Arc<Semaphore>, Option<mpsc::Receiver<Feed>>),
    mut stop: oneshot::Receiver<()>,
) {
    run.work.needs.push(Need::Machine(here.clone()));
    let running = async {
        let (reading, mut writing) = tokio::net::UnixStream::connect(&node)
            .await
            .map_err(|error| format!("{here}'s node didn't answer: {error}"))?
            .into_split();
        let mut line =
            serde_json::to_string(&Request::Run(run)).map_err(|error| error.to_string())?;
        line.push('\n');
        writing
            .write_all(line.as_bytes())
            .await
            .map_err(|error| format!("{here}'s node didn't answer: {error}"))?;
        let mut lines = BufReader::new(reading).lines();
        match serde_json::from_str::<Reply>(&said(&mut lines).await?) {
            Ok(Ok(Response::Running { .. })) => {}
            Ok(Err(why)) if fed.is_some() && why == fed::NAMES_NO_COMMAND => {
                return Err(fed::from_before(&format!("{here}'s")));
            }
            Ok(Err(why)) => return Err(format!("{here} refused the run: {why}")),
            other => return Err(format!("{here}'s node answered {other:?}")),
        }
        let says = async {
            loop {
                let ran = serde_json::from_str::<Ran>(&said(&mut lines).await?)
                    .map_err(|error| format!("its node said what isn't a run's: {error}"))?;
                if !ran.ends() {
                    // The window is never closed while the run holds it.
                    if let Ok(piece) = window.acquire().await {
                        piece.forget();
                    }
                }
                let ends = ran.ends();
                if back.send(RunSaid::Ran(ask, ran)).is_err() || ends {
                    return Ok(());
                }
            }
        };
        let mut says = std::pin::pin!(says);
        // Held to the run's end: letting it go hangs up on the node.
        let _writing = tokio::select! {
            ended = &mut says => return ended,
            writing = feed(fed, writing, (ask, &back)) => writing,
        };
        says.await
    };
    tokio::select! {
        ran = running => if let Err(why) = ran {
            // A link that dropped meanwhile has nobody to tell.
            let _ = back.send(RunSaid::Ran(ask, Ran::Failed(why)));
        },
        // Hanging up on the node stops the run.
        _ = &mut stop => {}
    }
}

/// Writes the input of a fed run numbered `ask` to its node over
/// `writing`, a line a piece as each comes from `fed`, telling `back`
/// each time this end takes one more: first now, its node having
/// answered the run as running, and again once each is written. It
/// ends, handing `writing` back, once the input's end is written,
/// the node takes no more or the link lets `fed` go; at once for a
/// run that isn't fed.
async fn feed(
    fed: Option<mpsc::Receiver<Feed>>,
    mut writing: OwnedWriteHalf,
    (ask, back): (u64, &mpsc::UnboundedSender<RunSaid>),
) -> OwnedWriteHalf {
    let Some(mut fed) = fed else { return writing };
    loop {
        // A link that dropped meanwhile has nobody to tell.
        let _ = back.send(RunSaid::FeedTaken(ask));
        let Some(piece) = fed.recv().await else { break };
        let Ok(mut line) = serde_json::to_vec(&piece) else {
            break;
        };
        line.push(b'\n');
        if writing.write_all(&line).await.is_err() || piece == Feed::End {
            break;
        }
    }
    writing
}

/// The next line a node says, or that it stopped answering.
async fn said(
    lines: &mut tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
) -> Result<String, String> {
    lines
        .next_line()
        .await
        .ok()
        .flatten()
        .ok_or_else(|| "its node stopped answering".to_owned())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::placement::{Need, Work};

    // Followup 535: the asker reads a run's refusal as its own node's, so
    // the room's must say it was the room's. The end that hands a run
    // on pins it to its machine, so it goes to the node as it came.
    #[tokio::test]
    async fn a_run_its_node_refuses_names_the_machine_that_refused() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("node.sock");
        let listening = tokio::net::UnixListener::bind(&node).expect("the node listens");
        let refusing = tokio::spawn(async move {
            let (mut stream, _) = listening.accept().await.expect("the run is handed over");
            let (reading, mut writing) = stream.split();
            let asked = BufReader::new(reading).lines().next_line().await;
            let refused: Reply = Err("nothing here runs an agent's command".to_owned());
            let mut line = serde_json::to_string(&refused).expect("a reply is JSON");
            line.push('\n');
            writing
                .write_all(line.as_bytes())
                .await
                .expect("the node answers");
            asked
        });
        let work = Work {
            needs: vec![Need::Machine("osprey".to_owned())],
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        };
        let asked_of_osprey = Run {
            from: Some("kestrel".to_owned()),
            ..crate::run::asked(work, None, vec!["true".to_owned()])
        };
        let (back, mut said) = mpsc::unbounded_channel();
        let (_stop, stop) = oneshot::channel();
        let window = Arc::new(Semaphore::new(RUN_WINDOW));
        let running = run(
            (node, "osprey".to_owned()),
            asked_of_osprey,
            (7, back),
            (window, None),
            stop,
        );
        tokio::time::timeout(Duration::from_secs(30), running)
            .await
            .expect("a refused run ends");
        let asked = refusing.await.expect("the node answers");
        assert!(
            asked.is_ok_and(|line| line.is_some_and(|line| line.contains("\"osprey\""))),
            "the run goes to the node pinned to the machine it was asked of"
        );
        let Ok(RunSaid::Ran(7, Ran::Failed(why))) = said.try_recv() else {
            panic!("the refusal is said as the run's end");
        };
        assert_eq!(
            why, "osprey refused the run: nothing here runs an agent's command",
            "the asker is told which machine refused, not left to take it as its own"
        );
    }
}
