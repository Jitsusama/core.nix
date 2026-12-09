//! Which disks a survey walks as for one short of room. Such a survey
//! spares a folder an hour and no longer (`marks::WALK_AGAIN_PRESSED`),
//! since a build no walk has found is one the pass can't take. Asked of
//! the worst band any disk was in, one small disk that sits nearly full
//! for days, as one of builds or of temporary files may, had every survey
//! walk every folder an hour old on every disk: what they all read on 8
//! December before any was spared.

use super::Guard;
use crate::band::Band;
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
    use super::short;
    use crate::band::Band;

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
}
