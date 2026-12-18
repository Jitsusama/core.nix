//! A worker's word of a session that still stands through another
//! worker: how long it waits for that one's end, what becomes of it
//! past that, and the word that waits for no end, since the other
//! worker's node told of the session's carry to it.

use crate::link::presence::heard::ended::{ENDS_AFTER, PRESENTS_WITHIN};
use crate::link::{End, LOOK_EVERY, id_said, kept_standing};
use crate::store;
use crate::store::Store;
use serde_json::Value;
use std::time::Duration;

/// Whether `theirs`, the carries the node of the worker `session`
/// stands through told, say the session went to `to` last, and
/// `its`, those the node of `to` told, say no carry of the session
/// since: the newest of theirs that names the session names `to`,
/// and each of `its` that names it is older. A session carried to a
/// worker and back inside the day both tell of has a carry told by
/// each, and only the newer says where it is. A carry of the
/// session that says no time it was ordered at, or one that doesn't
/// read, can't be held against the others, so it lets nothing in.
/// The times are the two workers' own clocks': two that disagree by
/// more than the time between a carry and the carry back read the
/// older as the newer.
fn went_last_to(theirs: &[Value], its: &[Value], session: &str, to: &str) -> bool {
    let names = |carry: &&Value| carry.get("session").and_then(Value::as_str) == Some(session);
    let ordered = |carry: &Value| {
        let at = carry.get("at").and_then(Value::as_str)?;
        at.parse::<jiff::Timestamp>().ok()
    };
    let mut newest = None;
    for carry in theirs.iter().filter(names) {
        let Some(at) = ordered(carry) else {
            return false;
        };
        if newest.is_none_or(|(newer, _)| at > newer) {
            newest = Some((at, carry));
        }
    }
    newest.is_some_and(|(at, carry)| {
        carry.get("to").and_then(Value::as_str) == Some(to)
            && (its.iter().filter(names)).all(|back| ordered(back).is_some_and(|back| back < at))
    })
}

/// How long a worker's presence of a session that stands through
/// another worker waits for that one's end, as a session carried from
/// one to the other does ([`End::moving`]), counted from its first
/// word, since this link can't see when the other worker's link
/// began to hold that end. It sums three spans and two looks, 106 s
/// in all: the 24 s the second worker's word may come before the
/// first says the session ended; the 20 s that end, said, is then
/// held ([`ENDS_AFTER`]); the 60 s it is held again where the
/// first worker's link is made anew inside those and its Have
/// leaves the session unnamed ([`PRESENTS_WITHIN`]); a look for
/// the first worker's link to carry that end out, and one for this
/// link to find it gone. A record held longer from the word
/// outlasts it, as one whose link's Have comes more than 44 s
/// after the word, or whose link is made anew a second time: the
/// presence is let go, said once, and the session is kept through
/// this worker only by a presence said once that record has gone.
pub(in crate::link) const MOVES_WITHIN: Duration = Duration::from_secs(
    24 + ENDS_AFTER.as_secs() + PRESENTS_WITHIN.as_secs() + LOOK_EVERY.as_secs() * 2,
);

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

    /// The other worker `session` stands through by `standing`
    /// ([`Self::moving_from`]) whose node told of the session's
    /// carry to the other end's machine as where it went last
    /// ([`went_last_to`]), at a home node's end of a worker's link.
    /// The session came up on the other end's machine before it
    /// ended where it was, and that worker's end, said, is held a
    /// while for a flap's return ([`Self::ending`]): waited for,
    /// the session read here as on the machine it had left for as
    /// long after every carry. So the other end's word of it waits
    /// for no end: it takes no name the session's own presence
    /// holds ([`Self::taken_names`]), and that presence is let go
    /// for it as it is kept ([`Self::lets_go_moved`]).
    ///
    /// The carries are each worker's own word, kept under its name
    /// only as its link heard them ([`Self::keep_made`]), so the
    /// worker a session stands through alone says which worker
    /// takes it, and none takes another's by its own word. Where
    /// either's can't be read, or no such carry is told, the word
    /// waits as any does.
    pub(in crate::link) fn moved_from(
        &self,
        standing: &[store::Presence],
        session: &str,
    ) -> Option<String> {
        if !self.holds_ends() {
            return None;
        }
        let from = self.moving_from(standing, session)?;
        let theirs = self.store.told_carries_of(&from).ok()?;
        let its = self.store.told_carries_of(&self.other).ok()?;
        went_last_to(&theirs, &its, session, &self.other).then_some(from)
    }

    /// Lets go of the word another worker said of `session`, where
    /// that worker's node told of the session's carry to the other
    /// end's machine ([`Self::moved_from`]) and the store refused
    /// the other end's word of it for that one, and answers whether
    /// it went, for the word to be put again at once. Nothing is
    /// awaited between the two, so no change of presence the store
    /// tells on this thread finds the session standing through
    /// neither; a reader of the folders in another process may.
    ///
    /// The worker it left says the session's end after, over its
    /// own link, which holds that end and carries it out against a
    /// store that keeps the session through that worker no more, so
    /// it ends nothing. A word that worker says of the session
    /// before its end waits on this end's, as any word of a session
    /// standing through another worker does, and goes as its end is
    /// said. Where the carry fails once the session came up here,
    /// the session is kept through that worker again only by a
    /// word it says while such a word may wait
    /// ([`MOVES_WITHIN`]) or once this end's is gone.
    ///
    /// A removal that fails is said once for as long as the word
    /// waits, and the word waits for that worker's end as it did.
    pub(in crate::link) fn lets_go_moved(&mut self, session: &str) -> bool {
        let reading = self.store.reading();
        let Some(from) = self.moved_from(&reading.presences, session) else {
            return false;
        };
        let moved = self.store.presence_moved();
        if let Err(error) = self.store.remove_presence(session, &from) {
            if self.refused_since.first_unlet(session) {
                said!(
                    "{from} told of carrying {} to {}, which spoke for it, and {from}'s \
                     word of it couldn't be let go, so {}'s waits for {from} to say its \
                     end: {error}",
                    id_said(session),
                    self.other,
                    self.other
                );
            }
            return false;
        }
        // A removal that found no word to let go answers as one
        // that let it go, and leaves presence where it was.
        if self.store.presence_moved() == moved {
            return false;
        }
        said!(
            "{from} told of carrying {} to {}, which spoke for it: let go of {from}'s \
             word of it for {}'s",
            id_said(session),
            self.other,
            self.other
        );
        true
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
