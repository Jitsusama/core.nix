//! What a look last kept for doing nothing, and when: the same
//! reason is kept again only once [`AGAIN`] has passed, so a node
//! that does nothing for hours still says what it saw of late.

use jiff::{SignedDuration, Timestamp};

/// How long after a line is kept for doing nothing before one for
/// the same reason is kept again.
pub(super) const AGAIN: SignedDuration = SignedDuration::from_mins(10);

/// The reason last kept, the doubt it said and whether it said
/// its machine is told to empty.
type Reason = (String, Option<String>, bool);

/// The reason of the last line kept for doing nothing, and when.
#[derive(Debug, Default)]
pub(super) struct Said(Option<(Reason, Timestamp)>);

impl Said {
    /// Whether a line for `why`, saying `doubt` and `emptying`, was
    /// kept within [`AGAIN`] of `now`, either way, so a clock set
    /// back keeps none silent longer; where not, it is kept now.
    pub(super) fn lately(
        &mut self,
        why: &str,
        doubt: Option<&str>,
        emptying: bool,
        now: Timestamp,
    ) -> bool {
        let reason = (why.to_owned(), doubt.map(str::to_owned), emptying);
        let lately = self
            .0
            .as_ref()
            .is_some_and(|(said, at)| *said == reason && now.duration_since(*at).abs() < AGAIN);
        if !lately {
            self.0 = Some((reason, now));
        }
        lately
    }

    /// Notes that a line putting sessions to sleep said `why` no
    /// carry went, with `doubt` and `emptying`, at `now`; a sleep
    /// that says no reason forgets the last.
    pub(super) fn slept(
        &mut self,
        why: Option<&str>,
        doubt: Option<&str>,
        emptying: bool,
        now: Timestamp,
    ) {
        self.0 = why.map(|why| ((why.to_owned(), doubt.map(str::to_owned), emptying), now));
    }
}
