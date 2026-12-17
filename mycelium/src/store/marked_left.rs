//! What a node's word that a machine left makes of that machine's
//! record, as a store answers it.
//!
//! A node says a machine left ([`super::Store::mark_left`]) and its
//! store keeps the word in memory, beside a record a link may write
//! over after. So the word is laid on each answer ([`held_left`]), and
//! a store that keeps many records judges by it which machine has left
//! before it copies a record out ([`left_by`]), as a node asks it to
//! of the machines that stay ([`Staying`]).

use std::collections::BTreeSet;

use crate::facts::{Machine, Readiness};

/// What a node asks its store of the other machines that stay
/// ([`super::Store::machines_staying`]).
#[derive(Debug, Clone, Copy)]
pub struct Staying<'a> {
    /// The machines asked of, or every one where none is named: a
    /// node that is told one machine's record moved asks of that one,
    /// and a store that keeps many reads no other for it.
    pub named: Option<&'a BTreeSet<String>>,
    /// The asker's own machine, which it asks nothing of.
    pub but: &'a str,
    /// When it asks: one that has left by then stays no more.
    pub now: jiff::Timestamp,
}

impl Staying<'_> {
    /// Whether `machine` is one asked of that stays, its node having
    /// said it left at `left` where it did.
    #[must_use]
    pub fn keeps(&self, machine: &Machine, left: Option<jiff::Timestamp>) -> bool {
        self.named.is_none_or(|named| named.contains(&machine.name))
            && machine.name != self.but
            && !left_by(machine, left, self.now)
    }
}

/// Has `machine` read as left at `left`, where its node said so
/// ([`super::Store::mark_left`]): its `leaves_at` is then no later than
/// that, whatever its record says. One that declared nothing has no
/// `leaves_at` to say it by, so it reads out of reach instead, as
/// [`super::left()`] leaves it, though its link puts it back as one that
/// takes work: a worker whose release failed may link again declaring
/// nothing.
pub(crate) fn held_left(machine: &mut Machine, left: Option<jiff::Timestamp>) {
    let Some(at) = left else {
        return;
    };
    match machine.declared.as_mut() {
        Some(declared) => {
            declared.leaves_at = Some(declared.leaves_at.map_or(at, |own| own.min(at)));
        }
        None => machine.state = Readiness::Unreachable,
    }
}

/// Whether `machine` has left by `now`, read as [`held_left`] has it
/// read where its node said it left at `left`: by the earlier of that
/// and the `leaves_at` its record says. One that declared nothing has
/// not, whatever its node said.
fn left_by(machine: &Machine, left: Option<jiff::Timestamp>, now: jiff::Timestamp) -> bool {
    let Some(declared) = &machine.declared else {
        return false;
    };
    (declared.leaves_at.into_iter().chain(left)).any(|at| at <= now)
}
