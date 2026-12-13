//! How many of a machine's sessions an end tells and keeps, and
//! whether the two machines are workers beside each other, by what
//! each end is taken for.
//!
//! Three of these hold an end back and one opens something to
//! it, and a machine held by its reach is held to a worker's rules and
//! given none of a worker's standing ([`Here::Held`]). So what an
//! end tells ([`Homed::tells_few`], [`Homed::told_as_beside`]) and
//! keeps ([`Homed::keeps_few`]) take a held machine as they take a
//! worker, and what only a worker beside is let ([`Homed::siblings`])
//! never does.

use super::{Here, Homed, There};

impl Homed {
    /// Whether this end tells the other of no more than
    /// [`stubs::MOST_FROM`] of its machine's sessions: it declares itself
    /// a worker, or is held by its reach, and the other end is either
    /// too, or has yet to say its machine, which an end that takes
    /// facts does as the link opens. Never so the end that made this
    /// machine, which is its home whatever it declares, and is told
    /// every session. Those left out of a held machine's telling go
    /// once it is judged one of the person's own, with nothing moved
    /// ([`End::retell`]).
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    /// [`End::retell`]: crate::link::End::retell
    pub(in crate::link) const fn tells_few(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (
                    Here::Worker | Here::Held,
                    There::Unheard | There::Worker | There::Held
                )
            )
    }

    /// Whether this end keeps no more than [`stubs::MOST_FROM`] of the
    /// other end's sessions, whatever it tells: this one declares
    /// itself a worker, or is held by its reach, the other declares
    /// itself a worker, and didn't make this machine. An end that
    /// keeps to this protocol tells no more ([`Self::tells_few`]), so
    /// only one that doesn't is held to it here. Never so of an end
    /// whose machine is held by its reach: nothing asks it again for
    /// what was left out once it is judged one of the person's own,
    /// so each of its sessions is kept as told until then.
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    pub(in crate::link) const fn keeps_few(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (Here::Worker | Here::Held, There::Worker)
            )
    }

    /// Whether the two ends are sibling rooms, as far as each has said:
    /// this machine declares itself a worker, the other end said its
    /// machine declares itself one too, and it didn't make this one.
    /// An end yet to say either is none yet: it may be a lasting
    /// machine, which is told each session whole, where a sibling is
    /// told as far as its own work with them ([`End::as_read`]). A
    /// machine held by its reach is none either, at either end: what
    /// only a worker beside is let is a worker's standing, which a
    /// reach gives no machine.
    ///
    /// [`End::as_read`]: crate::link::End::as_read
    pub(in crate::link) const fn siblings(&self) -> bool {
        !self.made && matches!((self.here, self.there), (Here::Worker, There::Worker))
    }

    /// Whether this end tells the other each session as a worker
    /// beside it reads one ([`End::as_read`]): the two are siblings
    /// ([`Self::siblings`]), or would be but that either is held by
    /// its reach. A held machine is told, and tells, no more than a
    /// worker would, and is told each whole once it is judged one of
    /// the person's own ([`End::retell`]).
    ///
    /// [`End::as_read`]: crate::link::End::as_read
    /// [`End::retell`]: crate::link::End::retell
    pub(in crate::link) const fn told_as_beside(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (Here::Worker | Here::Held, There::Worker | There::Held)
            )
    }
}
