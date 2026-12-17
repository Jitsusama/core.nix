//! The trees the workspaces sources speak of: which are spent, which a
//! holder still keeps, which are pinned, and what their markers park.

use super::Guard;
use crate::clock::Tick;
use crate::config::{Config, Source};
use crate::parks::Parks;
use crate::plan::Class;
use crate::survey::Offer;
use crate::workspaces::Began;
use std::collections::{BTreeMap, BTreeSet, HashSet};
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
    /// Those among the spent that finished quests list, which are
    /// spent whatever else is unread.
    pub(super) over: Vec<PathBuf>,
    /// Each entry a finished or an idle quest lists that is no tree
    /// to clear by, as its README spells it.
    pub(super) refused: BTreeSet<PathBuf>,
    /// Why what says which sessions go on wouldn't read whole, the
    /// first folder of each source that didn't, its sessions'
    /// records, its hosts' rosters or its markers: that source's
    /// every going quest is among the lived.
    pub(super) unlisted: Vec<String>,
}

impl Trees {
    /// The trees by which a build is spent or kept, gathered once for
    /// whoever asks of many builds.
    pub(super) fn spending(&self) -> Spending<'_> {
        Spending {
            spent: self.spent.iter().map(PathBuf::as_path).collect(),
            lived: self.lived.iter().map(|(tree, _)| tree.as_path()).collect(),
        }
    }
}

/// The spent trees and those a session that lives works in, each kept
/// to be found by its path. A look asks of every spent tree, and a
/// survey of every build, and each held against every tree in turn
/// took a laptop that listed 7,585 trees 5.6 seconds of a processor
/// at every look, a minute apart.
pub(super) struct Spending<'a> {
    spent: HashSet<&'a Path>,
    lived: HashSet<&'a Path>,
}

impl Spending<'_> {
    /// Whether a build in `dir` is spent: the nearest tree that holds
    /// it, of those spent and those a session that lives works in, is
    /// a spent one, and none a session works in lies as near. A
    /// README is text a session wrote, and spent by any tree above
    /// it, a build in a live quest's tree went with a finished
    /// quest that listed the same tree or a folder above it: its own
    /// quest's listing kept it from the idle, and from nothing else.
    /// A tree holds what lies under it part by part, so the folders
    /// above `dir` are asked from the nearest up, and last the path
    /// of no parts, which holds everything.
    pub(super) fn spends(&self, dir: &Path) -> bool {
        let above = dir.ancestors().chain([Path::new("")]);
        let nearest = above
            .map(|tree| (self.lived.contains(tree), self.spent.contains(tree)))
            .find(|held| *held != (false, false));
        nearest == Some((false, true))
    }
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
/// broker's word, and is taken as it stands. A README's tree is
/// handed on as it leads, which is how a build's checkout is named,
/// and each entry refused is told, for the log to say once. With
/// them too, the trees a session that lives works in, held to the
/// same folders and those searched for store roots: a README that
/// lists a home folder would keep every build beneath it as it
/// would spend them. While a session lives on a quest that says
/// nothing, no tree is spent, a finished quest's neither: that
/// session works in trees nobody can name.
/// Each folder of quests that lists a quest is noted in `listed`,
/// the guard's memory of them: one noted there, or beside a
/// session's record or a host's roster that names a quest, was lost
/// where it isn't there, and is unread (`workspaces::Quests::read`).
pub(super) fn spent_trees(
    config: &Config,
    running: impl Fn(u32, f64) -> bool + Copy,
    (boot, clock): (&str, &crate::snapshots::Boot),
    parks: &Parked,
    listed: &mut BTreeSet<PathBuf>,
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
    let (mut lived, mut unlisted, mut unsaid) = (Vec::new(), Vec::new(), false);
    let (walked, searched) = (fence(config, false), fence(config, true));
    let mut refused = BTreeSet::new();
    let mut cut = |listed: Vec<PathBuf>| -> Vec<PathBuf> {
        let led = |tree: PathBuf| {
            let led = crate::workspaces::cut_under(&tree, &walked);
            if led.is_none() {
                refused.insert(tree);
            }
            led
        };
        listed.into_iter().filter_map(led).collect()
    };
    let worked_in = |tree: PathBuf| crate::workspaces::kept_under(&tree, &searched);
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
        let known = listed.contains(quests)
            || crate::workspaces::names_a_quest(sessions.as_deref(), rosters.as_deref());
        let (folder, quests) = (quests, crate::workspaces::Quests::read(quests, known));
        if quests.held_a_quest() {
            listed.insert(folder.clone());
        }
        spent.extend(cut(crate::workspaces::finished_trees(&quests)));
        if let Some(records) = trees.as_deref() {
            left.extend(crate::workspaces::unheld_trees(
                records, &quests, resting, running,
            ));
        }
        if let Some(sessions) = sessions.as_deref() {
            let idle = crate::workspaces::idle_trees(&quests, sessions, resting, boot, alive);
            left.extend(cut(idle));
        }
        // A source may name its hosts' rosters or its parks and no
        // folder of records, and what they hold lives all the same.
        let keeps = session_keeps.0.as_secs_f64();
        let sessions = sessions.as_deref();
        let worked = crate::workspaces::session_trees(&quests, sessions, resting, boot, alive);
        unlisted.extend(worked.unlisted);
        unsaid |= worked.unsaid;
        let worked = worked.trees.into_iter().filter_map(worked_in);
        lived.extend(worked.map(|tree| (tree, keeps)));
        unread.extend_from_slice(quests.unread());
    }
    // A quest that says nothing and is lived on may list a tree a
    // finished quest does, in any folder, and its session builds
    // there.
    if unsaid {
        spent.clear();
    }
    // A quest that says nothing may list a tree another source's
    // records name, so one unread in any folder keeps them all.
    let over = spent.clone();
    if unread.is_empty() {
        spent.extend(left);
    }
    Trees {
        spent,
        unread,
        lived,
        over,
        refused,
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
/// keep every build beneath it. Where the records don't read whole
/// any tree may be held, and each build and root is kept so. A
/// build is its checkout's, as a finished tree's is.
pub(super) fn mark_lived(
    config: &Config,
    offers: &mut [Offer],
    lived: &[(PathBuf, f64)],
    held: &Held,
) {
    let longest = config.sources.values().filter_map(|source| match source {
        Source::Workspaces { session_keeps, .. } => Some(session_keeps.0.as_secs_f64()),
        _ => None,
    });
    let longest = longest.reduce(f64::max);
    let searched = fence(config, true);
    let fenced = |tree: &PathBuf| crate::workspaces::kept_under(tree, &searched);
    let any = longest.filter(|_| held.is_err());
    let held = held
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter_map(fenced);
    let held = held.filter_map(|tree| Some((tree, longest?)));
    let trees: Vec<(PathBuf, f64)> = lived.iter().cloned().chain(held).collect();
    for offer in offers {
        let candidate = &mut offer.candidate;
        let place: &Path = match candidate.class {
            Class::Target => candidate.checkout.as_deref().unwrap_or(&candidate.path),
            Class::StoreRoot { .. } => &candidate.path,
            _ => continue,
        };
        let keeps = trees.iter().filter(|(tree, _)| place.starts_with(tree));
        let keeps = keeps.map(|(_, keeps)| *keeps).chain(any);
        candidate.session_keeps = keeps.reduce(f64::max);
    }
}

/// The folders `config` has walked for builds, each as it resolves,
/// which is how the builds found beneath it are named; with those
/// searched for store roots where `roots_too`.
pub(super) fn walked(config: &Config, roots_too: bool) -> Vec<PathBuf> {
    let resolved = |root: &PathBuf| crate::survey::resolved(root);
    roots(config, roots_too).map(resolved).collect()
}

/// The folders a tree a README lists is held to
/// (`workspaces::cut_under`): those `walked`, with each as `config`
/// spells it, which is what says, before the disk is asked, whether
/// an entry is written under one.
fn fence(config: &Config, roots_too: bool) -> Vec<PathBuf> {
    let mut fence = walked(config, roots_too);
    fence.extend(roots(config, roots_too).cloned());
    fence
}

/// The folders `config` names to walk for builds, with those to
/// search for store roots where `roots_too`, each as it is spelled.
fn roots(config: &Config, roots_too: bool) -> impl Iterator<Item = &PathBuf> {
    let roots = config
        .sources
        .values()
        .filter_map(move |source| match source {
            Source::Cargo { roots, .. } | Source::Installs { roots, .. } => Some(roots),
            Source::StoreRoots { roots, .. } if roots_too => Some(roots),
            _ => None,
        });
    roots.flatten()
}

/// The trees a broker's records name a holder of, or why the
/// records don't read whole, where any tree may be held
/// (`workspaces::held_trees`).
pub(super) type Held = Result<Vec<PathBuf>, String>;

/// Whether `dir` lies in a tree of `held`, as it may wherever any
/// tree may be held.
pub(super) fn holds(held: &Held, dir: &Path) -> bool {
    let within = |held: &Vec<PathBuf>| held.iter().any(|tree| dir.starts_with(tree));
    held.as_ref().map_or(true, within)
}

/// The trees a broker's record names a holder of still `running`, which
/// nothing finishes while it holds them: on 12 November a session merged
/// its branch and went on in the tree its broker recorded it holding, and
/// twice the guard took the tree's packages within the half hour after.
/// Each is named as it resolves, which is how a build's checkout is: a
/// record that spelled its tree through a link held no build, and a
/// finished quest's listing spent what its holder still ran in. Why
/// the first source's records that don't read whole don't, in their
/// place: a record unread is of no one source, and may name any tree.
pub(super) fn held_trees(
    config: &Config,
    running: impl Fn(u32, f64) -> bool + Copy,
    parks: &Parked,
) -> Held {
    let recorded = config
        .sources
        .iter()
        .filter_map(|(name, source)| match source {
            Source::Workspaces {
                trees: Some(records),
                rosters,
                ..
            } => Some((records, rosters, parks.get(name))),
            _ => None,
        });
    let mut held = Vec::new();
    for (records, rosters, parks) in recorded {
        let none = Parks::default();
        let resting = (rosters.as_deref(), parks.unwrap_or(&none));
        let trees = crate::workspaces::held_trees(records, resting, running)?;
        held.extend(trees.into_iter().map(|tree| crate::survey::resolved(&tree)));
    }
    Ok(held)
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
        // The tick's own word for this boot, which this look's session
        // records are judged by too.
        let token = crate::parks::Token::said(&tick.boot);
        let mut read = crate::parks::read_each(&self.config, clock, &token, &self.memory.awake);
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

#[cfg(test)]
mod tests {
    use super::Trees;
    use std::path::{Path, PathBuf};

    /// The trees a case speaks of, spent and lived.
    fn trees(spent: &[&str], lived: &[&str]) -> Trees {
        Trees {
            spent: spent.iter().map(PathBuf::from).collect(),
            unread: Vec::new(),
            lived: lived
                .iter()
                .map(|tree| (PathBuf::from(tree), 0.0))
                .collect(),
            over: Vec::new(),
            refused: std::collections::BTreeSet::new(),
            unlisted: Vec::new(),
        }
    }

    // The trees are found by their paths, where each build was once
    // held against every tree: a tree holds a build by its parts, so
    // one spelled with a slash after it, a dot in it or no parts at
    // all holds what it held, and one that only opens a build's name
    // holds nothing. Each row is held to the plain reading of every
    // tree in turn, which says what "nearest" means, and so is every
    // spelling crossed with every other as a spent tree, a lived one
    // and the build's folder: a README's tree and a broker's record
    // reach here as they are written.
    #[test]
    fn a_tree_found_by_its_path_holds_a_build_as_one_held_against_every_tree_does() {
        let plainly = |trees: &Trees, dir: &Path| {
            let depth = |tree: &PathBuf| dir.starts_with(tree).then(|| tree.components().count());
            let spent = trees.spent.iter().filter_map(depth).max();
            let lived = trees.lived.iter().filter_map(|(tree, _)| depth(tree)).max();
            spent.is_some_and(|spent| lived.is_none_or(|lived| spent > lived))
        };
        let rows: [(&[&str], &[&str], &str, bool); 12] = [
            (&["/t/app/"], &[], "/t/app/crate", true),
            (&["/t/./app"], &[], "/t/app/crate", true),
            (&["/t/app"], &[], "/t/app/crate/", true),
            (&["/t/app"], &[], "/t/app", true),
            (&["/"], &[], "/t/app/crate", true),
            (&[""], &[], "/t/app/crate", true),
            (&[""], &[], "t/app", true),
            (&["t"], &[], "t/app", true),
            (&["/"], &[""], "/t/app/crate", true),
            (&[""], &["/"], "/t/app/crate", false),
            (&["/t/app/../app"], &[], "/t/app/crate", false),
            (
                &["/t/app/crate/deeper", "/t/ap", "t/app"],
                &[],
                "/t/app/crate",
                false,
            ),
        ];
        for (spent, lived, dir, spends) in rows {
            let (trees, dir) = (trees(spent, lived), Path::new(dir));
            assert_eq!(
                (trees.spending().spends(dir), plainly(&trees, dir)),
                (spends, spends),
                "whether {spent:?} spend {dir:?} beside {lived:?}, by path and then plainly"
            );
        }
        let spelled = [
            "",
            "/",
            "/t",
            "/t/",
            "/t/app",
            "/t/./app",
            "/t/app/..",
            "/t/app/../app",
            "/t/ap",
            "t",
            "t/app",
            "./t",
            "/t/app/crate",
            "/t/app/../app/crate",
            "/t//app/crate/",
        ];
        for spent in spelled {
            for lived in spelled.map(|tree| vec![tree]).into_iter().chain([vec![]]) {
                for dir in spelled.map(Path::new) {
                    let trees = trees(&[spent], &lived);
                    assert_eq!(
                        trees.spending().spends(dir),
                        plainly(&trees, dir),
                        "whether {spent:?} spends {dir:?} beside {lived:?}, by path, where \
                         every tree in turn says the other"
                    );
                }
            }
        }
    }

    // A build is its nearest listed tree's: one a session that lives
    // works in is spent by no tree above it or the same as it, and
    // a spent tree inside one a session works in spends its own.
    #[test]
    fn a_build_is_spent_by_the_nearest_tree_that_holds_it_and_kept_by_a_lived_one_as_near() {
        let spends = |spent: &[&str], lived: &[&str]| {
            let trees = trees(spent, lived);
            trees.spending().spends(Path::new("/t/group/app/crate"))
        };
        assert!(spends(&["/t/group/app"], &[]), "by its tree");
        assert!(spends(&["/t/group"], &["/t/other"]), "by a folder above it");
        assert!(
            !spends(&["/t/group/application"], &[]),
            "by a name it opens"
        );
        assert!(!spends(&[], &["/t/group/app"]), "by no tree");
        assert!(
            !spends(&["/t/group/app"], &["/t/group/app"]),
            "by the tree lived in"
        );
        assert!(
            !spends(&["/t/group", "/t"], &["/t/group/app"]),
            "from above one lived in"
        );
        // The nearest of each, where two of one kind hold it with
        // the other's tree between them.
        assert!(
            !spends(&["/t/group"], &["/t", "/t/group/app"]),
            "by a tree between two lived in"
        );
        assert!(
            spends(&["/t", "/t/group/app"], &["/t/group"]),
            "inside one lived in that lies inside one spent"
        );
        assert!(
            spends(&["/t/group/app"], &["/t/group"]),
            "inside one lived in"
        );
    }
}
