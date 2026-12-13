//! What a node's log is told of a mission that is not kept.
//!
//! A session's presence may say a `mission`, and one that is not in
//! its shape leaves its session listed with none: the judging says
//! nothing ([`crate::mesh::mission`]). The node that lists the
//! session says why in its log, once of a session and a way its
//! mission failed, since a presence is written thousands of times in
//! its session's life and judged again at each. What was said is the
//! node's own ([`Told`]), kept beside what its last judgement made of
//! each presence and for as long as the node holds that presence: a
//! session's goes as its presence does, so one that comes back
//! failing is told of anew, a node that runs for weeks is told of
//! the session that fails today, and nothing a session wrote stays
//! here once it has gone.

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use super::KeptSession;
use crate::mesh::mission;
use crate::store::{Presence, Reading};

/// The most sessions a node's log is told of at once ([`Told`]).
const TOLD_MOST: usize = 1024;

/// What a node's log was told of missions that are not kept: each
/// session told of whose presence the node holds still, by its id,
/// with the words of each way its mission failed. The log is told
/// once of a session and a way: the same session failing the same way
/// again says nothing more, and failing another way says that way
/// once. A node started again tells each once more.
///
/// It keeps [`TOLD_MOST`] sessions and no more, each with as many
/// ways as a mission has words for. While it holds that many, a
/// session not yet told of is neither kept nor told, the log saying
/// once that it is so: a session let go for another would be told
/// again at the next look while its mission still failed, and with
/// more failing than are kept every look would fill the log. A
/// session leaves it as its presence leaves the node
/// ([`Told::looks`]), so it has room again and the next that fails
/// is told; and the log says that it is full again only once it has
/// had room and filled.
#[derive(Debug, Default)]
pub(super) struct Told(Mutex<Table>);

/// What [`Told`] keeps.
#[derive(Debug, Default)]
struct Table {
    /// The ways each session failed that the log was told, by its id.
    of: BTreeMap<String, Vec<&'static str>>,
    /// Whether the log was told that no other session's is said, with
    /// no room made since: a session's mission went unsaid, and is
    /// looked at again at each judgement until there is room for it.
    full: bool,
}

/// What the log is to be told of a mission that is not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    /// Nothing: it was told already, or its session is past those kept.
    Nothing,
    /// Why this one is not kept, in the judging's words.
    Why(&'static str),
    /// That as many sessions as are kept were told of, and no other is.
    Full,
}

impl Told {
    /// Takes in a judgement of the sessions: `reading`, every presence
    /// the node's store read for it, and `judged`, for each of those
    /// in their order, what the judgement made of it, with the session
    /// that is where it is one, and whether it made it again.
    ///
    /// First each session told of whose presence the reading holds no
    /// more is let go, since its session ended or its presence was
    /// dropped; only where the reading is whole, as one that came up
    /// short says nothing of the presences it leaves out. Then the
    /// log is told of each presence that says a mission its session
    /// is listed without, as [`Told`] says. Only a session made again
    /// is looked at, since one that stands was looked at when it was
    /// made; but for a judgement that began with the log told that no
    /// other session's is said, which looks at every one, so a
    /// session that went unsaid is told as soon as there is room.
    pub(super) fn looks(&self, reading: &Reading, judged: &[(Arc<KeptSession>, bool)]) {
        let mut told = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let every = told.full;
        if reading.whole && !told.of.is_empty() {
            let held: HashSet<&str> = (reading.presences.iter())
                .map(|presence| presence.session.as_str())
                .collect();
            told.keeps(|session| held.contains(session));
        }
        for (presence, (made, again)) in reading.presences.iter().zip(judged) {
            let listed = made.session.as_ref();
            if (*again || every) && listed.is_some_and(|session| session.mission.is_none()) {
                told.tells(presence);
            }
        }
    }
}

impl Table {
    /// Lets go of each session told of that `held` doesn't say the
    /// node holds a presence of still, and knows it has room where it
    /// then keeps fewer than [`TOLD_MOST`].
    fn keeps(&mut self, held: impl Fn(&str) -> bool) {
        self.of.retain(|session, _| held(session));
        if self.of.len() < TOLD_MOST {
            self.full = false;
        }
    }

    /// What the log is to be told now of `presence`, whose session is
    /// listed with no mission: nothing where it says none, and where
    /// it says one that is not kept, what [`Told`] says, which is
    /// kept as told. The mission is judged again here for the way it
    /// failed, and not at all where its session is past those kept.
    fn says(&mut self, presence: &Presence) -> Says {
        let Some(said) = presence.body.get("mission") else {
            return Says::Nothing;
        };
        if !self.of.contains_key(&presence.session) && self.of.len() >= TOLD_MOST {
            let told = std::mem::replace(&mut self.full, true);
            return if told { Says::Nothing } else { Says::Full };
        }
        let Err(fault) = mission::read(said) else {
            return Says::Nothing;
        };
        let told = self.of.entry(presence.session.clone()).or_default();
        if told.contains(&fault) {
            return Says::Nothing;
        }
        told.push(fault);
        Says::Why(fault)
    }

    /// Tells the log what [`Self::says`] says of `presence`. The
    /// session is named as the log names one where a presence is
    /// kept, by its id, and the way in the judging's own words:
    /// nothing the mission held is said.
    fn tells(&mut self, presence: &Presence) {
        let session = &presence.session;
        match self.says(presence) {
            Says::Nothing => {}
            Says::Why(fault) => said!(
                "the presence of {session} says a mission that is not kept, so its session \
                 is listed with none: {fault}"
            ),
            Says::Full => said!(
                "{TOLD_MOST} sessions' presences say a mission that is not kept, as many as \
                 this node keeps to say each once, so it says no other session's until one \
                 of those presences goes"
            ),
        }
    }
}
