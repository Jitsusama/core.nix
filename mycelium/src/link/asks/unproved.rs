//! What an end nothing proved is told would prove it, where what
//! it asks is refused for want of that.

use crate::link::{ByAWaysLine, Dialled, End};
use crate::store::Store;

impl<S: Store> End<S> {
    /// What would prove the other end, where this node's dial of a
    /// line of the file written from the ways it holds reached it
    /// and nothing proves it ([`Self::proved`]): over one link that
    /// is only ever a way kept that bears out the name the file
    /// gives the line, where the far end said that name and the
    /// link opened waiting on it ([`Self::bear_out`]); a link that
    /// opened with no such name to weigh is told that nothing
    /// proves it while it stands. None of any other end.
    pub(in crate::link) fn waits_on_a_way(&self) -> Option<String> {
        let unproved = !self.proven
            && self.dialled == Dialled::Line
            && matches!(self.by_a_ways_line, ByAWaysLine::Alone(_));
        let (here, other) = (&self.here, &self.other);
        let waits = if self.awaited.is_some() {
            format!("until that file names it {other} and a way {here} keeps bears that name out")
        } else {
            format!(
                "while it stands, since it opened with no name for that line that a way \
                 {here} keeps could bear out"
            )
        };
        unproved.then(|| {
            format!(
                "{here} dialled {other} by a line of the file written from the ways it \
                 holds, whose place alone proves nothing: over this link nothing proves it \
                 {waits}"
            )
        })
    }
}
