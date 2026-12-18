//! Whether a hold a cell names is a lane that cell sprouted, for the
//! end and the carry it asks of it as the lane's starter.
//!
//! A cell names a lane by the id its sprout was answered, and what
//! it asks of that lane is done only where this node's own book
//! says the lane is that cell's, whatever the ask names:
//!
//! - the hold named is no hold the cell itself runs in;
//! - the book names the cell the starter of the start that landed
//!   as that id, and the hold the cell asks from the one it was
//!   sprouted from ([`Shared::sprouted_whence`]), or one the session
//!   this node began again in that hold stood in before
//!   ([`Shared::came_back_from`]);
//! - and no two sessions on the lane's machine claim the hold,
//!   since the book can't say which of two it started.
//!
//! A cell's address is what the one session in a hold says of
//! itself, and the hold is the kernel's word, so the address alone,
//! said from another hold, is given nothing. Each ask words its own
//! refusal of what fails here ([`Not`]), so an end keeps the words
//! it had and a carry says what it would have done.

use crate::node::Shared;
use crate::record::Session;
use crate::store::Store;

/// The cell that asks, as the node reads it: the hold its process
/// runs in and the address the one session there goes by.
#[derive(Clone, Copy)]
pub(super) struct Cell<'a> {
    /// The hold it asks from.
    pub(super) below: &'a str,
    /// The address its session goes by.
    pub(super) address: &'a str,
}

/// A lane the book says the asking cell sprouted.
pub(super) struct Lane {
    /// The machine its start landed on.
    pub(super) on: String,
    /// The machine and the hold this node hears its session stand in
    /// now, where a carry moved it
    /// ([`super::moved_on::stands_now`]).
    pub(super) moved: Option<(String, String)>,
    /// The sessions this node heard as it judged.
    pub(super) sessions: Vec<Session>,
}

/// Why a hold named is no lane its asker is given anything of.
pub(super) enum Not {
    /// It is the hold the cell itself runs in.
    Own,
    /// The book names no such sprout of the cell's from that hold.
    NoSprout,
    /// More than one session on the machine it landed on claims it:
    /// that machine, and who claims it, for the log.
    Claimed {
        /// The machine the lane landed on.
        on: String,
        /// How many sessions claim it, and the first of them.
        claimants: String,
    },
}

/// The lane held as `held` that `cell` sprouted, by the terms this
/// file opens with, read of one reading of the book.
///
/// # Errors
///
/// Which of them failed ([`Not`]): nothing is said or logged here.
pub(super) fn judged<S: Store>(
    shared: &Shared<S>,
    cell: Cell<'_>,
    held: &str,
) -> Result<Lane, Not> {
    let Cell { below, address } = cell;
    if held == below {
        return Err(Not::Own);
    }
    let booked = shared.starts.starters();
    let its = |on: &String| {
        let whence = || shared.sprouted_whence(&booked, on, held, address);
        (booked.of(on, held)).is_some_and(|one| one.eq_ignore_ascii_case(address))
            && whence().is_some_and(|from| from == below || shared.came_back_from(&from, below))
    };
    let landed = Some(held).filter(|id| crate::hold::is_an_id(id));
    let on = landed
        .and_then(|id| shared.starts.landed_on(id))
        .filter(its)
        .ok_or(Not::NoSprout)?;
    let sessions = shared.lock().state.sessions();
    let alone = booked.but_shared(crate::node::claims(&sessions));
    if alone.of(&on, held).is_none() {
        let claimants = crate::node::claimants(&sessions, &on, held);
        return Err(Not::Claimed { on, claimants });
    }
    let moved = super::moved_on::stands_now(shared, &sessions, (&on, held));
    Ok(Lane {
        on,
        moved,
        sessions,
    })
}
