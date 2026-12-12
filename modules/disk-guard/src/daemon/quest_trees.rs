//! The trees the workspaces sources speak of: which are spent, which a
//! holder still keeps, which are pinned, and what their markers park.

use super::Guard;
use crate::clock::Tick;
use crate::config::{Config, Source};
use crate::parks::Parks;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The trees whose builds are spent: every tree a finished quest lists,
/// every tree whose broker record names no holder still `running`, unless a
/// quest at work lists it, and every tree a quest lists while none of its
/// sessions is `running` in this boot, `boot`, whose clock is `clock`, nor
/// parked, as `parks` read the markers of each source that names them.
/// With them, why each quest that said nothing did: while any is named
/// no source clears a tree as nobody's or as an idle quest's.
pub(super) fn spent_trees(
    config: &Config,
    running: impl Fn(u32, f64) -> bool + Copy,
    (boot, clock): (&str, &crate::snapshots::Boot),
    parks: &Parked,
) -> (Vec<PathBuf>, Vec<crate::workspaces::Unread>) {
    // A session keeps when it started in clock ticks since boot.
    let alive =
        |pid: u32, ticks: u64| running(pid, clock.wall + crate::units::float(ticks) / clock.ticks);
    let (mut spent, mut left, mut unread) = (Vec::new(), Vec::new(), Vec::new());
    for (name, source) in &config.sources {
        let Source::Workspaces {
            quests,
            trees,
            sessions,
            rosters,
            ..
        } = source
        else {
            continue;
        };
        let none = Parks::default();
        let resting = (rosters.as_deref(), parks.get(name).unwrap_or(&none));
        let quests = crate::workspaces::Quests::read(quests);
        spent.extend(crate::workspaces::finished_trees(&quests));
        if let Some(records) = trees.as_deref() {
            left.extend(crate::workspaces::unheld_trees(
                records, &quests, resting, running,
            ));
        }
        if let Some(sessions) = sessions.as_deref() {
            left.extend(crate::workspaces::idle_trees(
                &quests, sessions, resting, boot, alive,
            ));
        }
        unread.extend_from_slice(quests.unread());
    }
    // A quest that says nothing may list a tree another source's
    // records name, so one unread in any folder keeps them all.
    if unread.is_empty() {
        spent.extend(left);
    }
    (spent, unread)
}

/// The trees a broker's record names a holder of still `running`, which
/// nothing finishes while it holds them: on 12 November a session merged
/// its branch and went on in the tree its broker recorded it holding, and
/// twice the guard took the tree's packages within the half hour after.
pub(super) fn held_trees(
    config: &Config,
    running: impl Fn(u32, f64) -> bool + Copy,
    parks: &Parked,
) -> Vec<PathBuf> {
    config
        .sources
        .iter()
        .filter_map(|(name, source)| match source {
            Source::Workspaces {
                trees: Some(records),
                rosters,
                ..
            } => Some((records, rosters, parks.get(name))),
            _ => None,
        })
        .flat_map(|(records, rosters, parks)| {
            let none = Parks::default();
            let resting = (rosters.as_deref(), parks.unwrap_or(&none));
            crate::workspaces::held_trees(records, resting, running)
        })
        .collect()
}

/// What the markers of parked sessions say, by the workspaces source
/// that names them.
pub(super) type Parked = BTreeMap<String, Parks>;

impl Guard {
    /// What the harness's markers say is parked at `tick`, in the boot
    /// whose clock is `boot`, with what they held within the last few
    /// minutes: read once for each look at who holds what, beside its
    /// reading of the processes.
    pub(super) fn parks(&mut self, boot: &crate::snapshots::Boot, tick: &Tick) -> Parked {
        let clock = (boot.wall, tick.wall);
        let mut read = crate::parks::read_each(&self.config, clock, &self.memory.awake);
        self.lingering.hold(&mut read, tick.monotonic);
        read
    }
}

/// The trees a broker's records name as snapshots pinned at a commit,
/// whose builds a gate or a reader made and nobody edits.
pub(super) fn pinned_trees(config: &Config) -> Vec<PathBuf> {
    config
        .sources
        .values()
        .filter_map(|source| match source {
            Source::Workspaces {
                trees: Some(records),
                ..
            } => Some(records),
            _ => None,
        })
        .flat_map(|records| crate::workspaces::pinned_trees(records))
        .collect()
}
