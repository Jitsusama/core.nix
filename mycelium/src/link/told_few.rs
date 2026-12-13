//! How many of a machine's sessions an end tells and keeps, and
//! whether the two machines are workers beside each other, by what
//! each end is taken for.

use super::{Here, Homed, There};

impl Homed {
    /// Whether this end tells the other of no more than
    /// [`stubs::MOST_FROM`] of its machine's sessions: it declares itself
    /// a worker, and the other end did too, or has yet to say its
    /// machine, which an end that takes facts does as the link opens.
    /// Never so the end that made this machine, which is its home
    /// whatever it declares, and is told every session.
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    pub(in crate::link) const fn tells_few(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (Here::Worker, There::Unheard | There::Worker)
            )
    }

    /// Whether this end keeps no more than [`stubs::MOST_FROM`] of the
    /// other end's sessions, whatever it tells: both declare themselves
    /// workers, and the other end didn't make this machine. An end that
    /// keeps to this protocol tells no more ([`Self::tells_few`]), so
    /// only one that doesn't is held to it here.
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    pub(in crate::link) const fn keeps_few(&self) -> bool {
        !self.made && matches!((self.here, self.there), (Here::Worker, There::Worker))
    }

    /// Whether the two ends are sibling rooms, as far as each has said:
    /// this machine declares itself a worker, the other end said its
    /// machine declares itself one too, and it didn't make this one.
    /// An end yet to say either is none yet: it may be a lasting
    /// machine, which is told each session whole, where a sibling is
    /// told as far as its own work with them ([`End::as_read`]).
    ///
    /// [`End::as_read`]: crate::link::End::as_read
    pub(in crate::link) const fn siblings(&self) -> bool {
        !self.made && matches!((self.here, self.there), (Here::Worker, There::Worker))
    }
}
