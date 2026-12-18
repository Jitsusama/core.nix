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
//! them ([`Hears::unless_stopped`]). The stop says so as it begins
//! ([`Stopped::tell_runs`]) and does its own work first, which no
//! asker holds up; then it waits for those lines ([`Told`]), no
//! longer than [`TOLD_WITHIN`] from its word for an asker that
//! reads nothing. A node killed outright writes none.
//! The record of runs keeps such a run as stopped by its node's stop
//! ([`Stopped::let_go`]), which is no doing of its asker's.

use std::ops::Deref;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::watch;

use super::Shared;
use crate::store::Store;
use crate::wire::Run;

/// How long after a node's stop says so each run's asker may take
/// to be written that it stops. An asker that reads is written its
/// line at once, so this only bounds one that reads nothing, which
/// would otherwise hold the stop until the service manager kills
/// the node.
const TOLD_WITHIN: Duration = Duration::from_secs(5);

/// The wait a node's stop owes the runs in hand as it said it had
/// begun: awaited, it ends once the task telling of each has written
/// its asker so and let its run go, or at [`TOLD_WITHIN`] from that
/// word, past which an asker that reads nothing is written nothing.
/// The stop awaits it once its own work is done, so an asker that
/// reads nothing costs the node none of that.
#[must_use = "a stop that never awaits it may end before its askers are written"]
pub(super) struct Told<'a> {
    /// The stop that said so.
    stopped: &'a Stopped,
    /// How many tasks telling of a run heard it.
    runs: usize,
    /// When it was said, which the wait counts from.
    began: tokio::time::Instant,
}

impl<'a> IntoFuture for Told<'a> {
    type Output = ();
    type IntoFuture = Pin<Box<dyn Future<Output = ()> + Send + 'a>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.stopped.told(self.runs, self.began))
    }
}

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
    /// hand, at once and waiting for none: each writes its asker so
    /// and lets its run go while the stop does its own work. What
    /// it answers is the wait for them.
    pub(super) fn tell_runs(&self) -> Told<'_> {
        self.begun.send_replace(true);
        Told {
            stopped: self,
            runs: self.begun.receiver_count(),
            began: tokio::time::Instant::now(),
        }
    }

    /// Waits for each of the `runs` tasks told at `began` that the
    /// stop had begun, as [`Told`] says. With no run in hand it ends
    /// at once.
    async fn told(&self, runs: usize, began: tokio::time::Instant) {
        // A run asked as the stop began is refused in its words too.
        let told = runs.max(self.begun.receiver_count());
        if told == 0 {
            return;
        }
        if tokio::time::timeout_at(began + TOLD_WITHIN, self.begun.closed())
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
    /// yet answered its one line, the line that says its name.
    Laying,
    /// How a run laid before stands, or its end: the stop ends
    /// nothing of one laid, and an end not yet asked of it is not
    /// asked.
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
                "{machine}'s node is stopping, so it stops this run unless it was laid, and \
                 says no name of one laid. Once the node answers, lay it again under the \
                 same `--word`, which lays no second; with none it may run twice"
            ),
            Asked::OfLaid => format!(
                "{machine}'s node is stopping, so it says no more of this run. It was laid, \
                 so the stop ends nothing of it: ask again once the node answers"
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
