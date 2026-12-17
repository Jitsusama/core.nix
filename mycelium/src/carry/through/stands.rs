//! An order that stands through its session's refusal, as the hands
//! that carry it on wait it out.
//!
//! A refusal ends a carry at the look that reads it. A session told
//! until when its order stands keeps the order it refused and goes
//! once nothing holds it, leaving its done file beside the refusal it
//! wrote first. So hands told such an order read no refusal while it
//! stands, and after it only that of a session with no done file
//! written since: the done file is the later word.
//!
//! Whoever asked the order may take it back, and its session is
//! told so. A session takes a kept order up at a look of its own,
//! and one that has taken it up leaves though it reads since that
//! the order was taken back. So a taking back ends the wait only
//! after a while ([`Stands::SETTLE`]), and then only for a session
//! that doesn't say in its presence that the order is in hand.

use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

use jiff::{SignedDuration, Timestamp};

use super::{Refused, Through, left};
use crate::carry::Hands;
use crate::record::Session;

/// An order that stands: until when, and when whoever asked it took
/// it back, where it did.
#[derive(Debug)]
pub struct Stands {
    until: Timestamp,
    /// When it was taken back, in milliseconds, and 0 until it is.
    taken_back: AtomicI64,
    /// Whether these hands said in the log that a refusal is waited
    /// out, which they say once.
    said: AtomicBool,
}

impl Stands {
    /// How long past its time a refusal is still waited out: a
    /// session that takes the order up a moment before its time lets
    /// the turn it is in end first, eight minutes at the most, and
    /// then carries.
    pub const PAST: SignedDuration = SignedDuration::from_mins(10);

    /// How long past its taking back a refusal is still waited out,
    /// whatever its session says: a session that can't watch its
    /// inbox looks at it once a minute, and may take the order up
    /// before it reads that the order was taken back. Its node hears
    /// that it did only once the session has said so.
    pub const SETTLE: SignedDuration = SignedDuration::from_secs(if cfg!(test) { 1 } else { 120 });

    /// An order that stands until `until`.
    #[must_use]
    pub fn until(until: Timestamp) -> Self {
        Self {
            until,
            taken_back: AtomicI64::new(0),
            said: AtomicBool::new(false),
        }
    }

    /// Takes the order back, as of now where it wasn't taken back
    /// before: a refusal of it is waited out [`Self::SETTLE`] more,
    /// and then only that of a session that says it took the order
    /// up.
    pub fn take_back(&self) {
        let now = Timestamp::now().as_millisecond().max(1);
        let _taken_before =
            self.taken_back
                .compare_exchange(0, now, Ordering::Relaxed, Ordering::Relaxed);
    }

    /// Whether a refusal of it is waited out at `now`, whatever its
    /// session says: its time is no further gone than
    /// [`Self::PAST`], and it wasn't taken back, or was no longer
    /// ago than [`Self::SETTLE`].
    #[must_use]
    pub fn waits(&self, now: Timestamp) -> bool {
        let settles = match self.taken_back.load(Ordering::Relaxed) {
            0 => true,
            at => (now - Self::SETTLE).as_millisecond() < at,
        };
        settles && now < self.until + Self::PAST
    }

    /// Whether it was taken back, and its time is no further gone at
    /// `now` than [`Self::PAST`]: a session that says it took the
    /// order up may leave on it yet.
    fn taken_back(&self, now: Timestamp) -> bool {
        self.taken_back.load(Ordering::Relaxed) != 0 && now < self.until + Self::PAST
    }
}

/// Whether `one` says in its presence that a carry ordered of it is
/// in hand: taken, and waited on or under way, as its harness says
/// one from the taking until the session closes or refuses anew.
fn took_up(one: &Session) -> bool {
    let state = one.presence.get("carry").and_then(|said| said.get("state"));
    matches!(
        state.and_then(serde_json::Value::as_str),
        Some("waiting" | "carrying")
    )
}

/// The refusals among `refused`, read by `hands` from their
/// handover for the carry they began, that end the carry now: every
/// one where no order stands (`standing`); none while one does,
/// which the log says once; and once it stands no longer, those of
/// sessions that wrote no done file since. Of an order taken back,
/// those of sessions that say they took it up end nothing either,
/// as their node lists them.
///
/// # Errors
///
/// Where the node doesn't say its sessions, in its words.
pub(super) fn waited_out(
    standing: Option<&Stands>,
    mut refused: Vec<Refused>,
    hands: &mut Through,
) -> Result<Vec<Refused>, String> {
    let Some(standing) = standing else {
        return Ok(refused);
    };
    let now = Timestamp::now();
    if !standing.waits(now) {
        refused.retain(|one| !left(&hands.handover, &one.session, hands.began));
        if standing.taken_back(now) && !refused.is_empty() {
            let sessions = hands.sessions()?;
            let in_hand = |id: &str| sessions.iter().any(|one| one.id == id && took_up(one));
            refused.retain(|one| !in_hand(&one.session));
        }
        return Ok(refused);
    }
    if let Some(one) = refused.first()
        && !standing.taken_back(now)
        && !standing.said.swap(true, Ordering::Relaxed)
    {
        said!(
            "mycelium: {} refused its carry, and its order stands until {}, so the refusal \
             is waited out: {}",
            one.session.escape_debug(),
            standing.until,
            one.why.escape_debug()
        );
    }
    Ok(Vec::new())
}
