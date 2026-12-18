//! An end this node asked of a hold elsewhere that went to the link
//! unanswered, noted apart from one that hold's machine took
//! ([`Telling::relayed_end`]): the hold may end there still, so its
//! loss is told to nobody, and may run on, so the cell that sprouted
//! it is told of it with when its end was asked.

use std::io;

use super::Telling;

/// Says where `noted`, the keeping of an end of `held` on `machine`
/// this node relayed, failed: it is held for this node's life.
pub(super) fn said_unkept(noted: io::Result<()>, machine: &str, held: &str) {
    if let Err(error) = noted {
        said!(
            "the end of {} on {} this node relayed can't be kept, so this node started \
             again may tell of it as ended with no end asked: {error}",
            held.escape_debug(),
            machine.escape_debug()
        );
    }
}

impl Telling {
    /// Notes that the end of the hold `held` on `machine` this node
    /// asked at `asked` went to the link to it unanswered; or, of a
    /// lane a carry moved, that the end asked where it stands did,
    /// noted of the machine it began on and the id its sprout was
    /// answered. One that can't be kept is said, and held for this
    /// node's life.
    pub fn asked_end(&self, machine: &str, held: &str, asked: jiff::Timestamp) {
        said_unkept(self.relayed.asked(machine, held, asked), machine, held);
    }

    /// When this node asked the end of the hold `held` on `machine`
    /// that went to the link unanswered, while it keeps that and that
    /// machine has answered no end of the hold since, by this
    /// machine's clock ([`super::Relayed::unanswered`]).
    #[must_use]
    pub fn end_asked(&self, machine: &str, held: &str) -> Option<jiff::Timestamp> {
        (self.relayed).unanswered(machine, held, jiff::Timestamp::now())
    }
}
