//! What a kept link says of a dial that failed, and of a way that
//! has stayed down.
//!
//! A way whose link dropped is dialled again and again
//! ([`super::linking`]), and each dial that fails is said. A machine
//! that moves between networks fails some at every move, so those
//! lines tell a way that hurts from none: what hurts is a way no link
//! has stood over for minutes. So the first dial to fail
//! [`SAID_AFTER`] or more after the way's last link stood, or after
//! this node began dialling it where none stood yet, says that too,
//! once for each such stretch, in words a reader of the log finds by
//! `the link over ` and ` has stayed down `. It changes no dial and
//! no wait.

use std::io;
use std::time::Duration;

use tokio::time::Instant;

use crate::link;

/// How long a way is dialled with no link standing before its log
/// says it has stayed down.
const SAID_AFTER: Duration = Duration::from_secs(300);

/// How long one way has gone with no link standing over it.
pub(super) struct Down {
    /// When its last link stood, or when it was first dialled where
    /// none has.
    since: Instant,
    /// Whether a link stood over it since this node started.
    stood: bool,
    /// Whether this stretch was said.
    said: bool,
}

impl Down {
    /// A way dialled from now, no link having stood over it.
    pub(super) fn began() -> Self {
        Self {
            since: Instant::now(),
            stood: false,
            said: false,
        }
    }

    /// Notes how the dial just made `ended`: where it was `dialled`
    /// and its link stood, however it ended since
    /// ([`link::never_stood`]), the way was up until now, so no
    /// stretch runs and the next is said afresh.
    pub(super) fn noted(&mut self, dialled: bool, ended: &io::Result<link::Ending>) {
        if dialled && !ended.as_ref().is_err_and(link::never_stood) {
            *self = Self {
                since: Instant::now(),
                stood: true,
                said: false,
            };
        }
    }

    /// Says that the link over `described` failed in `error`, and
    /// that its way has stayed down where it has and this stretch
    /// wasn't said ([`Self::stayed`]).
    pub(super) fn failed(&mut self, described: &str, error: &io::Error) {
        said!(
            "the link over {described} failed: {}",
            link::failure_said(error)
        );
        if let Some(stayed) = self.stayed(described, Instant::now()) {
            said!("{stayed}");
        }
    }

    /// What the way `described` says of itself at `now`, once a
    /// stretch: nothing until [`SAID_AFTER`] is over since its last
    /// link stood or it was first dialled, and then how many whole
    /// minutes it has stayed down and which of the two it counts
    /// from.
    fn stayed(&mut self, described: &str, now: Instant) -> Option<String> {
        let down = now.saturating_duration_since(self.since);
        if self.said || down < SAID_AFTER {
            return None;
        }
        self.said = true;
        let since = if self.stood {
            "since it last stood"
        } else {
            "and hasn't stood since this node started"
        };
        Some(format!(
            "the link over {described} has stayed down {} minutes {since}, and this node goes \
             on dialling it",
            down.as_secs() / 60
        ))
    }
}
