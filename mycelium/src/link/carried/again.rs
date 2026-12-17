//! When a link asks its node again to carry its asks, having asked
//! it once: half a second on where no node holds the asking, be it
//! away, silent or one that carried and hung up, since until it
//! asks again the node reaches its machine through no link and a
//! try costs nothing, and slower each time where a node refused it,
//! since it answers the same until what it refused changes. And it
//! begins no asking once its end let its machine's claim go
//! ([`Left`]).

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// How long a link waits for its node to answer that it carries the
/// link's asks, before it hangs up and asks again: a node that took the
/// call and never answers would otherwise hold the asks for good.
pub(super) const ANSWERED_WITHIN: Duration = Duration::from_secs(5);

/// What a link answers its node for an ask the other machine never
/// answered, its connection there having ended first.
///
/// These words are wire: the node that reads them may be another
/// build than the link that says them, and tells a take or a carry
/// that may have been asked from one refused by them alone, so they
/// change only with a word both read.
pub(super) const DROPPED: &str = "the link dropped before it answered";

/// Whether the end an asking is for let its machine's claim go. A
/// node that proves an end by the claim it holds refuses such an
/// end, which would say so in the log of the machine that dialled
/// it at every hand-on, of a link that only moved. A node that
/// reads no claim of a process, as a Mac's, judges an asking by
/// whose process asks: where it judges such an end the person's,
/// as one an ssh login ran is, or where no person works, it would
/// take the asking in the place of the newer end's. So such an end
/// begins no asking more; one in hand as it leaves runs to its end,
/// and nothing is said of how it ended.
#[derive(Debug, Clone, Default)]
pub(in crate::link) struct Left(Arc<AtomicBool>);

impl Left {
    /// Says the end let its claim go.
    pub(in crate::link) fn leaves(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Returns at once while the end holds its claim, and never
    /// once it let it go: its asking rests there, holding what it
    /// held, until it is dropped with its end.
    pub(super) async fn or_rests(&self) {
        if self.0.load(Ordering::Relaxed) {
            std::future::pending::<()>().await;
        }
    }
}

/// How long a link waits before asking its node again once it can't reach
/// it, as while the node restarts: short, since until it asks again the
/// node reads its machine ready with no link to ask it through, and a
/// missing socket costs nothing to try. A node that refuses the link is
/// asked again slower ([`asked_again_after`]).
pub(super) const ASKED_AGAIN_AFTER: Duration = Duration::from_millis(500);

/// A node's own answer that it carries none of a link's asks, told
/// apart from a node that can't be reached, never answers or hangs up:
/// it answers the same until what it refused changes.
#[derive(Debug)]
pub(super) struct Refused(pub(super) String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refused {}

/// The longest a link waits before it asks again a node that refuses
/// to let it carry: so that a link refused for good costs its node two
/// askings a minute, each with a dialled end's ask of what it guards,
/// and one whose refusal is mended carries within the half minute.
const REFUSED_AGAIN_WITHIN: Duration = Duration::from_secs(30);

/// How long a link waits before it asks its node again, having waited
/// `waited` before the asking that ended as `carried`: twice as long
/// where the node refused it ([`Refused`]), up to
/// [`REFUSED_AGAIN_WITHIN`], since a node that refuses answers the
/// same until what it refused changes, and each asking costs it a
/// connection and a judgement of the process that asks; and
/// [`ASKED_AGAIN_AFTER`] after any other end, a node away, one that
/// never answered and one that carried and hung up among them, since
/// such a node is restarting.
pub(super) fn asked_again_after(waited: Duration, carried: &io::Result<()>) -> Duration {
    if refused(carried) {
        (waited * 2).min(REFUSED_AGAIN_WITHIN)
    } else {
        ASKED_AGAIN_AFTER
    }
}

/// Whether an asking of the node that ended as `carried` was refused
/// by it ([`Refused`]): by a node that is there, then.
pub(super) fn refused(carried: &io::Result<()>) -> bool {
    let why = carried.as_ref().err().and_then(io::Error::get_ref);
    matches!(why, Some(why) if why.is::<Refused>())
}
