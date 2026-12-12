//! The trees the workspaces sources speak of: which are spent, which a
//! holder still keeps, which are pinned, and what their markers park.

use super::Guard;
use crate::clock::Tick;
use crate::config::{Config, Source};
use crate::parks::Parks;
use crate::plan::Class;
use crate::survey::Offer;
use crate::workspaces::Began;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What the workspaces sources say of the trees quests list.
pub(super) struct Trees {
    /// Those whose builds are spent.
    pub(super) spent: Vec<PathBuf>,
    /// Why each quest that said nothing did.
    pub(super) unread: Vec<crate::workspaces::Unread>,
    /// Those a session that lives works in, each with how long
    /// unused, in seconds, its source keeps what is built there.
    pub(super) lived: Vec<(PathBuf, f64)>,
    /// Why each folder of sessions' records that wouldn't list
    /// didn't: its source's every going quest is among the lived.
    pub(super) unlisted: Vec<String>,
}

/// The trees whose builds are spent: every tree a finished quest lists,
/// every tree whose broker record names no holder still `running`, unless a
/// quest at work lists it, and every tree a quest lists while none of its
/// sessions is `running` in this boot, `boot`, whose clock is `clock`, nor
/// parked, as `parks` read the markers of each source that names them.
/// With them, why each quest that said nothing did: while any is named
/// no source clears a tree as nobody's or as an idle quest's. A tree a
/// README lists is spent only inside a folder walked for builds
/// (`workspaces::cut_under`); one a broker's record names is the
/// broker's word, and is taken as it stands. With them too, the
/// trees a session that lives works in, held to the same folders
/// and those searched for store roots: a README that lists a home
/// folder would keep every build beneath it as it would spend them.
pub(super) fn spent_trees(
    config: &Config,
    running: impl Fn(u32, f64) -> bool + Copy,
    (boot, clock): (&str, &crate::snapshots::Boot),
    parks: &Parked,
) -> Trees {
    // A session keeps when it started in clock ticks since boot, or
    // the second it noted.
    let alive = |pid: u32, began: Began| {
        running(
            pid,
            match began {
                Began::Ticks(ticks) => clock.wall + crate::units::float(ticks) / clock.ticks,
                Began::Wall(wall) => wall,
            },
        )
    };
    let (mut spent, mut left, mut unread) = (Vec::new(), Vec::new(), Vec::new());
    let (mut lived, mut unlisted) = (Vec::new(), Vec::new());
    let (walked, searched) = (walked(config, false), walked(config, true));
    let cut = |tree: &PathBuf| crate::workspaces::cut_under(tree, &walked);
    let worked_in = |tree: &PathBuf| crate::workspaces::cut_under(tree, &searched);
    for (name, source) in &config.sources {
        let Source::Workspaces {
            quests,
            trees,
            sessions,
            rosters,
            session_keeps,
            ..
        } = source
        else {
            continue;
        };
        let none = Parks::default();
        let resting = (rosters.as_deref(), parks.get(name).unwrap_or(&none));
        let worked = crate::workspaces::worked(trees.as_deref(), sessions.as_deref());
        let quests = crate::workspaces::Quests::read(quests, worked);
        spent.extend(
            crate::workspaces::finished_trees(&quests)
                .into_iter()
                .filter(cut),
        );
        if let Some(records) = trees.as_deref() {
            left.extend(crate::workspaces::unheld_trees(
                records, &quests, resting, running,
            ));
        }
        if let Some(sessions) = sessions.as_deref() {
            let idle = crate::workspaces::idle_trees(&quests, sessions, resting, boot, alive);
            left.extend(idle.into_iter().filter(cut));
        }
        // A source may name its hosts' rosters or its parks and no
        // folder of records, and what they hold lives all the same.
        let keeps = session_keeps.0.as_secs_f64();
        let sessions = sessions.as_deref();
        let worked = crate::workspaces::session_trees(&quests, sessions, resting, boot, alive);
        unlisted.extend(worked.unlisted);
        let worked = worked.trees.into_iter().filter(worked_in);
        lived.extend(worked.map(|tree| (tree, keeps)));
        unread.extend_from_slice(quests.unread());
    }
    // A quest that says nothing may list a tree another source's
    // records name, so one unread in any folder keeps them all.
    if unread.is_empty() {
        spent.extend(left);
    }
    Trees {
        spent,
        unread,
        lived,
        unlisted,
    }
}

/// Marks each build and store root among `offers` that lies in a tree
/// a session that lives works in with how long that keeps it
/// (`plan::windows`): a tree of `lived`, and one of `held`, which a
/// broker's record names a running holder of, kept the longest any
/// source of `config` says, since a record is of no one source. A
/// held tree is held to the folders walked and searched as a lived
/// one is: a record that named a home folder, or the root, would
/// keep every build beneath it. A build is its checkout's, as a
/// finished tree's is.
pub(super) fn mark_lived(
    config: &Config,
    offers: &mut [Offer],
    lived: &[(PathBuf, f64)],
    held: &[PathBuf],
) {
    let longest = config.sources.values().filter_map(|source| match source {
        Source::Workspaces { session_keeps, .. } => Some(session_keeps.0.as_secs_f64()),
        _ => None,
    });
    let longest = longest.reduce(f64::max);
    let searched = walked(config, true);
    let fenced = |tree: &&PathBuf| crate::workspaces::cut_under(tree, &searched);
    let held = held.iter().filter(fenced);
    let held = held.filter_map(|tree| Some((tree, longest?)));
    let trees: Vec<(&PathBuf, f64)> = lived
        .iter()
        .map(|(tree, keeps)| (tree, *keeps))
        .chain(held)
        .collect();
    for offer in offers {
        let candidate = &mut offer.candidate;
        let place: &Path = match candidate.class {
            Class::Target => candidate.checkout.as_deref().unwrap_or(&candidate.path),
            Class::StoreRoot { .. } => &candidate.path,
            _ => continue,
        };
        let keeps = trees.iter().filter(|(tree, _)| place.starts_with(tree));
        candidate.session_keeps = keeps.map(|(_, keeps)| *keeps).reduce(f64::max);
    }
}

/// The folders `config` has walked for builds, each as it resolves,
/// which is how the builds found beneath it are named; with those
/// searched for store roots where `roots_too`.
fn walked(config: &Config, roots_too: bool) -> Vec<PathBuf> {
    let roots = config.sources.values().filter_map(|source| match source {
        Source::Cargo { roots, .. } | Source::Installs { roots, .. } => Some(roots),
        Source::StoreRoots { roots, .. } if roots_too => Some(roots),
        _ => None,
    });
    roots
        .flatten()
        .map(|root| crate::survey::resolved(root))
        .collect()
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
