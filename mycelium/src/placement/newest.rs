//! How new each machine's kit is as work weighs it.

use super::{Judged, Kits, Need, Newness, Work, fills, rank};
use crate::facts::Machine;

/// How new the kit of each of `machines` is as `work` weighs it, in
/// their order. A kit counts only of a machine with space
/// ([`Judged::has_space`]): one without is weighed as a machine whose
/// kit is unheard, or as refused where its kit is, so the newest kit
/// goes first among the machines that can take more and never ahead
/// of an older kit's machine that can. Work needing a cloud machine
/// weighs every machine's own. Other work weighs a kit only where its
/// placing fills machines (`filling`, as a start's does and a run's
/// never, which goes where the most headroom is whatever kit is
/// there), and only among the machines to fill ([`fills`]): a
/// machine's kit says which image it was made from, so a start that
/// says nothing goes to the newest kit's machines before an older
/// one's, as cloud work does, and lands on no image left behind while
/// a newer has space. A machine that is none to fill was made from no
/// such image. With space, it is weighed as the newest of the kits so
/// weighed of the machines to fill that qualify and are ranked alike
/// with it, meeting the same preferences and ordered as it is by
/// their work disks (`after`, each machine's bytes free where its
/// work disk orders it after), so it stands among those machines as
/// it stood among all, and each machine keeps one place in the
/// order.
pub(super) fn kits_weighed(
    work: &Work,
    machines: &[Machine],
    judged: &[Judged],
    (kits, now): (&Kits, jiff::Timestamp),
    (filling, after): (bool, &[Option<u64>]),
) -> Vec<Newness> {
    let own: Vec<Newness> = (machines.iter().zip(judged))
        .map(|(one, how)| {
            let newness = kits.newness(one, now);
            if how.has_space() {
                newness
            } else {
                newness.min(Newness::Unheard)
            }
        })
        .collect();
    if work.needs.contains(&Need::Cloud) {
        return own;
    }
    if !filling {
        return vec![Newness::Unheard; machines.len()];
    }
    let alike = |one: usize, other: usize| {
        rank(&judged[one]) == rank(&judged[other])
            && judged[one].preferred == judged[other].preferred
            && after[one].is_some() == after[other].is_some()
    };
    let newest_beside = |at: usize| {
        (0..machines.len())
            .filter(|&machine| fills(&machines[machine]) && judged[machine].hard.is_empty())
            .filter(|&machine| alike(machine, at))
            .map(|machine| own[machine])
            .max()
            .unwrap_or(Newness::Unheard)
    };
    (0..machines.len())
        .map(|at| {
            if fills(&machines[at]) {
                own[at]
            } else if judged[at].has_space() {
                newest_beside(at)
            } else {
                Newness::Unheard
            }
        })
        .collect()
}
