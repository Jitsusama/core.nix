//! What each walk of a root found, kept between steps, so a survey and
//! the hourly marking of builds for fanotify walk a root again only where
//! it changed. On 27 November the account's guard read 223 GB in three
//! hours and 35 minutes, and three of its hourly marking walks read about
//! 12.7 GB each, walking the same roots at the same depths for the same
//! targets as the survey before them. On 8 December the marks spared all
//! but the trees at work, while 17 surveys an hour apart still walked
//! every tree, reading 170 GB.
//!
//! A root is known by its stamp, as `crate::sizes` stamps an entry: the
//! newest change time of the root and of its folders one and two levels
//! down, and for a folder that is a Btrfs subvolume of its own holding no
//! other, as a work tree is, the last change anywhere in it, which its
//! record says unread. A checkout made in a root, or a target made at a
//! checkout's top, moves it. In a folder that is listed, a target made
//! deeper than the stamp reads, as a crate's own target three levels
//! below a checkout that is no subvolume is, is missed until the walk
//! kept is a day old and its turn comes, at the first walk once it is
//! 34 hours old at most, or an hour old where its disk is nearly full.
//! The marks walk hourly; a root only surveys walk, as one of installs
//! is, waits for a survey besides. That fails safe: a build whose folders
//! aren't marked keeps the hour, as one in a folder that couldn't be
//! marked does, and one no survey finds is offered by none.
//!
//! A folder whose stamp moved is walked again at once, but on a calm
//! disk, where it waits until its walk is six hours old
//! ([`WALK_AGAIN_CHANGED`]): one at work moves at every look. On 9
//! December the scratch of 40 quests at work, two checkouts and a work
//! tree were walked whole by every survey and every hour's marks, which
//! read 1 to 1.7 GB a walk, about 1.2 GB an hour for the marks alone.
//!
//! What's kept is saved in the state folder's [`FILE`], so a guard started
//! again marks at once from what the last one walked, and walks only the
//! roots that changed: on 3 December each switch's restart walked them all
//! again, reading 7 GB. When the builds were last marked isn't, since a
//! new guard's marks start with none.

use crate::discover::{self, Found, Kind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

/// Where in the state folder the walks kept are saved.
pub const FILE: &str = "marks.json";

/// How old a walk may grow, in wall seconds, before its root or folder is
/// walked again though its stamp holds, so a target made deeper than the
/// stamp reads is found a day on, once its folder's turn comes. Six hours
/// until 8 December, when every survey still walked every folder; with
/// the surveys sparing them too, each folder's age alone brings its walk,
/// and at six hours that was four walks of everything a day.
pub const WALK_AGAIN_AFTER: f64 = 24.0 * 3_600.0;

/// Of the folders kept straight under a root, one in this many at most is
/// walked again for its age by one walk, oldest first, as a survey walks
/// a tenth of its sizes again: every folder a survey walked turns a day
/// old together, and walked again together they would read as much as
/// surveys did before any was spared.
pub const WALK_AGAIN_SHARE: usize = 10;

/// How old a folder's walk may grow at the most, in wall seconds: one
/// this old is walked again by the next walk, whatever share of its root
/// that makes. The hourly marks take a tenth an hour of the roots they
/// walk, cargo's, so on Linux none there grows older than a day and ten
/// hours anyway; a root of installs has no marks, nor has a Mac, and
/// surveys six hours apart would leave the last tenth waiting two days
/// more.
pub const WALK_AGAIN_LATEST: f64 = WALK_AGAIN_AFTER + 10.0 * 3_600.0;

/// How old a folder's walk may grow, in wall seconds, in a survey of a
/// root on a disk that is nearly full or worse, where a build no walk
/// has found is one the pass can't take: the hour the marks walked every
/// tree at before any was spared, so such a disk's surveys read what
/// they did then at most. A pass a forecast sends above filling for a
/// disk still in that band surveys with a day's sparing, as any calm one.
pub const WALK_AGAIN_PRESSED: f64 = 3_600.0;

/// How old the walk of a folder whose stamp moved must be, in wall
/// seconds, before a calm disk's walk goes into it again: as long as a
/// filling disk waits for a build nobody uses, the soonest a band up to
/// filling takes anything a walk finds that isn't spent, so what is found
/// that much later is found by when such a disk's pass could first take
/// it. A folder at work moves at every look, and one walked for that
/// reads all it holds each time.
pub const WALK_AGAIN_CHANGED: f64 = 6.0 * 3_600.0;

/// Which of the folders straight under a root a walk spares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sparing {
    /// One whose stamp holds since its walk, but for its turn by age.
    Unchanged,
    /// As [`Sparing::Unchanged`], but none walked
    /// [`WALK_AGAIN_PRESSED`] ago or longer: a survey's for a disk nearly
    /// full or worse.
    Pressed,
    /// As [`Sparing::Unchanged`], and one whose stamp moved while its
    /// walk is under [`WALK_AGAIN_CHANGED`] old: a walk for a disk no
    /// pass reaches past filling for, of a root no budget holds, since a
    /// budget takes a build minutes old in any band.
    Calm,
}

/// What a daemon's walks go on from: when its marks last came, in wall
/// seconds, and what each root's last walk found, by a survey or by the
/// marks.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Marks {
    /// When the builds were last marked, or none before the first.
    #[serde(skip)]
    pub at: Option<f64>,
    /// Whether a writers' hold kept the last marks from a walk a root
    /// was due, so they come again as the hold ends, not an hour on.
    #[serde(skip)]
    pub owed: bool,
    /// The targets kept, so the marks walk a root again only once it
    /// changed.
    #[serde(default)]
    pub targets: Targets,
    /// The targets and installs kept for each folder straight under a
    /// root, by the folder and the depth left below it, so a walk of a
    /// root goes again only into the folders that changed. On 30
    /// November a root of about 1,600 work trees moved every hour, as
    /// trees came and went, and each marks walk read about 8 GB.
    #[serde(default)]
    pub trees: Targets,
}

/// What a walk of a root gave: what it found where it went, and what the
/// folders it spared held when they were last walked.
#[derive(Debug, Default)]
pub struct Rewalked {
    /// What the root itself and the folders the walk went into hold.
    pub found: Vec<Found>,
    /// The targets and installs each spared folder's last walk found, in
    /// the order that walk found them. A survey asks of each again
    /// whether a walk would still find it ([`discover::found_again`]).
    pub kept: Vec<(PathBuf, Kind)>,
    /// How many folders straight under the root the walk spared.
    pub spared: usize,
    /// The folders the walk couldn't list, or list all of.
    pub unread: Vec<PathBuf>,
}

impl Rewalked {
    /// Every target under the root, found now or kept.
    #[must_use]
    pub fn targets(&self) -> Vec<PathBuf> {
        let found = self.found.iter().map(|tree| (&tree.path, tree.kind));
        let kept = self.kept.iter().map(|(path, kind)| (path, *kind));
        found
            .chain(kept)
            .filter(|(_, kind)| *kind == Kind::Target)
            .map(|(path, _)| path.clone())
            .collect()
    }
}

impl Marks {
    /// Walks `root` to `depth` for its targets and installs, at the wall
    /// time `now` with the root stamped `stamp` just before, going only
    /// into the folders straight under it that changed: one whose own
    /// stamp holds since a walk kept what it held gives that unread,
    /// unless its walk is [`WALK_AGAIN_AFTER`] old and among the one in
    /// [`WALK_AGAIN_SHARE`] this walk goes into again for their age, or
    /// [`WALK_AGAIN_LATEST`] old, or as `sparing` says besides. A root
    /// of work trees moves whenever one is cut or taken, while most trees
    /// in it lie idle.
    ///
    /// A folder spared though its stamp moved gives what its last walk
    /// kept, and leaves the root matching no stamp, so the hourly marks
    /// come back to it until that folder's walk is old enough to go
    /// into. One a walk couldn't list all of isn't spared so.
    ///
    /// What it found is kept for the next walk, a survey's or the marks',
    /// and the root's targets are dated by the oldest walk reused, so the
    /// marks go on walking a root while a folder in it waits its turn. A
    /// walk `stop` cut short found only part, so it keeps nothing. A
    /// folder holding one the walk couldn't list all of is walked again
    /// whatever its stamp, for the builds past what was read, until two
    /// walks in a row miss the same: one that reads at no walk, as
    /// another account's inside a work tree, is then kept as any other,
    /// or its tree would be walked whole by every survey for good.
    ///
    /// # Errors
    ///
    /// When the root can't be read, or `stop` said yes on the way.
    pub fn walk(
        &mut self,
        (root, depth): (&Path, Option<u32>),
        home: Option<&Path>,
        stop: &dyn Fn() -> bool,
        (stamp, now, sparing): (f64, f64, Sparing),
    ) -> io::Result<Rewalked> {
        let below = depth.map(|depth| depth.saturating_sub(1));
        let due = self.trees.due_under((root, below), now);
        let kept = &self.trees;
        let mut spared = Vec::new();
        let mut standing = BTreeSet::new();
        let mut walked = Vec::new();
        let mut oldest = now;
        let mut waits = false;
        let mut unread = Vec::new();
        let found = discover::walk_sparing(
            root,
            depth.map(|depth| depth as usize),
            home,
            (stop, &mut unread),
            &mut |tree| {
                standing.insert(tree.to_owned());
                // Read before the walk goes in, as the root's is, so a
                // folder written while it's walked is stamped otherwise
                // by the next look, which walks it again.
                let stamp = crate::sizes::stamp(tree);
                let unchanged = kept.held((tree, below), stamp, now);
                let waiting = || kept.waiting((tree, below), now);
                let held = unchanged
                    .or_else(|| (sparing == Sparing::Calm).then(waiting).flatten())
                    .filter(|_| !due.contains(tree))
                    .filter(|held| {
                        sparing != Sparing::Pressed || now - held.at < WALK_AGAIN_PRESSED
                    });
                let Some(held) = held else {
                    walked.push((tree.to_owned(), stamp));
                    return false;
                };
                let installs = held.installs.iter().flatten();
                spared.extend(held.targets.iter().map(|path| (path.clone(), Kind::Target)));
                spared.extend(installs.map(|path| (path.clone(), Kind::Install)));
                oldest = oldest.min(held.at);
                waits |= unchanged.is_none();
                true
            },
        )?;
        // What lies under no folder there is the root's own listing.
        let roots_own = |dir: &PathBuf| !standing.iter().any(|tree| dir.starts_with(tree));
        let mut unsettled = waits || unread.iter().any(roots_own);
        for (tree, stamp) in &walked {
            let mut missed: Vec<PathBuf> = unread
                .iter()
                .filter(|dir| dir.starts_with(tree))
                .cloned()
                .collect();
            missed.sort();
            let before = self.trees.0.get(&(tree.clone(), below));
            let settled = missed.is_empty() || before.is_some_and(|walk| walk.unread == missed);
            unsettled |= !settled;
            let held = |kind: Kind| {
                found
                    .iter()
                    .filter(|one| one.kind == kind && one.path.starts_with(tree))
                    .map(|one| one.path.clone())
                    .collect()
            };
            let walk = Walked {
                // A stamp that isn't a number matches none, so the next
                // walk goes in again.
                stamp: if settled { *stamp } else { f64::NAN },
                at: now,
                targets: held(Kind::Target),
                installs: Some(held(Kind::Install)),
                unread: missed,
            };
            self.trees.0.insert((tree.clone(), below), walk);
        }
        // A root whose own listing fell short shows only some of its
        // folders, and the rest aren't gone.
        if !unread.iter().any(roots_own) {
            self.trees.keep_only_under(root, &standing);
        }
        let rewalked = Rewalked {
            found,
            kept: spared,
            spared: standing.len() - walked.len(),
            unread,
        };
        // A root with a folder to walk again matches no stamp, so the
        // marks walk it at their next hour for what that folder holds.
        let stamp = if unsettled { f64::NAN } else { stamp };
        self.targets
            .keep_paths((root, depth), (stamp, oldest), rewalked.targets());
        Ok(rewalked)
    }
}

/// What walks found under each root, by the root as walked, every link
/// resolved, and the depth it was walked to, since a shallower walk finds
/// fewer.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(from = "Vec<Kept>", into = "Vec<Kept>")]
pub struct Targets(BTreeMap<(PathBuf, Option<u32>), Walked>);

/// What one walk of a root found, the root's stamp read just before it
/// began, and when it was walked, in wall seconds. The installs are kept
/// for a folder under a root alone, and by no guard before the surveys
/// spared folders, so one kept without them is walked again.
#[derive(Clone, Debug)]
struct Walked {
    stamp: f64,
    at: f64,
    targets: Vec<PathBuf>,
    installs: Option<Vec<PathBuf>>,
    /// The folders in it the walk couldn't list all of, in order.
    unread: Vec<PathBuf>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    installs: Option<Vec<PathBuf>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    unread: Vec<PathBuf>,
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
                        installs: kept.installs,
                        unread: kept.unread,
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
                let installs = walked.installs.iter().flatten();
                walked.stamp.is_finite()
                    && walked.at.is_finite()
                    && root.to_str().is_some()
                    && walked
                        .targets
                        .iter()
                        .chain(installs)
                        .chain(&walked.unread)
                        .all(|path| path.to_str().is_some())
            })
            .map(|((root, depth), walked)| Kept {
                root,
                depth,
                stamp: walked.stamp,
                at: walked.at,
                targets: walked.targets,
                installs: walked.installs,
                unread: walked.unread,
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
        let walked = Walked {
            stamp,
            at,
            targets,
            installs: None,
            unread: Vec::new(),
        };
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
        let walked = self.0.get(&(root.to_owned(), depth))?;
        let same = walked.stamp.to_bits() == stamp.to_bits() && stamp.is_finite();
        (same && (0.0..WALK_AGAIN_AFTER).contains(&(now - walked.at)))
            .then_some(walked.targets.as_slice())
    }

    /// The targets the last walk of `root` to `depth` found, whatever
    /// the root's stamp and the walk's age, for marks that may not walk.
    #[must_use]
    pub fn kept(&self, (root, depth): (&Path, Option<u32>)) -> &[PathBuf] {
        self.0
            .get(&(root.to_owned(), depth))
            .map_or(&[], |walked| walked.targets.as_slice())
    }

    /// What the last walk of the folder `tree` to `depth` found, while
    /// the folder is still stamped `stamp` as it was before that walk,
    /// however old the walk is, since [`Targets::due_under`] says which a
    /// walk goes into again for their age. None for a stamp that isn't a
    /// number, a walk dated after `now`, or one that kept no installs.
    fn held(&self, (tree, depth): (&Path, Option<u32>), stamp: f64, now: f64) -> Option<&Walked> {
        let walked = self.0.get(&(tree.to_owned(), depth))?;
        let same = walked.stamp.to_bits() == stamp.to_bits() && stamp.is_finite();
        (same && now >= walked.at && walked.installs.is_some()).then_some(walked)
    }

    /// What the last walk of the folder `tree` to `depth` found, whatever
    /// the folder's stamp now, while that walk is under
    /// [`WALK_AGAIN_CHANGED`] old at `now`. None for a walk that kept no
    /// stamp that's a number, as one that couldn't list all of the folder
    /// does, or no installs, or one dated after `now`.
    fn waiting(&self, (tree, depth): (&Path, Option<u32>), now: f64) -> Option<&Walked> {
        let walked = self.0.get(&(tree.to_owned(), depth))?;
        let young = (0.0..WALK_AGAIN_CHANGED).contains(&(now - walked.at));
        (young && walked.stamp.is_finite() && walked.installs.is_some()).then_some(walked)
    }

    /// The folders kept straight under `root`, walked to `depth`, that a
    /// walk at `now` goes into again for their age: those walked
    /// [`WALK_AGAIN_AFTER`] ago or longer, oldest first, one in
    /// [`WALK_AGAIN_SHARE`] of those kept there at most, and with them
    /// every one walked [`WALK_AGAIN_LATEST`] ago or longer.
    fn due_under(&self, (root, depth): (&Path, Option<u32>), now: f64) -> BTreeSet<PathBuf> {
        let under: Vec<(&PathBuf, f64)> = self
            .0
            .iter()
            .filter(|((path, below), _)| *below == depth && path.parent() == Some(root))
            .map(|((path, _), walked)| (path, walked.at))
            .collect();
        let most = under.len().div_ceil(WALK_AGAIN_SHARE);
        let mut old: Vec<_> = under
            .into_iter()
            .filter(|(_, at)| now - at >= WALK_AGAIN_AFTER)
            .collect();
        old.sort_by(|(_, one), (_, other)| one.total_cmp(other));
        old.into_iter()
            .enumerate()
            .filter(|(nth, (_, at))| *nth < most || now - at >= WALK_AGAIN_LATEST)
            .map(|(_, (path, _))| path.clone())
            .collect()
    }
}
