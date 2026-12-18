//! Which candidates a pass takes in a band, and in what order, with
//! each band's windows: how long a candidate must have been idle
//! before that band takes it.

use crate::band::Band;
use crate::units::{float, whole};
use serde::{Deserialize, Deserializer, Serialize};
use std::path::PathBuf;

/// The groups a pass takes from, cheapest loss first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Waste,
    Garbage,
    Variants,
    Producers,
    Caches,
    Idle,
    Replaced,
    Occupied,
}

/// What a candidate is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Class {
    Target,
    Install,
    /// An incremental session a newer one of its crate replaced.
    Variant,
    /// Scratch whose source keeps it while healthy for this long.
    Scratch {
        healthy: Option<f64>,
    },
    /// An entry of a quest's `tmp/` while the quest is at work, which its
    /// session may still mean to read: its source keeps one `keeps` awake
    /// seconds with nothing written on a disk no worse than filling.
    QuestTemp {
        keeps: f64,
    },
    /// What a quest at work left in its workspace beside `tmp/`: a lab, a
    /// clone, a run, likelier than `tmp/`'s to be read again.
    QuestScratch,
    /// A link in a quest at work's `tmp/` into the store, which keeps a
    /// build from collection and holds nothing a build can't make again.
    QuestRoot,
    /// A link a tool keeps to hold a build of its own, which it makes
    /// again when next asked, once its place has gone `unused` awake
    /// seconds with nothing written.
    StoreRoot {
        unused: f64,
    },
    /// A snapshot whose process is gone.
    Snapshot,
    /// What git staged in a repository no git works on now.
    GitTemporary,
    /// A quest workspace whose quest is done with it.
    Workspace,
    Temp,
    Trash,
    /// A cache, ranked by how cheaply it refills, taken from a band on.
    Cache {
        rank: u8,
        from: Band,
    },
    Coredump,
    /// A Nix build directory no build holds.
    NixBuild,
    /// An older build of a crate a newer one replaced.
    Replaced,
    /// A batch of Nix's garbage, in the place the garbage policy gave it,
    /// and whether a healthy disk keeps it, being young and in budget.
    Garbage {
        kept: bool,
        order: u16,
    },
    /// A profile's generations that may expire, and whether a healthy
    /// disk keeps them, being young. The guard offers the young only
    /// once its own reading of their store's disk says filling, so a
    /// pass aimed there by a forecast or an account's ask is offered
    /// none. Expiring frees nothing itself: it makes garbage of what
    /// only they kept.
    Generations {
        kept: bool,
    },
    /// A producer's own collection, run every so long, or from a band on.
    Producer {
        every: Option<f64>,
        from: Option<Band>,
    },
    /// A log past its limit, trimmed to its last part.
    Log,
    /// podman's prune of dangling images and build cache, or of every
    /// image no container uses.
    Podman {
        unused: bool,
    },
}

/// Gives every class its kind: the name what it frees is learned under
/// and a journal's line keeps, and whether it's a command's. The one
/// table gives the kinds by class, which the compiler holds to every
/// class, and the classes' kinds by name: a class added says here
/// which it is, and a journal's line is read as its offer was. Kept
/// as two lists, a command's class left out of the names was noted as
/// an entry is, beside the folder it ran in, with nothing said.
macro_rules! kinds {
    ($($class:pat => $name:literal, $command:literal;)*) => {
        /// Each kind's name, and whether it's a command's.
        const KINDS: &[(&str, bool)] = &[$(($name, $command)),*];

        impl Class {
            /// The kind's name, and whether it's a command's.
            const fn named(self) -> (&'static str, bool) {
                match self {
                    $($class => ($name, $command),)*
                }
            }
        }
    };
}

kinds! {
    Class::Target => "target", false;
    Class::Install => "install", false;
    Class::Variant => "variant", false;
    Class::Scratch { .. } => "scratch", false;
    Class::QuestTemp { .. } => "quest-temp", false;
    Class::QuestScratch => "quest-scratch", false;
    Class::QuestRoot => "quest-root", false;
    Class::StoreRoot { .. } => "store-root", false;
    Class::Snapshot => "snapshot", false;
    Class::GitTemporary => "git-temporary", false;
    Class::Workspace => "workspace", false;
    Class::Temp => "temp", false;
    Class::Trash => "trash", false;
    Class::Cache { .. } => "cache", false;
    Class::Coredump => "coredump", false;
    Class::NixBuild => "nix-build", false;
    Class::Replaced => "replaced", false;
    Class::Garbage { .. } => "garbage", true;
    Class::Generations { .. } => "generations", true;
    Class::Producer { .. } => "producer", true;
    Class::Log => "log", false;
    Class::Podman { .. } => "podman", true;
}

impl Class {
    /// Whether it's a command, whose yield is known only by measuring.
    pub fn command(self) -> bool {
        self.named().1
    }

    /// Whether `kind`, as `kind` names a class and a journal's line
    /// keeps it, is a command's: what such a clear took is no entry
    /// of its candidate's name. It lies in the folder that candidate
    /// is named for, or for a profile's generations beside the
    /// profile's own link (`holders::Taken::of`).
    #[must_use]
    pub fn runs(kind: &str) -> bool {
        KINDS.contains(&(kind, true))
    }

    /// Whether `kind` is a class's, as a journal's line keeps it.
    #[must_use]
    pub fn names(kind: &str) -> bool {
        KINDS.iter().any(|(name, _)| *name == kind)
    }

    /// The kind's name, which what it frees is learned under.
    pub fn kind(self) -> &'static str {
        self.named().0
    }
}

/// Something a pass may reclaim. `idle` is the awake time since it was last
/// used, or since it was kept for what it was kept for; `size` is logical.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Candidate {
    #[serde(with = "crate::state::paths::one")]
    pub path: PathBuf,
    pub class: Class,
    #[serde(deserialize_with = "forever_when_null")]
    pub idle: f64,
    pub size: u64,
    /// A shell or agent sits in its tree.
    pub occupied: bool,
    /// How long, in idle seconds, a session that lives keeps it on a
    /// disk that fills, where its tree is one that session's quest
    /// lists or its broker's record holds: none where no session does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_keeps: Option<f64>,
    /// Its tree is finished or gone, or it's a pinned snapshot's build
    /// nobody has used for an hour, one of its older builds an hour unused,
    /// its incremental session while nobody sits in it, or a build past
    /// its source's budget, counting the most recently used first.
    pub spent: bool,
    /// The checkout it was built for, when known.
    #[serde(default, with = "crate::state::paths::maybe")]
    pub checkout: Option<PathBuf>,
}

/// What tells one of a pass's candidates from every other: its path and
/// its kind. Each thing a pass keeps of a candidate is kept under it.
pub type Key = (PathBuf, &'static str);

impl Candidate {
    /// What tells it from every other a pass is offered. Its path alone
    /// doesn't: an entry may lie at the very name a command's candidate
    /// is given, its folder's and the command's mark, and looked up by
    /// the path alone each of the two was taken as the other's offer
    /// said, the command run twice and the entry never cleared.
    pub fn key(&self) -> Key {
        (self.path.clone(), self.class.kind())
    }
}

/// An idle time read back: JSON writes one that's forever, as a producer
/// that never ran is, as null, and a survey holding one must still read.
fn forever_when_null<'de, D: Deserializer<'de>>(read: D) -> Result<f64, D::Error> {
    Ok(Option::<f64>::deserialize(read)?.unwrap_or(f64::INFINITY))
}

/// One candidate a plan takes, by its index among those offered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub index: usize,
    pub group: Group,
    pub predicted: u64,
}

const HOUR: f64 = 3600.0;
const DAY: f64 = 86400.0;

/// How long nothing may have written to a cache before a filling disk takes
/// it, ahead of its own band.
pub const CACHE_UNWRITTEN: f64 = 7.0 * DAY;

/// A window per band, healthy first: how long a candidate must have been
/// idle, in awake seconds, before that band takes it. None never does.
pub type Windows = [Option<f64>; 4];

const NEVER: Option<f64> = None;
const AT_ONCE: Option<f64> = Some(0.0);

#[expect(
    clippy::unnecessary_wraps,
    reason = "a window in the table is an Option, where None is never"
)]
fn hours(n: f64) -> Option<f64> {
    Some(n * HOUR)
}

#[expect(clippy::unnecessary_wraps, reason = "a window, as hours and days are")]
fn minutes(n: f64) -> Option<f64> {
    Some(n * 60.0)
}

#[expect(
    clippy::unnecessary_wraps,
    reason = "a window in the table is an Option, where None is never"
)]
fn days(n: f64) -> Option<f64> {
    Some(n * DAY)
}

/// Whether a Clear Joel asks for takes it: what a critically full disk
/// takes now, but nothing a build or a shell is using and none of the
/// store's garbage, which its own policy collects.
pub fn clears(candidate: &Candidate) -> bool {
    group(candidate, Band::CriticallyFull)
        .is_some_and(|group| !matches!(group, Group::Occupied | Group::Garbage))
}

/// How many seconds on the first of `candidates` the band doesn't take
/// yet will have been idle long enough that together they hold `bytes`,
/// if they ever will: what a pass that found nothing more to take can
/// wait for, since a candidate enters the plan only by its idle time
/// growing to its window. One used meanwhile grows younger, so it ripens
/// later, never sooner; one in the plan already was judged by that pass,
/// and one the band never takes, as a build someone sits in, never counts.
/// Less than `bytes` ripening ever is none, and an offer of no size, as a
/// producer's, holds nothing toward it: a survey reads gigabytes, so what
/// ripens is worth one only for what it holds. Each holds what `ratio`
/// says its kind frees of its size, as the plan predicts a clear, so a
/// kind that frees a twentieth of its size counts for a twentieth.
pub fn ripens(
    candidates: &[Candidate],
    band: Band,
    bytes: u64,
    ratio: impl Fn(Class) -> f64,
) -> Option<f64> {
    let mut ripening: Vec<(f64, u64)> = candidates
        .iter()
        .filter_map(|candidate| {
            let frees = whole(float(candidate.size) * ratio(candidate.class).max(0.0));
            Some((ripe_in(candidate, band)?, frees))
        })
        .collect();
    ripening.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut held = 0_u64;
    ripening.into_iter().find_map(|(seconds, size)| {
        held = held.saturating_add(size);
        (held >= bytes).then_some(seconds)
    })
}

/// How long until `band` takes `candidate` by its idle time alone, if it
/// ever will and doesn't already, by its window at the age it will be
/// then: a dump under a day no band but the worst takes, and from a day a
/// filling disk takes it at once.
fn ripe_in(candidate: &Candidate, band: Band) -> Option<f64> {
    let now = windows(candidate).1[band as usize];
    let window = match (now, &candidate.class) {
        (None, Class::Coredump) if candidate.idle < DAY => {
            let aged = Candidate {
                idle: DAY,
                ..candidate.clone()
            };
            windows(&aged).1[band as usize].map(|window| window.max(DAY))
        }
        _ => now,
    }?;
    (candidate.idle < window).then_some(window - candidate.idle)
}

/// How long a `class` whose windows don't turn on what it is must idle
/// before a disk no worse than filling takes it, if one ever does: the
/// sooner of what a healthy and a filling disk wait for it, before which
/// a survey for such a disk needn't date its kind again.
pub fn calm_window(class: Class) -> Option<f64> {
    let kind = Candidate {
        path: PathBuf::new(),
        class,
        idle: 0.0,
        size: 0,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    };
    let (_, windows) = windows(&kind);
    match (
        windows[Band::Healthy as usize],
        windows[Band::Filling as usize],
    ) {
        (Some(healthy), Some(filling)) => Some(healthy.min(filling)),
        (healthy, filling) => healthy.or(filling),
    }
}

/// The group a band takes a candidate in, if it takes it at all.
pub fn group(candidate: &Candidate, band: Band) -> Option<Group> {
    let (group, windows) = windows(candidate);
    let window = windows[band as usize]?;
    (candidate.idle >= window).then_some(group)
}

/// The group a candidate goes in, and how long it must have been idle
/// before each band takes it: the plan's table, as `unheld` gives it,
/// with what a session that lives keeps.
///
/// A build or a store root in a tree a live session's quest lists is
/// that session's working set, by the best sign there is. By the
/// table alone a disk nearly full takes each two hours unused, and
/// one its session wants again is built again, which frees nothing
/// that lasts and writes the same bytes twice: that is read from the
/// table and not yet measured, and the line a pass says of what it
/// left for sessions is there to measure it. So a filling disk and a
/// nearly full one wait for it as long as its session keeps it, where
/// their own clock is shorter; a keeping shorter than a band's clock
/// leaves that clock as it is. Sessions live for weeks, so the keeping
/// is bounded, by a day unless its source says otherwise: past that
/// unbuilt or unwritten it is no working set, and goes as any would.
/// No band waits longer for it than a healthy disk does, which for a
/// store root is as long as its source keeps one. A build someone
/// sits in is kept as long as an empty tree's, so the stronger sign
/// never has the shorter clock. A critically full disk waits for
/// nothing it wouldn't anyway.
pub fn windows(candidate: &Candidate) -> (Group, Windows) {
    let (group, mut windows) = unheld(candidate);
    // A spent build's healthy clock is no time, so the bound below
    // keeps nothing of it, unless someone sits in it, when it goes
    // only as a build sat in does, however finished its quest is.
    let kept = matches!(candidate.class, Class::Target | Class::StoreRoot { .. });
    if let Some(keeps) = candidate.session_keeps.filter(|_| kept) {
        let longest = windows[Band::Healthy as usize].unwrap_or(f64::INFINITY);
        for band in [Band::Filling, Band::NearlyFull] {
            let window = &mut windows[band as usize];
            *window = window.map(|window| window.max(keeps.min(longest)));
        }
    }
    (group, windows)
}

/// Whether a session that lives is all that keeps `candidate` from
/// `band`: one the band would take were no session keeping it.
pub fn kept_for_a_session(candidate: &Candidate, band: Band) -> bool {
    let window = |(_, windows): (Group, Windows)| windows[band as usize];
    let ripe = |window: Option<f64>| window.is_some_and(|window| candidate.idle >= window);
    ripe(window(unheld(candidate))) && !ripe(window(windows(candidate)))
}

/// The plan's table for a candidate no session keeps; a tree someone
/// sits in goes only as occupied, however finished it is.
fn unheld(candidate: &Candidate) -> (Group, Windows) {
    let tree = matches!(candidate.class, Class::Target | Class::Install);
    let (group, windows): (Group, Windows) = match candidate.class {
        Class::Target | Class::Install if candidate.occupied => match candidate.class {
            Class::Target => (Group::Occupied, [NEVER, NEVER, days(1.0), AT_ONCE]),
            _ => (Group::Occupied, [NEVER, NEVER, NEVER, AT_ONCE]),
        },
        _ if tree && candidate.spent => (Group::Waste, [AT_ONCE; 4]),
        // A pinned snapshot's incremental sessions while nobody builds
        // there, and its older builds an hour unused, serve no one; nor
        // does a leftover from before this boot, with no maker left to
        // come back.
        Class::Variant | Class::Replaced | Class::Temp if candidate.spent => {
            (Group::Waste, [AT_ONCE; 4])
        }
        // Even a healthy disk sheds a build or an install nobody has used
        // for a week or two of awake time: one wanted again costs a build,
        // and keeping every one ever made is how a disk fills.
        Class::Target => (Group::Idle, [days(7.0), hours(6.0), hours(2.0), AT_ONCE]),
        Class::Install => (Group::Idle, [days(14.0), days(3.0), hours(2.0), AT_ONCE]),
        Class::Variant => (
            Group::Variants,
            [days(7.0), days(1.0), hours(2.0), hours(2.0)],
        ),
        Class::Scratch { healthy } => (
            Group::Variants,
            [healthy, days(1.0), hours(6.0), hours(2.0)],
        ),
        // A quest at work may come back for what it left, so its source
        // says how long with nothing written is the sign it won't, on a
        // disk merely filling too, a week unless it says: on one laptop
        // that sat filling for days, its quests' tmp/ folders held
        // 124 GiB, a quarter unwritten for a week. A nearly full disk
        // waits a day, or as long as the source says where that is
        // sooner, and a critically full one six hours, which no source
        // says less than.
        Class::QuestTemp { keeps } => (
            Group::Idle,
            [Some(keeps), Some(keeps), Some(keeps.min(DAY)), hours(6.0)],
        ),
        // Beside tmp/, a lab or a run is likelier to be read again, so a
        // disk nearly full waits two days for one rather than one. On one
        // laptop on 11 November, 53 GiB lay there, 11 GiB of it unwritten
        // for a week.
        Class::QuestScratch => (Group::Idle, [days(7.0), days(7.0), days(2.0), hours(12.0)]),
        // A build a quest linked into its tmp/ is made again in minutes, or
        // fetched, so a day unwritten is enough whatever the band. On one
        // laptop on 12 November, 51 such links held 4.3 GiB of the store,
        // some unwritten for eighteen days.
        Class::QuestRoot => (Group::Idle, [days(1.0), days(1.0), hours(6.0), hours(6.0)]),
        // Its source says how long its tool's builds are worth keeping;
        // a disk nearly full waits no more than six hours, as for a
        // quest's links. On one laptop on 12 November, development
        // shells' links in trees a day unused held 9.7 GiB of the store.
        Class::StoreRoot { unused } => {
            let pressed = Some(unused.min(6.0 * HOUR));
            (Group::Idle, [Some(unused), Some(unused), pressed, pressed])
        }
        // Of a log, what's trimmed is history nobody reads; the rest stays.
        Class::Snapshot | Class::GitTemporary | Class::NixBuild | Class::Log => {
            (Group::Waste, [AT_ONCE; 4])
        }
        // A quest that's over owns nothing: its scratch goes once nothing
        // has written to it for a few minutes, whatever the disk's band.
        Class::Workspace => (Group::Waste, [minutes(10.0); 4]),
        Class::Trash => (Group::Waste, [days(30.0), days(7.0), days(1.0), AT_ONCE]),
        Class::Temp => (Group::Waste, [days(1.0), days(1.0), hours(6.0), hours(2.0)]),
        // A cache goes from its own band on; before it, on a filling disk,
        // once nothing has written to it for a week, since a cache in use
        // is written to all the time and one that isn't refills when asked.
        Class::Cache { from, .. } => {
            let from = |band: Band| {
                if band >= from {
                    AT_ONCE
                } else if band >= Band::Filling {
                    Some(CACHE_UNWRITTEN)
                } else {
                    NEVER
                }
            };
            (
                Group::Caches,
                [
                    from(Band::Healthy),
                    from(Band::Filling),
                    from(Band::NearlyFull),
                    from(Band::CriticallyFull),
                ],
            )
        }
        Class::Coredump if candidate.idle < DAY => {
            (Group::Occupied, [NEVER, NEVER, NEVER, AT_ONCE])
        }
        // A crash is in the journal once its dump is a day old, and on 9
        // November two of Nix's from two days before held 3.7 GB of a disk
        // filling for days, so a filling disk keeps them only that day.
        Class::Coredump => (Group::Waste, [days(7.0), days(1.0), days(1.0), AT_ONCE]),
        Class::Replaced => (
            Group::Replaced,
            [
                Some(3.0 * DAY),
                Some(DAY + HOUR),
                Some(DAY + HOUR),
                Some(DAY + HOUR),
            ],
        ),
        // Their own policies decide how much each takes.
        // What's young and within budget waits for a filling disk.
        Class::Garbage { kept: true, .. } | Class::Generations { kept: true } => {
            (Group::Garbage, [NEVER, AT_ONCE, AT_ONCE, AT_ONCE])
        }
        Class::Garbage { kept: false, .. } | Class::Generations { kept: false } => {
            (Group::Garbage, [AT_ONCE; 4])
        }
        Class::Producer { every, from } => {
            let window = |band: Band| producer_window(every, from, band);
            (
                Group::Producers,
                [
                    window(Band::Healthy),
                    window(Band::Filling),
                    window(Band::NearlyFull),
                    window(Band::CriticallyFull),
                ],
            )
        }
        // At most hourly, like a producer's, once the disk fills. Images no
        // container uses go once a day on a filling disk: on 9 November they
        // were 16.6 of podman's 16.9 GB and grew 3 GB a day, on a disk that
        // had been filling for days and so never pruned them.
        Class::Podman { unused: false } => {
            (Group::Caches, [NEVER, hours(1.0), hours(1.0), hours(1.0)])
        }
        Class::Podman { unused: true } => {
            (Group::Occupied, [NEVER, days(1.0), hours(1.0), hours(1.0)])
        }
    };
    (group, windows)
}

/// How long a producer waits between runs in `band`, or none where no
/// pass in that band takes it: its schedule's `every`, and from its band
/// `from` on as often as an hour allows, so a band that keeps returning
/// doesn't run a long collection every pass.
pub fn producer_window(every: Option<f64>, from: Option<Band>, band: Band) -> Option<f64> {
    match from {
        Some(from) if band >= from => Some(every.map_or(HOUR, |every| every.min(HOUR))),
        _ => every,
    }
}

/// What a band takes, cheapest loss first: by group, caches by how cheaply
/// they refill, then the longest idle. Waste costs nothing to lose, so it
/// goes largest first, and a few big builds aren't left behind thousands of
/// small temp entries that are idle longer. With a shortfall the plan stops once
/// what it predicts freeing covers it, each candidate predicted at its size
/// times the share of its size its class has been measured to free; without
/// one, as on a healthy disk's upkeep, it takes everything due.
pub fn plan(
    candidates: &[Candidate],
    band: Band,
    shortfall: Option<u64>,
    ratio: impl Fn(Class) -> f64,
) -> Vec<Step> {
    let mut steps: Vec<Step> = candidates
        .iter()
        .enumerate()
        .filter_map(|(index, candidate)| {
            let group = group(candidate, band)?;
            let predicted = whole(float(candidate.size) * ratio(candidate.class).max(0.0));
            Some(Step {
                index,
                group,
                predicted,
            })
        })
        .collect();
    let rank = |step: &Step| match candidates[step.index].class {
        Class::Cache { rank, .. } => u16::from(rank),
        // After every cache: images are the slowest to fetch again.
        Class::Podman { .. } => u16::MAX,
        // Generations, ranked with everything else at 0, come first, since
        // what they free is garbage, then the garbage policy's own order: by
        // age, then by size.
        Class::Garbage { order, .. } => order.saturating_add(1),
        _ => 0,
    };
    steps.sort_by(|a, b| {
        let idle = |step: &Step| candidates[step.index].idle;
        let size = |step: &Step| candidates[step.index].size;
        let waste = a.group == Group::Waste && b.group == Group::Waste;
        (a.group, rank(a))
            .cmp(&(b.group, rank(b)))
            .then_with(|| {
                if waste {
                    size(b).cmp(&size(a))
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .then(idle(b).total_cmp(&idle(a)))
    });
    if let Some(shortfall) = shortfall {
        let mut covered = 0;
        let enough = steps.iter().position(|step| {
            covered += step.predicted;
            covered >= shortfall
        });
        if let Some(last) = enough {
            steps.truncate(last + 1);
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::KINDS;

    // Which kinds are a command's is said once, in the table of
    // classes, and read from there by a pass, a journal's line and a
    // clear's note. The table itself is read here: a list of classes
    // kept beside it by hand passed for a class added as a command's
    // and left off the list.
    #[test]
    fn the_kinds_a_command_runs_are_garbage_generations_producers_and_podmans_alone() {
        let run: Vec<&str> = KINDS
            .iter()
            .filter(|(_, command)| *command)
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(
            run,
            ["garbage", "generations", "producer", "podman"],
            "the kinds a command runs"
        );
        let mut names: Vec<&str> = KINDS.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(
            names.len(),
            KINDS.len(),
            "two classes share a kind's name, so a journal's line can't say which it was"
        );
    }
}
