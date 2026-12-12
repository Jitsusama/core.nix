//! Whether a machine is a worker by what it declares, as two
//! questions and never one: is it held to a worker's rules, and is
//! it given a worker's standing. A judge in a node's own process is
//! handed the node's own word, by which the two are one question.

use super::Declared;
use crate::guarded::{Guarded, Guards};

impl Declared {
    /// Whether it is a worker to a judge in its node's own process,
    /// which is handed the node's own word: a node that named its
    /// networks always answers, so held to a worker's rules and given
    /// a worker's standing are one question there.
    #[must_use]
    pub fn is_worker(&self, guards: &Guards) -> bool {
        self.given_as_worker(guards.word())
    }

    /// Whether it is held to a worker's rules: a machine lent or paid
    /// for, which work goes to but which isn't one of the person's
    /// own lasting machines, so nothing but the work is carried
    /// there, or one that reaches a network the judge's node guards.
    /// Where that node gave no answer, any network it reaches may be
    /// one, so it is held ([`Guarded::may_hold`]).
    #[must_use]
    pub fn held_as_worker(&self, guarded: &Guarded) -> bool {
        self.costs_money
            || self.leaves_at.is_some()
            || self.reach.iter().any(|network| guarded.may_hold(network))
    }

    /// Whether it is given a worker's standing, which opens what
    /// only a worker is given: as [`Self::held_as_worker`], but for a
    /// network only where the judge's node said it guards that one
    /// or it is the one the source names, so by no other where that
    /// node gave no answer ([`Guarded::holds`]).
    #[must_use]
    pub fn given_as_worker(&self, guarded: &Guarded) -> bool {
        self.costs_money
            || self.leaves_at.is_some()
            || self.reach.iter().any(|network| guarded.holds(network))
    }
}
