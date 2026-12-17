//! What a machine's system says that changes seldom, read once a span
//! and kept between. A node measures its machine at every ask and by
//! each link's end, so a reading that costs the kernel a folder's
//! listing and a file of each entry is made once for all of them.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// One reading, kept for a span from when it ended, by a clock handed
/// in: how far behind some beginning lies, as a clock that never
/// goes back says it.
pub(super) struct KeptFor<Read> {
    span: Duration,
    kept: Mutex<Option<(Duration, Read)>>,
}

impl<Read: Clone> KeptFor<Read> {
    /// A place that keeps a reading for `span` and holds none yet.
    pub(super) const fn new(span: Duration) -> Self {
        Self {
            span,
            kept: Mutex::new(None),
        }
    }

    /// What was read last, where that reading ended less than the
    /// span before what `clock` says, and what `read` finds otherwise,
    /// kept from when it was found where it finds any. So a word is
    /// as old as the span and its own reading's length at the most.
    /// A reading that finds none is kept as nothing and what was kept
    /// before it is let go, so the next ask reads anew.
    ///
    /// One reading is made at a time: an ask that comes while one
    /// reads waits for it, and since the clock is asked once the ask
    /// is let in, it takes what that reading found, where it found
    /// any, however long the reading took. So asks made at once as a
    /// span ends cost one reading and not one each. Behind a reading
    /// that found none each ask reads for itself in turn, so the
    /// last waits for them all, and a reading that never ends holds
    /// every ask after it.
    pub(super) fn or_read(
        &self,
        clock: impl Fn() -> Duration,
        read: impl FnOnce() -> Option<Read>,
    ) -> Option<Read> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((ended, held)) = kept.as_ref()
            && clock().saturating_sub(*ended) < self.span
        {
            return Some(held.clone());
        }
        let found = read();
        *kept = found.clone().map(|found| (clock(), found));
        found
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::TryLockError;
    use std::time::Duration;

    use super::KeptFor;

    const SPAN: Duration = Duration::from_secs(30);

    /// The least a clock tells apart, for an ask just inside a span.
    const SHORT: Duration = Duration::from_nanos(1);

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
        for ask in 0..100 {
            let at = SPAN / 100 * ask;
            assert_eq!(
                kept.or_read(|| at, counted(&reads)),
                Some(1),
                "ask {ask} of a hundred inside the span is said the first reading"
            );
        }
        assert_eq!(reads.get(), 1, "a hundred asks inside the span read once");
    }

    // An ask at the end of a kept reading's span reads anew, and that
    // reading is kept for a span of its own.
    #[test]
    fn a_reading_asked_at_its_spans_end_is_read_anew_and_kept_from_then() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        let asked = [
            (Duration::ZERO, 1, "the first ask reads"),
            (
                SPAN.saturating_sub(SHORT),
                1,
                "an ask just inside the span is said what is kept",
            ),
            (SPAN, 2, "an ask at the span's end reads anew"),
            (
                (SPAN * 2).saturating_sub(SHORT),
                2,
                "the second reading is kept from when it was made",
            ),
            (SPAN * 2, 3, "and read anew at the end of its own span"),
        ];
        for (at, said, why) in asked {
            assert_eq!(kept.or_read(|| at, counted(&reads)), Some(said), "{why}");
        }
    }

    // The span is counted from when a reading ended, not from when it
    // was asked: an ask let in as a reading longer than the span ends
    // takes what it found, where a span counted from the asking would
    // have each such ask read anew, one behind the other.
    #[test]
    fn a_reading_is_kept_from_when_it_ended_and_not_from_when_it_was_asked() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        let clock = Cell::new(Duration::ZERO);
        let long = SPAN + Duration::from_secs(10);
        let slow = || {
            clock.set(clock.get() + long);
            counted(&reads)()
        };
        assert_eq!(
            kept.or_read(|| clock.get(), slow),
            Some(1),
            "the first ask reads, and its reading takes longer than the span"
        );
        let asked = [
            (long, 1, "an ask let in as that reading ends takes it"),
            (
                (long + SPAN).saturating_sub(SHORT),
                1,
                "and it is kept a span from when it ended",
            ),
            (long + SPAN, 2, "an ask a span after it ended reads anew"),
        ];
        for (at, said, why) in asked {
            assert_eq!(kept.or_read(|| at, counted(&reads)), Some(said), "{why}");
        }
    }

    // A reading that found nothing is not kept: the next ask reads
    // anew, at once. Where a kept reading's span is out and the new
    // reading finds nothing, the old one is said no more, to an ask
    // whose clock reads inside its span either.
    #[test]
    fn a_reading_that_found_nothing_is_read_anew_at_the_next_ask() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        let none = || {
            reads.set(reads.get() + 1);
            None::<u32>
        };
        let began = || Duration::ZERO;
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
            kept.or_read(|| SPAN, none),
            None,
            "past the span a reading that finds nothing says nothing, not what was kept"
        );
        assert_eq!(
            kept.or_read(began, counted(&reads)),
            Some(4),
            "what was kept before it is let go: a clock that reads inside the old span reads anew"
        );
    }

    // A clock that reads before the instant a kept reading ended, as
    // none that never goes back does, is inside the span: the ask is
    // said what is kept and nothing is read.
    #[test]
    fn a_clock_that_reads_before_the_kept_reading_ended_is_inside_its_span() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        assert_eq!(
            kept.or_read(|| SPAN * 3, counted(&reads)),
            Some(1),
            "the first ask reads, three spans on"
        );
        assert_eq!(
            kept.or_read(|| Duration::ZERO, counted(&reads)),
            Some(1),
            "a clock that reads before the kept reading's end reads nothing anew"
        );
    }

    // The place is held while a reading is made, so an ask that comes
    // then waits for that reading and makes none of its own; and the
    // clock is asked only once the place is held, so an ask that
    // waited is judged by when it was let in, not by when it came.
    #[test]
    fn a_reading_holds_its_place_while_it_reads_so_one_is_made_at_a_time() {
        let kept = KeptFor::new(SPAN);
        let held = || matches!(kept.kept.try_lock(), Err(TryLockError::WouldBlock));
        let clock = || {
            assert!(held(), "the clock is asked only once the place is held");
            Duration::ZERO
        };
        let found = kept.or_read(clock, || {
            assert!(held(), "the place is held while its reading is made");
            Some(7)
        });
        assert_eq!(found, Some(7), "the reading is made and said");
        assert_eq!(
            kept.or_read(clock, || None),
            Some(7),
            "an ask inside the span asks the clock with the place held, too, and reads nothing"
        );
        assert!(!held(), "the place is free once its reading was said");
    }

    // A reading that panics takes its own ask down and no other: the
    // place is free after it and holds nothing, so the next ask reads.
    #[test]
    fn a_reading_that_panicked_keeps_nothing_and_the_next_ask_reads() {
        let kept = KeptFor::new(SPAN);
        let reads = Cell::new(0);
        let failed = catch_unwind(AssertUnwindSafe(|| {
            kept.or_read(
                || Duration::ZERO,
                || -> Option<u32> { panic!("a reading fails") },
            )
        }));
        assert!(failed.is_err(), "the reading's panic reaches its own ask");
        assert_eq!(
            kept.or_read(|| Duration::ZERO, counted(&reads)),
            Some(1),
            "the ask after a reading that panicked reads, and is said what it found"
        );
    }
}
