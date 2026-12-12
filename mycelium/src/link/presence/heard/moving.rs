//! A worker's word of a session that still stands through another
//! worker: how long it waits for that one's end, and what becomes of
//! it past that.

use crate::link::{End, kept_standing};
use crate::store;
use crate::store::Store;
use serde_json::Value;
use std::time::Duration;

/// How long a worker's presence of a session that stands through
/// another worker waits for that one's end, as a session carried from
/// one to the other does ([`End::moving`]): as long as an end is
/// held and as long again and a few looks more, counted from its
/// first word, since this link can't see when the other worker's
/// link began to hold that end. So a session that comes up on the
/// second worker up to 24 s before the first says it ended is kept.
/// Past it the one that stands is no end being held, and the presence
/// is let go as it was before any waited.
pub(in crate::link) const MOVES_WITHIN: Duration = Duration::from_secs(45);

/// The most sessions whose words wait so, or waited their time out,
/// that a link remembers at once.
const MOST_MOVING: usize = 64;

/// A worker's word of a session that stands through another worker
/// ([`End::moving`]).
pub(in crate::link) struct Moving {
    /// When the worker first spoke for it so.
    came: tokio::time::Instant,
    /// The worker it stood through then.
    machine: String,
    /// Whether it waited its time out and was let go.
    pub(in crate::link) spent: bool,
}

/// Whether a worker's word of a session that stands through another
/// worker still waits for that one's end ([`End::moves_still`]).
pub(in crate::link) enum Moves {
    /// It waits on.
    Waits,
    /// Its time is up as of now.
    Over,
    /// Its time was up before, and said then.
    Spent,
    /// As many wait as a link remembers, so it never waited.
    Full,
}

impl Moves {
    /// Why the word isn't taken, to say, where it is to be said.
    pub(in crate::link) fn why_not(&self) -> Option<String> {
        match self {
            Self::Waits | Self::Spent => None,
            Self::Over => Some(format!(
                "still, {} s after it first did",
                MOVES_WITHIN.as_secs()
            )),
            Self::Full => Some(format!(
                "while {MOST_MOVING} more of its words wait on sessions that do"
            )),
        }
    }
}

impl<S: Store> End<S> {
    /// The other worker `session` stands through by `standing`, where
    /// it does: a session carried from one worker to another stands
    /// so until its end where it was is carried out, which a home node
    /// holds a while ([`Self::ending`]). One standing through a
    /// machine that is no worker is a peer's own, which no worker
    /// speaks for, so it is none.
    pub(in crate::link) fn moving_from(
        &self,
        standing: &[store::Presence],
        session: &str,
    ) -> Option<String> {
        standing.iter().find_map(|presence| {
            let machine = presence.elsewhere.as_deref()?;
            (kept_standing(presence)
                && presence.session == session
                && machine != self.other
                && self.store.is_worker(machine))
            .then(|| machine.to_owned())
        })
    }

    /// Whether `session`'s word, which the worker said while the
    /// session stood through `machine`, another worker, still waits
    /// for that one's end: it does for [`MOVES_WITHIN`] from the first
    /// such word. Past that it is let go by the one asking, and
    /// remembered as spent while the session stands so, so the worker
    /// saying it again starts no new wait and no new line.
    pub(in crate::link) fn moves_still(&mut self, session: &str, machine: &str) -> Moves {
        let stood = self.moving.get(session);
        if stood.is_some_and(|moving| moving.machine != machine) {
            // It stands through another worker now, which is a new move.
            self.moving.remove(session);
        }
        if !self.moving.contains_key(session) && self.moving.len() >= MOST_MOVING {
            // The oldest that waited its time out makes room, said so
            // or not, and where every one still waits this one doesn't.
            let spent = (self.moving.iter())
                .filter(|(_, moving)| moving.spent || moving.came.elapsed() >= MOVES_WITHIN)
                .min_by_key(|(_, moving)| moving.came)
                .map(|(session, _)| session.clone());
            let Some(spent) = spent else {
                return Moves::Full;
            };
            self.moving.remove(&spent);
        }
        let moving = (self.moving.entry(session.to_owned())).or_insert_with(|| Moving {
            came: tokio::time::Instant::now(),
            machine: machine.to_owned(),
            spent: false,
        });
        if moving.spent {
            return Moves::Spent;
        }
        if moving.came.elapsed() < MOVES_WITHIN {
            return Moves::Waits;
        }
        moving.spent = true;
        Moves::Over
    }

    /// Settles `session`'s unkept `word`, whose own id is taken, where
    /// it stands through `from`, another worker, still: it waits on
    /// for that one's end, only so long, and is then let go and said.
    /// That is no pass failed, so none is counted. Where it stands
    /// through none, nothing is done and the answer is false, for the
    /// one asking to say why it isn't taken.
    pub(in crate::link) fn waits_to_move(
        &mut self,
        session: &str,
        word: (Value, Option<Vec<Value>>),
        from: Option<String>,
    ) -> bool {
        let Some(machine) = from else {
            self.moving.remove(session);
            return false;
        };
        let moves = self.moves_still(session, &machine);
        if matches!(moves, Moves::Waits) {
            self.unkept.insert(session.to_owned(), word);
        } else if let Some(why_not) = moves.why_not() {
            said!(
                "{} spoke for {}, which stands through {machine} {why_not}, and it isn't \
                 taken",
                self.other,
                crate::declared::controls_escaped(session)
            );
        }
        true
    }
}
