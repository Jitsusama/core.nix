//! How a lane a notice lists is ended from the machine that tells of
//! it, and by which of the cells told.
//!
//! A node ends a hold by its id for the cell its book names the
//! starter and for no other session, so that end is offered to the
//! lane's starter alone. A lane's owner is whatever cell its start
//! named, which may be another: it is told the lane ends only itself,
//! and is offered no end its node refuses.

use crate::record::Session;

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
    /// it: an end by its hold only where `cell` started the lane.
    pub(super) fn told_to(self, lane: &Session, cell: &str) -> Self {
        let started = lane.started_by.as_deref();
        match self {
            Self::ByItsHold if !started.is_some_and(|by| by.eq_ignore_ascii_case(cell)) => {
                Self::Itself
            }
            door => door,
        }
    }
}
