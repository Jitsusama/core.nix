//! An arrival weighed before its carry: whether this end would let
//! it, said to the machine that would ask it, with nothing marked, handed
//! on or started.
//!
//! On 10 December 2026 a seat on one room was carried to a room
//! beside it whose launcher took no arrival: the seat was told, ended
//! where it ran, and the start that was to bring it back started
//! nothing. Every step before the telling had judged the carry by
//! what the leaving room knew, and none had asked the room it went
//! to. So the leaving room's node asks this end first
//! ([`super::Frame::Weigh`]), with the very start its carry would
//! ask once the seat has left, and this end judges it by the steps
//! it judges that arrival by when it comes
//! ([`End::arrival_let_by`]): who asks, the command word for word,
//! and whose word lets it. A refusal reaches the asking node while
//! its seat still runs, so the carry is refused there with the seat
//! untouched.
//!
//! What it can't say: that the mark the arrival is let by will be
//! made when it comes, that this machine's node will then place its
//! start, or that the launcher the start runs through makes it a
//! session. The first two are judged again as the arrival is asked;
//! the last the machine declares of itself, which the asking node reads
//! before it asks here.

use super::{End, Unlet};
use crate::store::Store;
use crate::wire::{Response, Start};

/// What a link whose other end never said it weighs an arrival
/// can't do, as its asker is told.
pub(super) const CANNOT: &str = "weigh an arrival before its carry";

/// How many refusals of an arrival weighed an end says in its log
/// while its link stands: the other end chooses how often it asks.
const SAID_AT_MOST: u8 = 4;

impl<S: Store> End<S> {
    /// Answers the other end's ask, numbered `ask`, whether the
    /// arrival `start` asks would be let here as it is asked:
    /// [`Response::Weighed`] where it would, or why not, in the words
    /// the arrival itself would be refused in.
    ///
    /// Only a sibling machine's arrival is weighed
    /// ([`Self::asks_an_arrival`]): the other end is no worker of
    /// this machine's, both said they declare themselves workers,
    /// and the command opens as a carried session's arrival. Every
    /// other start is refused unweighed, since this end would answer
    /// it by other steps than these. One weighed is judged as
    /// [`Self::answer_arrival`] judges one asked, and what that
    /// judging gives is let go: the mark is not made, this machine's
    /// node is handed nothing, and nothing starts. The log says a
    /// refusal, a few while the link stands
    /// ([`SAID_AT_MOST`]), and says nothing of one it would let,
    /// which the arrival's own line says when it comes.
    pub(super) fn weigh(&mut self, ask: u64, start: &Start) {
        let weighed = if self.asks_an_arrival(start) {
            // The mark is let go unmade.
            self.arrival_let_by(start).map(drop)
        } else {
            Err(Unlet::from(
                "only the arrival of a carried session is weighed, and only for a room \
                 beside this one once both have said what they declare"
                    .to_owned(),
            ))
        };
        let reply = weighed.map(|()| Response::Weighed).map_err(|unlet| {
            let Unlet { told: why, kept } = unlet;
            let (machine, here) = (&self.other, &self.here);
            if self.said_refused.weigh < SAID_AT_MOST {
                let besides = kept.map(|kept| format!(", and {kept}")).unwrap_or_default();
                let last = if self.said_refused.weigh + 1 == SAID_AT_MOST {
                    "; no more of these is said while this link stands"
                } else {
                    ""
                };
                said!(
                    "carry: {machine}, a sibling room, asked whether an arrival would be let \
                     here before its carry, and it would not: {why}{besides}{last}"
                );
            }
            format!("{here} would start no arrival for {machine}: {why}")
        });
        if reply.is_err() {
            let said = self.said_refused.weigh.saturating_add(1);
            self.said_refused.weigh = said.min(SAID_AT_MOST);
        }
        // The link outlives this call, so its loop is there to send it.
        let _ = self.answering.send((ask, reply));
    }
}
