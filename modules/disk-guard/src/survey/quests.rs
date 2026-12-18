//! A workspaces source's survey: which quests its sessions work on
//! and which folders of handovers are this machine's, read once, and
//! the workspaces offered by them.

use super::sources::offer_workspaces;
use super::{Action, Offer, World};
use crate::anchor::Counted;
use crate::carried::Here;
use crate::config::Source;
use crate::parks::Parks;
use crate::workspaces;
use std::collections::HashSet;
use std::path::Path;

impl Action {
    /// Why a carry holds the quest of `path`, which it offered, now,
    /// where one does: by its mark, for what a survey offered beside a
    /// quest's `tmp/`, and by the trees it left here that still stand,
    /// for the workspace of one that's over; each by the names of this
    /// machine that survey read or those it goes by now, and never for
    /// any other.
    #[must_use]
    pub fn carried_now(&self, path: &Path) -> Option<&'static str> {
        let (held, why) = match self {
            Action::Scratch { root, here, .. } => (
                crate::carried::holds_now(root, here),
                "a carry took a session of its hypha elsewhere, or its handover can't be read",
            ),
            Action::Workspace { here, .. } => (
                crate::carried::leaves_trees_now(path, here),
                "a tree its carry's done file names still stands, or its handover can't be read",
            ),
            _ => return None,
        };
        held.then_some(why)
    }

    /// Whether `path`, which it offered, is shared through mycelium now,
    /// as its quest's ledgers say just before it goes: a folder they name,
    /// a workspace they name anything of, or either once a ledger can't be
    /// read. Nothing else asks them.
    #[must_use]
    pub fn shared_now(&self, path: &Path) -> bool {
        match self {
            Action::Scratch { ledgers, .. } => path
                .file_name()
                .is_none_or(|name| ledgers.read().holds(name)),
            Action::Workspace { ledgers, .. } => ledgers.read().any(),
            _ => false,
        }
    }
}

/// Offers what the quests of `source`, a workspaces one named `name`,
/// left in their workspaces. The sessions are read before any mark of a
/// carry is, which a carried session writes before it ends.
pub(super) fn offer_quests(
    name: &str,
    source: &Source,
    world: &mut World,
    offers: &mut Vec<Offer>,
) {
    let Source::Workspaces {
        path,
        quests,
        sessions,
        rosters,
        shared,
        machine,
        temp_keeps,
        live_temp_keeps,
        ..
    } = source
    else {
        return;
    };
    let keeps = crate::scratch::TempKeeps {
        left: temp_keeps.0.as_secs_f64(),
        live: live_temp_keeps.0.as_secs_f64(),
    };
    let resting = (rosters.as_deref(), world.parks.get(name));
    let worked = Worked::read(sessions.as_deref(), resting, world);
    let here = Here::read(machine.as_deref());
    let held = offer_workspaces(path, quests, (&worked, &here), keeps, shared, world, offers);
    world.carried.add(held);
}

/// What the quest in `workspace`, on `device`, that a carry's mark holds
/// keeps beside its `tmp/`, for the count: each entry's size as the
/// survey's record knows it, by when the entry itself last changed,
/// which one look reads, and how many it doesn't know. One unknown is
/// walked only for a disk no pass presses: a survey for a pass that
/// does, or of a part, is waited on, and can take nothing a mark
/// holds. A write deeper than the entry shows once the record walks it
/// again for its age. `counted` is the held quests' own, so what an
/// offer shares with one is sized as before any was counted.
pub(super) fn held_beside_tmp(
    workspace: &Path,
    device: u64,
    counted: &mut Counted,
    world: &World,
) -> (u64, usize) {
    let (mut bytes, mut unknown) = (0, 0);
    for entry in crate::scratch::listed_beside_tmp(workspace) {
        let Some(stamp) = crate::scratch::changed_at(&entry) else {
            continue;
        };
        let mut sizes = world.sizes.borrow_mut();
        let size = if world.calm.contains(&device) {
            let walk = || {
                let size = super::measured(&entry, counted, world.stop);
                (!(world.stop)()).then_some(size)
            };
            Some(sizes.of(&entry, stamp, walk))
        } else {
            sizes.known_at(&entry, stamp)
        };
        match size {
            Some(size) => bytes += size,
            None => unknown += 1,
        }
    }
    (bytes, unknown)
}

/// Which quests live sessions work on, as a survey of workspaces knows it.
pub(super) enum Worked {
    /// No session records are named, so each entry goes by its own age.
    Unknown,
    /// They're named but can't be read, so any quest may be.
    Any,
    These(HashSet<String>),
}

impl Worked {
    /// Reads the sessions' records in `sessions` and the hosts' rosters,
    /// with what the markers of parked sessions said as the survey began,
    /// `parks`, where the source names them, counting in `world` what
    /// they held and which told less. A source that names markers and no
    /// records still holds the quests the markers name, and those its
    /// hosts' rosters do, as one whose records' folder isn't there;
    /// and any quest where the markers' listing was short, as
    /// `workspaces::worked_on` holds any.
    pub(super) fn read(
        sessions: Option<&Path>,
        (rosters, parks): (Option<&Path>, Option<&Parks>),
        world: &mut World,
    ) -> Self {
        let none = Parks::default();
        let named = parks.is_some();
        let parks = parks.unwrap_or(&none);
        world.parked.0 += parks.quests.len();
        world.parked.1.extend(parks.untold.iter().cloned());
        let Some(sessions) = sessions else {
            return if named {
                // A roster unread may hold a conversation on any, and
                // a marker the listing didn't reach may name any.
                let hosted = rosters.map(workspaces::hosted).transpose();
                let (Ok(hosted), None) = (hosted, &parks.short) else {
                    return Worked::Any;
                };
                let mut live = hosted.unwrap_or_default();
                live.extend(parks.quests.iter().cloned());
                Worked::These(live)
            } else {
                Worked::Unknown
            };
        };
        workspaces::worked_on(sessions, (rosters, parks), world.processes, &world.boot)
            .map_or(Worked::Any, Worked::These)
    }
}
