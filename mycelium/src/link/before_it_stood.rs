//! How a link ended before it stood: the other end closed unheard,
//! said nothing in its time, or was turned away as the link began;
//! and what whoever dialled the link reads of how it ended. And how
//! long a hello took to come, which a link that came to stand says
//! of its dial as one that never stood says how long before it
//! failed it was dialled: no line says when a dial begins.

use std::time::Duration;
use std::{fmt, io};

use super::{Hello, takeover};

/// Hears `hello` out, the other end's as a link opens, and answers
/// it with how long that took, by the clock a link's waits run on.
pub(super) async fn timed<T>(
    hello: impl Future<Output = io::Result<T>>,
) -> io::Result<(T, Duration)> {
    let began = tokio::time::Instant::now();
    Ok((hello.await?, began.elapsed()))
}

/// `other`, a hello let in, once the log is told how long `after`
/// its link was dialled it came, where this node `dialled` the link
/// and that is a second or more ([`crate::lines::lasted`]): a line
/// unsaid reads as under a second, and a link that came in says
/// none. The name is said only here, of a hello let in.
pub(super) fn greeted(other: Hello, after: Duration, dialled: bool) -> Hello {
    if let Some(after) = crate::lines::lasted(after).filter(|_| dialled) {
        said!(
            "{} said hello {after} after its link was dialled",
            other.machine
        );
    }
    other
}

/// The other end closed before it said hello, so no link came up, in
/// the words that say how.
#[derive(Debug)]
pub(super) struct ClosedUnheard(pub(super) String);

impl fmt::Display for ClosedUnheard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ClosedUnheard {}

/// The other end said nothing within the time it has to say hello, so no
/// link came up, in the words that say how long.
#[derive(Debug)]
pub(super) struct Unanswered(pub(super) String);

impl fmt::Display for Unanswered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unanswered {}

/// The link was turned away as it began, before it stood: its hello was
/// refused, said another machine than its way in reaches, or its claim
/// to the machine wasn't had, in the words that say which.
#[derive(Debug)]
struct TurnedAway(String);

impl fmt::Display for TurnedAway {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for TurnedAway {}

/// `error`, which ended a link as it began, marked as ending it before
/// it stood ([`never_stood`]); one that says no link came up at all
/// ([`never_up`]) says so already and is left as it is.
pub(super) fn turned_away(error: io::Error) -> io::Error {
    if never_up(&error) {
        return error;
    }
    io::Error::new(error.kind(), TurnedAway(error.to_string()))
}

/// Our hello, written to an end that closed before it was taken, which
/// is a way in that ended before any link came up, as a provider's that
/// says its machine is gone and exits may.
pub(super) fn unheard_write(error: io::Error) -> io::Error {
    if matches!(
        error.kind(),
        io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
    ) {
        let words = format!("the other end closed before our hello was taken: {error}");
        io::Error::new(error.kind(), ClosedUnheard(words))
    } else {
        error
    }
}

/// What a link's failure, `error`, says, each control and format character
/// escaped as [`crate::declared::controls_escaped`] does. It can quote the
/// other end's words, as the exchange's error naming a file it sent does,
/// so a line saying it can't be started or turned by them.
#[must_use]
pub fn failure_said(error: &io::Error) -> String {
    crate::declared::controls_escaped(&error.to_string())
}

/// Whether a link ended in `error` because the other end closed before
/// it said hello, so no link ever came up. Only then is what the way in
/// said its own, as a provider says before it dials, rather than what a
/// machine it reached said once there.
#[must_use]
pub fn closed_unheard(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(<dyn std::error::Error + Send + Sync>::is::<ClosedUnheard>)
}

/// Whether a link ended in `error` before it came up: the other end
/// closed before it said hello, or said nothing within its time to.
#[must_use]
pub fn never_up(error: &io::Error) -> bool {
    closed_unheard(error)
        || error
            .get_ref()
            .is_some_and(<dyn std::error::Error + Send + Sync>::is::<Unanswered>)
}

/// Whether a link ended in `error` before it stood: none came up
/// ([`never_up`]), or the other end answered and the link was turned
/// away as it began, its hello refused or its machine not the one its
/// way in reaches. A link that stood and then failed isn't one.
#[must_use]
pub fn never_stood(error: &io::Error) -> bool {
    never_up(error)
        || error
            .get_ref()
            .is_some_and(<dyn std::error::Error + Send + Sync>::is::<TurnedAway>)
}

/// The machine whose newer link took over the link that ended in
/// `error`, which that link held the claim of here: the far machine's
/// own dial, served here, or another way of this node's to it. None
/// for a link that ended any other way. It is the name the link's own
/// hello was let in by, and what keeps a link up reads it only to
/// rest a dial: a way that keeps no name of the machine it reaches
/// learns from it which machine beside carries itself here.
#[must_use]
pub fn taken_over_by(error: &io::Error) -> Option<&str> {
    takeover::taken_over_by(error)
}
