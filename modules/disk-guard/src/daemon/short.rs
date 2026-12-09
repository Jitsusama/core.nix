//! Which disks a survey walks as for one short of room. Such a survey
//! spares a folder an hour and no longer (`marks::WALK_AGAIN_PRESSED`),
//! since a build no walk has found is one the pass can't take. Asked of
//! the worst band any disk was in, one small disk that sits nearly full
//! for days, as one of builds or of temporary files may, had every survey
//! walk every folder an hour old on every disk: what they all read on 8
//! December before any was spared.
//!
//! And which are calm, with no pass reaching past filling for them, so a
//! survey offers as found what of quests' scratch no such pass takes.

use super::Guard;
use crate::band::{Band, Thresholds};
use crate::decide::Decision;
use std::collections::BTreeSet;

impl Guard {
    /// The devices a survey walks the roots of as for a disk short of
    /// room, as [`short`] finds them among the disks watched.
    pub(super) fn short_of_room(&self) -> BTreeSet<u64> {
        let disks = self
            .watched
            .iter()
            .map(|(&device, watched)| (device, watched.band, watched.backing));
        short(&disks.collect::<Vec<_>>())
    }

    /// The devices of the disks short of room and, for a `whole` survey,
    /// of those no pass reaches past filling for, as [`calm`] finds them
    /// among the disks watched: a survey of a part is for a clear asked
    /// for or a producer's pass, which take by other windows than its
    /// disk's band has, so none is calm for one.
    pub(super) fn short_and_calm(&self, whole: bool) -> (BTreeSet<u64>, BTreeSet<u64>) {
        if !whole {
            return (self.short_of_room(), BTreeSet::new());
        }
        let disks = self
            .watched
            .iter()
            .map(|(&device, watched)| (device, watched.band, watched.reach, watched.backing));
        (self.short_of_room(), calm(&disks.collect::<Vec<_>>()))
    }

    /// Keeps for each disk watched the band the pass `due` for it reaches
    /// for, or that none does, ahead of the survey those passes are
    /// offered: a forecast's reach is past the band its disk is in.
    pub(super) fn note_reaches(&mut self, due: &[(u64, Decision, Thresholds)]) {
        let due: Vec<_> = due
            .iter()
            .map(|&(of, decision, _)| (of, decision))
            .collect();
        for (&device, watched) in &mut self.watched {
            watched.reach = reach(device, &due);
        }
    }
}

/// The band the pass among `due` for `device` reaches for, when one is
/// due for it and reaches: upkeep and a collection reach for none.
fn reach(device: u64, due: &[(u64, Decision)]) -> Option<Band> {
    due.iter().find_map(|&(of, decision)| match decision {
        Decision::Reach(band) if of == device => Some(band),
        _ => None,
    })
}

/// Of `disks`, each its device, its band, the band its pass reaches for
/// when it reaches, and its pool as [`short`] reads one, those no pass
/// reaches past filling for: every one but those short of room by the
/// worse of its band and its reach, as a forecast's is, and the images on
/// them. A survey for such a disk offers as an earlier one found it what
/// of quests' `tmp/` no band up to filling takes, since dating it reads
/// it and nothing there could take it; a disk not watched is never calm,
/// so what lies on one is dated as ever.
fn calm(disks: &[(u64, Band, Option<Band>, Option<u64>)]) -> BTreeSet<u64> {
    let reached: Vec<_> = disks
        .iter()
        .map(|&(device, band, reach, backing)| {
            (device, reach.map_or(band, |reach| reach.max(band)), backing)
        })
        .collect();
    let short = short(&reached);
    reached
        .iter()
        .map(|&(device, ..)| device)
        .filter(|device| !short.contains(device))
        .collect()
}

/// Of `disks`, each its device, its band and the device of the pool an
/// image gives its freed blocks back to, those nearly full or worse and
/// every image on one of them, since a pass for a disk short of room is
/// offered what an image on it holds too.
fn short(disks: &[(u64, Band, Option<u64>)]) -> BTreeSet<u64> {
    let full = |device: u64| {
        disks
            .iter()
            .any(|&(disk, band, _)| disk == device && band >= Band::NearlyFull)
    };
    disks
        .iter()
        .filter(|&&(device, _, backing)| full(device) || backing.is_some_and(full))
        .map(|&(device, ..)| device)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{calm, reach, short};
    use crate::band::Band;
    use crate::decide::Decision;

    #[test]
    fn a_disk_s_reach_is_that_of_the_pass_due_for_it_alone() {
        let due = [
            (1, Decision::Upkeep),
            (2, Decision::Reach(Band::NearlyFull)),
            (3, Decision::Reach(Band::Filling)),
        ];
        assert_eq!(
            [1, 2, 3, 4].map(|device| reach(device, &due)),
            [None, Some(Band::NearlyFull), Some(Band::Filling), None],
            "each disk's reach is other than the band the pass due for it reaches for"
        );
    }

    #[test]
    fn only_a_disk_short_of_room_and_the_images_on_it_are_walked_as_for_one() {
        // A disk of work trees that is filling, a small one of builds
        // that sits nearly full, and an image on each.
        let disks = [
            (1, Band::Filling, None),
            (2, Band::NearlyFull, None),
            (3, Band::Healthy, Some(1)),
            (4, Band::Healthy, Some(2)),
            (5, Band::CriticallyFull, Some(1)),
        ];
        assert_eq!(
            short(&disks).into_iter().collect::<Vec<_>>(),
            [2, 4, 5],
            "a survey walks as for a disk short of room other than the disks nearly \
             full or worse and the images on them"
        );
    }

    #[test]
    fn a_disk_is_calm_while_no_pass_reaches_past_filling_for_it_or_its_pool() {
        // A healthy disk forecast to fill, a filling one its own pass
        // reaches for, one a forecast's pass reaches nearly full for, a
        // nearly full one, and an image on the second and on the third.
        let disks = [
            (1, Band::Healthy, Some(Band::Filling), None),
            (2, Band::Filling, Some(Band::Filling), None),
            (3, Band::Filling, Some(Band::NearlyFull), None),
            (4, Band::NearlyFull, None, None),
            (5, Band::Healthy, None, Some(2)),
            (6, Band::Healthy, None, Some(3)),
        ];
        assert_eq!(
            calm(&disks).into_iter().collect::<Vec<_>>(),
            [1, 2, 5],
            "the calm disks are other than those no pass reaches past filling for, \
             nor for their pool"
        );
    }
}
