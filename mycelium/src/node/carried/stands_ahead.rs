//! The pass ahead that stands whole where a session will land, as
//! this run of the node took it there: what the node lays on that
//! session's order to carry, so its harness brings only what changed
//! since.
//!
//! A session's scratch is sent ahead of its carry in passes
//! ([`crate::ahead`]), and the carry packs only what changed since
//! the pass its order numbers. That number is this node's own to
//! say, as what the landing takes is: it is kept here only once a
//! pass this node took to its end stands whole at the landing, and
//! is the word of no asker and of no file a session could write. It
//! is forgotten as a later pass of the session begins, since a
//! landing that lays a pass holds its folder at neither; where a
//! pass ends with none standing; and once a carry of the session
//! this node carried on has ended. It is kept in memory alone, so a
//! node started again holds none, and for [`KEPT_FOR`] at the most,
//! since nothing tells this node of a pass the landing came to hold
//! no more; and an order laid with none has the scratch carried
//! whole, which is slower and right.
//!
//! One pass of a session is in hand at a time ([`StandsAhead::begins`]):
//! two that ran together would each bind the landing's folder and
//! the later would be kept, whichever stood. A pass in hand as a
//! carry of its session ends keeps nothing at its own end
//! ([`InHand::keep`]), since what it took went to where the session
//! no longer leaves from.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The most sessions a pass is kept for at once: past it the one
/// kept longest is forgotten, so a session that ended with no carry
/// holds its place for no longer than that many passes after it.
const KEPT_MOST: usize = 1024;

/// For how long a pass kept is said of its session: twelve hours,
/// half the day a landing keeps what a pass left there that nothing
/// wrote to, so no order numbers a pass its landing took away for
/// its age. A session's own carry asks the landing nothing of the
/// pass before its order, so an older number would be this node's
/// word alone.
const KEPT_FOR: Duration = Duration::from_secs(12 * 60 * 60);

/// One session's pass that stands whole at a landing.
struct Stood {
    session: String,
    to: String,
    pass: u64,
    /// When it was kept.
    kept: Instant,
}

/// A session whose pass is in hand.
struct Taken {
    session: String,
    /// Whether what was kept of the session was forgotten since the
    /// pass began, so its end keeps nothing.
    forgotten: bool,
}

/// What is kept of every session's passes.
#[derive(Default)]
struct Kept {
    /// The pass that stands whole where each session will land, the
    /// one kept longest first.
    stood: VecDeque<Stood>,
    /// The sessions a pass is in hand for: as many as passes run at
    /// once, each gone at its pass's end.
    taken: Vec<Taken>,
}

/// The pass that stands whole where each session will land, by its
/// session, and the sessions a pass is in hand for.
#[derive(Default)]
pub(in crate::node) struct StandsAhead(Mutex<Kept>);

/// A pass in hand for a session, until this is dropped: no other of
/// that session begins meanwhile.
pub(in crate::node) struct InHand {
    stands: Arc<StandsAhead>,
    session: String,
}

impl InHand {
    /// Keeps that the pass in hand ended with pass `pass` standing
    /// whole on the machine `to`; nothing where what was kept of its
    /// session was forgotten since it began.
    pub(in crate::node) fn keep(&self, to: &str, pass: u64) {
        let kept = self.stands.kept();
        let its = |one: &&Taken| one.session == self.session;
        let forgotten = kept.taken.iter().find(its).is_none_or(|one| one.forgotten);
        drop(kept);
        if !forgotten {
            self.stands.keep(&self.session, to, pass);
        }
    }
}

impl Drop for InHand {
    fn drop(&mut self) {
        let mut kept = self.stands.kept();
        kept.taken.retain(|one| one.session != self.session);
    }
}

impl StandsAhead {
    /// What is kept, held: by what a holder that panicked left too,
    /// each change to it being whole.
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a pass of `session`, forgetting what was kept of it;
    /// none where one is in hand, with nothing forgotten.
    pub(in crate::node) fn begins(stands: &Arc<Self>, session: &str) -> Option<InHand> {
        let mut kept = stands.kept();
        if kept.taken.iter().any(|one| one.session == session) {
            return None;
        }
        kept.stood.retain(|one| one.session != session);
        kept.taken.push(Taken {
            session: session.to_owned(),
            forgotten: false,
        });
        Some(InHand {
            stands: Arc::clone(stands),
            session: session.to_owned(),
        })
    }

    /// Keeps that pass `pass` of `session`'s scratch stands whole on
    /// the machine `to`, in the place of whatever was kept of that
    /// session.
    pub(in crate::node) fn keep(&self, session: &str, to: &str, pass: u64) {
        let mut kept = self.kept();
        let kept = &mut kept.stood;
        kept.retain(|one| one.session != session);
        if kept.len() >= KEPT_MOST {
            kept.pop_front();
        }
        kept.push_back(Stood {
            session: session.to_owned(),
            to: to.to_owned(),
            pass,
            kept: Instant::now(),
        });
    }

    /// Forgets what was kept of `session`: no pass of it stands
    /// anywhere that an order may number, and one in hand keeps
    /// none at its end.
    pub(in crate::node) fn forget(&self, session: &str) {
        let mut kept = self.kept();
        kept.stood.retain(|one| one.session != session);
        for one in &mut kept.taken {
            one.forgotten |= one.session == session;
        }
    }

    /// The pass of `session`'s scratch that stands whole on the
    /// machine `to`: none where none is kept of that session, the
    /// one kept stands on another machine, or it was kept more than
    /// [`KEPT_FOR`] ago.
    pub(in crate::node) fn at(&self, session: &str, to: &str) -> Option<u64> {
        self.as_of(session, to, Instant::now())
    }

    /// [`Self::at`], read at the time `now`.
    fn as_of(&self, session: &str, to: &str, now: Instant) -> Option<u64> {
        let kept = self.kept();
        let its = |one: &&Stood| one.session == session && one.to == to;
        let fresh = |one: &&Stood| now.saturating_duration_since(one.kept) <= KEPT_FOR;
        kept.stood
            .iter()
            .find(its)
            .filter(fresh)
            .map(|one| one.pass)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use super::{KEPT_FOR, KEPT_MOST, StandsAhead};

    #[test]
    fn a_pass_that_begins_forgets_the_one_kept_and_keeps_its_own_at_its_end() {
        let stands = Arc::new(StandsAhead::default());
        stands.keep("0193-ab", "tern", 3);

        let in_hand = StandsAhead::begins(&stands, "0193-ab").expect("no pass is in hand");

        assert_eq!(
            stands.at("0193-ab", "tern"),
            None,
            "the pass kept is still said while the next is in hand"
        );

        in_hand.keep("tern", 4);

        assert_eq!(
            stands.at("0193-ab", "tern"),
            Some(4),
            "the pass in hand isn't kept at its end"
        );
    }

    #[test]
    fn one_pass_of_a_session_is_in_hand_at_a_time_and_the_next_begins_once_it_ended() {
        let stands = Arc::new(StandsAhead::default());
        let in_hand = StandsAhead::begins(&stands, "0193-ab").expect("no pass is in hand");
        in_hand.keep("tern", 4);

        assert!(
            StandsAhead::begins(&stands, "0193-ab").is_none(),
            "a second pass of a session begins while one is in hand"
        );
        assert_eq!(
            stands.at("0193-ab", "tern"),
            Some(4),
            "a pass refused forgot what the one in hand kept"
        );
        assert!(
            StandsAhead::begins(&stands, "0193-cd").is_some(),
            "a pass of one session holds up another session's"
        );

        drop(in_hand);

        assert!(
            StandsAhead::begins(&stands, "0193-ab").is_some(),
            "no pass begins though the one in hand ended"
        );
    }

    // A carry of the session that ended while its pass was in hand
    // took the session away: the pass went to where it no longer
    // leaves from.
    #[test]
    fn a_pass_in_hand_as_its_session_is_forgotten_keeps_nothing_at_its_end() {
        let stands = Arc::new(StandsAhead::default());
        let in_hand = StandsAhead::begins(&stands, "0193-ab").expect("no pass is in hand");

        stands.forget("0193-ab");
        in_hand.keep("tern", 4);

        assert_eq!(
            stands.at("0193-ab", "tern"),
            None,
            "a pass forgotten while in hand is kept at its end"
        );
    }

    #[test]
    fn a_pass_is_kept_for_its_session_and_its_landing_alone() {
        let stands = StandsAhead::default();

        stands.keep("0193-ab", "tern", 3);

        assert_eq!(
            stands.at("0193-ab", "tern"),
            Some(3),
            "the pass kept isn't said of its session and its landing"
        );
        assert_eq!(
            stands.at("0193-ab", "osprey"),
            None,
            "a pass that stands on tern is said of another machine"
        );
        assert_eq!(
            stands.at("0193-cd", "tern"),
            None,
            "a pass of one session is said of another"
        );
    }

    #[test]
    fn a_later_pass_takes_the_place_of_the_one_kept_and_forgetting_leaves_none() {
        let stands = StandsAhead::default();
        stands.keep("0193-ab", "tern", 3);

        stands.keep("0193-ab", "osprey", 1);

        assert_eq!(
            (stands.at("0193-ab", "tern"), stands.at("0193-ab", "osprey")),
            (None, Some(1)),
            "a session keeps two passes, or the earlier one"
        );

        stands.forget("0193-ab");

        assert_eq!(
            stands.at("0193-ab", "osprey"),
            None,
            "a pass forgotten is still said"
        );
    }

    // A session that ended with no carry is never forgotten by name,
    // so the one kept longest goes once the most are kept.
    #[test]
    fn past_the_most_kept_the_one_kept_longest_is_forgotten() {
        let stands = StandsAhead::default();
        for nth in 0..=KEPT_MOST {
            stands.keep(&format!("s-{nth}"), "tern", 1);
        }

        assert_eq!(
            stands.at("s-0", "tern"),
            None,
            "the first kept stays past the most"
        );
        assert_eq!(
            (
                stands.at("s-1", "tern"),
                stands.at(&format!("s-{KEPT_MOST}"), "tern")
            ),
            (Some(1), Some(1)),
            "another than the one kept longest was forgotten"
        );
    }
    // A session's own carry asks the landing nothing before its
    // order, and nothing tells this node of a pass the landing took
    // away. So a number is said only while it is young: past that
    // the order numbers none and the scratch goes whole.
    #[test]
    fn a_pass_kept_longer_than_it_is_kept_for_is_said_no_more() {
        let stands = StandsAhead::default();
        let before = Instant::now();
        stands.keep("0193-ab", "tern", 3);
        let kept_by = Instant::now();

        assert_eq!(
            stands.as_of("0193-ab", "tern", before + KEPT_FOR),
            Some(3),
            "a pass is said no more before the time it is kept for has passed"
        );
        assert_eq!(
            stands.as_of(
                "0193-ab",
                "tern",
                kept_by + KEPT_FOR + Duration::from_secs(1)
            ),
            None,
            "a pass kept longer than it is kept for is said on an order"
        );
    }
}
