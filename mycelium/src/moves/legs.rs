//! The carries of one session to one machine, each by when it was
//! asked and when it ended, so that an arrival's file is read as the
//! carry's it was written for.
//!
//! A session's arrivals on a machine leave one file there, each
//! written over the last, and it names its session and no carry.
//! Two clocks may differ by a minute, so a file is taken from a
//! minute before its carry was asked until a minute after it ended.
//! A session carried to that machine again inside the minute would
//! have its later landing read as the earlier carry's too, and its
//! earlier landing as the later carry's until that one's own file
//! comes. So a file is a carry's only where no other carry of that
//! session to that machine lies nearer the time it is stamped, of
//! the carries this machine holds a line of. A carry whose end
//! wasn't said lies where it was asked: a file stamped after that
//! is nearer it than any carry that ended before.

use std::collections::BTreeMap;

use super::{End, SESSIONS_MOST, began, ended, sound};
use crate::timings::{Act, Carry, Moved};

/// When a carry was asked, and when it ended where its line says.
type Leg = (jiff::Timestamp, Option<jiff::Timestamp>);

/// The quest, the session and the machine gone to that carries of
/// one session to one machine share.
type Key = (String, String, String);

/// The carries read, a session carried a leg.
#[derive(Default)]
pub(super) struct Legs(BTreeMap<Key, Vec<Leg>>);

/// What the carries of `moved`'s session that went where `carry`
/// did are kept under.
fn key(carry: &Carry, moved: &Moved) -> Key {
    let record = &carry.record;
    let to = record.to.clone().unwrap_or_default();
    (record.subject.clone(), moved.session.clone(), to)
}

/// When `carry` was asked of `moved`, its line's own time where it
/// says no asking, and when it ended: none where its line has no
/// time.
fn leg(carry: &Carry, moved: &Moved) -> Option<Leg> {
    let time = |said: &str| said.parse::<jiff::Timestamp>().ok();
    let at = time(&carry.record.at)?;
    let asked = moved.asked.as_deref().and_then(time).unwrap_or(at);
    Some((asked, (ended(carry) != End::Unsaid).then_some(at)))
}

/// How far `at` lies from the carry `(asked, ended)`: no way where
/// it lies inside it.
fn apart((asked, ended): Leg, at: jiff::Timestamp) -> jiff::SignedDuration {
    let ended = ended.map_or(asked, |ended| ended.max(asked));
    if at < asked {
        asked.duration_since(at)
    } else if at > ended {
        at.duration_since(ended)
    } else {
        jiff::SignedDuration::ZERO
    }
}

impl Legs {
    /// Takes what `carry` records among the carries read, a session
    /// of it a leg: nothing of a line that is no carry's, names
    /// anything unplainly or is an order refused.
    pub(super) fn take(&mut self, carry: &Carry) {
        if carry.record.act != Act::Carry || !sound(carry) || !began(carry) {
            return;
        }
        for moved in carry.sessions.iter().take(SESSIONS_MOST) {
            if let Some(leg) = leg(carry, moved) {
                self.0.entry(key(carry, moved)).or_default().push(leg);
            }
        }
    }

    /// Whether a file of `moved`'s arrival stamped `at` is of the
    /// carry `carry` records: no other carry read of that session to
    /// that machine lies nearer `at`. A carry asked at the same
    /// instant is the same one, said by another line.
    pub(super) fn own(&self, carry: &Carry, moved: &Moved, at: jiff::Timestamp) -> bool {
        let Some(own) = leg(carry, moved) else {
            return true;
        };
        let mine = apart(own, at);
        let nearer = |other: &Leg| other.0 != own.0 && apart(*other, at) < mine;
        let others = self.0.get(&key(carry, moved));
        !others.is_some_and(|legs| legs.iter().any(nearer))
    }
}
