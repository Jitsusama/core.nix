//! Where work asked on a worker is held to.

use super::{Guarded, Machine, Need, Work, lasting_reach, names_worker};

/// `work` asked on `here`, as it is to be placed: where `here` is a worker
/// and the work names no worker of `machines`, it stays on `here`, so an
/// agent on a machine lent for its work runs that work where it was lent,
/// never on the person's own machines, which it was never given. Only a
/// need names another worker here: a preference for one by name only
/// ranks, so it lifts no pin, else work would rather a worker with no
/// space could leave for the person's own machines.
#[must_use]
pub fn asked_on(work: &Work, here: &Machine, machines: &[Machine], guarded: &Guarded) -> Work {
    let mut work = work.clone();
    let given =
        |one: &Machine| (one.declared.as_ref()).is_some_and(|said| said.given_as_worker(guarded));
    let names_one = names_worker(&work, &lasting_reach(machines, guarded))
        || work.needs.iter().any(|need| {
            machines
                .iter()
                .any(|one| given(one) && *need == Need::Machine(one.name.clone()))
        });
    if (here.declared.as_ref()).is_some_and(|said| said.held_as_worker(guarded)) && !names_one {
        work.needs.push(Need::Machine(here.name.clone()));
    }
    work
}
