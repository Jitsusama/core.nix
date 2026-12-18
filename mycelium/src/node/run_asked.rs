//! A run asked at this node's socket, or at an agents' machine's worker
//! socket by a session held there: where it runs is written to its asker,
//! and then what it says as it goes.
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
//!
//! A node asked to stop ends each run it tells of with one last
//! line, which says so ([`Hears`]), before it lets the asker's
//! socket go.

use std::collections::VecDeque;

use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _, BufReader};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{mpsc, oneshot};

use super::stopping::Hears;
use super::{Shared, refused, run_at_commit, write};
use crate::acts::TELLS;
use crate::run::fed::{self, Counted, Feed, LINE_MOST, Pieces, Taken};
use crate::run::stranger;
use crate::store::Store;
use crate::wire::{By, Ran, Reply, Response, Run};

/// Runs what a client asks, writing where it runs and then what it says as
/// it goes, each line written before the next is taken, so a client that
/// reads slowly slows the run. A client that hangs up, or says anything
/// more, stops it, and so does the node's own stop, which its asker is
/// told.
pub(super) async fn hand_on_run<S: Store>(
    shared: &Shared<S>,
    asked: Run,
    lines: tokio::io::Lines<BufReader<OwnedReadHalf>>,
    writing: OwnedWriteHalf,
) {
    // Heard from before anything is placed, so a stop that begins
    // meanwhile waits for what this run's asker is written.
    let mut stops = shared.hears_stop(&asked);
    // An ask of a run laid before runs nothing: it is answered of
    // this machine's own, or passed to the machine it names.
    if asked.ran.is_some() {
        let running = stops.unless_stopped(Box::pin(shared.ran(asked))).await;
        return told(running, lines, writing, stops).await;
    }
    // A laying is read before the road a fed run or one at a commit
    // takes, so one that says either too is refused on neither.
    let mut asked = asked;
    if let Err(why) = super::laid_run::named(&mut asked) {
        return told(Err(why), lines, writing, stops).await;
    }
    if asked.fed.is_some() {
        return hand_on_fed(shared, asked, lines.into_inner(), writing, stops).await;
    }
    // A machine it names whose link this node let rest is dialled
    // before the run is placed.
    let placing = Box::pin(async {
        shared.dialled_for(&asked.work, "a run names it").await;
        shared.run(asked).await
    });
    let running = stops.unless_stopped(placing).await;
    told(running, lines, writing, stops).await;
}

/// Writes to a run's asker what `running` says of it: where it runs
/// and then what it says as it goes, each line written before the
/// next is taken, or why it doesn't run. An asker that hangs up, or
/// says anything more on `lines`, stops it; so does the node's stop,
/// as `stops` hears it, which is weighed ahead of what the run says
/// next and told its asker as the run's end ([`last`]).
pub(super) async fn told(
    running: Result<(String, mpsc::Receiver<Ran>), String>,
    mut lines: tokio::io::Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
    mut stops: Hears,
) {
    let (machine, mut said) = match running {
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
            // In this order: a run that keeps talking holds no stop
            // from its asker.
            biased;
            () = stops.stop() => {
                last(said, &mut writing, stops.why()).await;
                return;
            }
            // Dropping what it says stops the run.
            _ = lines.next_line() => return,
            ran = said.recv() => {
                let ran = ran.unwrap_or_else(|| {
                    Ran::Failed("the run ended without saying how".to_owned())
                });
                let ends = ran.ends();
                if write(&mut writing, &ran).await.is_err() || ends {
                    return;
                }
            }
        }
    }
}

/// Writes a run's asker the last it reads of it, as `why` stops the
/// run: what the run said to its own end where `said` holds that
/// already, since a run that ended by itself is told as it ended,
/// and otherwise `why`, with what it said and nobody was written
/// let go. `said` is let go, which stops the run, before anything
/// is written; an asker that hung up hears nothing either way.
async fn last(mut said: mpsc::Receiver<Ran>, writing: &mut OwnedWriteHalf, why: String) {
    let mut held = Vec::new();
    for _ in 0..said.len() {
        let Ok(ran) = said.try_recv() else { break };
        held.push(ran);
    }
    drop(said);
    if !held.iter().any(Ran::ends) {
        held = vec![Ran::Failed(why)];
    }
    for ran in held {
        let ends = ran.ends();
        if write(writing, &ran).await.is_err() || ends {
            return;
        }
    }
}

/// A fed run's input as the node hands it to where the run is run.
pub(super) struct Input {
    /// How many bytes its ask said follow.
    said: u64,
    /// Its pieces as they come, and then that they ended.
    pieces: Pieces,
}

impl Input {
    /// The input whole, once its asker said it ended: what an act
    /// asked kept writes down before it is answered
    /// ([`super::acted`]). Nothing where its asker let go before
    /// saying so, since a part of an input is none.
    pub(super) async fn whole(mut self) -> Option<Vec<u8>> {
        let mut whole = Vec::new();
        loop {
            match self.pieces.recv().await? {
                Some(piece) => whole.extend(piece),
                None => return Some(whole),
            }
        }
    }

    /// `whole`, an input kept whole, as one that comes from its
    /// asker: every byte of it a piece at a time, and then that it
    /// ended, for as long as what takes them does.
    pub(super) fn of(whole: Vec<u8>) -> Self {
        let (feeder, pieces) = fed::pieces();
        let said = whole.len() as u64;
        tokio::spawn(async move {
            for piece in whole.chunks(crate::run::PIECE) {
                if feeder.send(Some(piece.to_vec())).await.is_err() {
                    return;
                }
            }
            let _ = feeder.send(None).await;
        });
        Self { said, pieces }
    }
}

/// The count `asked`, a run that is fed, is held to, its command made
/// the one its input is for. It keeps what it said of its input, for
/// the link that carries it where it is placed on another machine
/// ([`afar`]). One that came over a link is held as any other. An
/// act that is fed names no command beside its count, and is held
/// to the count alone here: what its machine's row lets it be fed
/// is the act's road's to judge ([`Shared::act`]).
///
/// # Errors
///
/// When it runs at a commit, names a command of its own beside the
/// one it is fed, or says more input follows than a run is fed:
/// before anything starts.
fn named(asked: &mut Run) -> Result<Counted, String> {
    if let Some(more) = (asked.commit.as_ref()).and(crate::run::at_commit::says_more(asked)) {
        return Err(crate::run::at_commit::said_more(more));
    }
    let Some(fed) = &asked.fed else {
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
    let counted = Counted::of(fed)?;
    asked.command.clone_from(&fed.command);
    Ok(counted)
}

/// What `fed`, a run's input where it is fed, is to the run as it is
/// placed, on this machine or another: its pieces for where it runs,
/// and the count of what was taken from them, by the step that runs
/// it here or the link that carries it there, for the line that ends
/// its record. The line that starts its record, `started`, gains how
/// many bytes its ask said.
pub(super) fn noted(
    fed: Option<Input>,
    started: &mut serde_json::Value,
) -> (Option<Pieces>, Option<Taken>) {
    let Some(fed) = fed else {
        return (None, None);
    };
    started["input"] = serde_json::json!(fed.said);
    let taken = fed.pieces.taken();
    (Some(fed.pieces), Some(taken))
}

/// Asks `machine` to run `asked` through the link reaching it from
/// the machine `here`, fed `input` where it is fed, answering what it
/// says as it goes or why it can't be asked. One that is fed names
/// its command beside its count alone again, as it came, and a
/// link's refusal of its input is said in words that name both
/// machines ([`fed::afar`]). One at a commit names its command
/// beside its commit alone again too, and what a node from before
/// that word answers it is said as that
/// ([`run_at_commit::heard_from`]). A stranger's laying crosses
/// under its own key ([`Run::says_alike`]).
pub(super) async fn afar(
    asks: &crate::link::starts::Asks,
    (machine, here): (&str, &str),
    mut asked: Run,
    input: Option<Pieces>,
) -> Result<mpsc::Receiver<Ran>, String> {
    if asked.fed.is_some() || asked.laid.is_some() {
        asked.command.clear();
    }
    asked.says_alike();
    let at_commit = run_at_commit::carried(&mut asked);
    let said = asks.run_fed(machine, asked, input).await;
    let said = said.map_err(|why| fed::afar(why, (machine, here)))?;
    Ok(if at_commit {
        run_at_commit::heard_from(said, machine)
    } else {
        said
    })
}

impl<S: Store> Shared<S> {
    /// Asks `machine` to run `asked`, fed `input` where it is fed,
    /// as [`afar`] asks it, once the one judge of what leaves this
    /// machine lets its command and its input go there
    /// ([`Shared::run_may_leave`]): `who` is who asked it, as this
    /// node judged them before it recast any run, and `session`
    /// the session it proved asks.
    ///
    /// # Errors
    ///
    /// That `machine` says no words for a stranger's run, where
    /// `asked` is one ([`Self::strangers_go_to`]), or the judge's
    /// refusal, each with nothing said to any link; or why the link
    /// takes no run now.
    pub(super) async fn run_afar(
        &self,
        machine: &str,
        (who, session): (By, Option<&str>),
        (asked, input): (Run, Option<Pieces>),
    ) -> Result<mpsc::Receiver<Ran>, String> {
        self.strangers_go_to(&asked, machine)?;
        self.run_may_leave((who, asked.from.as_deref()), session, machine)?;
        afar(&self.asks, (machine, &self.machine), asked, input).await
    }

    /// Lets `asked` go on to `machine`, which a link here reaches,
    /// where it is no stranger's run or that machine says the words
    /// one goes through ([`stranger::says`]), as this node keeps it.
    /// A node from before the word reads past it on a run and would
    /// run the command as the person's own, and says no such words.
    ///
    /// # Errors
    ///
    /// That `machine` says none, with nothing asked of it.
    pub(super) fn strangers_go_to(&self, asked: &Run, machine: &str) -> Result<(), String> {
        let strangers = asked.stranger.is_strangers();
        let unsaid = strangers.then(|| stranger::unsaid(&self.machines(), machine));
        unsaid.flatten().map_or(Ok(()), |why| {
            refused(&why);
            Err(why)
        })
    }
}

/// Runs what a client asks with input, as [`hand_on_run`] runs any
/// other, feeding it what the client says after its ask: an act by
/// the act's road, and any other run placed and counted; the node's
/// stop, as `stops` hears it, stops it and is told as its end.
async fn hand_on_fed<S: Store>(
    shared: &Shared<S>,
    asked: Run,
    reading: BufReader<OwnedReadHalf>,
    writing: OwnedWriteHalf,
    stops: Hears,
) {
    let runs = |asked: Run, input| async move {
        shared.dialled_for(&asked.work, "a run names it").await;
        if asked.act.is_some() {
            shared.act(asked, Some(input)).await
        } else {
            shared.run_counted(asked, Some(input)).await
        }
    };
    fed_by(asked, reading, writing, stops, runs).await;
}

/// Has `runs` run `asked`, a run that is fed, with its input as it
/// comes from `reading`, the lines its asker says after its ask,
/// and writes to `writing` where it runs and then what it says as
/// it goes, or why it doesn't run.
pub(super) async fn fed_by<R, F>(
    mut asked: Run,
    mut reading: BufReader<OwnedReadHalf>,
    mut writing: OwnedWriteHalf,
    mut stops: Hears,
    runs: R,
) where
    R: FnOnce(Run, Input) -> F,
    F: Future<Output = Result<(String, mpsc::Receiver<Ran>), String>>,
{
    let mut counted = match named(&mut asked) {
        Ok(counted) => Some(counted),
        Err(why) => {
            // A client that hung up hears nothing.
            let _ = write(&mut writing, &Reply::Err(why)).await;
            return;
        }
    };
    let (feeder, pieces) = fed::pieces();
    let input = Input {
        said: counted.as_ref().map_or(0, Counted::said),
        pieces,
    };
    let placing = Box::pin(runs(asked, input));
    let (machine, said) = match stops.unless_stopped(placing).await {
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
            () = stops.stop() => break stops.why(),
            on = feeder.reserve(), if feeds && !ahead.is_empty() => {
                // A run that ended is fed no more, and what it said
                // last is still told.
                let (Ok(on), Some(piece)) = (on, ahead.pop_front()) else {
                    feeds = false;
                    ahead.clear();
                    continue;
                };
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
/// how it ended or its asker is gone; `stopped`, weighed ahead of
/// what the run says next, lets `said` go, which stops the run, and
/// tells its asker why ([`last`]).
async fn tell(
    mut said: mpsc::Receiver<Ran>,
    mut writing: OwnedWriteHalf,
    mut stopped: oneshot::Receiver<String>,
) {
    loop {
        tokio::select! {
            // In this order: a run that keeps talking holds no stop
            // from its asker.
            biased;
            why = &mut stopped => {
                if let Ok(why) = why {
                    last(said, &mut writing, why).await;
                }
                return;
            }
            ran = said.recv() => {
                let ran = ran.unwrap_or_else(|| {
                    Ran::Failed("the run ended without saying how".to_owned())
                });
                let ends = ran.ends();
                if write(&mut writing, &ran).await.is_err() || ends {
                    return;
                }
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
