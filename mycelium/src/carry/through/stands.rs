//! An order that stands through its session's refusal, as the hands
//! that carry it on wait it out.
//!
//! A refusal ends a carry at the look that reads it. A session told
//! until when its order stands keeps the order it refused and goes
//! once nothing holds it, leaving its done file beside the refusal it
//! wrote first. So hands told such an order read no refusal while it
//! stands, and after it only that of a session with no done file
//! written since: the done file is the later word.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::{SignedDuration, Timestamp};

use super::{Refused, left};

/// An order that stands: until when, and whether whoever asked it
/// took it back since.
#[derive(Debug)]
pub struct Stands {
    until: Timestamp,
    taken_back: AtomicBool,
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

    /// An order that stands until `until`.
    #[must_use]
    pub fn until(until: Timestamp) -> Self {
        Self {
            until,
            taken_back: AtomicBool::new(false),
            said: AtomicBool::new(false),
        }
    }

    /// Takes the order back: a refusal of it is waited out no more.
    pub fn take_back(&self) {
        self.taken_back.store(true, Ordering::Relaxed);
    }

    /// Whether a refusal of it is waited out at `now`: it wasn't
    /// taken back, and its time is no further gone than
    /// [`Self::PAST`].
    #[must_use]
    pub fn waits(&self, now: Timestamp) -> bool {
        !self.taken_back.load(Ordering::Relaxed) && now < self.until + Self::PAST
    }
}

/// The refusals among `refused`, read from `handover` for a carry
/// begun at `since`, that end the carry now: every one where no
/// order stands (`standing`); none while one does, which the log
/// says once; and once it stands no longer, those of sessions that
/// wrote no done file since.
pub(super) fn waited_out(
    standing: Option<&Stands>,
    mut refused: Vec<Refused>,
    (handover, since): (&Path, Timestamp),
) -> Vec<Refused> {
    let Some(standing) = standing else {
        return refused;
    };
    if !standing.waits(Timestamp::now()) {
        refused.retain(|one| !left(handover, &one.session, since));
        return refused;
    }
    if let Some(one) = refused.first()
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
    Vec::new()
}
