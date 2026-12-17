//! Where the roots a machine declares for its classes are, as a
//! night's count finds them at each look: on which disk, passed over
//! as a link, or on none.

use super::{Lost, Placing};
use crate::config::Class;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The `classes`' roots as a count finds them now.
pub(super) struct Roots<'a> {
    /// Each that is on a disk, in the classes' order, with the disk.
    pub(super) placed: Vec<(&'a PathBuf, u64)>,
    /// Those passed over as links.
    pub(super) linked: Vec<&'a PathBuf>,
    /// Those on no disk: one that isn't there, as on a disk not
    /// mounted yet.
    absent: Vec<&'a PathBuf>,
    /// Those on a mount served from elsewhere, each with why it is
    /// refused, which names the mount: on no disk of this machine's,
    /// and looked at no further, since a look at one whose server is
    /// gone waits as long as the mount does.
    pub(super) away: Vec<(&'a PathBuf, String)>,
}

impl<'a> Roots<'a> {
    /// The first root on each disk.
    pub(super) fn first(&self) -> Vec<(&'a PathBuf, u64)> {
        let mut seen = BTreeSet::new();
        let placed = self.placed.iter().copied();
        placed.filter(|(_, disk)| seen.insert(*disk)).collect()
    }

    /// How many roots are on no disk, or are links, where a count
    /// reads, as `lost` has it: each may be all there is of a disk
    /// to count. Where no count reads neither is, as the roots a
    /// machine declares for folders it never made are.
    pub(super) fn lost(&self, lost: &Lost) -> usize {
        let unplaced = self.linked.iter().chain(&self.absent);
        unplaced.filter(|root| lost(root)).count()
    }

    /// Whether any root is declared at all.
    pub(super) fn declared(&self) -> bool {
        let here = self.placed.is_empty() && self.linked.is_empty() && self.absent.is_empty();
        !self.away.is_empty() || !here
    }
}

/// Where each of the `classes`' roots is, as `placing` has it. One
/// that stands as a link, or is reached through one, is no root, so
/// a disk no other root is on isn't counted by night: a count marks
/// nothing for a link (`crate::counting`), and a path whoever owns a
/// folder on the way aims elsewhere names no disk the machine
/// declared. Each is placed by one look, so none is taken as no
/// link at one and followed as one at the next. A mount point left
/// as an empty folder names the disk under it, which this can't
/// tell from a root there.
pub(super) fn roots<'a>(classes: &'a BTreeMap<String, Class>, placing: &Placing) -> Roots<'a> {
    let mut found = Roots {
        placed: Vec::new(),
        linked: Vec::new(),
        absent: Vec::new(),
        away: Vec::new(),
    };
    for root in classes.values().flat_map(|class| &class.roots) {
        match placing(root) {
            Ok(Some(disk)) => found.placed.push((root, disk)),
            Ok(None) => found.linked.push(root),
            Err(error) if crate::pool::is_away(&error) => {
                found.away.push((root, error.to_string()));
            }
            Err(_) => found.absent.push(root),
        }
    }
    found
}

/// Whether `root` lies where this machine's count reads, a night
/// that `walks` reading a disk of another kind too.
#[cfg(target_os = "linux")]
pub(super) fn reads_there(root: &Path, walks: bool) -> bool {
    crate::linux::lies_where_counted(root, Path::new(crate::linux::BTRFS_SYSFS), walks)
}

/// Whether `root` lies where this machine's count reads: on a Mac,
/// whose every disk is of a kind only a walk counts, wherever the
/// night `walks`.
#[cfg(target_os = "macos")]
pub(super) fn reads_there(_root: &Path, walks: bool) -> bool {
    walks
}

/// The first of the roots `placed` to count a disk through next:
/// one that isn't `passed` over with its disk, as one whose disk
/// is done or that was asked through this night is, so a root that
/// names another disk at each look is asked through once, and a
/// disk it comes to name is counted through the next root on it.
/// A root on one of the disks `short`, whose count a stop cut short
/// before, comes after every other: a disk too large to count in the
/// hours a night has would else be begun first each night, and keep
/// every disk after it from ever being counted. Among those the one
/// cut short longest ago comes first, `short` holding them in the
/// order they were cut: taken in the classes' order, a disk stopped
/// once behind one no night can finish waited behind it for good.
pub(super) fn untried<'a>(
    placed: &[(&'a PathBuf, u64)],
    passed: &dyn Fn(&Path, u64) -> bool,
    short: &[u64],
) -> Option<(&'a PathBuf, u64)> {
    let left = || {
        placed
            .iter()
            .copied()
            .filter(|(root, disk)| !passed(root, *disk))
    };
    let whole = left().find(|(_, disk)| !short.contains(disk));
    let cut = || {
        short
            .iter()
            .find_map(|cut| left().find(|(_, disk)| disk == cut))
    };
    whole.or_else(cut)
}

#[cfg(test)]
mod tests {
    use super::untried;
    use std::path::{Path, PathBuf};

    // Two disks cut short are asked through in the order they were
    // cut, after every disk that wasn't: in the classes' order, the
    // one no night can finish kept the other behind it every night.
    #[test]
    fn of_the_disks_cut_short_the_one_cut_longest_ago_is_asked_through_first() {
        let roots = ["/a", "/b", "/c"].map(PathBuf::from);
        let placed: Vec<_> = roots.iter().zip(1_u64..).collect();
        let next = |short: &[u64], done: u64| {
            let passed = |_: &Path, disk: u64| disk == done;
            untried(&placed, &passed, short).map(|(_, disk)| disk)
        };
        assert_eq!(
            [
                next(&[], 0),
                next(&[1], 0),
                next(&[3, 1], 0),
                next(&[1, 2, 3], 0),
                next(&[2, 3, 1], 0),
                next(&[2, 3, 1], 2),
                next(&[1], 1)
            ],
            [
                Some(1),
                Some(2),
                Some(2),
                Some(1),
                Some(2),
                Some(3),
                Some(2)
            ],
            "a disk cut short came before one that wasn't, or the disks cut short weren't \
             asked through in the order they were cut, or one passed over was asked through"
        );
    }
}

// No case runs a night on a Mac, so its night is held only as far as
// its own two answers go: this one, and the count's of a disk unasked.
#[cfg(all(test, target_os = "macos"))]
mod on_a_mac {
    #[test]
    fn a_mac_s_night_reads_a_root_only_where_it_walks() {
        let root = std::path::Path::new("/never/made");
        assert_eq!(
            (
                super::reads_there(root, true),
                super::reads_there(root, false)
            ),
            (true, false),
            "a root lies where a count reads on a Mac only as the night walks"
        );
    }
}
