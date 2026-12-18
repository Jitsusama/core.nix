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
//! node started again holds none, and an order laid with none has
//! the scratch carried whole, which is slower and right.

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

/// The most sessions a pass is kept for at once: past it the one
/// kept longest is forgotten, so a session that ended with no carry
/// holds its place for no longer than that many passes after it.
const KEPT_MOST: usize = 1024;

/// One session's pass that stands whole at a landing.
struct Stood {
    session: String,
    to: String,
    pass: u64,
}

/// The pass that stands whole where each session will land, by its
/// session, the one kept longest first.
#[derive(Default)]
pub(in crate::node) struct StandsAhead(Mutex<VecDeque<Stood>>);

impl StandsAhead {
    /// Keeps that pass `pass` of `session`'s scratch stands whole on
    /// the machine `to`, in the place of whatever was kept of that
    /// session.
    pub(in crate::node) fn keep(&self, session: &str, to: &str, pass: u64) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|one| one.session != session);
        if kept.len() >= KEPT_MOST {
            kept.pop_front();
        }
        kept.push_back(Stood {
            session: session.to_owned(),
            to: to.to_owned(),
            pass,
        });
    }

    /// Forgets what was kept of `session`: no pass of it stands
    /// anywhere that an order may number.
    pub(in crate::node) fn forget(&self, session: &str) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|one| one.session != session);
    }

    /// The pass of `session`'s scratch that stands whole on the
    /// machine `to`: none where none is kept of that session, or
    /// the one kept stands on another machine.
    pub(in crate::node) fn at(&self, session: &str, to: &str) -> Option<u64> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let its = |one: &&Stood| one.session == session && one.to == to;
        kept.iter().find(its).map(|one| one.pass)
    }
}

#[cfg(test)]
mod tests {
    use super::{KEPT_MOST, StandsAhead};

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
            (stands.at("s-1", "tern"), stands.at(&format!("s-{KEPT_MOST}"), "tern")),
            (Some(1), Some(1)),
            "another than the one kept longest was forgotten"
        );
    }
}
