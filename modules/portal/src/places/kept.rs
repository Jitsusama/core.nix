//! The node's places as a window keeps them: read the first time
//! they are wanted and kept from then on, since he asks for them at
//! a key and the node reads each checkout's manifest to list them.
//!
//! A list that couldn't be read is none kept, so the next asking
//! reads for it again. That is right for Tab and for a start, which
//! he asked, and wrong for each letter he types: a node that doesn't
//! answer is waited on for seconds (`LISTS`), on the one thread that
//! asks in turn, so ten letters queued most of a minute of asks in
//! front of the Tab that would have said why (Joel, 2026-12-11:
//! "there was no completion help of any sort, i was flying
//! blinkd"). A read that failed is therefore said again as it was,
//! unasked, to what he types for a short while after.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use super::Places;

/// How long after a read that failed a letter typed is told the
/// same and nothing is read: longer than the read may take, so a
/// line typed through never queues a second one behind the first.
const SPARED: Duration = Duration::from_secs(10);

/// The node's places once read, and why they last couldn't be.
#[derive(Default)]
pub struct Kept {
    places: RefCell<Option<Places>>,
    /// When a read last failed, and why: none once one is kept.
    failed: RefCell<Option<(Instant, String)>>,
}

impl Kept {
    /// Does `does` with the places, which `read` reads where none
    /// are kept yet, whatever a read a moment ago came to: what Tab
    /// and a start ask.
    ///
    /// # Errors
    ///
    /// Why no places were read, in words for the line.
    pub fn with<Did>(
        &self,
        read: impl FnOnce() -> Result<Places, String>,
        does: impl FnOnce(&Places) -> Did,
    ) -> Result<Did, String> {
        let mut kept = self.places.borrow_mut();
        let places = match kept.take().map_or_else(read, Ok) {
            Ok(places) => places,
            Err(why) => {
                self.failed.replace(Some((Instant::now(), why.clone())));
                return Err(why);
            }
        };
        self.failed.take();
        Ok(does(kept.insert(places)))
    }

    /// Does `does` with the places as `with` does, for a letter he
    /// typed at `now`: one that comes within `SPARED` of a read that
    /// failed is told why that one did, and nothing is read.
    ///
    /// # Errors
    ///
    /// Why no places were read, now or a moment ago, in words for
    /// the line.
    pub fn as_typed<Did>(
        &self,
        now: Instant,
        read: impl FnOnce() -> Result<Places, String>,
        does: impl FnOnce(&Places) -> Did,
    ) -> Result<Did, String> {
        let failed = self.failed.borrow().clone();
        match failed {
            Some((at, why)) if now.saturating_duration_since(at) < SPARED => Err(why),
            _ => self.with(read, does),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{places, unasked};
    use super::*;

    const SILENT: &str = "the node didn't answer";

    fn silent() -> Result<Places, String> {
        Err(SILENT.to_owned())
    }

    fn named(places: &Places) -> String {
        places.said("~/src/core")
    }

    #[test]
    fn places_are_read_once_and_kept_and_read_for_again_where_they_couldn_t_be() {
        let kept = Kept::default();
        // A node that didn't answer leaves none kept.
        assert_eq!(kept.with(silent, named), Err(SILENT.to_owned()));
        let (places, asked) = places(unasked);
        let read = kept.with(|| Ok(places), named);
        assert_eq!(read.as_deref(), Ok("/home/joel/src/core"));
        // Once read they are kept, and nothing reads them again.
        let again = kept.with(|| panic!("the places were read twice"), named);
        assert_eq!(again.as_deref(), Ok("/home/joel/src/core"));
        let asked = asked.lock().expect("what was asked");
        assert_eq!(asked.len(), 1, "the node was asked {asked:?}");
    }

    #[test]
    fn a_letter_typed_after_a_read_that_failed_is_told_so_and_reads_nothing_for_a_while() {
        let kept = Kept::default();
        let unread = || panic!("a letter typed had the node asked again");
        // Nothing failed yet: a letter reads as Tab would.
        assert_eq!(
            kept.as_typed(Instant::now(), silent, named),
            Err(SILENT.to_owned())
        );
        let soon = Instant::now() + SPARED / 2;
        assert_eq!(kept.as_typed(soon, unread, named), Err(SILENT.to_owned()));
        // Tab asks anew all the same, and what it's told is what the
        // letters after it are.
        let slow = || Err("the node was slow".to_owned());
        assert_eq!(kept.with(slow, named), Err("the node was slow".to_owned()));
        let soon = Instant::now() + SPARED / 2;
        assert_eq!(
            kept.as_typed(soon, unread, named),
            Err("the node was slow".to_owned())
        );
        // Past the while, a letter reads again.
        let (read, _asked) = places(unasked);
        let late = Instant::now() + SPARED;
        let found = kept.as_typed(late, || Ok(read), named);
        assert_eq!(found.as_deref(), Ok("/home/joel/src/core"));
    }

    #[test]
    fn places_read_after_a_failure_are_what_a_letter_typed_then_gets() {
        let kept = Kept::default();
        assert_eq!(kept.with(silent, named), Err(SILENT.to_owned()));
        let (read, _asked) = places(unasked);
        assert_eq!(
            kept.with(|| Ok(read), named).as_deref(),
            Ok("/home/joel/src/core")
        );
        // The failure is a moment old still, and no longer true.
        let unread = || panic!("places kept were read again");
        let found = kept.as_typed(Instant::now(), unread, named);
        assert_eq!(found.as_deref(), Ok("/home/joel/src/core"));
    }
}
