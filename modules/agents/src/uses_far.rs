//! What sessions use on another machine, asked of that machine's node
//! through this machine's: `{"UsesOn": {"machine", "sessions"}}` at
//! the node's own socket (mycelium's the-daemon-interface.md), which
//! asks the machine once over the link that reaches it now and passes
//! on what came back.
//!
//! Such an ask crosses a link, and the machine asked reads its holds
//! for it, so it is made only while the launcher shows a cell there:
//! that cell's page, or the lens ordered by what each cell uses, for
//! the cells it lists (`in_view.rs` says which). Each [`PACE`] while one
//! is shown, and at once as another machine comes to be; never while
//! the launcher is shut, and never for a place only watched.
//!
//! One ask is out to a machine at a time, as its node allows: one
//! still unanswered when the next is due is waited for, and that
//! machine isn't asked again until it ends. A refusal is kept in the
//! node's own words, which open with the machine's name, and a cell
//! there says them in its drawer (`cell_uses.rs`); nothing here reads
//! what kind of refusal it is.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::holds::PACE;
use crate::sprout;
use crate::uses::{Answer, Listed, Used};

/// How long this machine's node may take over one ask: it waits thirty
/// seconds on the machine it asks, and answers after.
const PATIENCE: Duration = Duration::from_secs(35);

/// The most sessions one ask names, and the longest id, as the node
/// takes them: one past either and it refuses the whole.
pub const MOST: usize = 256;
pub const ID_MOST: usize = 128;

/// The sessions shown on each other machine, by the machine's name.
pub type Shown = BTreeMap<String, Vec<String>>;

/// What the node's `reply` says the `sessions` asked of use on
/// `machine`, heard at `heard`. A session it left out has no figure
/// there, which is said as one this machine's node lists bare. A
/// refusal is kept in its words, and a reply of neither shape, or
/// none, is a node that didn't answer.
#[must_use]
pub fn answer(machine: &str, sessions: &[String], reply: Option<&Value>, heard: Instant) -> Answer {
    let uses = reply.and_then(|reply| reply["Ok"]["Uses"].as_object());
    let said = uses.map(|uses| {
        let listed = sessions.iter().map(|id| {
            let listed = match uses.get(id) {
                None | Some(Value::Null) => Listed::Bare,
                Some(uses) => Used::of(uses).map_or(Listed::Misread, Listed::Used),
            };
            (id.clone(), listed)
        });
        listed.collect()
    });
    let refused = reply.and_then(|reply| reply["Err"].as_str());
    Answer {
        machine: machine.to_owned(),
        heard,
        said,
        refused: refused.map(str::to_owned),
    }
}

/// What the asks share: which machines one is out to, what each last
/// refused, and whether the hearer has gone.
#[derive(Default)]
struct Asking {
    out: Mutex<BTreeSet<String>>,
    refused: Mutex<HashMap<String, Option<String>>>,
    gone: AtomicBool,
}

impl Asking {
    /// Whether `machine` may be asked now, which it then is: no ask is
    /// out to it.
    fn begins(&self, machine: &str) -> bool {
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        out.insert(machine.to_owned())
    }

    /// The ask out to `machine` ended, saying `answer`: told the
    /// journal once each time what it refuses changes, since the
    /// drawer that says it is seldom open.
    fn ended(&self, machine: &str, answer: &Answer) {
        let mut refused = self.refused.lock().unwrap_or_else(PoisonError::into_inner);
        let before = refused.insert(machine.to_owned(), answer.refused.clone());
        if before.as_ref() != Some(&answer.refused) {
            match (&answer.refused, before.flatten()) {
                (Some(why), _) => eprintln!("agents: what sessions use is refused: {why}"),
                (None, Some(_)) => eprintln!("agents: {machine} is asked what sessions use again"),
                (None, None) => {}
            }
        }
        drop(refused);
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        out.remove(machine);
    }
}

/// Asks the node at `node` what the sessions `shown` names use on each
/// other machine, each [`PACE`] while it names any and at once as it
/// comes to name another machine, handing each answer to `tell`, until
/// `tell` says its hearer has gone or nothing can wake it any more.
/// `woken` says what is shown may have moved. Its own thread's, and
/// each ask is on a thread of its own, so a machine slow to answer
/// holds up no other.
pub fn ask_while_shown(
    node: &Path,
    woken: &Receiver<()>,
    shown: impl Fn() -> Shown,
    tell: impl Fn(Answer) -> bool + Send + Sync + 'static,
) {
    let asking = Arc::new(Asking::default());
    let tell = Arc::new(tell);
    let mut asked: BTreeSet<String> = BTreeSet::new();
    let mut due = Instant::now();
    while !asking.gone.load(Ordering::Acquire) {
        let far = shown();
        if far.is_empty() {
            // Nothing far is shown, so nothing is asked on any beat.
            asked.clear();
            if woken.recv().is_err() {
                return;
            }
            continue;
        }
        let now = Instant::now();
        let another = far.keys().any(|machine| !asked.contains(machine));
        if now >= due || another {
            asked = far.keys().cloned().collect();
            due = now + PACE;
            for (machine, sessions) in far {
                ask(node.to_owned(), machine, sessions, &asking, &tell);
            }
        }
        let wait = due.saturating_duration_since(Instant::now());
        if woken.recv_timeout(wait) == Err(RecvTimeoutError::Disconnected) {
            return;
        }
    }
}

/// Asks the node at `node` what `sessions` use on `machine`, on a
/// thread of its own, unless an ask is out to that machine already.
fn ask(
    node: PathBuf,
    machine: String,
    sessions: Vec<String>,
    asking: &Arc<Asking>,
    tell: &Arc<impl Fn(Answer) -> bool + Send + Sync + 'static>,
) {
    if !asking.begins(&machine) {
        return;
    }
    let (asking, tell) = (Arc::clone(asking), Arc::clone(tell));
    thread::spawn(move || {
        let request = json!({"UsesOn": {"machine": machine, "sessions": sessions}});
        let reply = sprout::asked(&node, &request, PATIENCE);
        let answer = answer(&machine, &sessions, reply.as_ref().ok(), Instant::now());
        asking.ended(&machine, &answer);
        if !tell(answer) {
            asking.gone.store(true, Ordering::Release);
        }
    });
}

#[cfg(test)]
#[path = "uses_far_tests.rs"]
mod tests;
