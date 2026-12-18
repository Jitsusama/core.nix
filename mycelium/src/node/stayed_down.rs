//! What a kept link says of a dial that failed, and of a way that
//! has stayed down.
//!
//! No line says when a dial begins, so a dial that never stood says,
//! after the line that says it failed, how long before that it was
//! dialled, where that is a second or more ([`crate::lines::lasted`]):
//! the second it began is the line's own less those. A link that
//! stood said so of its hello instead, where it is said at all
//! (`link::before_it_stood`), so a dial has one such line.
//!
//! A way whose link dropped is dialled again and again
//! ([`super::linking`]), and each dial that fails is said. A machine
//! that moves between networks fails some at every move, so those
//! lines tell a way that hurts from none: what hurts is a way no link
//! has stood over for minutes while the machine reached others. A
//! machine with no network fails every way at once, and none of them
//! hurts, so a way's time down is counted only while another link
//! this node dialled stands: a dial that fails with none standing
//! starts the count again. Nor is a way down while it is left
//! undialled on purpose: while another way of this node's carries
//! its machine, while it rests on a link that machine dialled, and
//! while it waits on what its way in said, that it turns this machine
//! away or that its machine is stopped, gone or past what pays for
//! it. The count starts again at the dial after any of those
//! ([`Down::dialled`]). The first dial to fail with [`SAID_AFTER`] or
//! more counted says that too, once for each stretch between two
//! links of its own or two such waits, in words a reader of the log
//! finds by their fixed parts ([`FIXED`]). It changes no dial and no
//! wait.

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
    /// none has, when it was first dialled after it was left
    /// undialled on purpose, or when a dial of it last failed with no
    /// other link of this node's standing, whichever is latest.
    since: Instant,
    /// Whether a link stood over it since this node started.
    stood: bool,
    /// Whether this stretch was said.
    said: bool,
    /// Whether its last dial brought up no link that stood and
    /// wasn't said as failed ([`Self::failed`]): a way dialled again
    /// so waited on what its way in said of that dial.
    unsaid: bool,
}

impl Down {
    /// A way dialled from now, no link having stood over it.
    pub(super) fn began() -> Self {
        Self {
            since: Instant::now(),
            stood: false,
            said: false,
            unsaid: false,
        }
    }

    /// Notes that the way is dialled now, having `rested` before it
    /// or not: it gave way to another way that carries its machine,
    /// or rested on a link that machine dialled. Where it did, or
    /// where its last dial ended in a wait on what its way in said,
    /// it was left undialled on purpose, so its count starts again
    /// from now and what it stays down from here is said afresh.
    pub(super) fn dialled(&mut self, rested: bool) {
        if rested || std::mem::take(&mut self.unsaid) {
            self.since = Instant::now();
            self.said = false;
        }
    }

    /// Notes how the dial just made `ended`: where it was `dialled`
    /// and its link stood, however it ended since
    /// ([`link::never_stood`]), the way was up until now, so no
    /// stretch runs and the next is said afresh. Any other dial is
    /// one not yet said as failed.
    pub(super) fn noted(&mut self, dialled: bool, ended: &io::Result<link::Ending>) {
        let stood = dialled && !ended.as_ref().is_err_and(link::never_stood);
        self.unsaid = !stood;
        if stood {
            (self.since, self.stood, self.said) = (Instant::now(), true, false);
        }
    }

    /// Says that the link over `described` failed in `error`, how
    /// long before that it was dialled where the dial `lasted` a
    /// second or more and no link of it stood ([`Self::noted`]), and
    /// that its way has stayed down where it has and this stretch
    /// wasn't said ([`Self::stayed`]). Another link of this node's
    /// stands where its process holds a machine's claim in `store`,
    /// as each link it dialled does while it runs.
    pub(super) fn failed(
        &mut self,
        described: &str,
        (error, lasted): (&io::Error, Duration),
        store: &impl Store,
    ) {
        let never_stood = std::mem::take(&mut self.unsaid);
        said!(
            "the link over {described} failed: {}",
            link::failure_said(error)
        );
        if let Some(lasted) = crate::lines::lasted(lasted).filter(|_| never_stood) {
            said!("the link over {described} was dialled {lasted} before it failed");
        }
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
