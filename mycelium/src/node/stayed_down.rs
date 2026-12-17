//! What a kept link says of a dial that failed, and of a way that
//! has stayed down.
//!
//! A way whose link dropped is dialled again and again
//! ([`super::linking`]), and each dial that fails is said. A machine
//! that moves between networks fails some at every move, so those
//! lines tell a way that hurts from none: what hurts is a way no link
//! has stood over for minutes while the machine reached others. A
//! machine with no network fails every way at once, and none of them
//! hurts, so a way's time down is counted only while another link
//! this node dialled stands: a dial that fails with none standing
//! starts the count again. The first dial to fail with [`SAID_AFTER`]
//! or more counted says that too, once for each stretch between two
//! links of its own, in words a reader of the log finds by their
//! fixed parts ([`FIXED`]). It changes no dial and no wait.

use std::io;
use std::time::Duration;

use tokio::time::Instant;

use crate::link;
use crate::store::Store;

/// How long a way is dialled with no link standing before its log
/// says it has stayed down.
const SAID_AFTER: Duration = Duration::from_secs(300);

/// The parts of the line a way that has stayed down says that are
/// the same of every way and every count, in the order it holds
/// them: what a reader of the log finds the line by, and what a
/// program that counts such lines holds its pattern equal to.
const FIXED: [&str; 3] = [
    "the link over ",
    " has stayed down ",
    " while another link of this node's stood",
];

/// How long one way has gone with no link standing over it while
/// another link of this node's stood.
pub(super) struct Down {
    /// When its last link stood, when it was first dialled where
    /// none has, or when a dial of it last failed with no other link
    /// of this node's standing, whichever is latest.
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
    /// wasn't said ([`Self::stayed`]). Another link of this node's
    /// stands where its process holds a machine's claim in `store`,
    /// as each link it dialled does while it runs.
    pub(super) fn failed(&mut self, described: &str, error: &io::Error, store: &impl Store) {
        said!(
            "the link over {described} failed: {}",
            link::failure_said(error)
        );
        let beside = !store.claimed_here().is_empty();
        if let Some(stayed) = self.stayed(described, Instant::now(), beside) {
            said!("{stayed}");
        }
    }

    /// What the way `described` says of itself at `now`, once a
    /// stretch. With no other link of this node's standing `beside`
    /// it, nothing, and its count starts again from `now`. With one,
    /// nothing until [`SAID_AFTER`] is counted, and then how many
    /// whole minutes it has stayed down so and whether a link ever
    /// stood over it.
    fn stayed(&mut self, described: &str, now: Instant, beside: bool) -> Option<String> {
        if !beside {
            self.since = now;
            return None;
        }
        let down = now.saturating_duration_since(self.since);
        if self.said || down < SAID_AFTER {
            return None;
        }
        self.said = true;
        let stood = if self.stood {
            "it stood before"
        } else {
            "it hasn't stood since this node started"
        };
        let [over, down_for, while_another] = FIXED;
        Some(format!(
            "{over}{described}{down_for}{} minutes{while_another}: {stood}, and this node goes \
             on dialling it",
            down.as_secs() / 60
        ))
    }
}
