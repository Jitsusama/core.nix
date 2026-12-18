//! What sessions use on another machine, asked of that machine's node
//! through this machine's: `{"UsesOn": {"machine", "sessions"}}` at
//! the node's own socket (mycelium's the-daemon-interface.md), which
//! asks the machine once over the link that reaches it now and passes
//! on what came back.
//!
//! Such an ask crosses a link, and the machine asked reads its holds
//! for it, so it is made only while the launcher shows a cell there:
//! that cell's page, or the lens ordered by what each cell uses, which
//! orders every live cell by it (`in_view.rs` says which, and at what
//! pace: a page asks its one machine as often as this machine's node
//! is read, and the lens asks every machine, so each [`LENS_PACE`]).
//! A machine is asked at once as it comes to be shown and no oftener
//! than the pace after, though what shows it went and came back;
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
use crate::uses::{Answer, Failed, Listed, Used};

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

/// How often the lens ordered by what each cell uses asks a machine:
/// it asks every machine with a cell, each of which reads its holds
/// for the answer, and an order needs no fresher figure. Two asks a
/// minute of each, so 66 a minute of 33 machines.
pub const LENS_PACE: Duration = Duration::from_secs(30);

/// How long a machine's last ask is remembered once nothing shows it:
/// past any pace, so one shown again is asked no sooner for that.
const REMEMBERED: Duration = Duration::from_secs(60);

/// The most of a refusal's words that are kept.
const WORDS_MOST: usize = 240;

/// The sessions shown on each other machine, by the machine's name.
pub type Shown = BTreeMap<String, Vec<String>>;

/// What the asker tells its hearer.
#[derive(Debug)]
pub enum Said {
    /// These sessions are asked of from this moment on, and no other,
    /// each machine at this pace.
    Asked(Shown, Instant, Duration),
    /// A machine's node answered, or didn't.
    Answered(Answer),
}

/// What the node's `reply` says the `sessions` asked of use on
/// `machine`, heard at `heard`. A session it left out has no figure
/// there, which is said as one this machine's node lists bare. A
/// refusal is kept in its words, on one line. A reply of neither
/// shape is one not read here, and none is a node that didn't answer
/// in time, until its asker says what became of the ask.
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
    let failed = match (reply, &said, refused) {
        (_, Some(_), _) | (_, _, Some(_)) => None,
        (Some(_), None, None) => Some(Failed::Misshapen),
        (None, None, None) => Some(Failed::Silent),
    };
    Answer {
        machine: machine.to_owned(),
        heard,
        said,
        refused: refused.map(plain),
        failed,
    }
}

/// What the ask of `machine` about `sessions` that `reply` ended says,
/// heard at `heard`. This machine's node failing is said of it, never
/// of the machine it was asked about.
fn ended(
    machine: &str,
    sessions: &[String],
    reply: &Result<Value, sprout::Unanswered>,
    heard: Instant,
) -> Answer {
    let mut answer = answer(machine, sessions, reply.as_ref().ok(), heard);
    if let Err(unanswered) = reply {
        answer.failed = Some(Failed::of(unanswered));
    }
    answer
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

/// The journal's line as an ask of `machine` ends, bringing no figures
/// for `why` where it brought none, after one that ended as `before`
/// says, none where this is the first to end: nothing while each ends
/// as the one before it did.
fn journalled(machine: &str, before: Option<&Option<String>>, why: Option<&str>) -> Option<String> {
    let said = match (before.map(Option::as_deref), why) {
        (Some(before), why) if before == why => return None,
        (_, Some(why)) => format!("is unread: {why}"),
        (None, None) => "is read".to_owned(),
        (Some(_), None) => "is read again".to_owned(),
    };
    Some(format!("agents: what sessions use on {machine} {said}"))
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
    /// changes, since the drawer that says it is seldom open, and once
    /// as its node first answers with figures, since nothing else at
    /// home shows that another machine's node was ever read.
    fn ended(&self, machine: &str, why: Option<String>) {
        let mut unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
        let before = unread.insert(machine.to_owned(), why.clone());
        if let Some(line) = journalled(machine, before.as_ref(), why.as_deref()) {
            eprintln!("{line}");
        }
        drop(unread);
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        out.remove(machine);
    }
}

/// Asks the node at `node` what the sessions `shown` names use on each
/// other machine, at the pace it says beside them: a machine at once
/// as it comes to be named, and again each pace after its last ask,
/// handing `tell` which are asked of and then each answer, until
/// `tell` says its hearer has gone or nothing can wake it any more.
/// `woken` says what is shown may have moved. Its own thread's, and
/// each ask is on a thread of its own, so a machine slow to answer
/// holds up no other.
pub fn ask_while_shown(
    node: &Path,
    woken: &Receiver<()>,
    shown: impl Fn() -> (Shown, Duration),
    tell: impl Fn(Said) -> bool + Send + Sync + 'static,
) {
    let asking = Arc::new(Asking::default());
    let tell = Arc::new(tell);
    // When each machine was last asked, and what was last said asked.
    let mut asked: HashMap<String, Instant> = HashMap::new();
    let mut said = Shown::new();
    while !asking.gone.load(Ordering::Acquire) {
        let (far, pace) = shown();
        let now = Instant::now();
        asked.retain(|_, at| now.saturating_duration_since(*at) < REMEMBERED);
        let owed = |machine: &&String| {
            let last = asked.get(*machine);
            last.is_none_or(|at| now.saturating_duration_since(*at) >= pace)
        };
        let owed: Vec<String> = far.keys().filter(owed).cloned().collect();
        // Said as it changes too, with nothing owed: a cell shown again
        // inside its machine's pace is asked of, and one shown no more
        // is not, from now.
        if !(owed.is_empty() && far == said) {
            if !tell(Said::Asked(far.clone(), now, pace)) {
                return;
            }
            said.clone_from(&far);
        }
        for machine in owed {
            let sessions = far.get(&machine).cloned().unwrap_or_default();
            // One with an ask still out is left until its next pace.
            asked.insert(machine.clone(), now);
            ask(node.to_owned(), machine, sessions, &asking, &tell);
        }
        let next = far.keys().filter_map(|machine| asked.get(machine)).min();
        let ended = match next {
            // Nothing far is shown, so nothing is asked on any beat.
            None => woken.recv().is_err(),
            Some(last) => {
                let wait = (*last + pace).saturating_duration_since(Instant::now());
                woken.recv_timeout(wait) == Err(RecvTimeoutError::Disconnected)
            }
        };
        if ended {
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
        let answer = ended(&machine, &sessions, &reply, Instant::now());
        asking.ended(&machine, unread(&reply, &answer));
        if !tell(Said::Answered(answer)) {
            asking.gone.store(true, Ordering::Release);
        }
    });
}

#[cfg(test)]
#[path = "uses_far_tests.rs"]
mod tests;
