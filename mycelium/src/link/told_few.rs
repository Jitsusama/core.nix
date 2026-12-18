//! How many of a machine's sessions an end tells and keeps, and
//! whether the two machines are workers beside each other, by what
//! each end is taken for.
//!
//! A machine held by its reach is held to a worker's rules and given
//! none of a worker's standing ([`There::Held`]), and what a hold
//! takes comes back when it lifts. So what a worker's end tells
//! ([`Homed::tells_few`], [`Homed::told_as_beside`]) takes a held
//! machine as it takes a worker, since the end tells it whole the
//! moment it is judged one of the person's own, and meanwhile ends
//! nothing it told it and holds for it each line it can't yet
//! have, one whose sayer it is left untold of among them, as many
//! as a link holds so ([`Homed::few_by_a_hold`]); what it keeps
//! ([`Homed::keeps_few`]) and what only a worker beside is let
//! ([`Homed::siblings`]) never do; and an end whose own machine is
//! held ([`Here::Held`]) answers each as one yet to learn what its
//! machine declares does, since what it left out or let go nothing
//! would bring back.

use super::{Here, Homed, There};

impl Homed {
    /// Whether this end tells the other of no more than
    /// [`stubs::MOST_FROM`] of its machine's sessions: it declares itself
    /// a worker, and the other end did too, or is held by its reach,
    /// or has yet to say its machine, which an end that takes facts
    /// does as the link opens. Never so the end that made this
    /// machine, which is its home whatever it declares, and is told
    /// every session. Those left out of a held machine's telling go
    /// once it is judged one of the person's own, with nothing moved
    /// ([`End::retell`]). An end whose own machine is held tells as
    /// one yet to learn what it declares: each session it left out,
    /// and each it told and then said ended, would cost a lasting
    /// machine's sessions their place at the other end for a hold of
    /// a minute.
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    /// [`End::retell`]: crate::link::End::retell
    pub(in crate::link) const fn tells_few(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (Here::Worker, There::Unheard | There::Worker | There::Held)
            )
    }

    /// Whether this end keeps no more than [`stubs::MOST_FROM`] of the
    /// other end's sessions, whatever it tells: both declare themselves
    /// workers, and the other end didn't make this machine. An end that
    /// keeps to this protocol tells no more ([`Self::tells_few`]), so
    /// only one that doesn't is held to it here. Never so where either
    /// machine is held by its reach: nothing asks the other end again
    /// for a session left out, or gives back a lease let go, once the
    /// held one is judged one of the person's own, so each is kept as
    /// told until an answer judges it.
    ///
    /// [`stubs::MOST_FROM`]: crate::link::stubs::MOST_FROM
    pub(in crate::link) const fn keeps_few(&self) -> bool {
        !self.made && matches!((self.here, self.there), (Here::Worker, There::Worker))
    }

    /// Whether the two ends are sibling machines, as far as each has said:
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
    /// ([`Self::siblings`]), or would be but that the other is held
    /// by its reach. A held machine is told no more than a worker
    /// would be, and is told each whole once it is judged one of the
    /// person's own ([`End::retell`]).
    ///
    /// [`End::as_read`]: crate::link::End::as_read
    /// [`End::retell`]: crate::link::End::retell
    pub(in crate::link) const fn told_as_beside(&self) -> bool {
        !self.made
            && matches!(
                (self.here, self.there),
                (Here::Worker, There::Worker | There::Held)
            )
    }

    /// Whether this end tells the other few only for as long as a
    /// reach holds that machine: it declares itself a worker, and the
    /// other, which didn't make it, is held. Such a machine may be
    /// one of the person's own, so a hold keeps for it what a worker
    /// is cut: a session this link already told it keeps its place
    /// there past the few ([`End::fewer`]), and a line it can't
    /// have while it may be a worker is held for it by no hour and
    /// kept for each link after, as many as a link holds so
    /// ([`End::holds_lines_for_a_hold`]), where a worker is told
    /// each such session ended and has each such line held an hour
    /// and kept for no link.
    ///
    /// [`End::fewer`]: crate::link::End::fewer
    /// [`End::holds_lines_for_a_hold`]: crate::link::End::holds_lines_for_a_hold
    pub(in crate::link) const fn few_by_a_hold(&self) -> bool {
        !self.made && matches!((self.here, self.there), (Here::Worker, There::Held))
    }

    /// What the other end is said to be where this end tells it few
    /// of its sessions ([`Self::tells_few`]), for the log: a machine
    /// held by its reach where it is one, since what would have it
    /// told whole is an answer of this end's own node, and another
    /// worker otherwise, one yet to say its machine among them.
    pub(in crate::link) const fn told_few_as(&self) -> &'static str {
        if matches!(self.there, There::Held) {
            "a machine held by its reach"
        } else {
            "another"
        }
    }
}
