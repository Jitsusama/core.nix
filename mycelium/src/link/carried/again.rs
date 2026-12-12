//! When a link asks its node again to carry its asks, having asked
//! it once: half a second on where no node took the asking, since
//! such a node is restarting, and slower each time where a node
//! refused it, since it answers the same until what it refused
//! changes.

use std::io;
use std::time::Duration;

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
