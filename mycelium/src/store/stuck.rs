//! Which sessions a store was told are stuck, kept in memory beside
//! the presences and read with them ([`super::Reading`]).
//!
//! A session's machine's node says that the session is stuck
//! ([`crate::record::stuck`]). A link carries that word beside the
//! session's presence, and the store that keeps the presence keeps
//! the word with it, whole and unread
//! ([`super::Store::put_presence_stuck`]), so whoever reads one
//! reading finds both as they were said together. This machine's
//! node says its own sessions' ([`super::Store::say_stuck`]), for its
//! links to read from the same reading.
//!
//! Nothing of it is written to disk. A node that starts again says
//! its own at its first look, and hears another machine's with the
//! first presence a link brings of the session. A word is kept by
//! who said it: another machine's is read only beside a presence
//! that machine says, and this node's only beside one of this
//! machine's own, so none is read of a session whose presence has
//! gone to another sayer, or has gone.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

use super::Presence;

/// The most another machine's word may be, written as JSON, in bytes.
/// A node's own, with its line of a hundred and twenty characters,
/// comes to under a quarter of it.
pub const MOST: usize = 1024;

/// What each session of a reading is stuck on, by session, each as
/// its machine's node said it.
pub type Said = BTreeMap<String, Arc<Value>>;

/// What another machine last said of a session.
#[derive(Debug)]
struct Far {
    /// The machine that said it.
    by: String,
    /// Its word; none where the word was past [`MOST`], which is
    /// kept so the log says it of the session once and not at each
    /// presence.
    stuck: Option<Arc<Value>>,
}

/// The words a store holds.
#[derive(Debug, Default)]
struct Words {
    /// What this machine's node says of its own sessions.
    own: Said,
    /// What another machine last said of a session it says stuck.
    far: BTreeMap<String, Far>,
}

/// The words a store holds, shared by every copy of it.
#[derive(Debug, Default, Clone)]
pub(super) struct Kept(Arc<Mutex<Words>>);

impl Kept {
    /// Keeps `stuck` as what this machine's node says of `session`,
    /// or that it says nothing where there is none, and answers
    /// whether that differs from what it said before.
    pub(super) fn say_own(&self, session: &str, stuck: Option<&Value>) -> bool {
        let mut words = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(stuck) = stuck else {
            return words.own.remove(session).is_some();
        };
        if words.own.get(session).is_some_and(|was| **was == *stuck) {
            return false;
        }
        words
            .own
            .insert(session.to_owned(), Arc::new(stuck.clone()));
        true
    }

    /// Keeps `stuck` as what `machine` says of `session`, in place of
    /// what any machine said of it before, or that it says nothing
    /// where there is none. One past [`MOST`] bytes as JSON is kept
    /// as none, and the log says so once for as long as the
    /// session's word stays past it. It answers nothing: the put of
    /// the presence it comes with tells whoever watches.
    pub(super) fn say_far(&self, session: &str, machine: &str, stuck: Option<&Value>) {
        let mut words = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(stuck) = stuck else {
            words.far.remove(session);
            return;
        };
        let over = (words.far.get(session)).is_some_and(|was| was.stuck.is_none());
        let size = stuck.to_string().len();
        let kept = (size <= MOST).then(|| Arc::new(stuck.clone()));
        if kept.is_none() && !over {
            said!(
                "{machine} says {session} is stuck in {size} bytes, past the {MOST} kept \
                 of such a word, so its presence is kept without it"
            );
        }
        let by = machine.to_owned();
        words
            .far
            .insert(session.to_owned(), Far { by, stuck: kept });
    }

    /// Forgets what any other machine said of `session`, as its
    /// presence is let go.
    pub(super) fn forget_far(&self, session: &str) {
        let mut words = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        words.far.remove(session);
    }

    /// The word kept of each session `presences` holds, where the one
    /// who said the word is the one whose presence it is: this
    /// machine's node of one of its own, another machine of one it
    /// says.
    pub(super) fn among(&self, presences: &[Presence]) -> Said {
        let words = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if words.own.is_empty() && words.far.is_empty() {
            return Said::new();
        }
        (presences.iter())
            .filter_map(|presence| {
                let stuck = match &presence.elsewhere {
                    None => words.own.get(&presence.session)?,
                    Some(machine) => {
                        let far = words.far.get(&presence.session)?;
                        far.stuck.as_ref().filter(|_| far.by == *machine)?
                    }
                };
                Some((presence.session.clone(), Arc::clone(stuck)))
            })
            .collect()
    }
}
