//! Which far ends have each message a link lately spoke of, so the
//! node can tell the sender of one that reached nobody.
//!
//! Each link knows what its own far end has: what it sent there, what
//! came from there and what the far end listed. The node looks across
//! them a minute after it keeps a line for a peer, and a link is a
//! task of its own, so each notes what it knows here, in memory alone
//! as what waited is ([`super::waited`]), shared by every copy of its
//! store. A node that stops keeps none, and tells of no line it kept
//! before.
//!
//! What is kept is bounded three ways. Only a message whose id says
//! it was sent within [`NOTED_WITHIN`] of now, before or after, is
//! noted, so a link catching up, or a far end listing all it holds
//! or ids of a time to come, notes those minutes' and no more. Each is
//! forgotten [`KEPT_FOR`] after it was first noted. And no more than
//! [`MOST`] are kept: past that the oldest goes before its time, and
//! for as long as one so lost could still be asked after, nothing is
//! answered for any, since a line taken as sent nowhere would have
//! its sender told what isn't so.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

/// How long before or after now, in milliseconds, a message's id may
/// say it was sent and still be noted: twice what the node asks
/// after ([`crate::node`] tells of no line stamped further from now),
/// so the two clocks' reading a moment apart leaves none it asks
/// after unnoted. A new link reaches back as long before its other
/// end was last heard, so what goes over it and what is listed to
/// it widen with this.
pub const NOTED_WITHIN: i64 = 10 * 60 * 1000;

/// How long a message's far ends are kept from when it was first
/// noted, well past the minute after which the node asks.
const KEPT_FOR: Duration = Duration::from_secs(15 * 60);

/// The most messages whose far ends are kept at once.
const MOST: usize = 16_384;

/// The far ends that have a message: each machine a link of this
/// node's reaches, and whether that link sent it there, rather than
/// its being held there already, or its being that machine's by a
/// way this node can't see, as a word a worker's link withholds is,
/// bar one said on a machine its node reached as a worker. And each
/// machine a worker named as one its own line goes on to by a link
/// the worker runs itself, noted as sent there on that worker's
/// word alone.
pub type FarEnds = Vec<(String, bool)>;

/// What the links noted, shared by every copy of its store.
#[derive(Debug, Clone, Default)]
pub(super) struct Noted(Arc<Mutex<Notes>>);

#[derive(Debug, Default)]
struct Notes {
    /// The far ends that have each message.
    by_id: HashMap<String, FarEnds>,
    /// When each was first noted, the oldest first.
    order: VecDeque<(Instant, String)>,
    /// When one was last let go before its time, to keep within
    /// [`MOST`].
    overrun: Option<Instant>,
}

impl Notes {
    /// Lets go of what was first noted over [`KEPT_FOR`] before `now`.
    fn forget(&mut self, now: Instant) {
        while (self.order.front())
            .is_some_and(|(noted, _)| now.saturating_duration_since(*noted) >= KEPT_FOR)
        {
            if let Some((_, id)) = self.order.pop_front() {
                self.by_id.remove(&id);
            }
        }
    }
}

impl Noted {
    /// Notes that the far end of the link with `machine` has the
    /// message `id`, `sent` there by that link or held there already,
    /// or sent there by a worker's own link, as that worker said.
    /// One sent stays sent, whatever is noted of it after.
    pub(super) fn note(&self, machine: &str, id: &str, sent: bool) {
        let wall = jiff::Timestamp::now().as_millisecond();
        let near = |sent: i64| sent.abs_diff(wall) <= NOTED_WITHIN.unsigned_abs();
        if !super::folders::sent_at(id).is_some_and(near) {
            return;
        }
        let now = Instant::now();
        let mut notes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        notes.forget(now);
        if let Some(ends) = notes.by_id.get_mut(id) {
            match ends.iter_mut().find(|(has, _)| has == machine) {
                Some(end) => end.1 |= sent,
                None => ends.push((machine.to_owned(), sent)),
            }
            return;
        }
        if notes.by_id.len() >= MOST {
            if let Some((_, oldest)) = notes.order.pop_front() {
                notes.by_id.remove(&oldest);
            }
            notes.overrun = Some(now);
        }
        notes
            .by_id
            .insert(id.to_owned(), vec![(machine.to_owned(), sent)]);
        notes.order.push_back((now, id.to_owned()));
    }

    /// The far ends noted as having the message `id`, none of them
    /// where no link noted one; or nothing, where one noted was let
    /// go before its time and could still be asked after, so what is
    /// kept can't say.
    pub(super) fn has(&self, id: &str) -> Option<FarEnds> {
        let now = Instant::now();
        let mut notes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        notes.forget(now);
        if (notes.overrun).is_some_and(|at| now.saturating_duration_since(at) < KEPT_FOR) {
            return None;
        }
        Some(notes.by_id.get(id).cloned().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An id saying it was sent `ahead` milliseconds after now, apart
    /// from every other by its `tail`.
    fn id_at(ahead: i64, tail: usize) -> String {
        let at = jiff::Timestamp::now().as_millisecond() + ahead;
        format!("{at}-OWN001-1-{tail:08x}")
    }

    // The node asks after no line stamped far from now, on either
    // side, so nothing else need be noted: one stamped well ahead was,
    // and a far end listing ids of the future filled what is kept.
    // The rest holds what the module's opening says of it: one sent
    // stays sent, one stamped long ago isn't noted, each is forgotten
    // in its time, and past the most kept nothing is answered for as
    // long as one lost could be asked after.
    #[tokio::test(start_paused = true)]
    async fn only_what_the_node_asks_after_is_noted_and_kept_within_bounds() {
        let noted = Noted::default();
        let ends = |id: &str| noted.has(id).expect("what is kept can say");
        let minute = 60 * 1000;

        let id = id_at(0, 0);
        noted.note("kestrel", &id, true);
        noted.note("kestrel", &id, false);
        noted.note("osprey", &id, false);
        assert_eq!(
            ends(&id),
            vec![("kestrel".to_owned(), true), ("osprey".to_owned(), false)],
            "one sent stays sent, and each far end is kept once"
        );
        assert!(ends(&id_at(0, 1)).is_empty(), "none where no link noted");

        let near = [
            id_at(minute - NOTED_WITHIN, 2),
            id_at(NOTED_WITHIN - minute, 3),
        ];
        let far = [
            id_at(-NOTED_WITHIN - minute, 4),
            id_at(NOTED_WITHIN + minute, 5),
        ];
        for id in near.iter().chain(&far) {
            noted.note("kestrel", id, true);
        }
        assert!(
            near.iter().all(|id| !ends(id).is_empty()),
            "one stamped within ten minutes of now is noted"
        );
        assert!(ends(&far[0]).is_empty(), "one stamped long ago isn't");
        assert!(ends(&far[1]).is_empty(), "nor one stamped well ahead");

        let nearly = KEPT_FOR.saturating_sub(Duration::from_secs(1));
        tokio::time::advance(nearly).await;
        assert!(!ends(&id).is_empty(), "kept until its time");
        tokio::time::advance(Duration::from_secs(1)).await;
        assert!(ends(&id).is_empty(), "and forgotten at it");

        let most: Vec<String> = (0..=MOST).map(|tail| id_at(0, 10 + tail)).collect();
        for id in &most {
            noted.note("kestrel", id, false);
        }
        assert!(
            noted.has(&most[MOST]).is_none(),
            "past the most kept, nothing is answered for any"
        );
        tokio::time::advance(nearly).await;
        assert!(
            noted.has(&most[MOST]).is_none(),
            "for as long as one lost could be asked after"
        );
        tokio::time::advance(Duration::from_secs(1)).await;
        assert!(noted.has(&most[MOST]).is_some(), "and no longer");
    }
}
