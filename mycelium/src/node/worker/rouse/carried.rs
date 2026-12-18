//! The lines a session took on the machine a carry takes it from,
//! as each end of that carry keeps them ([`super`]).
//!
//! A link sends a session's lines after it for an hour, and the
//! node it lands on owes it each one that gives a turn. A session
//! that lands awake is read running and so held to have taken them.
//! One that lands parked is read parked, and would be woken once
//! for a line it took where it was. So the node it leaves says
//! which lines it settled for the session, on the start that brings
//! it in, and the node it lands on settles those before it judges
//! any line against it.

use super::super::super::Shared;
use super::{Kept, held, now_ms};
use crate::link::messages::sent::HELD_FOR;
use crate::store::Store;
use crate::store::folders::sent_since;
use crate::wire::LinesSettled;

impl<S: Store> Shared<S> {
    /// The lines this node settled for `session` that a link may
    /// send after it where it goes: those sent within the hour a
    /// link holds a line back for a session that moves
    /// ([`HELD_FOR`]), oldest first. A line still owed is none of
    /// them. It waits on a look that runs, so it is asked on a
    /// thread that may wait: a carry's own.
    pub(in crate::node) fn settled_for(&self, session: &str) -> LinesSettled {
        let held_for = i64::try_from(HELD_FOR.as_millis()).unwrap_or(i64::MAX);
        let since = now_ms().saturating_sub(held_for);
        let mut kept = held(&self.rousing.kept);
        let settled = kept.record(&self.held).settled_of(session);
        LinesSettled::of(
            settled
                .filter(|line| sent_since(line, since))
                .map(str::to_owned),
        )
    }

    /// Takes `lines` as what the node `session` left settled for
    /// it, to be settled here at the next look, before that look
    /// judges any line against the session
    /// ([`Self::settle_carried`]). What was passed over as the
    /// lines were read is said once, here. Kept apart from what a
    /// look holds, as a line that landed is, since the node's own
    /// thread says it and must wait on no look.
    pub(in crate::node) fn rouse_carried(&self, session: &str, lines: &LinesSettled) {
        if lines.passed_over() > 0 {
            said!(
                "{} arrives parked with {} of the words said settled for it passed over: \
                 each was no line's id, or older than the newest {} a node keeps",
                session.escape_debug(),
                lines.passed_over(),
                crate::wire::SETTLED_MOST
            );
        }
        if self.starts_apart && !lines.lines().is_empty() {
            held(&self.rousing.carried).push((session.to_owned(), lines.lines().to_vec()));
        }
    }

    /// Settles for each session that arrived parked since the last
    /// look the lines the node it left said it took, and owes it
    /// none of them: a look does this before it judges what landed.
    pub(super) fn settle_carried(&self, kept: &mut Kept) {
        for (session, lines) in held(&self.rousing.carried).drain(..) {
            if let Some(owing) = kept.owed.get_mut(&session) {
                owing.lines.retain(|owed| !lines.contains(&owed.id));
            }
            kept.owed.retain(|_, owing| !owing.lines.is_empty());
            for line in &lines {
                kept.record(&self.held).settle(&session, line);
            }
        }
    }
}
