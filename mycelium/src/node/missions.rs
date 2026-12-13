//! What a node's log is told of a mission that is not kept.
//!
//! A session's presence may say a `mission`, and one that is not in
//! its shape leaves its session listed with none: the judging says
//! nothing ([`crate::mesh::mission`]). The node that lists the
//! session says why in its log, once of a session and a way its
//! mission failed, since a presence is written thousands of times in
//! its session's life and judged again at each. What was said is the
//! node's own ([`Told`]), kept beside what its last judgement made of
//! each presence and for as long as the store holds that presence: a
//! session's place goes as its presence does, so a node that runs
//! for weeks is told of the session that fails today. One that comes
//! back failing is told of anew, though no sooner than
//! [`ANEW_AFTER`] from the last line said of it, so a presence that
//! leaves and returns at every reading buys no line at each: for
//! that long and no longer the node keeps the id of a session that
//! left and the ways it was told, apart from the sessions it holds
//! and bounded as they are.

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::KeptSession;
use crate::mesh::mission;
use crate::store::{Presence, Reading};

/// The most sessions a node's log is told of at once ([`Told`]).
const TOLD_MOST: usize = 1024;

/// How long from the last line said of a session before one whose
/// presence went and came back is told of anew, and from the log
/// being told that it is full before a table that had room and
/// filled again says so anew. Ten minutes, the pace a link's log says
/// again what it goes on being owed. It is counted on the clock the
/// node's judgements read, which a case drives.
const ANEW_AFTER: Duration = Duration::from_secs(10 * 60);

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
/// session leaves it as the store lets its presence go
/// ([`Told::looks`]), so it has room again and the next that fails
/// is told; and the log says that it is full again only once it has
/// had room and filled, and no sooner than [`ANEW_AFTER`] from when
/// it last said so, so sessions that take turns leaving a full table
/// buy no line at each turn.
///
/// A session that left is kept apart for [`ANEW_AFTER`] from the last
/// line said of it, [`TOLD_MOST`] of them at the most, and takes no
/// place of a session held: one that comes back within that time
/// takes up what it was told and says nothing of a way it was told,
/// and one that comes back later is told anew. Past that many, those
/// told longest ago are forgotten first, being the nearest to their
/// line anew.
#[derive(Debug, Default)]
pub(super) struct Told(Mutex<Table>);

/// What [`Told`] keeps.
#[derive(Debug, Default)]
struct Table {
    /// What the log was told of each session whose presence the store
    /// holds, by its id.
    of: BTreeMap<String, Said>,
    /// The same of each session whose presence went less than
    /// [`ANEW_AFTER`] from the last line said of it.
    gone: BTreeMap<String, Said>,
    /// Whether a session's mission went unsaid for want of room, with
    /// none made since: every session is looked at again at each
    /// judgement until there is room for it.
    unsaid: bool,
    /// Whether the log was told that no other session's is said, with
    /// no room made since.
    full: bool,
    /// When the log was last told so.
    full_at: Option<Instant>,
}

/// What the log was told of one session.
#[derive(Debug)]
struct Said {
    /// The words of each way its mission failed that the log was told.
    ways: Vec<&'static str>,
    /// When the last of them was said.
    last: Instant,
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
    /// dropped: only where the reading is whole and left no presence's
    /// file out. One that came up short says nothing of the presences
    /// it lacks, and neither does a whole one that read a file still
    /// there as no presence, as one being written again as it was
    /// read: the store has let no presence go that such a reading
    /// lacks, so its session is held as told of. Then the
    /// log is told of each presence that says a mission its session
    /// is listed without, as [`Told`] says. Only a session made again
    /// is looked at, since one that stands was looked at when it was
    /// made; but for a judgement that began with a session's mission
    /// unsaid for want of room, which looks at every one, so a
    /// session that went unsaid is told as soon as there is room.
    pub(super) fn looks(&self, reading: &Reading, judged: &[(Arc<KeptSession>, bool)]) {
        let now = Instant::now();
        let mut told = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let every = told.unsaid;
        if reading.whole && !reading.left_out && !told.of.is_empty() {
            let held: HashSet<&str> = (reading.presences.iter())
                .map(|presence| presence.session.as_str())
                .collect();
            told.keeps(|session| held.contains(session));
        }
        told.forgets(now);
        for (presence, (made, again)) in reading.presences.iter().zip(judged) {
            let listed = made.session.as_ref();
            if (*again || every) && listed.is_some_and(|session| session.mission.is_none()) {
                told.tells(presence, now);
            }
        }
    }
}

impl Table {
    /// Gives back the place of each session told of that `held`
    /// doesn't say the store holds a presence of still, keeping what
    /// it was told apart ([`Self::forgets`]), and knows it has room
    /// where it then keeps fewer than [`TOLD_MOST`].
    fn keeps(&mut self, held: impl Fn(&str) -> bool) {
        let left: Vec<String> = (self.of.keys())
            .filter(|session| !held(session))
            .cloned()
            .collect();
        for session in left {
            if let Some(said) = self.of.remove(&session) {
                self.gone.insert(session, said);
            }
        }
        if self.of.len() < TOLD_MOST {
            self.unsaid = false;
            self.full = false;
        }
    }

    /// Forgets each session that left whose last line is
    /// [`ANEW_AFTER`] old at `now`, and of more than [`TOLD_MOST`] of
    /// them those told longest ago, the first by its id where two were
    /// told at once.
    fn forgets(&mut self, now: Instant) {
        self.gone
            .retain(|_, said| now.saturating_duration_since(said.last) < ANEW_AFTER);
        let over = self.gone.len().saturating_sub(TOLD_MOST);
        if over > 0 {
            let mut oldest: Vec<(Instant, String)> = (self.gone.iter())
                .map(|(session, said)| (said.last, session.clone()))
                .collect();
            oldest.sort();
            for (_, session) in oldest.into_iter().take(over) {
                self.gone.remove(&session);
            }
        }
    }

    /// What the log is to be told at `now` of `presence`, whose
    /// session is listed with no mission: nothing where it says none,
    /// and where it says one that is not kept, what [`Told`] says,
    /// which is kept as told. The mission is judged again here for the
    /// way it failed, and not at all where its session is past those
    /// kept. A session that left and is back takes up what it was
    /// told where that is kept still.
    fn says(&mut self, presence: &Presence, now: Instant) -> Says {
        let Some(said) = presence.body.get("mission") else {
            return Says::Nothing;
        };
        if !self.of.contains_key(&presence.session) {
            if self.of.len() >= TOLD_MOST {
                return self.says_full(now);
            }
            if let Some(back) = self.gone.remove(&presence.session) {
                self.of.insert(presence.session.clone(), back);
            }
        }
        let Err(fault) = mission::read(said) else {
            return Says::Nothing;
        };
        let told = (self.of.entry(presence.session.clone())).or_insert_with(|| Said {
            ways: Vec::new(),
            last: now,
        });
        if told.ways.contains(&fault) {
            return Says::Nothing;
        }
        told.ways.push(fault);
        told.last = now;
        Says::Why(fault)
    }

    /// What the log is to be told at `now` of a session that goes
    /// unsaid for want of room: that the table is full, where it was
    /// not told so since it last had room and [`ANEW_AFTER`] has
    /// passed since it was last told so at all, and else nothing. A
    /// line held back so is said at the first judgement past that
    /// time that finds a session unsaid still.
    fn says_full(&mut self, now: Instant) -> Says {
        self.unsaid = true;
        let waited =
            (self.full_at).is_none_or(|at| now.saturating_duration_since(at) >= ANEW_AFTER);
        if self.full || !waited {
            return Says::Nothing;
        }
        self.full = true;
        self.full_at = Some(now);
        Says::Full
    }

    /// Tells the log what [`Self::says`] says at `now` of `presence`.
    /// The session is named as the log names one where a presence is
    /// kept, by its id, and the way in the judging's own words:
    /// nothing the mission held is said.
    fn tells(&mut self, presence: &Presence, now: Instant) {
        let session = &presence.session;
        match self.says(presence, now) {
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
