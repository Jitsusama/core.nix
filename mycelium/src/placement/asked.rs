//! Where work asked on a worker is held to.

use super::{CORDONED, Guarded, Machine, Need, Work, lasting_reach, names_worker};
use crate::declared::{Declared, Effect};

/// `work` asked on `here`, as it is to be placed: where `here` is a worker
/// and the work names no worker of `machines`, it stays on `here`, so an
/// agent on a machine lent for its work runs that work where it was lent,
/// never on the person's own machines, which it was never given. Only a
/// need names another worker here: a preference for one by name only
/// ranks, so it lifts no pin, else work would rather a worker with no
/// space could leave for the person's own machines. One of those is
/// named past the pin: the machine `here`'s node says made it, where
/// a need names it, as a lane a session on a worker sprouts there
/// does. What a worker begins there is that machine's own end of the
/// link's to judge ([`crate::link`]), which takes that lane alone.
///
/// Where `here` is a cloud machine being emptied ([`emptied_for`]), the
/// work is held to the cloud machines instead: pinned it would be
/// refused, so a session there could begin nothing, and `here` refuses
/// it among them as it refuses any. A worker that costs nothing keeps
/// its pin while it is emptied, since what was lent with it may be
/// reached from no cloud machine.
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
    let names_maker = (here.made_by.as_ref())
        .is_some_and(|maker| work.needs.contains(&Need::Machine(maker.clone())));
    let worker = (here.declared.as_ref()).filter(|said| said.held_as_worker(guarded));
    if let Some(said) = worker.filter(|_| !names_one && !names_maker) {
        let beside = said.costs_money && emptied_for(said, &work);
        work.needs.push(if beside {
            Need::Cloud
        } else {
            Need::Machine(here.name.clone())
        });
    }
    work
}

/// Whether the machine that says `said` of itself is being emptied, as
/// `work` meets it: it says [`CORDONED`] as a taint it never takes work
/// past, and the work doesn't say it tolerates that.
#[must_use]
pub fn emptied_for(said: &Declared, work: &Work) -> bool {
    let never = |key: &str| {
        (said.taints.iter()).any(|taint| taint.key == key && taint.effect == Effect::Never)
    };
    never(CORDONED) && !work.tolerating(CORDONED)
}
