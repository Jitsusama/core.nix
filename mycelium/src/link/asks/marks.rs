//! The turns in which a link's end makes the marks that arrivals and
//! lanes the other end asks are let on, and when one that waited its
//! turn is refused untried.
//!
//! A mark is made holding this machine's gifts, on a thread that may
//! block for as long as a person's word waits on them
//! ([`GIFTS_WAIT`]). Four are made at once, so a machine that asks
//! many takes four threads and no more, and each asked meanwhile
//! waits its turn, which takes none. However many wait, each is
//! tried in its turn: a worker machine easing itself carries tens of
//! sessions inside a few seconds, and a count of those in hand
//! refused one of them, which had quit to be carried, while every
//! mark before it was being made.
//!
//! What refuses one untried is the marks themselves. Where as many
//! as [`STUCK_AHEAD`] made since it was asked each waited for the
//! gifts and found them another's, the gifts are stuck, as a command
//! stopped while it held them leaves them, and a turn for it would
//! only answer its asker later. Each mark that is made, however long
//! it waited, counts toward no refusal, so where marks are slow and
//! made the last of a burst is answered as late as the burst is
//! long; a start asked again under its name joins one that landed
//! late ([`starts::START_ANSWERED_WITHIN`]).

use crate::link::starts;
use crate::share::exchange::{GIFTS_WAIT, Marking};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::sync::Semaphore;

/// How many marks a link's end makes at once. Each may hold a thread
/// that blocks for as long as a person's word waits on this
/// machine's gifts; one asked while as many are made waits its turn,
/// which takes no thread.
const MARKS_AT_ONCE: usize = 4;

/// How many rounds of marks, [`MARKS_AT_ONCE`] a round, an end tries
/// against gifts that stay another's before each that waited behind
/// them is refused untried ([`STUCK_AHEAD`]).
const MARK_ROUNDS: u32 = 4;

/// How many marks made since one was asked, each finding this
/// machine's gifts another's for as long as it waited, refuse that
/// one untried at its turn. With the gifts stuck, [`MARK_ROUNDS`]
/// rounds are tried, and each that waited behind them is refused as
/// the first mark of the last round ends.
const STUCK_AHEAD: usize = MARKS_AT_ONCE * (MARK_ROUNDS as usize - 1) + 1;

// With the gifts stuck, whichever waited its turn is answered inside
// half of what the machine that asked it waits for a start's answer.
const _: () = assert!(
    GIFTS_WAIT.saturating_mul(MARK_ROUNDS).as_secs() * 2 <= starts::START_ANSWERED_WITHIN.as_secs(),
    "the rounds tried against stuck gifts take over half of what a start's answer is waited"
);

/// The turns of the marks one end of a link makes.
#[derive(Clone)]
pub(in crate::link) struct Turns {
    /// The turns of the marks made at once ([`MARKS_AT_ONCE`]).
    at_once: Arc<Semaphore>,
    /// How many marks this end made that found the gifts another's
    /// for as long as each waited.
    stuck: Arc<AtomicUsize>,
}

impl Default for Turns {
    fn default() -> Self {
        Self {
            at_once: Arc::new(Semaphore::new(MARKS_AT_ONCE)),
            stuck: Arc::default(),
        }
    }
}

impl Turns {
    /// The turn of a mark asked as this is called: behind each asked
    /// before it, and knowing how many marks had found the gifts
    /// stuck by then.
    pub(super) fn asked(&self) -> Turn {
        Turn {
            stuck_before: self.stuck.load(Ordering::Relaxed),
            turns: self.clone(),
        }
    }
}

/// The turn of one mark ([`Turns::asked`]).
pub(super) struct Turn {
    /// The turns it waits among.
    turns: Turns,
    /// How many marks had found the gifts stuck when it was asked.
    stuck_before: usize,
}

impl Turn {
    /// Makes `marking` once its turn comes, on a thread that may
    /// block, and gives the turn to the next as the mark is made or
    /// refused. Waiting for the turn takes no thread.
    ///
    /// # Errors
    ///
    /// Why no mark is made: as the marking says; or, where
    /// [`STUCK_AHEAD`] marks made since this one was asked each found
    /// the gifts another's, what `untried` says, with nothing tried.
    pub(super) async fn makes(
        self,
        marking: Marking,
        untried: impl FnOnce() -> String,
    ) -> Result<(), String> {
        let stuck = &self.turns.stuck;
        // Its turn comes as an earlier mark is made or refused. The
        // turns are never closed, so one always comes.
        let _turn = self.turns.at_once.acquire().await;
        if stuck.load(Ordering::Relaxed) >= self.stuck_before.saturating_add(STUCK_AHEAD) {
            return Err(untried());
        }
        match tokio::task::spawn_blocking(move || marking.make()).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) => {
                // Counted before the turn is given up, so the next
                // to take it reads this one.
                if error.kind() == io::ErrorKind::WouldBlock {
                    stuck.fetch_add(1, Ordering::Relaxed);
                }
                Err(error.to_string())
            }
            Err(stopped) => Err(format!("the marking stopped: {stopped}")),
        }
    }
}

/// What one refused untried is told it waited behind: the marks
/// `other` asked for ahead of it, each of which found this machine's
/// gifts another's.
pub(super) fn stuck_ahead(other: &str) -> String {
    format!(
        "{STUCK_AHEAD} marks {other} asked for ahead of this one each found another `mycelium` \
         here still holding this machine's gifts"
    )
}
