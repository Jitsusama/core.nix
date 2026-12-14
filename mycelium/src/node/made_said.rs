//! A make said stopped by its way in, and its booking taken away
//! once what kept it linked ends.

use super::Shared;
use crate::made::Made;
use crate::store::{self, Store};

impl<S: Store> Shared<S> {
    /// Says that `made` is stopped since `at` on `by`
    /// ([`store::stopped`]), as [`Shared::leaves`] says a leaving: only
    /// where no make of the same name was booked at another place since,
    /// and whole under the bookings' lock.
    pub(super) fn stops(&self, made: &Made, at: jiff::Timestamp, by: &str) {
        let inner = self.lock();
        let ours = inner
            .booked
            .get(&made.machine)
            .is_none_or(|(place, _)| *place == made.place);
        if ours && store::stopped(&self.store, &made.machine, at, by) == store::StopSaid::Held {
            said!(
                "{} is said stopped, but another link holds it, so it stays",
                made.machine
            );
        }
        drop(inner);
    }

    /// Takes away `made`'s booking, where the machine of its name is still
    /// booked at its place rather than for a make of the same name since.
    pub(super) fn unbook(&self, made: &Made) {
        let mut inner = self.lock();
        if inner
            .booked
            .get(&made.machine)
            .is_some_and(|(place, _)| *place == made.place)
        {
            inner.booked.remove(&made.machine);
            inner.promised.remove(&made.machine);
            inner.ends.remove(&made.machine);
            self.demand.unbooked(made);
        }
    }
}
