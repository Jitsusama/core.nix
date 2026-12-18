//! The node's stop, as what it carries on meanwhile hears it: a flag
//! that what waits in the background reads, so it waits no longer
//! once the node has stopped, and the word that reaches the task
//! telling of each run as the stop begins.
//!
//! A node's process ends with its stop, and every socket it holds
//! closes with it. A run's asker that reads only the end of its
//! connection can't tell a node that stopped from a run that broke,
//! and is told nothing of what to do. So each run in hand is ended
//! with one last line, which names the machine whose node stops and
//! says what its asker does next, in the words true of what it
//! asked ([`Hears::why`]); one not yet said to run is refused in
//! them ([`Hears::unless_stopped`]). The stop waits for those lines
//! ([`Stopped::tell_runs`]), and no longer than [`TOLD_WITHIN`] for
//! an asker that reads nothing. A node killed outright writes none.
//! The record of runs keeps such a run as stopped by its node's stop
//! ([`Stopped::let_go`]), which is no doing of its asker's.

use std::ops::Deref;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::watch;

use super::Shared;
use crate::store::Store;
use crate::wire::Run;

/// How long a node's stop waits for each run's asker to be written
/// that it stops. An asker that reads is written its line at once,
/// so this only bounds one that reads nothing, which would otherwise
/// hold the stop until the service manager kills the node.
const TOLD_WITHIN: Duration = Duration::from_secs(5);

/// The node's stop, as what it carries on meanwhile hears it.
#[derive(Default)]
pub(super) struct Stopped {
    /// Set once the node has stopped.
    ended: Arc<AtomicBool>,
    /// Whether its stop has begun, as the task telling of each run
    /// hears it: held by each for as long as it tells.
    begun: watch::Sender<bool>,
}

/// Read and set as the flag that says the node has stopped, which
/// is all that most of what holds it asks of it.
impl Deref for Stopped {
    type Target = AtomicBool;

    fn deref(&self) -> &AtomicBool {
        &self.ended
    }
}

impl Stopped {
    /// The flag alone, for what runs apart from the node's tasks
    /// and reads no more of its stop than that it has stopped.
    pub(super) fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.ended)
    }

    /// Why a run's reader let go of it, as the record of runs keeps
    /// it, asked as it lets go: the node's stop once that has begun,
    /// since the task telling of a run lets it go then, and its
    /// asker's own doing before.
    pub(super) fn let_go(self: &Arc<Self>) -> impl Fn() -> &'static str + Send + 'static {
        let stopped = Arc::clone(self);
        move || {
            if *stopped.begun.borrow() {
                "its node stopped"
            } else {
                "its asker let go"
            }
        }
    }

    /// Says the stop has begun to the task telling of each run in
    /// hand, and waits for each to have written its asker so and let
    /// its run go: as long as [`TOLD_WITHIN`], past which an asker
    /// that reads nothing is written nothing. With no run in hand it
    /// ends at once.
    pub(super) async fn tell_runs(&self) {
        self.begun.send_replace(true);
        let told = self.begun.receiver_count();
        if told == 0 {
            return;
        }
        let began = tokio::time::Instant::now();
        if tokio::time::timeout(TOLD_WITHIN, self.begun.closed())
            .await
            .is_ok()
        {
            let took = began.elapsed().as_millis();
            said!(
                "stopping: told the askers of its {told} runs in hand that it stops, in {took} ms"
            );
            return;
        }
        let unread = self.begun.receiver_count();
        said!(
            "stopping: {unread} of the askers of its {told} runs in hand read nothing for {} s, \
             so they are told nothing of the stop",
            TOLD_WITHIN.as_secs()
        );
    }
}

/// Says the node has stopped as it drops, and that its stop has
/// begun where nothing said so yet: held by the node's loop, so what
/// it carries on hears it however the node ends.
pub(super) struct Stops(pub(super) Arc<Stopped>);

impl Drop for Stops {
    fn drop(&mut self) {
        self.0.ended.store(true, Ordering::Relaxed);
        self.0.begun.send_replace(true);
    }
}

/// What a run's asker asked, which says what becomes of it as the
/// node that tells of it stops.
#[derive(Clone, Copy)]
enum Asked {
    /// A run, which is stopped as its telling ends.
    Run,
    /// A laying, which may have been laid or not where it was not
    /// yet answered its one line.
    Laying,
    /// The end of a run laid before, which goes on.
    OfLaid,
}

/// Its node's stop, as the task telling of one run hears it.
pub(super) struct Hears {
    /// Whether the stop has begun.
    begun: watch::Receiver<bool>,
    /// The machine whose node stops.
    machine: String,
    /// What its asker asked.
    asked: Asked,
}

impl Hears {
    /// Resolves once the node's stop has begun; never before.
    pub(super) async fn stop(&mut self) {
        if self.begun.wait_for(|begun| *begun).await.is_err() {
            // What says the stop is gone, and said none.
            std::future::pending::<()>().await;
        }
    }

    /// What `placing` answers of a run not yet said to run, or the
    /// refusal that the node stops where its stop begins first: the
    /// run is then placed no further, and its asker waits on nothing
    /// of a node that is going. Its caller boxes `placing`, which
    /// held as it is would lie twice in the future of each task
    /// that tells of a run.
    pub(super) async fn unless_stopped<T>(
        &mut self,
        placing: impl Future<Output = Result<T, String>>,
    ) -> Result<T, String> {
        tokio::select! {
            placed = placing => placed,
            () = self.stop() => Err(self.why()),
        }
    }

    /// Why the run's telling ends as the node stops, as its asker
    /// reads it: which machine's node stops, what becomes of what
    /// was asked, and what to do once that node answers again.
    pub(super) fn why(&self) -> String {
        let machine = &self.machine;
        match self.asked {
            Asked::Run => format!(
                "{machine}'s node is stopping, so it says no more of this run and stops it. \
                 What came so far is all that was told: run it again once the node answers"
            ),
            Asked::Laying => format!(
                "{machine}'s node is stopping, so it says no more of this run, and stops it \
                 unless it was laid. What came so far is all it told: once the node answers, \
                 run it again, or where it was laid ask of its end again"
            ),
            Asked::OfLaid => format!(
                "{machine}'s node is stopping, so it says no more of this run, which goes on \
                 as it was laid: ask of its end again once the node answers"
            ),
        }
    }
}

impl<S: Store> Shared<S> {
    /// This node's stop, as the task that tells of the run `asked`
    /// hears it, counted among the runs in hand from here until it
    /// is dropped.
    pub(super) fn hears_stop(&self, asked: &Run) -> Hears {
        let asked = match (asked.ran.is_some(), asked.laid.is_some()) {
            (true, _) => Asked::OfLaid,
            (_, true) => Asked::Laying,
            _ => Asked::Run,
        };
        Hears {
            begun: self.stopped.begun.subscribe(),
            machine: self.machine.clone(),
            asked,
        }
    }
}
