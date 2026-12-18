//! How a lane a notice lists is ended from the machine that tells of
//! it, and by which of the cells told.
//!
//! A node ends a hold by its id for the session that runs in it and
//! for the cell its book names the starter, and for no other, so of
//! the cells told that end is offered to the lane's starter alone. A
//! lane's owner is whatever cell its start named, which may be
//! another: it is told the lane ends only itself, and is offered no
//! end its node refuses.

use crate::record::{Session, State};

/// How a lane a notice lists is ended from the machine that tells of
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    /// `mycelium holds HELD end` here ends it.
    ByItsHold,
    /// Only its own ask ends it.
    Itself,
    /// Only its own ask ends it, and the hold its machine names isn't
    /// repeated: something of a hold on the telling machine bears that
    /// id, or that machine can't look, so it can't tell the id from
    /// a hold of its own, which an end asked there by it would end
    /// where one lives.
    ItselfUnnamed,
}

impl Door {
    /// This door as `cell`, one of the cells told of `lane`, is told
    /// it: an end by its hold only where `cell` started the lane and
    /// a session among `sessions` asks as it on `machine`, where the
    /// notice is told ([`asks_as`]).
    pub(super) fn told_to(
        self,
        lane: &Session,
        cell: &str,
        (sessions, machine): (&[Session], &str),
    ) -> Self {
        let started = lane.started_by.as_deref();
        let ends = started.is_some_and(|by| by.eq_ignore_ascii_case(cell));
        match self {
            Self::ByItsHold if !(ends && asks_as(sessions, cell, machine)) => Self::Itself,
            door => door,
        }
    }

    /// How a notice of lanes that end by `doors` closes: on each door
    /// one of them opens and on no other, so a cell whose every lane
    /// ends only itself is told no end by a hold.
    pub(super) fn closing(doors: impl Iterator<Item = Self>) -> &'static str {
        let (mut by_hold, mut itself) = (false, false);
        for door in doors {
            by_hold |= door == Self::ByItsHold;
            itself |= door != Self::ByItsHold;
        }
        match (by_hold, itself) {
            (_, false) => "\nGive each work, or end it with `mycelium holds HELD end`.",
            (false, true) => {
                "\nGive each work, or end it by asking it to run `mycelium holds self end`."
            }
            (true, true) => {
                "\nGive each work, or end it with `mycelium holds HELD end`, or, where it ends \
                 only itself, by asking it to run `mycelium holds self end`."
            }
        }
    }
}

/// Whether a session that runs on `machine` asks its node as `cell`.
/// A node judges an end by the one address its asker's presence lists
/// first, which is the session's address here, whatever others it
/// goes by: a starter renamed is told by the address the book names,
/// which it keeps, and asks by its new one, which the book doesn't
/// name.
fn asks_as(sessions: &[Session], cell: &str, machine: &str) -> bool {
    sessions.iter().any(|one| {
        one.machine == machine
            && matches!(one.state, State::Busy | State::Idle)
            && one.address.eq_ignore_ascii_case(cell)
    })
}
