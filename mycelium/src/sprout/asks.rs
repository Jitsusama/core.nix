//! What a sprout asks the node to start, and what its seed leaves
//! out.

use std::path::PathBuf;

use super::{LeftOut, Seed, Seeded, Sprouted, asker, command, seeded, told_too};
use crate::placement::{Need, Work};
use crate::wire::{Sprout, Start};

/// What a sprout asks the node to start: its session on `machine` and
/// nowhere else, or where placement chooses where it names none, in
/// `folder` and never at home where that machine hasn't
/// it (`strict`), never saying it may cost (the node says so for the
/// person's, never for an agent's), its seed carrying
/// the sprout's own `id`, told the cell it came `from`, any `note` on
/// where it begins and the `quest` it works where its sprout names
/// one; and what that seed leaves out.
#[must_use]
pub fn start(
    machine: Option<&str>,
    folder: Option<PathBuf>,
    seed: &Seed,
    said: (Option<&str>, Option<&str>, Option<&str>),
    id: &str,
) -> Sprouted {
    start_as(None, machine, folder, seed, said, id)
}

/// As [`start`] asks it, of a sprout that says the cell `asker` asks
/// it where it says one ([`asker::said`]): its session is told first
/// what a cell's lane is ([`asker::first`]), and its seed names that
/// cell as the one it came from where its sprout names no other, so
/// the harness that writes its first words from the seed says a cell
/// asked.
pub(super) fn start_as(
    asker: Option<&str>,
    machine: Option<&str>,
    folder: Option<PathBuf>,
    seed: &Seed,
    (from, note, quest): (Option<&str>, Option<&str>, Option<&str>),
    id: &str,
) -> Sprouted {
    // A cell that names itself names no other, in whatever case it
    // says its letters, so its seed names it as its asker is proved.
    let other = from.filter(|from| asker.is_none_or(|asker| !from.eq_ignore_ascii_case(asker)));
    let Seeded { data, mut left_out } = seeded(seed, other.or(asker), quest, id);
    let mut start = Start {
        title: None,
        owner: None,
        work: Work {
            needs: machine
                .map(|machine| Need::Machine(machine.to_owned()))
                .into_iter()
                .collect(),
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        },
        folder,
        strict: true,
        command: command(&asker::first(seed, asker, from, quest), data.as_deref()),
        may_cost: false,
        carries: false,
        none_joined: false.into(),
        once: None,
        zone: None,
        made_by: None,
        asked: None,
        starter: None,
        arrival_kept: false.into(),
        // Nothing here: what its sprout says of it is laid over this
        // ([`super::starting`]), and the node that counts the start
        // says it where the sprout was asked from a hold it keeps so.
        unattended: crate::wire::Unattended::Unsaid,
        behind: false.into(),
    };
    if let Some(note) = note {
        told_too(&mut start.command, note, &mut left_out);
    }
    Sprouted {
        start,
        left_out: LeftOut {
            id: id.to_owned(),
            reasons: left_out,
            asked_by: None,
        },
        kept_here: false,
        cut: None,
        here: String::new(),
        out: None,
        took: None,
    }
}

/// `work` needing what `asked` needs as well, on the machine it names or
/// whichever meets them, and minding none of the taints `asked` says
/// it tolerates.
pub(super) fn placed_by_needs(work: &mut Work, asked: &Sprout) {
    work.needs.extend(asked.needs.iter().cloned());
    work.tolerates.extend(asked.tolerates.iter().cloned());
}
