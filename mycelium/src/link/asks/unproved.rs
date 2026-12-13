//! The words an end nothing proved is told of the proof it wants:
//! those of what would prove one a ways-written line's place alone
//! reached, where there are any (`End::waits_on_a_way`), which each
//! refusal that carries them says for itself, and those of which
//! proof a start wants, where `End::start_refused` says them
//! (`End::wants_proof`).

use super::roads;
use crate::acts::TELLS;
use crate::link::{ByAWaysLine, Dialled, End};
use crate::store::Store;

impl<S: Store> End<S> {
    /// What would prove the other end, where this node's dial of a
    /// line of the file written from the ways it holds reached it,
    /// it is no [`reached::Unheld`], which the ways kept spoke
    /// against as its link opened, until they are judged to no
    /// longer, and nothing proves it ([`Self::proved`]): over one
    /// link that is only ever a way kept that bears out the name
    /// the file gives the line, where the far end said that name
    /// and the link opened waiting on it ([`Self::bear_out`]); a
    /// link that opened with no such name to weigh is told that
    /// nothing proves it while it stands. None of any other end.
    ///
    /// [`reached::Unheld`]: crate::link::reached::Unheld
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

    /// Which proof of the other end is wanting, where it is a worker
    /// beside this one that nothing proved and it asks a start. One
    /// [`Self::waits_on_a_way`] has words for, which a ways-written
    /// line's place alone reached and that is no
    /// [`reached::Unheld`], is told those and no more: what would
    /// prove it over this link, or that nothing does while it
    /// stands. Any other is told what the link lacks, closing by
    /// what a session that meets this tells ([`TELLS`]), as a run
    /// refused for want of the same proof does. Where this node
    /// dialled by a program, or no pinned key let the link in and
    /// no line of its SSH file reached it, no ask of a worker's
    /// lifts that ([`roads::a_session_tells`]). An
    /// [`reached::Unheld`], which the ways kept spoke against as
    /// its link opened, whichever line reached it, is judged again
    /// each minute at the least until they are judged to speak
    /// against it no longer, and a start asked after that goes to
    /// the node over a hand's line, though not over every
    /// ways-written one: so it is told to ask again later, and that
    /// a session refused again tells. It is told only that the ways
    /// speak against it and that this node's log says so, since the
    /// far end may not be the machine it says. One the ways kept
    /// come to speak against while its link stands is no such end:
    /// a way passed on since proves nothing against the machine a
    /// line already reached.
    ///
    /// [`reached::Unheld`]: crate::link::reached::Unheld
    pub(in crate::link) fn wants_proof(&self) -> String {
        if let Some(waits) = self.waits_on_a_way() {
            return waits;
        }
        let (here, other) = (&self.here, &self.other);
        let holds = format!("that {here} holds nothing that proves {other}");
        if self.unheld.is_some() {
            return format!(
                "{here} dialled {other} by a line of its SSH file, and the ways {here} keeps \
                 don't leave it the machine that line reaches, which {here}'s log says and \
                 {here} judges again each minute: ask it again later, and where it is \
                 refused again, {TELLS}, {holds}"
            );
        }
        let wanting = if matches!(self.dialled, Dialled::Program | Dialled::Placed) {
            format!(
                "{here} dialled {other} by a provider's program, which proves no worker beside \
                 it, as a link {other} dials by a key {here}'s key file pins to its name would"
            )
        } else {
            format!(
                "no key {here}'s key file pins to {other}'s name let this link in, and it is \
                 no link {here} dialled by a line of its SSH file"
            )
        };
        format!("{wanting}: {}", roads::a_session_tells("worker", &holds))
    }
}
