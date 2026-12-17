//! What sessions use on another machine, asked of that machine's node
//! through this machine's: `{"UsesOn": {"machine", "sessions"}}` at
//! the node's own socket (mycelium's the-daemon-interface.md), which
//! asks the machine once over the link that reaches it now and passes
//! on what came back.
//!
//! Such an ask crosses a link, and the machine asked reads its holds
//! for it, so it is made only while the launcher shows a cell there:
//! that cell's page, or the lens ordered by what each cell uses, which
//! orders every live cell by it (`in_view.rs` says which). Each pace
//! while one is shown, and at once as another machine comes to be;
//! never while the launcher is shut, and never for a place only
//! watched. Which sessions are asked of is said each time too, so a
//! cell says its node hasn't answered only while that node is asked.
//!
//! One ask is out to a machine at a time, as its node allows: one
//! still unanswered when the next is due is waited for, and that
//! machine isn't asked again until it ends. A refusal is kept in the
//! node's own words, which open with the machine's name, and a cell
//! there says them in its drawer (`cell_uses.rs`); nothing here reads
//! what kind of refusal it is. Part of those words may be the other
//! machine's, so they are held to one line of a length a drawer shows.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::sprout;
use crate::uses::{Answer, Listed, Used};

/// How long this machine's node may take over one ask: it waits thirty
/// seconds on the machine it asks, and answers after.
const PATIENCE: Duration = Duration::from_secs(35);

/// The most sessions one ask names, and the longest id, as the node
/// takes them: one past either and it refuses the whole.
pub const MOST: usize = 256;
pub const ID_MOST: usize = 128;

/// The most machines asked at once, each on a thread of its own: a
/// realm's records name the machines, and nothing else bounds them.
pub const MACHINES_MOST: usize = 64;

/// The most of a refusal's words that are kept.
const WORDS_MOST: usize = 240;

/// The sessions shown on each other machine, by the machine's name.
pub type Shown = BTreeMap<String, Vec<String>>;

/// What the asker tells its hearer.
#[derive(Debug)]
pub enum Said {
    /// These sessions are asked of from this moment on, and no other.
    Asked(Shown, Instant),
    /// A machine's node answered, or didn't.
    Answered(Answer),
}

/// What the node's `reply` says the `sessions` asked of use on
/// `machine`, heard at `heard`. A session it left out has no figure
/// there, which is said as one this machine's node lists bare. A
/// refusal is kept in its words, on one line, and a reply of neither
/// shape, or none, is a node that didn't answer.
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
    let plain = |why: &str| -> String {
        let shown = why.chars().filter(|one| !one.is_control());
        shown.take(WORDS_MOST).collect()
    };
    Answer {
        machine: machine.to_owned(),
        heard,
        said,
        refused: refused.map(plain),
    }
}

/// Why the ask of `machine` that `reply` ended brought no figures,
/// for the journal; none where it brought them.
fn unread(reply: &Result<Value, sprout::Unanswered>, answer: &Answer) -> Option<String> {
    match (reply, &answer.refused) {
        (_, Some(why)) => Some(why.clone()),
        (Err(sprout::Unanswered::Unreached(why)), _) => {
            Some(format!("this machine's node couldn't be reached: {why}"))
        }
        (Err(sprout::Unanswered::Silent), _) => {
            Some("this machine's node didn't answer in time".to_owned())
        }
        (Ok(_), None) if answer.said.is_some() => None,
        (Ok(reply), None) => {
            let said: String = reply.to_string().chars().take(WORDS_MOST).collect();
            Some(format!("this machine's node answered {said}"))
        }
    }
}

/// What the asks share: which machines one is out to, why each last
/// brought no figures, and whether the hearer has gone.
#[derive(Default)]
struct Asking {
    out: Mutex<BTreeSet<String>>,
    unread: Mutex<HashMap<String, Option<String>>>,
    gone: AtomicBool,
}

impl Asking {
    /// Whether `machine` may be asked now, which it then is: no ask is
    /// out to it.
    fn begins(&self, machine: &str) -> bool {
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        out.insert(machine.to_owned())
    }

    /// The ask out to `machine` ended, bringing no figures for `why`
    /// where it brought none: told the journal once each time that
    /// changes, since the drawer that says it is seldom open.
    fn ended(&self, machine: &str, why: Option<String>) {
        let mut unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
        let before = unread.insert(machine.to_owned(), why.clone()).flatten();
        if before != why {
            match why {
                Some(why) => eprintln!("agents: what sessions use on {machine} is unread: {why}"),
                None => eprintln!("agents: what sessions use on {machine} is read again"),
            }
        }
        drop(unread);
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        out.remove(machine);
    }
}

/// Asks the node at `node` what the sessions `shown` names use on each
/// other machine, each `pace` while it names any and at once as it
/// comes to name another machine, handing `tell` which are asked of
/// and then each answer, until `tell` says its hearer has gone or
/// nothing can wake it any more. `woken` says what is shown may have
/// moved. Its own thread's, and each ask is on a thread of its own, so
/// a machine slow to answer holds up no other.
pub fn ask_while_shown(
    node: &Path,
    woken: &Receiver<()>,
    pace: Duration,
    shown: impl Fn() -> Shown,
    tell: impl Fn(Said) -> bool + Send + Sync + 'static,
) {
    let asking = Arc::new(Asking::default());
    let tell = Arc::new(tell);
    let mut asked: BTreeSet<String> = BTreeSet::new();
    let mut due = Instant::now();
    while !asking.gone.load(Ordering::Acquire) {
        let far = shown();
        let now = Instant::now();
        if far.is_empty() {
            // Nothing far is shown any more, which is said once, and
            // then nothing is asked or said on any beat.
            if !(asked.is_empty() || tell(Said::Asked(far, now))) {
                return;
            }
            asked.clear();
            if woken.recv().is_err() {
                return;
            }
            continue;
        }
        let another = far.keys().any(|machine| !asked.contains(machine));
        if now >= due || another {
            asked = far.keys().cloned().collect();
            due = now + pace;
            if !tell(Said::Asked(far.clone(), now)) {
                return;
            }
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
    tell: &Arc<impl Fn(Said) -> bool + Send + Sync + 'static>,
) {
    if !asking.begins(&machine) {
        return;
    }
    let (asking, tell) = (Arc::clone(asking), Arc::clone(tell));
    thread::spawn(move || {
        let request = json!({"UsesOn": {"machine": machine, "sessions": sessions}});
        let reply = sprout::asked(&node, &request, PATIENCE);
        let answer = answer(&machine, &sessions, reply.as_ref().ok(), Instant::now());
        asking.ended(&machine, unread(&reply, &answer));
        if !tell(Said::Answered(answer)) {
            asking.gone.store(true, Ordering::Release);
        }
    });
}

#[cfg(test)]
#[path = "uses_far_tests.rs"]
mod tests;
