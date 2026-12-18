//! The passes over this machine's sessions, made apart from the
//! node's one thread, and which of them judge.
//!
//! A session writes its presence as it works: its step, its footer,
//! what it has used and the lines it pins move many times a minute,
//! and the store tells the node of each write. A judgement lists
//! every hold, reads the book of starts and each row a session
//! returns by, and says whether the machine is at work, so one begun
//! at each such write is most of what a node with many sessions
//! does while nothing it judges by moves.
//!
//! So a telling that moves nothing a judgement reads begins none.
//! A judgement names the words it reads ([`judged_by`]): those a
//! session is made of and its hold found by, asked where they are
//! read ([`mesh::words::read`]). Every other word a session says,
//! one no harness says yet among them, is for whoever watches, and
//! reaches them through the sessions the state holds. A pass asked
//! by nothing but tellings first looks at whether every presence
//! stands as the last judgement kept it or says each word a
//! judgement reads as it did. Where so it sets what the presences
//! say in what was kept and sends that on
//! ([`Shared::passes_words`]): it lists no hold, reads no book, row
//! or queue, and makes no session again from a hold. Such a pass is
//! no judgement. It takes no number, so an ask that waits for a
//! judgement begun after it ([`Shared::judged_anew`]) is answered by
//! none.
//!
//! Anything else judges whole: a presence come or gone, a word a
//! judgement reads moved, whether it lives or where it runs, and
//! every ask that is no telling (the minute, a hold's watch, a join,
//! an ask that waits), since those may move what no presence says.
//! A judgement lists what is held once, and says whether the machine
//! is at work from that listing ([`Shared::holds_work`]).

use std::sync::Arc;
use std::sync::atomic::Ordering;

use serde_json::Value;
use tokio::task::JoinHandle;

use super::{KeptSession, KeptSessions, Reading, Shared};
use crate::mesh;
use crate::record::Session;
use crate::store::{self, Store};

/// The words a session is made of that a pass sets as said: its
/// step and when its presence was written, of which a judgement
/// makes nothing but the session's own `step` and `at`.
const SET_AS_SAID: [&str; 2] = ["at", "step"];

/// The word a judgement reads of a presence beside those a session
/// is made of: the fence its session says it runs in, which the
/// line kept of its hold says after it.
const FENCE: &str = "fence";

/// The words of a presence a judgement reads: those a session is
/// made of and its hold found by ([`mesh::words::read`]), all but
/// [`SET_AS_SAID`], and [`FENCE`]. No other word moves what a
/// judgement makes, so a presence that says these as it did is
/// passed on.
fn judged_by() -> impl Iterator<Item = &'static str> {
    let read = mesh::words::read().iter().copied();
    read.filter(|word| !SET_AS_SAID.contains(word))
        .chain([FENCE])
}

/// Whether the presence that said `was` says in `says` each word a
/// judgement reads ([`judged_by`]) as it said it. One that is no
/// list of words says nothing a pass could pass on.
fn says_as_judged(was: &Value, says: &Value) -> bool {
    let (Some(was), Some(says)) = (was.as_object(), says.as_object()) else {
        return false;
    };
    judged_by().all(|word| was.get(word) == says.get(word))
}

/// What the last judgement `kept` of `presence`, with the words it
/// says for a viewer now and whether those moved: none where it is
/// to be judged, as one that lives or runs otherwise than it did,
/// says a word a judgement reads otherwise, or is a session now and
/// was none.
fn passed(
    kept: &Arc<KeptSession>,
    presence: &store::Presence,
    here: &str,
) -> Option<(Arc<KeptSession>, bool)> {
    let placed = kept.lives == presence.lives
        && kept.elsewhere == presence.elsewhere
        && kept.unreachable_since == presence.unreachable_since;
    if !placed {
        return None;
    }
    if Arc::ptr_eq(&kept.body, &presence.body) {
        return Some((Arc::clone(kept), false));
    }
    if !says_as_judged(&kept.body, &presence.body) {
        return None;
    }
    let session = match (&kept.session, mesh::session(presence, here)) {
        (Some(was), Some(says)) => Some(Session {
            step: says.step,
            at: says.at,
            presence: says.presence,
            ..was.clone()
        }),
        (None, None) => None,
        _ => return None,
    };
    let passed = KeptSession {
        body: Arc::clone(&presence.body),
        lives: kept.lives,
        elsewhere: kept.elsewhere.clone(),
        unreachable_since: kept.unreachable_since,
        holding: kept.holding.clone(),
        book: kept.book.clone(),
        session,
    };
    Some((Arc::new(passed), true))
}

/// What `last`, the last judgement, kept of each of `presences`,
/// with the words each says for a viewer now ([`passed`]): none
/// where no judgement has set the sessions, where a presence came or
/// went, or where any is to be judged.
fn all_passed(
    presences: &[store::Presence],
    last: &KeptSessions,
    here: &str,
) -> Option<Vec<(Arc<KeptSession>, bool)>> {
    if last.set == 0 || presences.len() != last.by_presence.len() {
        return None;
    }
    let passed = |presence: &store::Presence| {
        let kept = last.by_presence.get(&presence.session)?;
        passed(kept, presence, here)
    };
    presences.iter().map(passed).collect()
}

impl<S: Store> Shared<S> {
    /// Judges every session again as [`Shared::sessions_read`] does,
    /// off the node's one thread, then tells `judged` whether what
    /// this machine holds is at work. Its reads open every presence
    /// and what is held, which on a busy disk waits for seconds; the
    /// node's loop, waiting, took no client. One pass runs at a time,
    /// and any number asked while it does become one more after it,
    /// since it reads them all. It answers the pass begun, or none
    /// where one already runs.
    pub(super) fn judge_sessions_apart(&self) -> Option<JoinHandle<()>> {
        // Said before the pass is asked for, so the pass that takes
        // this ask reads it.
        self.judgements.whole.store(true, Ordering::SeqCst);
        self.pass_apart()
    }

    /// Takes in that the store told a presence moved: a pass over
    /// the sessions as [`Self::judge_sessions_apart`] asks one, which
    /// judges only where the presences moved what a judgement reads
    /// and else passes on what they say for a viewer.
    pub(super) fn presence_told(&self) -> Option<JoinHandle<()>> {
        self.pass_apart()
    }

    /// Begins a pass over the sessions unless one runs, which is
    /// asked for one more.
    fn pass_apart(&self) -> Option<JoinHandle<()>> {
        if !self.judging.begin() {
            return None;
        }
        let shared = self.clone();
        Some(tokio::task::spawn_blocking(move || {
            let judging = Reading(&shared.judging);
            loop {
                if !shared.passes_words() {
                    shared.judges_whole();
                }
                if !judging.0.again() {
                    break;
                }
            }
        }))
    }

    /// One judgement of every session, numbered, and its word of
    /// whether this machine is at work. The turns take in what it
    /// listed as held, so one whose hold has ended is over
    /// ([`Self::turns_judged`]).
    fn judges_whole(&self) {
        // Numbered before it reads, so a pass numbered past what an
        // ask saw began reading after that ask.
        let pass = self.judgements.begun.fetch_add(1, Ordering::SeqCst) + 1;
        let held = self.sessions_read();
        self.turns_judged(&held);
        self.judgements.ended.send_replace(pass);
        // A node whose loop has ended keeps nothing awake.
        let _ = self.judged.send(self.holds_work(&held));
    }

    /// Passes on what the presences say for a viewer, where no ask
    /// since the last pass was more than a telling and every
    /// presence stands as the last judgement kept it, those words
    /// aside ([`all_passed`]): whether it did, so that nothing is
    /// left to judge.
    fn passes_words(&self) -> bool {
        if self.judgements.whole.swap(false, Ordering::SeqCst) {
            return false;
        }
        let reading = self.store.reading();
        let last = self.judgements.last();
        let Some(passed) = all_passed(&reading.presences, &last, &self.machine) else {
            return false;
        };
        let lines = last.of_lines.values().cloned().collect();
        self.set_judged(&reading, (passed, lines), &last, None);
        true
    }

    /// Sets the state's sessions to those `judged` holds of
    /// `reading`'s presences, kept from `last`
    /// ([`super::Judgements::set`]), takes what the reading tells of
    /// every session at once, and sends each watch what changed. A
    /// judgement says when it `began`, for a look at what its
    /// sessions are owed; a pass that only passes words on says none.
    pub(super) fn set_judged(
        &self,
        reading: &store::Reading,
        judged: (Vec<(Arc<KeptSession>, bool)>, Vec<Session>),
        last: &KeptSessions,
        began: Option<tokio::time::Instant>,
    ) {
        let twice = self.asks.twice();
        // Read before the sessions are set, while `last` is still the
        // judgement before this one.
        let rows_moved = self.rows_moved(&reading.presences, last);
        let mut inner = self.lock();
        let within = &mut *inner;
        let placing = (
            &mut within.state,
            &within.joins,
            self.machine.as_str(),
            &twice,
        );
        let events = (self.judgements).set(placing, &reading.presences, judged, last);
        self.heard_judged(reading, || within.state.sessions());
        // Said while the sessions it set are still held, so a look
        // at what a machine's sessions are owed reads them with
        // this judgement's word and no other's.
        if let Some(began) = began {
            self.rouse_judging(began, reading);
        }
        // A stub's row is no session judged, so one that came, went
        // or moved is in no event: the watches are told all the same.
        if !events.is_empty() || rows_moved {
            self.said.sessions_moved();
        }
        for event in events {
            inner.send_all(&event);
        }
    }
}
