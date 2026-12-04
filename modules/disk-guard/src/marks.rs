//! The targets each walk of a root found, kept between steps, so the
//! hourly marking of builds for fanotify walks a root again only when it
//! changed. On 27 November the account's guard read 223 GB in three hours
//! and 35 minutes, and three of its hourly marking walks read about
//! 12.7 GB each, walking the same roots at the same depths for the same
//! targets as the survey before them.
//!
//! A root is known by its stamp, as `crate::sizes` stamps an entry: the
//! newest change time of the root and of its folders one and two levels
//! down. A checkout made in a root, or a target made at a checkout's top,
//! moves it. A target made deeper than the stamp reads, as a crate's own
//! target three levels below a work tree is, is missed until the next
//! survey walks the root, or until the walk kept is six hours old. That
//! fails safe: a build whose folders aren't marked keeps the hour, as
//! one in a folder that couldn't be marked does.
//!
//! What's kept is saved in the state folder's [`FILE`], so a guard started
//! again marks at once from what the last one walked, and walks only the
//! roots that changed: on 3 December each switch's restart walked them all
//! again, reading 7 GB. When the builds were last marked isn't, since a
//! new guard's marks start with none.

use crate::discover::{Found, Kind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Where in the state folder the targets kept are saved.
pub const FILE: &str = "marks.json";

/// How old a walk may grow, in wall seconds, before the marking walks its
/// root again though its stamp holds, so a target made deeper than the
/// stamp reads is marked within hours however long no survey comes.
pub const WALK_AGAIN_AFTER: f64 = 6.0 * 3_600.0;

/// What a daemon's marks go on from: when they last came, in wall
/// seconds, and the targets each root's last walk found, by a survey or
/// by the marks.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Marks {
    /// When the builds were last marked, or none before the first.
    #[serde(skip)]
    pub at: Option<f64>,
    /// The targets kept, so the marks walk a root again only once it
    /// changed.
    #[serde(default)]
    pub targets: Targets,
    /// The targets kept for each folder straight under a root, by the
    /// folder and the depth left below it, so a walk of a changed root
    /// goes again only into the folders that changed. On 30 November a
    /// root of about 1,600 work trees moved every hour, as trees came and
    /// went, and each marks walk read about 8 GB.
    #[serde(default)]
    pub trees: Targets,
}

impl Marks {
    /// Keeps what a whole walk of `root` to `depth` `found`, which began at
    /// `at` with the root stamped `stamp`: for the root, and for each folder
    /// straight under it the walk went into, stamped as `trees` names. A
    /// survey keeps its walks so, so the marks after it spare every folder
    /// it walked rather than going on from what an older walk found there.
    /// Only a walk that finished is kept, since one a stop cut short found
    /// only part of them.
    pub fn keep_walk(
        &mut self,
        (root, depth): (&Path, Option<u32>),
        (stamp, at): (f64, f64),
        found: &[Found],
        trees: &[(PathBuf, f64)],
    ) {
        let targets: Vec<PathBuf> = found
            .iter()
            .filter(|tree| tree.kind == Kind::Target)
            .map(|tree| tree.path.clone())
            .collect();
        self.keep_trees(depth, at, &targets, trees);
        let standing = trees.iter().map(|(tree, _)| tree.clone()).collect();
        self.trees.keep_only_under(root, &standing);
        self.targets.keep_paths((root, depth), (stamp, at), targets);
    }

    /// Keeps, for each folder of `trees` straight under a root walked to
    /// `depth`, the `targets` it holds, walked at `at` with the folder
    /// stamped as `trees` names.
    pub fn keep_trees(
        &mut self,
        depth: Option<u32>,
        at: f64,
        targets: &[PathBuf],
        trees: &[(PathBuf, f64)],
    ) {
        let below = depth.map(|depth| depth.saturating_sub(1));
        for (tree, stamp) in trees {
            let held = targets
                .iter()
                .filter(|target| target.starts_with(tree))
                .cloned()
                .collect();
            self.trees.keep_paths((tree, below), (*stamp, at), held);
        }
    }
}

/// The targets found under each root, by the root as walked, every link
/// resolved, and the depth it was walked to, since a shallower walk finds
/// fewer.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(from = "Vec<Kept>", into = "Vec<Kept>")]
pub struct Targets(BTreeMap<(PathBuf, Option<u32>), Walked>);

/// What one walk of a root found, the root's stamp read just before it
/// began, and when it was walked, in wall seconds.
#[derive(Clone, Debug)]
struct Walked {
    stamp: f64,
    at: f64,
    targets: Vec<PathBuf>,
}

/// One walk as it's saved: JSON keys a map only by text, and a root's is a
/// path and a depth. Only a walk with a stamp that's a number, and paths
/// that are text, is saved: JSON writes any other stamp as null and won't
/// read it back, and refuses a path that isn't text, either of which would
/// lose the whole file. A walk left out is walked again, as one never kept.
#[derive(Serialize, Deserialize)]
struct Kept {
    root: PathBuf,
    depth: Option<u32>,
    stamp: f64,
    at: f64,
    targets: Vec<PathBuf>,
}

impl From<Vec<Kept>> for Targets {
    fn from(kept: Vec<Kept>) -> Self {
        Targets(
            kept.into_iter()
                .map(|kept| {
                    let walked = Walked {
                        stamp: kept.stamp,
                        at: kept.at,
                        targets: kept.targets,
                    };
                    ((kept.root, kept.depth), walked)
                })
                .collect(),
        )
    }
}

impl From<Targets> for Vec<Kept> {
    fn from(targets: Targets) -> Self {
        targets
            .0
            .into_iter()
            .filter(|((root, _), walked)| {
                walked.stamp.is_finite()
                    && walked.at.is_finite()
                    && root.to_str().is_some()
                    && walked
                        .targets
                        .iter()
                        .all(|target| target.to_str().is_some())
            })
            .map(|((root, depth), walked)| Kept {
                root,
                depth,
                stamp: walked.stamp,
                at: walked.at,
                targets: walked.targets,
            })
            .collect()
    }
}

impl Targets {
    /// Keeps `targets` as those a walk of `root` to `depth` found, which
    /// began at `at` with the root stamped `stamp`.
    pub fn keep_paths(
        &mut self,
        (root, depth): (&Path, Option<u32>),
        (stamp, at): (f64, f64),
        targets: Vec<PathBuf>,
    ) {
        let walked = Walked { stamp, at, targets };
        self.0.insert((root.to_owned(), depth), walked);
    }

    /// Forgets what was kept for each folder straight under `root` but
    /// those in `standing`, so a tree gone from it is kept no longer.
    pub fn keep_only_under(&mut self, root: &Path, standing: &BTreeSet<PathBuf>) {
        self.0
            .retain(|(path, _), _| path.parent() != Some(root) || standing.contains(path));
    }

    /// The targets the last walk of `root` to `depth` found, while the
    /// root is still stamped `stamp` as it was before that walk, and the
    /// walk is under [`WALK_AGAIN_AFTER`] old at `now`. A stamp that isn't
    /// a number never matches, as the root may be changing, and a walk
    /// dated after `now` is walked again, as the clock that dated it can't
    /// be trusted.
    #[must_use]
    pub fn fresh(
        &self,
        (root, depth): (&Path, Option<u32>),
        stamp: f64,
        now: f64,
    ) -> Option<&[PathBuf]> {
        self.fresh_since((root, depth), stamp, now)
            .map(|(targets, _)| targets)
    }

    /// The targets [`Targets::fresh`] answers, and when the walk that
    /// found them began, so a walk that reuses them can be dated by the
    /// oldest of what it reused.
    #[must_use]
    pub fn fresh_since(
        &self,
        (root, depth): (&Path, Option<u32>),
        stamp: f64,
        now: f64,
    ) -> Option<(&[PathBuf], f64)> {
        let walked = self.0.get(&(root.to_owned(), depth))?;
        let age = now - walked.at;
        let same = walked.stamp.to_bits() == stamp.to_bits() && stamp.is_finite();
        (same && (0.0..WALK_AGAIN_AFTER).contains(&age))
            .then_some((walked.targets.as_slice(), walked.at))
    }
}
