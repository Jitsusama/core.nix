//! A run asked at this node's socket, or at a room's worker socket by
//! a seat held there: where it runs is written to its asker, and then
//! what it says as it goes.
//!
//! A run fed its asker's input ([`crate::run::fed`]) names its command
//! beside how many bytes follow; the lines after its ask carry them, a
//! piece each, and then say they ended. The node reads them as they
//! come, whether or not the command reads yet, so an asker that hangs
//! up is always heard, and keeps what the command has yet to take: a
//! run's whole input at most. What the run says is written to its
//! asker all the while, so neither waits on the other. The node counts
//! what it reads against what the ask said and stops the run, saying
//! why, where a line is none a fed run's asker says, is past its most,
//! or the count is wrong; an asker that hangs up before the end was
//! said stops it too, as one that hangs up, or says anything more,
//! after it does any run.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, BufReader};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{mpsc, oneshot};

use super::{Shared, write};
use crate::acts::TELLS;
use crate::run::fed::{self, Counted, Feed, LINE_MOST, Pieces};
use crate::store::Store;
use crate::wire::{Ran, Reply, Response, Run};

/// Runs what a client asks, writing where it runs and then what it says as
/// it goes, each line written before the next is taken, so a client that
/// reads slowly slows the run. A client that hangs up, or says anything
/// more, stops it.
pub(super) async fn hand_on_run<S: Store>(
    shared: &Shared<S>,
    asked: Run,
    mut lines: tokio::io::Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    if asked.fed.is_some() {
        return hand_on_fed(shared, asked, lines.into_inner(), writing).await;
    }
    // A machine it names whose link this node let rest is dialled
    // before the run is placed.
    shared.dialled_for(&asked.work, "a run names it").await;
    let (machine, mut said) = match shared.run(asked).await {
        Ok(running) => running,
        Err(why) => {
            // A client that hung up hears nothing.
            let _ = write(&mut writing, &Reply::Err(why)).await;
            return;
        }
    };
    if write(&mut writing, &Reply::Ok(Response::Running { machine }))
        .await
        .is_err()
    {
        return;
    }
    loop {
        tokio::select! {
            ran = said.recv() => {
                let ran = ran.unwrap_or_else(|| Ran::Failed("the run ended without saying how".to_owned()));
                let ends = ran.ends();
                if write(&mut writing, &ran).await.is_err() || ends {
                    return;
                }
            }
            // Dropping what it says stops the run.
            _ = lines.next_line() => return,
        }
    }
}

/// A fed run's input as the node hands it to where the run is run.
pub(super) struct Input {
    /// How many bytes its ask said follow.
    said: u64,
    /// Its pieces as they come, and then that they ended.
    pieces: Pieces,
    /// How many bytes went on so far, for the record of runs.
    taken: Arc<AtomicU64>,
}

/// What refuses input asked beside an act.
const AN_ACT_TAKES_NONE: &str = "an act takes no input: name a command after `--`";

/// The count `asked`, a run that is fed, is held to, its command made
/// the one its input is for.
///
/// # Errors
///
/// When it says an act, names a command of its own beside the one it
/// is fed, came from another machine, or says more input follows than
/// a run is fed: before anything starts.
fn named(asked: &mut Run) -> Result<Counted, String> {
    if asked.act.is_some() {
        return Err(AN_ACT_TAKES_NONE.to_owned());
    }
    let Some(fed) = asked.fed.take() else {
        return Err(format!(
            "a run fed nothing was taken for one that is, so nothing was started: {TELLS}"
        ));
    };
    if !asked.command.is_empty() {
        return Err(format!(
            "a run that is fed names one command, beside its input, and this names another \
             of its own too, so nothing was started: {TELLS}"
        ));
    }
    if let Some(from) = &asked.from {
        return Err(format!(
            "a run asked from {from} came saying input follows, and no link carries a \
             run's input yet, so nothing was started: {TELLS}"
        ));
    }
    let counted = Counted::of(&fed)?;
    asked.command = fed.command;
    Ok(counted)
}

/// What `fed`, a run's input where it is fed, is to the run placed on
/// `machine` by the node of `here`: its pieces for where it runs, and
/// the count of what went on for the line that ends its record. The
/// line that starts its record, `started`, gains how many bytes its
/// ask said.
///
/// # Errors
///
/// When it is fed and placed on another machine than this one,
/// before anything starts.
pub(super) fn noted(
    fed: Option<Input>,
    (machine, here): (&str, &str),
    started: &mut serde_json::Value,
) -> Result<(Option<Pieces>, Option<Arc<AtomicU64>>), String> {
    let Some(fed) = fed else {
        return Ok((None, None));
    };
    if machine != here {
        return Err(here_alone(machine));
    }
    started["input"] = serde_json::json!(fed.said);
    Ok((Some(fed.pieces), Some(fed.taken)))
}

/// What refuses a fed run placed on `machine`, another than the one
/// it was asked of.
fn here_alone(machine: &str) -> String {
    format!(
        "{machine} would run it, and a run is fed only on the machine it is asked of until \
         a link carries its input, so nothing was started and none of its input was sent: \
         no call of mycelium's feeds a run on another machine yet: {TELLS}"
    )
}

/// Runs what a client asks with input, as [`hand_on_run`] runs any
/// other, feeding it what the client says after its ask.
async fn hand_on_fed<S: Store>(
    shared: &Shared<S>,
    mut asked: Run,
    mut reading: BufReader<OwnedReadHalf>,
    mut writing: OwnedWriteHalf,
) {
    let mut counted = match named(&mut asked) {
        Ok(counted) => Some(counted),
        Err(why) => {
            // A client that hung up hears nothing.
            let _ = write(&mut writing, &Reply::Err(why)).await;
            return;
        }
    };
    shared.dialled_for(&asked.work, "a run names it").await;
    let (feeder, pieces) = fed::pieces();
    let taken = Arc::new(AtomicU64::new(0));
    let input = Input {
        said: counted.as_ref().map_or(0, Counted::said),
        pieces,
        taken: Arc::clone(&taken),
    };
    let (machine, said) = match shared.run_placed(asked, Some(input)).await {
        Ok(running) => running,
        Err(why) => {
            let _ = write(&mut writing, &Reply::Err(why)).await;
            return;
        }
    };
    if write(&mut writing, &Reply::Ok(Response::Running { machine }))
        .await
        .is_err()
    {
        return;
    }
    let (stop, stopped) = oneshot::channel();
    let mut telling = std::pin::pin!(tell(said, writing, stopped));
    let mut line = Vec::new();
    // What was read that the run has yet to take, each a piece or
    // that the input ended; and whether the run is fed any more.
    let mut ahead: VecDeque<Option<Vec<u8>>> = VecDeque::new();
    let mut feeds = true;
    let why = loop {
        tokio::select! {
            // In this order: what was read goes on before more is
            // read, so a hang-up heard next finds it gone on.
            biased;
            () = &mut telling => return,
            on = feeder.reserve(), if feeds && !ahead.is_empty() => {
                // A run that ended is fed no more, and what it said
                // last is still told.
                let (Ok(on), Some(piece)) = (on, ahead.pop_front()) else {
                    feeds = false;
                    ahead.clear();
                    continue;
                };
                let bytes = piece.as_ref().map_or(0, Vec::len);
                taken.fetch_add(bytes as u64, Ordering::Relaxed);
                on.send(piece);
            }
            heard = heard(&mut reading, &mut line) => {
                let feed = match heard {
                    Ok(feed) => feed,
                    Err(Some(why)) => break why,
                    // Dropping what it says stops the run.
                    Err(None) => return,
                };
                // Once its input ended, a client that says anything
                // more stops the run, as it does any run.
                let Some(count) = counted.as_mut() else { return };
                let piece = match count.takes(feed) {
                    Ok(piece) => piece,
                    Err(why) => break why,
                };
                if piece.is_none() {
                    counted = None;
                }
                if feeds {
                    ahead.push_back(piece);
                }
            }
        }
    };
    let _ = stop.send(why);
    telling.await;
}

/// Writes what a run says, from `said`, to its asker until it says
/// how it ended or its asker is gone; `stopped` lets `said` go, which
/// stops the run, and tells its asker why.
async fn tell(
    mut said: mpsc::Receiver<Ran>,
    mut writing: OwnedWriteHalf,
    mut stopped: oneshot::Receiver<String>,
) {
    loop {
        tokio::select! {
            ran = said.recv() => {
                let ran = ran.unwrap_or_else(|| {
                    Ran::Failed("the run ended without saying how".to_owned())
                });
                let ends = ran.ends();
                if write(&mut writing, &ran).await.is_err() || ends {
                    return;
                }
            }
            why = &mut stopped => {
                drop(said);
                if let Ok(why) = why {
                    let _ = write(&mut writing, &Ran::Failed(why)).await;
                }
                return;
            }
        }
    }
}

/// The next line a fed run's asker says, read to [`LINE_MOST`]; what
/// of it has come is kept in `line` meanwhile, so a read put down for
/// another is taken up where it stood.
///
/// # Errors
///
/// With nothing where its asker hung up, mid-line or not; and in the
/// words that stop the run where the line is longer than one that
/// carries a piece, or is none a fed run's asker says.
async fn heard(
    reading: &mut BufReader<OwnedReadHalf>,
    line: &mut Vec<u8>,
) -> Result<Feed, Option<String>> {
    let room = (LINE_MOST + 1).saturating_sub(line.len());
    let read = (&mut *reading)
        .take(room as u64)
        .read_until(b'\n', line)
        .await;
    if read.is_err() {
        return Err(None);
    }
    if line.last() != Some(&b'\n') {
        return Err((line.len() > LINE_MOST).then(|| {
            format!(
                "the run was stopped: a line of its input is past {LINE_MOST} bytes, the \
                 most one that carries a piece is: {TELLS}"
            )
        }));
    }
    let feed = serde_json::from_slice(line);
    line.clear();
    feed.map_err(|_| {
        Some(format!(
            "the run was stopped: a line after its ask is neither a piece of its input \
             nor its end: {TELLS}"
        ))
    })
}
