//! What a machine's system says that changes seldom, read once a span
//! and kept between. A node measures its machine at every ask and by
//! each link's end, so a reading that costs the kernel a folder's
//! listing and a file of each entry is made once for all of them.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// One reading, kept for a span from the instant it was asked at.
pub(super) struct KeptFor<Read> {
    span: Duration,
    kept: Mutex<Option<(Instant, Read)>>,
}

impl<Read: Clone> KeptFor<Read> {
    /// A place that keeps a reading for `span` and holds none yet.
    pub(super) const fn new(span: Duration) -> Self {
        Self {
            span,
            kept: Mutex::new(None),
        }
    }

    /// What was read last, where that was asked less than the span
    /// before `now`, and what `read` finds otherwise, kept from `now`
    /// where it finds any. A reading that finds none is kept as
    /// nothing and what was kept before it is let go, so the next ask
    /// reads anew and none is said a word older than the span. One
    /// reading is made at a time: an ask that comes while one reads
    /// waits for it and takes what it found, so asks made at once as
    /// a span ends cost one reading and not one each.
    pub(super) fn or_read(
        &self,
        now: Instant,
        read: impl FnOnce() -> Option<Read>,
    ) -> Option<Read> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((at, held)) = kept.as_ref()
            && now.saturating_duration_since(*at) < self.span
        {
            return Some(held.clone());
        }
        let found = read();
        *kept = found.clone().map(|found| (now, found));
        found
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::sync::TryLockError;
    use std::time::{Duration, Instant};

    use super::KeptFor;

    const SPAN: Duration = Duration::from_secs(30);

    /// A reader that counts its readings in `reads` and says the count.
    fn counted(reads: &Cell<u32>) -> impl Fn() -> Option<u32> {
        move || {
            reads.set(reads.get() + 1);
            Some(reads.get())
        }
    }

    // However often a reading is asked inside its span it is read
    // once, and each ask is said what that reading found.
    #[test]
    fn a_reading_asked_again_inside_its_span_is_read_once() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        let began = Instant::now();
        for ask in 0..100 {
            let now = began + SPAN / 100 * ask;
            assert_eq!(
                kept.or_read(now, counted(&reads)),
                Some(1),
                "ask {ask} of a hundred inside the span is said the first reading"
            );
        }
        assert_eq!(reads.get(), 1, "a hundred asks inside the span read once");
    }

    // The span is counted from the instant the kept reading was asked
    // at: an ask at its end reads anew, and that reading is kept for a
    // span of its own.
    #[test]
    fn a_reading_asked_at_its_spans_end_is_read_anew_and_kept_from_then() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        let began = Instant::now();
        let short = Duration::from_nanos(1);
        let asked = [
            (Duration::ZERO, 1, "the first ask reads"),
            (
                SPAN.saturating_sub(short),
                1,
                "an ask just inside the span is said what is kept",
            ),
            (SPAN, 2, "an ask at the span's end reads anew"),
            (
                (SPAN * 2).saturating_sub(short),
                2,
                "the second reading is kept from when it was asked",
            ),
            (SPAN * 2, 3, "and read anew at the end of its own span"),
        ];
        for (after, said, why) in asked {
            assert_eq!(
                kept.or_read(began + after, counted(&reads)),
                Some(said),
                "{why}"
            );
        }
    }

    // A reading that found nothing is not kept: the next ask reads
    // anew, at once. Where a kept reading's span is out and the new
    // reading finds nothing, the old one is said no more, to an ask
    // handed an instant inside its span either.
    #[test]
    fn a_reading_that_found_nothing_is_read_anew_at_the_next_ask() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        let began = Instant::now();
        let none = || {
            reads.set(reads.get() + 1);
            None::<u32>
        };
        assert_eq!(
            kept.or_read(began, none),
            None,
            "the first reading finds nothing"
        );
        assert_eq!(
            kept.or_read(began, counted(&reads)),
            Some(2),
            "an ask at the same instant reads anew, since nothing was kept"
        );
        assert_eq!(
            kept.or_read(began + SPAN, none),
            None,
            "past the span a reading that finds nothing says nothing, not what was kept"
        );
        assert_eq!(
            kept.or_read(began, counted(&reads)),
            Some(4),
            "what was kept before it is let go: an ask handed an instant inside the old span reads"
        );
    }

    // Measures are made on threads of their own, so an ask can hand an
    // instant before the one a kept reading was asked at: it is inside
    // the span and is said what is kept.
    #[test]
    fn an_ask_handed_an_instant_before_the_kept_readings_is_said_what_is_kept() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        let earlier = Instant::now();
        assert_eq!(
            kept.or_read(earlier + SPAN * 3, counted(&reads)),
            Some(1),
            "the first ask reads, three spans on"
        );
        assert_eq!(
            kept.or_read(earlier, counted(&reads)),
            Some(1),
            "an instant before the kept reading's own reads nothing anew"
        );
    }

    // The place is held while a reading is made, so an ask that comes
    // then waits for that reading and makes none of its own.
    #[test]
    fn a_reading_holds_its_place_while_it_reads_so_one_is_made_at_a_time() {
        let kept = KeptFor::new(SPAN);
        let found = kept.or_read(Instant::now(), || {
            assert!(
                matches!(kept.kept.try_lock(), Err(TryLockError::WouldBlock)),
                "the place is free while its reading is made, so asks made at once each read"
            );
            Some(7)
        });
        assert_eq!(found, Some(7), "the reading is made and said");
        assert!(
            kept.kept.try_lock().is_ok(),
            "the place is held after its reading was said"
        );
    }
}
