//! What of core.nix's, the harness's and mycelium's merges the running
//! system carries, so a landing waits to be tried until it is on the
//! laptop (WCJQSG, 2026-11-13: Joel tried a line at 20:10 that no switch
//! had carried yet, and it failed, as clock-follows had at 19:35).
//!
//! update-to-main says the core it followed in its last ask's answer,
//! `followed.core`, which is what's running once that ask's `step` is
//! `done`; a failed ask rewrites it, and the folder it's in goes at a
//! boot, so the daemon keeps the last done one in a file of its own.
//! Which merges that commit holds is read from a clone of core's
//! (cadence keeps one, fetched each tick) by the subjects on its first
//! parents, `Merge pull request #N from ...`, as main merges each change.
//! Both that clone and the harness's mirror are another program's to
//! write, so git reads their objects alone, through a git folder of the
//! daemon's own, and obeys nothing that lies in them (`reading`).
//!
//! The harness runs as pi-packages installed it: its `current` link names
//! the commit, whose merges its mirror's history says the same way, read
//! again as the link moves. Mycelium runs as that core's flake.lock pins
//! it, but no clone of mycelium's is kept here, so its pin is told by the
//! time of the commit it pins. That's most often the merge of the
//! change it was bumped for, as on 13 November, when core pinned #152's
//! and the harness wrote #152's landing 7.5 s later; the harness writes
//! one 3 to 34 s after GitHub merges it, so a landing written within
//! 34 s of the pin, or before it, is the pin's own or older. Only a merge
//! within 31 s of the one pinned would be taken as carried when it isn't;
//! mycelium's closest that day were 52 s apart.
//! Where any of it can't be told, nothing is held back, as before.
//!
//! The harness is a folder of core's now, `harness/`, installed from the
//! last of main's first parents to move it, so a merge of core's that
//! moved that folder runs in his sessions only once the install holds
//! it, whatever the system's core is: on 18 December a switch raised two
//! commands into To Try that no session on the laptop had (VV0WMB,
//! 4b0fd8ea). A landing of core's so waits for whichever of the two its
//! merge moved files of, the harness's folder, anything else, or both,
//! as git says the merge's files past its first parent. The install's
//! merges are read in core's clone, not in its mirror, so an install cut
//! from another history holds none of them. Where the install or the
//! files can't be read, a merge the system holds is not let through on
//! that alone (DM2UB0, c98b3c51): it is `untold`, held back and counted,
//! and weighed again at the next read. So is every landing of core's
//! while the clone doesn't hold the core the system followed, as just
//! after a switch that ran ahead of a fetch. Only a machine that can't
//! say which core its system runs, or keeps no clone of core's to read
//! it in, still holds nothing of core's back.
//!
//! When each of core's merges reached the machine is told by the
//! switches the integration record lists, a line a switch with when and
//! the core it ran (`{"at", "revs": {"core"}}`), in the order they ran:
//! what a switch brought is what its first parents hold past the one
//! before, and the latest switch to bring a merge is its. Read from the
//! newest back, the first line that can't be read, or pair git can't
//! say, ends what is told, since a switch back across it may have taken
//! a merge away and brought it again. The time is shown only for a merge
//! the machine is known to carry, and only while the record's newest
//! switch ran the core that runs, so a switch back leaves no date on
//! what it took away, nor does one the record hasn't told yet. The
//! harness's merges carry no time yet: the markers pi-packages leaves
//! in `retired` go with a version it sweeps, and one is written for a
//! build never swapped to, so they don't say each swap.
//!
//! Long because more than half of it is the tests beside it, which build
//! real histories and records for each way an arrival is told; the code
//! itself changes for one reason, what the machine carries and since when.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};

use crate::{clock, file};

/// How long after its merge the harness writes a landing at the most,
/// in ms: 34 s, the most seen on 13 November.
const RECORDED_WITHIN: i64 = 34_000;

/// How many of the latest arrivals are read, so a read stays bounded
/// however long the record grows: a merge older than them goes undated,
/// since a switch at every merge passes them in days, not weeks.
const ARRIVALS_READ: usize = 200;

/// One arrival: when, the commit running before and the commit after;
/// none where the record can't say, which ends what is told before it.
type Arrival = Option<(i64, String, String)>;

/// What of each repository's merges the running system carries, by their
/// numbers, or of mycelium's by the time of its pin, each none where that
/// can't be told.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Carried {
    core: Option<HashSet<u64>>,
    harness: Option<HashSet<u64>>,
    mycelium: Option<i64>,
    /// When the arrival that brought each merge happened, in ms, by its
    /// repository's name and its number, where that's told.
    since: HashMap<&'static str, HashMap<u64, i64>>,
    /// Whether the system's merges are unread only for now: it says
    /// which core it followed and keeps a clone of core's, which doesn't
    /// hold that core yet.
    unfetched: bool,
    /// Core's merges the harness installed holds, where that harness is
    /// cut from core's history, as it is since the harness became a
    /// folder of core's.
    installed: Option<HashSet<u64>>,
    /// What each of core's merges moved, by its number, where read.
    moved: HashMap<u64, Moved>,
}

/// How a landing of core's stands with what runs here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stands {
    /// Whatever its merge moved runs.
    Carried,
    /// Something its merge moved doesn't run yet, or nothing holds it.
    Waits,
    /// The system or the install holds it, but whether that is all its
    /// merge moved can't be read.
    Untold,
}

/// What a landing of core's is held off To Try for, where that isn't
/// only the system's switch: such a one rose with the switch before
/// the daemon weighed the install, so its rising is a return
/// (`back_to_try.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lacks {
    /// The system carries its merge, and the harness installed doesn't
    /// hold what that moved of the harness.
    Install,
    /// Whether it is carried can't be read.
    Reading,
}

/// What one of core's merges moved past its first parent: files under
/// the harness's folder, and files anywhere else.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Moved {
    harness: bool,
    rest: bool,
}

/// Where what runs is said: update-to-main's last answer, the core the
/// daemon kept, core's clone, and where pi-packages installs the harness.
#[derive(Debug, Clone, Copy)]
pub struct Said<'a> {
    pub switched: Option<&'a Path>,
    pub kept: &'a Path,
    pub clone: Option<&'a Path>,
    pub harness: Option<&'a Path>,
    /// The integration's record of switches, a line each.
    pub switches: Option<&'a Path>,
}

impl Carried {
    /// What the system carries, as `said` tells it: core as update-to-main
    /// says it followed once done, else as the daemon kept it, its merges
    /// and mycelium's pin read from core's clone; the harness as installed.
    /// Each done ask's core is kept for the next start.
    pub fn read(said: Said) -> Self {
        let done = said
            .switched
            .and_then(file::read)
            .and_then(|answer| followed(&answer).map(str::to_owned));
        let was = file::read(said.kept).and_then(|kept| kept["core"].as_str().map(str::to_owned));
        if let Some(core) = &done
            && was.as_ref() != Some(core)
            && let Err(why) = keep(said.kept, core)
        {
            eprintln!("agents: can't keep {}: {why}", said.kept.display());
        }
        let through = said.kept.with_file_name(THROUGH);
        let through = through.as_path();
        let core = done.or(was);
        let running = core.clone();
        let (core, mycelium) = match (said.clone, core) {
            (Some(clone), Some(core)) => (
                at_commit(&MERGES, clone, &core, || {
                    first_parents(through, clone, &core)
                }),
                at_commit(&PINS, clone, &core, || {
                    git(through, clone, &["show", &format!("{core}:flake.lock")])
                        .and_then(|lock| pinned(&serde_json::from_str(&lock).ok()?))
                }),
            ),
            _ => (None, None),
        };
        let install = said.harness.and_then(|folder| {
            let commit = installed(&fs::read_link(folder.join("current")).ok()?)?;
            Some((folder.join("mirror.git"), commit))
        });
        let harness = install.as_ref().and_then(|(mirror, commit)| {
            at_commit(&MERGES, mirror, commit, || {
                first_parents(through, mirror, commit)
            })
        });
        let install = install.as_ref().map(|(_, commit)| commit.as_str());
        let (installed, moved) = match (said.clone, &running) {
            (Some(clone), Some(core)) => of_cores(through, clone, core, install),
            _ => (None, HashMap::new()),
        };
        let cloned = said
            .clone
            .is_some_and(|clone| clone.join("objects").is_dir());
        let unfetched = core.is_none() && running.is_some() && cloned;
        let mut since = HashMap::new();
        if let (Some(clone), Some(switches)) = (said.clone, said.switches) {
            // A stray byte costs its line, never the record.
            let lines = fs::read(switches).unwrap_or_default();
            let switches = switched(&String::from_utf8_lossy(&lines));
            if ends_on(&switches, running.as_deref()) {
                since.insert("core.nix", brought(&switches, between(through, clone)));
            }
        }
        Self {
            core,
            harness,
            mycelium,
            since,
            unfetched,
            installed,
            moved,
        }
    }

    /// How core's merge `number` stands here. With the system's merges
    /// unread it is untold where the clone is only behind (`unfetched`),
    /// and else carried, nothing of core's being held back, as before.
    /// With them read, one that
    /// neither the system nor the install holds waits; one both hold is
    /// carried; and one that only one of them holds goes by what its
    /// merge moved: carried where that one holds all of it, waiting
    /// where the other is known to lack some, and untold where its
    /// files, or the install its files need, can't be read.
    fn stands(&self, number: u64) -> Stands {
        let Some(core) = &self.core else {
            return if self.unfetched {
                Stands::Untold
            } else {
                Stands::Carried
            };
        };
        let in_core = core.contains(&number);
        let in_harness = self.installed.as_ref().map(|held| held.contains(&number));
        if in_core && in_harness == Some(true) {
            return Stands::Carried;
        }
        if !in_core && in_harness != Some(true) {
            return Stands::Waits;
        }
        let Some(moved) = self.moved.get(&number) else {
            return Stands::Untold;
        };
        // One of the two holds it: whether that is enough, and whether
        // the other is known to lack it. The system alone is enough for
        // a merge that moved nothing of the harness's, and the install
        // alone for one that moved the harness's files and no others.
        let (enough, other_lacks) = if in_core {
            (!moved.harness, in_harness.is_some())
        } else {
            (moved.harness && !moved.rest, true)
        };
        match (enough, other_lacks) {
            (true, _) => Stands::Carried,
            (false, true) => Stands::Waits,
            (false, false) => Stands::Untold,
        }
    }

    /// When the switch that brought landing `one` happened, in ms: one of
    /// core's the machine is known to carry, where that's told. With what
    /// runs unknown, a merge a switch back took away would keep its date.
    /// Only core's are dated, and one the install carried ahead of the
    /// system says no date, since the install's swaps aren't told.
    pub fn since(&self, one: &Value) -> Option<i64> {
        let (name, number) = numbered(one);
        let number = number?;
        let at = self.since.get(name)?.get(&number).copied()?;
        let carried = self.core.as_ref()?.contains(&number);
        (carried && self.stands(number) == Stands::Carried).then_some(at)
    }

    /// Whether landing `one` is on the running system: one of core's once
    /// whatever its merge moved runs (`stands`), one of the harness's own
    /// repository once its install holds its merge, one of mycelium's once
    /// its pin is surely past it, and any other as it lands. One of the
    /// harness's or mycelium's that can't be told is let through.
    pub fn carries(&self, one: &Value) -> bool {
        let (name, number) = numbered(one);
        let holds = |merged: &Option<HashSet<u64>>| match (merged, number) {
            (Some(merged), Some(number)) => merged.contains(&number),
            _ => true,
        };
        match name {
            "core.nix" => number.is_none_or(|number| self.stands(number) == Stands::Carried),
            "agentic-harness.pi" => holds(&self.harness),
            "mycelium" => match (self.mycelium, clock::ms_of(&one["at"]), number) {
                (Some(pin), Some(at), Some(_)) => at - RECORDED_WITHIN <= pin,
                _ => true,
            },
            _ => true,
        }
    }

    /// Whether landing `one` is held back only because what would say
    /// it is carried can't be read.
    pub fn untold(&self, one: &Value) -> bool {
        let (name, number) = numbered(one);
        name == "core.nix" && number.is_some_and(|number| self.stands(number) == Stands::Untold)
    }

    /// Whether anything is told of the system's core: that it is read,
    /// or that its clone is only behind. Where nothing is, as on a
    /// machine that follows none or where what says it can't be read,
    /// nothing of core's is held back.
    pub fn says_core(&self) -> bool {
        self.core.is_some() || self.unfetched
    }

    /// What landing `one` is held off To Try for, where it is held and
    /// not only waiting for the system's switch.
    pub fn lacks(&self, one: &Value) -> Option<Lacks> {
        let (name, number) = numbered(one);
        let number = number.filter(|_| name == "core.nix")?;
        let in_core = || {
            self.core
                .as_ref()
                .is_some_and(|core| core.contains(&number))
        };
        match self.stands(number) {
            Stands::Untold => Some(Lacks::Reading),
            Stands::Waits if in_core() => Some(Lacks::Install),
            Stands::Waits | Stands::Carried => None,
        }
    }

    /// One whose system and harness both carry exactly `merged` of
    /// core's, for a test.
    #[cfg(test)]
    pub fn of(merged: &[u64]) -> Self {
        Self {
            core: Some(merged.iter().copied().collect()),
            installed: Some(merged.iter().copied().collect()),
            ..Self::default()
        }
    }

    /// One whose system carries exactly `merged` of core's, those among
    /// `harness` having moved the harness alone, and which tells no
    /// harness installed, for a test.
    #[cfg(test)]
    pub fn uninstalled(merged: &[u64], harness: &[u64]) -> Self {
        let moved = |number: &u64| {
            let harness = harness.contains(number);
            (
                *number,
                Moved {
                    harness,
                    rest: !harness,
                },
            )
        };
        Self {
            core: Some(merged.iter().copied().collect()),
            moved: merged.iter().map(moved).collect(),
            ..Self::default()
        }
    }

    /// One telling only that core's merge `number` reached the machine
    /// at `at`, in ms, for a test.
    #[cfg(test)]
    pub fn arrived(number: u64, at: i64) -> Self {
        Self {
            core: Some(HashSet::from([number])),
            installed: Some(HashSet::from([number])),
            since: HashMap::from([("core.nix", HashMap::from([(number, at)]))]),
            ..Self::default()
        }
    }
}

/// Landing `one`'s repository, by its name alone, and its merge's number,
/// where its ref names one. The harness says the repository only as it
/// keeps a landing (its landing-history.ts); one read from a session's
/// presence says none, and its name is then the part of its ref before
/// the `#`, as the harness reads it there. Taken as no repository's, a
/// landing of core's read that way waited for no switch.
fn numbered(one: &Value) -> (&str, Option<u64>) {
    let said = one["ref"].as_str().unwrap_or("");
    let repo = one["repo"].as_str().unwrap_or("");
    let name = match repo.rsplit('/').next() {
        Some(name) if !name.is_empty() => name,
        _ => said.rsplit_once('#').map_or("", |(before, _)| before),
    };
    let number = said
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('#'))
        .and_then(|number| number.parse::<u64>().ok());
    (name, number)
}

/// What was last said of each history, by its folder: the commit it was
/// read at and what that commit holds.
type AtCommit<T> = OnceLock<Mutex<HashMap<PathBuf, (String, T)>>>;

/// The merges each history's commit holds, core's clone's and the
/// harness's mirror's alike, as last read.
static MERGES: AtCommit<HashSet<u64>> = OnceLock::new();

/// When the mycelium each of core's commits pins was made, as last read.
static PINS: AtCommit<i64> = OnceLock::new();

/// The merges of core's the harness installed holds, as last read in
/// core's clone: apart from `MERGES`, which keeps one commit a folder,
/// and the clone's there is the system's.
static INSTALLED: AtCommit<HashSet<u64>> = OnceLock::new();

/// What the merges up to the system's core moved, and what those past
/// it up to the install's commit did, as last read in core's clone.
static MOVED: AtCommit<HashMap<u64, Moved>> = OnceLock::new();
static MOVED_AHEAD: AtCommit<HashMap<u64, Moved>> = OnceLock::new();

/// How many of the latest first parents are asked what they moved, so a
/// read stays bounded: 2,500 of main's reached back 2.7 days on 18
/// December and took git 0.28 s, and a landing waits in To Try one day.
/// An older merge's files go unread, and it is untold where they matter.
const MOVES_READ: &str = "2000";

/// The harness's folder in core's tree.
const HARNESS: &str = "harness/";

/// Of core's merges, read in its clone at `folder`: those the harness
/// installed at `install` holds, none where that commit isn't core's or
/// isn't fetched yet, and what each of the latest up to the system's
/// `core`, and each past it up to the install, moved.
fn of_cores(
    through: &Path,
    folder: &Path,
    core: &str,
    install: Option<&str>,
) -> (Option<HashSet<u64>>, HashMap<u64, Moved>) {
    let installed = install.and_then(|commit| {
        at_commit(&INSTALLED, folder, commit, || {
            first_parents(through, folder, commit)
        })
    });
    let read = |kept, span: &str| {
        at_commit(kept, folder, span, || moves(through, folder, span)).unwrap_or_default()
    };
    let mut moved = read(&MOVED, core);
    // Only where the install is read, so its commit is surely core's.
    if let Some(commit) = install.filter(|commit| installed.is_some() && *commit != core) {
        moved.extend(read(&MOVED_AHEAD, &format!("{core}..{commit}")));
    }
    (installed, moved)
}

/// What each merge among the latest first parents of `span`, a commit
/// or a range, moved past its first parent in the history at `folder`,
/// where git says them, read by way of `through` (`git`).
fn moves(through: &Path, folder: &Path, span: &str) -> Option<HashMap<u64, Moved>> {
    let log = git(
        through,
        folder,
        &[
            "log",
            "--first-parent",
            "--diff-merges=first-parent",
            "--no-renames",
            "--name-only",
            "-z",
            "--format=%x01%s",
            "-n",
            MOVES_READ,
            span,
        ],
    );
    log.map(|log| moved(&log))
}

/// What each merge in `log` moved, by its number: `log` as git writes
/// it for `moves`, each commit opening on a byte of 1, then its subject
/// and the names of the files it moved, a byte of 0 after each, the
/// first name after a line break. A file is the harness's by its path
/// under the harness's folder, so a folder only named like it isn't.
fn moved(log: &str) -> HashMap<u64, Moved> {
    let one = |commit: &str| {
        let mut said = commit.split('\0');
        let number = merged(said.next()?).into_iter().next()?;
        let mut moved = Moved::default();
        for name in said.map(|name| name.trim_start_matches('\n')) {
            if name.starts_with(HARNESS) {
                moved.harness = true;
            } else if !name.is_empty() {
                moved.rest = true;
            }
        }
        Some((number, moved))
    };
    log.split('\u{1}').filter_map(one).collect()
}

/// What `read` says of `commit` in the history at `folder`, kept from
/// the last time it was said there, since a commit's history and files
/// never change. Cadence fetches core's clone every five minutes, and
/// each fetch wakes a read, which had asked git for every one of core's
/// first parents again: 17% of the daemon's time on 3 December, though
/// what runs had not moved. Only the latest commit read in each folder is
/// kept, so what's held stays one history's worth, and nothing git
/// couldn't say is kept, so a commit not yet fetched is asked again.
fn at_commit<T: Clone>(
    kept: &'static AtCommit<T>,
    folder: &Path,
    commit: &str,
    read: impl FnOnce() -> Option<T>,
) -> Option<T> {
    let held = kept.get_or_init(Mutex::default);
    let known = held.lock().ok().and_then(|held| {
        held.get(folder)
            .filter(|(at, _)| at == commit)
            .map(|(_, said)| said.clone())
    });
    if known.is_some() {
        return known;
    }
    let said = read()?;
    if let Ok(mut held) = held.lock() {
        held.insert(folder.to_path_buf(), (commit.to_owned(), said.clone()));
    }
    Some(said)
}

/// The merges on the first parents of `commit` in the history at
/// `folder`, where git says them, read by way of `through` (`git`).
fn first_parents(through: &Path, folder: &Path, commit: &str) -> Option<HashSet<u64>> {
    let log = git(
        through,
        folder,
        &["log", "--first-parent", "--format=%s", commit],
    );
    log.map(|log| merged(&log))
}

/// A history's folder and two of its commits, which name what lies between.
type Span = (PathBuf, String, String);

/// The subjects on the first parents from one commit to another in the
/// history at `folder`, a line each, where git says them, read by way
/// of `through` (`git`). Kept once said, since two commits' history
/// never changes: a re-read asks git only of an arrival it hasn't read
/// before.
fn between<'a>(through: &'a Path, folder: &'a Path) -> impl Fn(&str, &str) -> Option<String> + 'a {
    static SAID: OnceLock<Mutex<HashMap<Span, String>>> = OnceLock::new();
    move |was, now| {
        let key = (folder.to_path_buf(), was.to_owned(), now.to_owned());
        let said = SAID.get_or_init(Mutex::default);
        if let Some(subjects) = said.lock().ok()?.get(&key) {
            return Some(subjects.clone());
        }
        let range = format!("{was}..{now}");
        let log = ["log", "--first-parent", "--format=%s", &range];
        let subjects = git(through, folder, &log)?;
        said.lock().ok()?.insert(key, subjects.clone());
        Some(subjects)
    }
}

/// When each merge last arrived, in ms, by its number: what each of
/// `arrivals`, in the order they ran, brought past the commit before it,
/// as `log` says the first parents between them, of the latest
/// `ARRIVALS_READ`. The latest arrival to bring one is its, since a
/// switch back that dropped it and a switch on that brought it again
/// mean it has run only since the second. Read from the newest back, so
/// an arrival the record or `log` can't say ends it: past that, a date
/// may be from before a switch back. Their own times aren't trusted to
/// order them, so one clock set wrong can't outrank every later switch.
fn brought(arrivals: &[Arrival], log: impl Fn(&str, &str) -> Option<String>) -> HashMap<u64, i64> {
    let latest = arrivals.len().saturating_sub(ARRIVALS_READ);
    let mut since = HashMap::new();
    for arrival in arrivals[latest..].iter().rev() {
        let Some((at, was, now)) = arrival else {
            break;
        };
        if was == now {
            continue;
        }
        let Some(subjects) = log(was, now) else {
            break;
        };
        for number in merged(&subjects) {
            since.entry(number).or_insert(*at);
        }
    }
    since
}

/// Whether the newest of `arrivals` ran the core `running`: past a
/// switch the record hasn't told yet, its dates may be from before a
/// switch back. A boot into an older generation isn't seen here, since
/// `running` is then the core the last done switch kept, not what booted.
fn ends_on(arrivals: &[Arrival], running: Option<&str>) -> bool {
    match (arrivals.last(), running) {
        (Some(Some((_, _, now))), Some(running)) => now == running,
        _ => false,
    }
}

/// Each switch in the integration's record `lines`, when, the core
/// before it and the core it ran, from lines next to each other that
/// both say when and a whole core, in the order the record keeps, which
/// is the order its switches ran. A line that doesn't is a break, since
/// what ran across it isn't said, and a switch past it may have gone
/// through a switch back the pair can't see.
fn switched(lines: &str) -> Vec<Arrival> {
    let said: Vec<Option<(i64, String)>> = lines
        .lines()
        .map(|line| {
            let one = serde_json::from_str::<Value>(line).ok()?;
            let core = one["revs"]["core"].as_str().filter(|core| whole(core))?;
            Some((clock::ms_of(&one["at"])?, core.to_owned()))
        })
        .collect();
    said.windows(2)
        .map(|pair| match pair {
            [Some((_, was)), Some((at, now))] => Some((*at, was.clone(), now.clone())),
            _ => None,
        })
        .collect()
}

/// The git folder of the daemon's own, beside what it keeps, that each
/// read of another program's repository goes through: a `HEAD` and an
/// empty `refs`, and no config.
const THROUGH: &str = "carried-reads.git";

/// What whoever started the daemon, or a git above it, could hand a git
/// of a repository, its config or its objects: none reaches a read.
const CLEARED: [&str; 12] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
    "GIT_NAMESPACE",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_GRAFT_FILE",
    "GIT_SHALLOW_FILE",
    "GIT_REPLACE_REF_BASE",
    "GIT_CONFIG",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
];

/// Git, ready for what to read of the repository whose git folder is
/// `folder`: of that folder its objects alone, by way of the daemon's own
/// git folder `through`. Core's clone is cadence's to write and the
/// harness's mirror pi-packages', and git run in such a folder obeys what
/// lies there, as the daemon: a config planted between two of cadence's
/// sweeps that names a program to run, a replace ref or a commit graph
/// that has a commit read as another. So no config, ref or hook of that
/// folder is read, nor the account's or the machine's config, nor a
/// commit graph among its objects; no object it lacks is fetched; and
/// no folder above it is looked in, as `-C` let git do where the folder
/// read as no repository. Its objects are still its writer's to say.
fn reading(through: &Path, folder: &Path) -> Command {
    let mut git = Command::new("git");
    git.arg("--git-dir")
        .arg(through)
        .args(["-c", "core.commitGraph=false"])
        .env("GIT_OBJECT_DIRECTORY", folder.join("objects"))
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .env("GIT_NO_LAZY_FETCH", "1")
        .stdin(Stdio::null());
    for name in CLEARED {
        git.env_remove(name);
    }
    git
}

/// What git says of the repository whose git folder is `folder`, run
/// with `args` as `reading` has it, where it says it without failing.
/// The daemon's own git folder at `through` is held as `own` has it.
fn git(through: &Path, folder: &Path, args: &[&str]) -> Option<String> {
    own(through)?;
    let ran = reading(through, folder).args(args).output().ok();
    let ran = ran.filter(|ran| ran.status.success())?;
    Some(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// What the `HEAD` of the daemon's own git folder says: a branch that
/// never is, so the folder names no commit.
const HEAD: &str = "ref: refs/heads/none\n";

/// Holds the daemon's own git folder at `through` to what it lays there,
/// that `HEAD` and an empty `refs`, before each read. Git obeys a config
/// in the folder it's pointed at, and a command the harness fences could
/// write beside the daemon's kept file until the fence closed that
/// folder, so anything else found there goes, journalled by name, and
/// the folder is made again.
fn own(through: &Path) -> Option<()> {
    let strays = strays(through);
    if !strays.is_empty() {
        eprintln!("{}", journalled(through, &strays));
        let whole = fs::symlink_metadata(through).is_ok_and(|is| is.is_dir());
        let gone = if whole {
            fs::remove_dir_all(through)
        } else {
            fs::remove_file(through)
        };
        gone.ok()?;
    }
    if !through.join("HEAD").exists() {
        fs::create_dir_all(through.join("refs")).ok()?;
        fs::write(through.join("HEAD"), HEAD).ok()?;
    }
    Some(())
}

/// How many strays the journal names, and how many letters of each.
const NAMED: (usize, usize) = (4, 40);

/// The journal's line for `strays` gone from the folder at `through`:
/// how many, and the first few by name. A name is whatever its writer
/// chose, a line break and a line in the daemon's own voice after it
/// among them, and there may be thousands, so each is cut short with
/// anything but plain letters, digits, spaces and `._/-` replaced.
fn journalled(through: &Path, strays: &[String]) -> String {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "._/- ".contains(letter);
    let said = |name: &String| -> String {
        let letters = name.chars().take(NAMED.1);
        letters
            .map(|letter| if plain(letter) { letter } else { '?' })
            .collect()
    };
    let named: Vec<String> = strays.iter().take(NAMED.0).map(said).collect();
    let more = strays.len().saturating_sub(NAMED.0);
    let more = if more == 0 {
        String::new()
    } else {
        format!(" and {more} more")
    };
    format!(
        "agents: {} held {} the daemon didn't lay there, now gone: {}{more}",
        through.display(),
        strays.len(),
        named.join(", ")
    )
}

/// What lies at `through` that isn't the daemon's own git folder as it
/// lays it, by name: none where it's as laid, or not there yet.
fn strays(through: &Path) -> Vec<String> {
    let plain = |path: &Path| fs::symlink_metadata(path).ok();
    let names = |path: &Path| -> Vec<String> {
        let held = fs::read_dir(path).into_iter().flatten().flatten();
        held.map(|held| held.file_name().to_string_lossy().into_owned())
            .collect()
    };
    let Some(folder) = plain(through) else {
        return Vec::new();
    };
    if !folder.is_dir() {
        return vec!["a file or a link in its place".to_owned()];
    }
    let (head, refs) = (through.join("HEAD"), through.join("refs"));
    let file = plain(&head).is_some_and(|is| is.is_file());
    // A `HEAD` that can't be read isn't the one the daemon laid: the folder
    // then goes whole and is made again, as for one that says otherwise.
    let says = file && fs::read_to_string(&head).is_ok_and(|says| says == HEAD);
    let laid = says && plain(&refs).is_some_and(|is| is.is_dir());
    let mut strays: Vec<String> = names(through)
        .into_iter()
        .filter(|name| !laid || !["HEAD", "refs"].contains(&name.as_str()))
        .collect();
    // Only a `refs` that is a folder of its own is looked in: one that is
    // a link goes by its name, the folder it points at unread.
    if laid {
        strays.extend(names(&refs).into_iter().map(|name| format!("refs/{name}")));
    }
    strays.sort();
    strays
}

/// The commit pi-packages installed, from where its `current` link
/// points, `versions/<commit>`, or `versions/<commit>+<seconds>` where
/// pi-packages built the same commit again.
fn installed(points: &Path) -> Option<String> {
    let folder = points.file_name()?.to_str()?;
    let commit = folder.split_once('+').map_or(folder, |(commit, _)| commit);
    whole(commit).then(|| commit.to_owned())
}

/// When the commit core's `lock` pins mycelium at was made, in ms.
fn pinned(lock: &Value) -> Option<i64> {
    lock["nodes"]["mycelium"]["locked"]["lastModified"]
        .as_i64()
        .map(|seconds| seconds * 1000)
}

/// Whether `commit` names one whole, as forty hexadecimal digits.
fn whole(commit: &str) -> bool {
    commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit())
}

/// The core update-to-main followed, from its last answer `said`, where
/// that ask is done; a failed or stopped one says nothing of what runs.
pub fn followed(said: &Value) -> Option<&str> {
    let core = said["followed"]["core"].as_str()?;
    (said["step"] == "done" && whole(core)).then_some(core)
}

/// The changes merged on first parents whose subjects are `log`, a line
/// each, by their numbers.
pub fn merged(log: &str) -> HashSet<u64> {
    log.lines()
        .filter_map(|line| line.strip_prefix("Merge pull request #"))
        .filter_map(|rest| rest.split(' ').next()?.parse().ok())
        .collect()
}

/// Keeps `core` at `kept`, written whole and renamed into place.
fn keep(kept: &Path, core: &str) -> std::io::Result<()> {
    if let Some(folder) = kept.parent() {
        fs::create_dir_all(folder)?;
    }
    let writing = kept.with_extension("json.new");
    fs::write(&writing, json!({ "core": core }).to_string())?;
    fs::rename(writing, kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORE: &str = "7aab2c55ccf240baa727bd4ac09b82b1079ed695";

    #[test]
    fn only_a_done_ask_says_which_core_runs() {
        let done = json!({"step": "done", "followed": {"core": CORE}});
        assert_eq!(followed(&done), Some(CORE), "a done ask's core runs");
        let failed = json!({"step": "failed", "followed": {"core": CORE}});
        assert_eq!(followed(&failed), None, "a failed ask's core may not run");
        let short = json!({"step": "done", "followed": {"core": "7aab2c55"}});
        assert_eq!(followed(&short), None, "only a whole commit names one");
    }

    #[test]
    fn a_merge_is_read_from_its_subject_on_main() {
        let log = "Merge pull request #4199 from Jitsusama/jitsusama/host-down\n\
                   fix(pi-host): stay quiet\n\
                   Merge pull request #4178 from Jitsusama/eero-narrow\n";
        assert_eq!(
            merged(log),
            HashSet::from([4199, 4178]),
            "each merge by its number, the commits beneath none"
        );
    }

    #[test]
    fn a_landing_of_cores_is_carried_only_once_its_merge_runs() {
        let carried = Carried::of(&[4177]);
        let landing = |repo: &str, at: &str| json!({"repo": repo, "ref": at});
        for (one, carries, why) in [
            (
                landing("Jitsusama/core.nix", "core.nix#4177"),
                true,
                "its merge runs",
            ),
            (
                landing("Jitsusama/core.nix", "core.nix#4178"),
                false,
                "no switch brought it",
            ),
            (
                landing("core.nix", "core.nix#4178"),
                false,
                "core named alone is core",
            ),
            (
                landing("", "core.nix#4178"),
                false,
                "one saying no repository is core's by its ref",
            ),
            (
                landing("", "core.nix#4177"),
                true,
                "and is carried once its merge runs",
            ),
            (
                landing("Jitsusama/mycelium", "mycelium#154"),
                true,
                "mycelium's pin isn't told here",
            ),
            (
                landing("Jitsusama/agentic-harness.pi", "agentic-harness.pi#1521"),
                true,
                "the harness's install isn't told here",
            ),
            (
                landing("", "PLAN-20261113-KRINS0#3"),
                true,
                "a plan's item isn't a merge",
            ),
        ] {
            assert_eq!(carried.carries(&one), carries, "{why}");
        }
        assert!(
            Carried::default().carries(&landing("Jitsusama/core.nix", "core.nix#4178")),
            "with nothing known, nothing waits"
        );
    }

    #[test]
    fn a_landing_of_the_harnesss_is_carried_once_its_install_holds_its_merge() {
        let carried = Carried {
            harness: Some(HashSet::from([1521])),
            ..Carried::default()
        };
        let landing = |number: u64| {
            json!({"repo": "Jitsusama/agentic-harness.pi",
                   "ref": format!("agentic-harness.pi#{number}")})
        };
        assert!(carried.carries(&landing(1521)), "its merge is installed");
        assert!(
            !carried.carries(&landing(1523)),
            "pi-packages hasn't moved to it"
        );
        assert!(
            carried.carries(&json!({"repo": "Jitsusama/core.nix", "ref": "core.nix#4178"})),
            "core's isn't told by the harness's install"
        );
    }

    #[test]
    fn the_harness_install_is_the_commit_its_link_names() {
        let commit = "5e6e94320e16624795aa25b62713ce13557335b8";
        assert_eq!(
            installed(Path::new(&format!("versions/{commit}"))).as_deref(),
            Some(commit),
            "the version's folder is named by its commit"
        );
        assert_eq!(
            installed(Path::new(&format!("versions/{commit}+1795300000"))).as_deref(),
            Some(commit),
            "a rebuild's folder is named by its commit too"
        );
        assert_eq!(
            installed(Path::new("versions/next")),
            None,
            "only a commit names one"
        );
    }

    #[test]
    fn a_landing_of_myceliums_is_carried_once_cores_pin_is_its_merge_or_after() {
        // The pin, 2026-11-13T20:50:01Z, and landings written about it.
        let pin = 1_794_603_001_000;
        let carried = Carried {
            mycelium: Some(pin),
            ..Carried::default()
        };
        let landing =
            |at: &str| json!({"repo": "Jitsusama/mycelium", "ref": "mycelium#155", "at": at});
        for (at, carries, why) in [
            (
                "2026-11-13T20:40:00.000Z",
                true,
                "written well before the pin",
            ),
            (
                "2026-11-13T20:50:08.500Z",
                true,
                "written 7.5 s after, so it's the pin's own merge",
            ),
            (
                "2026-11-13T20:50:36.000Z",
                false,
                "written 35 s after, so merged after it",
            ),
            ("2026-11-13T22:26:00.000Z", false, "merged after the pin"),
        ] {
            assert_eq!(carried.carries(&landing(at)), carries, "{why}");
        }
        assert_eq!(
            pinned(&json!({"nodes": {"mycelium": {"locked": {"lastModified": 1_794_603_001}}}})),
            Some(pin),
            "the pin's time is its commit's, in ms"
        );
    }

    #[test]
    fn a_merge_arrived_with_the_switch_that_brought_it_past_the_one_before() {
        let (a, b, c) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
        // In the order they ran, one clock set back (150), and a switch to
        // the core already running, as one for the machine repository's
        // own change is.
        let arrivals = vec![
            Some((200, a.clone(), b.clone())),
            Some((250, b.clone(), b.clone())),
            Some((300, b.clone(), c.clone())),
            Some((400, c.clone(), b.clone())),
            Some((150, b.clone(), c.clone())),
        ];
        let log = |was: &str, now: &str| match (&was[..1], &now[..1]) {
            ("a", "b") => Some("Merge pull request #10 from x/y\nfix(z): w\n".to_owned()),
            ("b", "c") => Some(
                "Merge pull request #12 from x/y\nMerge pull request #11 from x/y\n".to_owned(),
            ),
            ("c", "b") => Some(String::new()),
            _ => panic!("asked only between the switches next to each other: {was}..{now}"),
        };
        assert_eq!(
            brought(&arrivals, log),
            HashMap::from([(10, 200), (11, 150), (12, 150)]),
            "each merge by the latest switch to run that brought it, after a switch back \
             took it away, whatever its clock said"
        );
    }

    #[test]
    fn dates_are_told_only_while_the_records_last_switch_ran_what_runs() {
        let (a, b) = ("a".repeat(40), "b".repeat(40));
        let record = vec![Some((200, a.clone(), b.clone()))];
        assert!(ends_on(&record, Some(&b)), "the last switch ran what runs");
        assert!(
            !ends_on(&record, Some(&a)),
            "a switch the record hasn't told since"
        );
        assert!(!ends_on(&record, None), "what runs unknown");
        assert!(
            !ends_on(&[Some((200, a, b.clone())), None], Some(&b)),
            "a last line that can't be read"
        );
        assert!(!ends_on(&[], Some(&b)), "no switch on record");
    }

    #[test]
    fn nothing_is_told_from_before_what_the_record_or_git_cant_say() {
        let (a, b, c) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
        let log = |was: &str, now: &str| match (&was[..1], &now[..1]) {
            ("a", "b") => Some("Merge pull request #10 from x/y\n".to_owned()),
            ("b", "c") => Some("Merge pull request #11 from x/y\n".to_owned()),
            _ => None,
        };
        let unread = vec![
            Some((200, a.clone(), b.clone())),
            None,
            Some((300, b.clone(), c.clone())),
        ];
        assert_eq!(
            brought(&unread, log),
            HashMap::from([(11, 300)]),
            "a switch back may hide behind a line that can't be read"
        );
        let unsaid = vec![
            Some((200, a.clone(), b.clone())),
            Some((250, b.clone(), a.clone())),
            Some((300, b.clone(), c)),
        ];
        assert_eq!(
            brought(&unsaid, log),
            HashMap::from([(11, 300)]),
            "nor is a merge dated across a pair git can't say, as a commit gone from the clone"
        );
    }

    #[test]
    fn only_the_latest_arrivals_are_read() {
        let arrivals: Vec<Arrival> = (0..=ARRIVALS_READ)
            .map(|at| {
                Some((
                    i64::try_from(at).unwrap_or(0),
                    format!("{at}"),
                    "x".to_owned(),
                ))
            })
            .collect();
        let asked = std::cell::RefCell::new(Vec::new());
        let _ = brought(&arrivals, |was, _| {
            asked.borrow_mut().push(was.to_owned());
            Some(String::new())
        });
        assert_eq!(asked.borrow().len(), ARRIVALS_READ, "a bounded record");
        assert!(
            !asked.borrow().contains(&"0".to_owned()),
            "the oldest goes unread"
        );
    }

    #[test]
    fn a_merge_whose_history_cant_be_read_arrived_at_no_time_told() {
        let arrivals = vec![Some((200, "a".repeat(40), "b".repeat(40)))];
        assert!(
            brought(&arrivals, |_, _| None).is_empty(),
            "git said nothing"
        );
    }

    #[test]
    fn a_switch_is_read_from_lines_next_to_each_other_that_say_when_and_the_core_whole() {
        let (a, b, c, d) = (
            "a".repeat(40),
            "b".repeat(40),
            "c".repeat(40),
            "d".repeat(40),
        );
        let line = |at: &str, core: &str| json!({"at": at, "revs": {"core": core}}).to_string();
        let lines = [
            line("2026-11-18T06:05:43-05:00", &a),
            line("2026-11-18T07:00:00-05:00", &b),
            line("2026-11-18T07:18:33-05:00", "a3d5300"),
            "not json".to_owned(),
            json!({"revs": {"core": CORE}}).to_string(),
            line("2026-11-18T08:00:00-05:00", &c),
            line("2026-11-18T09:00:00-05:00", &d),
        ]
        .join("\n");
        assert_eq!(
            switched(&lines),
            vec![
                Some((1_795_003_200_000, a.clone(), b.clone())),
                None,
                None,
                None,
                None,
                Some((1_795_010_400_000, c.clone(), d.clone())),
            ],
            "each pair of whole lines, and a break for each across a line that isn't"
        );
    }

    #[test]
    fn a_landing_says_since_when_the_machine_has_had_its_merge() {
        let carried = Carried {
            core: Some(HashSet::from([4177, 4178])),
            installed: Some(HashSet::from([4177, 4178])),
            since: HashMap::from([("core.nix", HashMap::from([(4177, 200)]))]),
            ..Carried::default()
        };
        let landing = |repo: &str, at: &str| json!({"repo": repo, "ref": at});
        for (one, since, why) in [
            (
                landing("Jitsusama/core.nix", "core.nix#4177"),
                Some(200),
                "core's by its switch",
            ),
            (
                landing("Jitsusama/core.nix", "core.nix#4178"),
                None,
                "no switch told brought it",
            ),
            (
                landing("Jitsusama/core.nix", "agentic-harness.pi#1802"),
                None,
                "a ref of another repository's",
            ),
            (
                landing("", "PLAN-20261113-KRINS0#3"),
                None,
                "a plan's item isn't a merge",
            ),
        ] {
            assert_eq!(carried.since(&one), since, "{why}");
        }
        let rolled_back = Carried {
            core: Some(HashSet::from([4176])),
            ..carried.clone()
        };
        assert_eq!(
            rolled_back.since(&landing("Jitsusama/core.nix", "core.nix#4177")),
            None,
            "a merge a switch back took away isn't on the machine since any time"
        );
        let unknown = Carried {
            core: None,
            ..carried
        };
        assert_eq!(
            unknown.since(&landing("Jitsusama/core.nix", "core.nix#4177")),
            None,
            "with what runs unknown, a date may be from before a switch back"
        );
    }

    /// Runs git in `folder` as a test's own, with no settings of the
    /// person's, and answers what it printed.
    fn git_here(folder: &Path, args: &[&str]) -> String {
        let ran = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .output()
            .expect("git runs");
        assert!(ran.status.success(), "git {args:?}: {ran:?}");
        String::from_utf8_lossy(&ran.stdout).trim().to_owned()
    }

    #[test]
    fn the_machine_says_since_when_from_its_switches_in_real_history() {
        let folder = std::env::temp_dir().join(format!("agents-since-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let repo = folder.join("core");
        fs::create_dir_all(&repo).expect("a repository's folder");
        git_here(&repo, &["init", "-q"]);
        let commit = |subject: &str| {
            git_here(&repo, &["commit", "-q", "--allow-empty", "-m", subject]);
            git_here(&repo, &["rev-parse", "HEAD"])
        };
        commit("init");
        let nine = commit("Merge pull request #9 from x/nine");
        let ten = commit("Merge pull request #10 from x/ten");
        let eleven = commit("Merge pull request #11 from x/eleven");

        let switches = folder.join("switches.jsonl");
        let line = |at: i64, core: &str| json!({"at": at, "revs": {"core": core}}).to_string();
        fs::write(
            &switches,
            format!(
                "{}\n{}\n{}\n",
                line(1_000, &nine),
                line(2_000, &ten),
                line(3_000, &eleven)
            ),
        )
        .expect("the switches");
        // The harness's install is the same history, current naming `ten`,
        // so its merge is carried but given no time.
        let harness = folder.join("harness");
        fs::create_dir_all(&harness).expect("its folder");
        let repo = repo.join(".git");
        std::os::unix::fs::symlink(&repo, harness.join("mirror.git")).expect("its mirror");
        std::os::unix::fs::symlink(format!("versions/{ten}"), harness.join("current"))
            .expect("its current");
        let answer = folder.join("last.json");
        let read = |core: &str| {
            fs::write(
                &answer,
                json!({"step": "done", "followed": {"core": core}}).to_string(),
            )
            .expect("an answer");
            Carried::read(Said {
                switched: Some(&answer),
                kept: &folder.join("kept.json"),
                clone: Some(&repo),
                harness: Some(&harness),
                switches: Some(&switches),
            })
        };
        let landing = |repo: &str, number: u64| {
            let name = repo.rsplit('/').next().unwrap_or("");
            json!({"repo": repo, "ref": format!("{name}#{number}")})
        };

        let running = read(&eleven);
        let rolled_back = read(&ten);
        fs::remove_dir_all(&folder).expect("the test's folder gone");

        for (one, since, why) in [
            (
                landing("Jitsusama/core.nix", 9),
                None,
                "the first switch on record brought nothing it can say",
            ),
            (
                landing("Jitsusama/core.nix", 10),
                Some(2_000),
                "core's by the switch that brought it",
            ),
            (
                landing("Jitsusama/core.nix", 11),
                Some(3_000),
                "and not by an earlier one",
            ),
            (
                landing("Jitsusama/agentic-harness.pi", 10),
                None,
                "the harness's swaps aren't told",
            ),
        ] {
            assert_eq!(running.since(&one), since, "{why}");
        }
        assert!(
            running.carries(&landing("Jitsusama/agentic-harness.pi", 10)),
            "though its install carries it"
        );
        assert!(
            running.carries(&landing("Jitsusama/core.nix", 9)),
            "though the machine carries it"
        );
        assert_eq!(
            rolled_back.since(&landing("Jitsusama/core.nix", 11)),
            None,
            "once core runs the commit before, its merge isn't on the machine"
        );
        assert_eq!(
            rolled_back.since(&landing("Jitsusama/core.nix", 10)),
            None,
            "nor is any date told while the record's last switch isn't what runs"
        );
    }

    /// A repository begun in `folder`, with one commit saying `subject`:
    /// the commit.
    fn begun(folder: &Path, subject: &str) -> String {
        fs::create_dir_all(folder).expect("a repository's folder");
        git_here(folder, &["init", "-q", "-b", "main"]);
        git_here(folder, &["commit", "-q", "--allow-empty", "-m", subject]);
        git_here(folder, &["rev-parse", "HEAD"])
    }

    /// A change merged in `repo` as main merges one, a branch's commit
    /// and a merge of it, whose files are those it moved past its first
    /// parent: the merge.
    fn merged_here(repo: &Path, number: u64, files: &[&str]) -> String {
        let branch = format!("b{number}");
        git_here(repo, &["checkout", "-q", "-b", &branch]);
        for file in files {
            let file = repo.join(file);
            fs::create_dir_all(file.parent().expect("a folder")).expect("its folder");
            fs::write(file, number.to_string()).expect("a file");
        }
        git_here(repo, &["add", "-A"]);
        git_here(repo, &["commit", "-q", "-m", "work"]);
        git_here(repo, &["checkout", "-q", "main"]);
        let subject = format!("Merge pull request #{number} from x/{branch}");
        git_here(repo, &["merge", "-q", "--no-ff", "-m", &subject, &branch]);
        git_here(repo, &["rev-parse", "HEAD"])
    }

    /// Which of core's #9 to #14 `machine` carries, and which it holds
    /// back only for what it couldn't read.
    fn of_nine_to_fourteen(machine: &Carried) -> (Vec<u64>, Vec<u64>) {
        let of = |holds: &dyn Fn(&Value) -> bool| -> Vec<u64> {
            (9..=14).filter(|number| holds(&cores(*number))).collect()
        };
        (
            of(&|one| machine.carries(one)),
            of(&|one| machine.untold(one)),
        )
    }

    /// A landing of core's merge `number`.
    fn cores(number: u64) -> Value {
        json!({"repo": "Jitsusama/core.nix", "ref": format!("core.nix#{number}")})
    }

    // A landing held off though the system carries it may have stood in
    // To Try before the install was weighed; one waiting for its switch
    // never did (DM2UB0, 67d08adf: returns are counted, arrivals not).
    #[test]
    fn a_landing_held_off_says_what_it_lacks_unless_it_only_waits_for_its_switch() {
        let harness = Moved {
            harness: true,
            rest: false,
        };
        let behind = Carried {
            core: Some(HashSet::from([1, 2])),
            installed: Some(HashSet::from([1])),
            moved: HashMap::from([(2, harness)]),
            ..Carried::default()
        };
        let unread = Carried::uninstalled(&[1, 2], &[2]);
        let lacks = |machine: &Carried| -> Vec<Option<Lacks>> {
            (1..=3)
                .map(|number| machine.lacks(&cores(number)))
                .collect()
        };
        assert_eq!(
            lacks(&behind),
            vec![None, Some(Lacks::Install), None],
            "with the install behind the system: #1, which both hold, lacks nothing; #2, \
             which moved the harness, lacks the install; #3, which no switch brought, only \
             waits"
        );
        assert_eq!(
            lacks(&unread),
            vec![None, Some(Lacks::Reading), None],
            "with no install told: #2, which moved the harness, lacks a reading"
        );
        assert_eq!(
            behind.lacks(&json!({"repo": "Jitsusama/tide", "ref": "tide#2"})),
            None,
            "a landing of another repository's is said to lack something of core's"
        );
    }

    // At 01:53Z on 18 December 2026 a switch brought core 2b6abd50ab03,
    // and #14532 "Type /needs …" and #14520 "Type /guards …", each of
    // which moved files under harness/ alone, rose into To Try, though
    // the harness the laptop's sessions ran was cut from 366ccb2f, before
    // either: he was told to type two commands no session there had.
    #[test]
    fn a_landing_of_cores_waits_for_whichever_of_the_system_and_the_harness_its_merge_moved() {
        let folder = std::env::temp_dir().join(format!("agents-moved-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let repo = folder.join("core");
        begun(&repo, "init");
        let nine = merged_here(&repo, 9, &["modules/nine"]);
        let ten = merged_here(&repo, 10, &["harness/ten", "harness/lib/ten"]);
        merged_here(&repo, 11, &["modules/eleven"]);
        merged_here(&repo, 12, &["harness/twelve", "modules/twelve"]);
        let thirteen = merged_here(&repo, 13, &["harness/thirteen"]);
        let fourteen = merged_here(&repo, 14, &["harnessed/fourteen"]);
        // Another repository's commit, as a harness not of core's is cut from.
        let apart = folder.join("apart");
        let elsewhere = begun(&apart, "Merge pull request #13 from y/z");

        let switches = folder.join("switches.jsonl");
        let line = |at: i64, core: &str| json!({"at": at, "revs": {"core": core}}).to_string();
        fs::write(
            &switches,
            format!("{}\n{}\n", line(1_000, &nine), line(2_000, &fourteen)),
        )
        .expect("the switches");
        let clone = repo.join(".git");
        let answer = folder.join("last.json");
        // What a machine carries whose system followed `core` and whose
        // harness is installed at `harness` out of the history at `mirror`.
        let read = |core: &str, harness: Option<(&Path, &str)>| {
            fs::write(
                &answer,
                json!({"step": "done", "followed": {"core": core}}).to_string(),
            )
            .expect("an answer");
            let install = folder.join("harness");
            let _ = fs::remove_dir_all(&install);
            if let Some((mirror, commit)) = harness {
                fs::create_dir_all(&install).expect("its folder");
                std::os::unix::fs::symlink(mirror, install.join("mirror.git")).expect("a mirror");
                std::os::unix::fs::symlink(format!("versions/{commit}"), install.join("current"))
                    .expect("its current");
            }
            Carried::read(Said {
                switched: Some(&answer),
                kept: &folder.join("kept.json"),
                clone: Some(&clone),
                harness: harness.is_some().then_some(install.as_path()),
                switches: Some(&switches),
            })
        };
        let carried = of_nine_to_fourteen;

        let system_ahead = read(&fourteen, Some((&clone, &ten)));
        let harness_ahead = read(&nine, Some((&clone, &thirteen)));
        let no_install = read(&fourteen, None);
        let not_cores = read(&fourteen, Some((&apart.join(".git"), &elsewhere)));
        fs::remove_file(&answer).expect("the answer gone");
        let follows_none = Carried::read(Said {
            switched: None,
            kept: &folder.join("none-kept.json"),
            clone: Some(&clone),
            harness: None,
            switches: None,
        });
        fs::remove_dir_all(&folder).expect("the test's folder gone");

        assert_eq!(
            carried(&system_ahead),
            (vec![9, 10, 11, 14], vec![]),
            "with the system at #14 and the harness at #10: #12, which moved both, and #13, \
             which moved the harness alone, wait for the harness, read and not untold; #14 \
             moved a folder only named like it"
        );
        assert_eq!(
            carried(&harness_ahead),
            (vec![9, 10, 13], vec![]),
            "with the system at #9 and the harness at #13: what moved the harness alone is \
             carried as the harness holds it, and #11 and #12 wait for the switch"
        );
        assert_eq!(
            (
                system_ahead.since(&cores(11)),
                system_ahead.since(&cores(13))
            ),
            (Some(2_000), None),
            "one the machine carries says since when, and one waiting for the harness says \
             no time it has been on the machine since"
        );
        for (machine, why) in [
            (&no_install, "no harness is installed here"),
            (
                &not_cores,
                "the harness installed isn't cut from core's history",
            ),
        ] {
            assert_eq!(
                carried(machine),
                (vec![9, 11, 14], vec![10, 12, 13]),
                "{why}: what moved nothing of the harness's goes by the system's core, and \
                 what moved any of it is held back as untold, not let through"
            );
        }
        assert_eq!(
            carried(&follows_none),
            (vec![9, 10, 11, 12, 13, 14], vec![]),
            "a machine that says no core it followed follows no switch: nothing waits there, \
             as before"
        );
    }

    // DM2UB0, d62f0b4b: no landing rises where what would hold it is
    // unread. A switch may follow a core the clone hasn't fetched yet,
    // and letting all of core's through then raised what it didn't bring.
    #[test]
    fn a_followed_core_its_clone_cant_read_holds_cores_landings_as_untold() {
        let folder = std::env::temp_dir().join(format!("agents-unread-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let repo = folder.join("core");
        begun(&repo, "init");
        let nine = merged_here(&repo, 9, &["modules/nine"]);
        let elsewhere = begun(&folder.join("apart"), "Merge pull request #9 from y/z");
        let answer = folder.join("last.json");
        let read = |core: &str, clone: &Path| {
            fs::write(
                &answer,
                json!({"step": "done", "followed": {"core": core}}).to_string(),
            )
            .expect("an answer");
            Carried::read(Said {
                switched: Some(&answer),
                kept: &folder.join("kept.json"),
                clone: Some(clone),
                harness: None,
                switches: None,
            })
        };
        let clone = repo.join(".git");
        let read_whole = read(&nine, &clone);
        let unfetched = read(&elsewhere, &clone);
        let no_clone = read(&nine, &folder.join("none.git"));
        fs::remove_dir_all(&folder).expect("the test's folder gone");

        let stands = |machine: &Carried| (machine.carries(&cores(9)), machine.untold(&cores(9)));
        assert_eq!(
            stands(&read_whole),
            (true, false),
            "a core the clone holds doesn't carry the merge it holds"
        );
        assert_eq!(
            stands(&unfetched),
            (false, true),
            "a core followed that its clone doesn't hold yet let core's landing through \
             unread, where it is to be held back as untold until the clone is fetched"
        );
        assert_eq!(
            stands(&no_clone),
            (true, false),
            "a machine that keeps no clone of core's can tell nothing of it, and holds \
             nothing back, as before"
        );
    }

    // Git ran in core's clone with `-C` and the daemon's surroundings,
    // so what another program left in that folder was the daemon's to obey.
    #[test]
    fn a_read_takes_a_repositorys_objects_and_none_of_its_config_or_refs() {
        let folder = std::env::temp_dir().join(format!("agents-reads-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let clone = folder.join("core.git");
        fs::create_dir_all(&clone).expect("the clone's folder");
        git_here(&clone, &["init", "-q", "--bare"]);
        let commit = |subject: &str, parent: Option<&str>| {
            let tree = git_here(&clone, &["write-tree"]);
            let mut args = vec!["commit-tree", &tree, "-m", subject];
            args.extend(parent.iter().flat_map(|parent| ["-p", *parent]));
            git_here(&clone, &args)
        };
        let nine = commit("Merge pull request #9 from x/nine", None);
        let ten = commit("Merge pull request #10 from x/ten", Some(&nine));
        let through = folder.join(THROUGH);
        let read = || first_parents(&through, &clone, &ten);
        let both = Some(HashSet::from([9, 10]));
        assert_eq!(read(), both, "the commit's merges, read from its objects");
        git_here(&clone, &["replace", &ten, &nine]);
        assert_eq!(
            read(),
            both,
            "a replace ref laid in the clone moves no read"
        );
        let config = clone.join("config");
        let mut laid = fs::read_to_string(&config).expect("the clone's config");
        laid.push_str("[core]\n\trepositoryformatversion = 99\n");
        fs::write(&config, laid).expect("a config laid in the clone");
        assert_eq!(
            read(),
            both,
            "and a config laid there is never read: git run in the clone refuses this one"
        );
        let refuses = "[core]\n\trepositoryformatversion = 99\n";
        fs::write(through.join("config"), refuses).expect("a config laid in the daemon's own");
        fs::write(through.join("refs").join("stray"), &nine).expect("a ref laid there too");
        assert_eq!(
            strays(&through),
            ["config", "refs/stray"],
            "what the daemon didn't lay in its own git folder is found by name"
        );
        assert_eq!(
            read(),
            both,
            "and goes ahead of the next read, so git obeys none of it"
        );
        assert!(
            strays(&through).is_empty(),
            "leaving the folder as the daemon lays it"
        );
        assert!(!through.join("config").exists(), "with no config in it");
        fs::remove_dir_all(&folder).expect("the test's folder gone");
    }

    #[test]
    fn the_daemons_own_git_folder_is_laid_over_whatever_stands_in_its_place() {
        let folder = std::env::temp_dir().join(format!("agents-own-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let through = folder.join(THROUGH);
        let laid = || {
            own(&through).expect("its own git folder");
            let head = fs::read_to_string(through.join("HEAD")).ok();
            (head, through.join("refs").is_dir(), strays(&through))
        };
        let as_laid = (Some(HEAD.to_owned()), true, Vec::new());
        fs::create_dir_all(&through).expect("an empty folder in its place");
        assert_eq!(
            laid(),
            as_laid,
            "an empty folder gains its HEAD and its refs"
        );
        fs::remove_dir_all(&through).expect("the folder gone");
        fs::write(&through, "a file").expect("a file in its place");
        assert_eq!(
            strays(&through),
            ["a file or a link in its place"],
            "a file where the folder goes is no folder of the daemon's"
        );
        assert_eq!(laid(), as_laid, "so it goes, and the folder is laid");
        fs::write(through.join("HEAD"), "ref: refs/heads/main\n").expect("another HEAD");
        assert_eq!(
            strays(&through),
            ["HEAD", "refs"],
            "a HEAD that says otherwise leaves nothing there as the daemon laid it"
        );
        assert_eq!(laid(), as_laid, "so the whole folder is laid again");
        let elsewhere = folder.join("elsewhere");
        fs::create_dir_all(elsewhere.join("theirs")).expect("a folder elsewhere");
        fs::remove_dir(through.join("refs")).expect("its refs gone");
        std::os::unix::fs::symlink(&elsewhere, through.join("refs")).expect("a link for refs");
        assert_eq!(
            strays(&through),
            ["HEAD", "refs"],
            "a refs that is a link is a stray by its name, the folder it points at unread"
        );
        assert_eq!(laid(), as_laid, "and the folder is laid again");
        assert!(
            elsewhere.join("theirs").is_dir(),
            "with nothing gone from elsewhere"
        );
        fs::remove_dir_all(&folder).expect("the test's folder gone");
    }

    #[test]
    fn the_journal_says_how_many_strays_went_and_a_few_by_name_in_plain_letters() {
        let through = Path::new("/own/reads.git");
        let strays = |names: &[&str]| -> Vec<String> {
            names.iter().map(|name| (*name).to_owned()).collect()
        };
        assert_eq!(
            journalled(through, &strays(&["config", "refs/stray"])),
            "agents: /own/reads.git held 2 the daemon didn't lay there, now gone: \
             config, refs/stray",
            "a few strays are each named"
        );
        let long = "x".repeat(90);
        let many = strays(&["a\nagents: all is well", &long, "c", "d", "e", "f"]);
        assert_eq!(
            journalled(through, &many),
            format!(
                "agents: /own/reads.git held 6 the daemon didn't lay there, now gone: \
                 a?agents? all is well, {}, c, d and 2 more",
                "x".repeat(40)
            ),
            "a name's line break and other marks are replaced, a long name is cut short, and \
             past four the rest are counted"
        );
    }

    #[test]
    fn a_read_is_handed_nothing_of_the_daemons_surroundings_or_the_accounts_config() {
        use std::ffi::OsStr;
        let (through, folder) = (Path::new("/own/reads.git"), Path::new("/theirs/core.git"));
        let git = reading(through, folder);
        let args: Vec<&OsStr> = git.get_args().collect();
        assert_eq!(
            args,
            [
                "--git-dir",
                "/own/reads.git",
                "-c",
                "core.commitGraph=false"
            ],
            "the daemon's own git folder, never `-C`, and no commit graph read"
        );
        let envs: HashMap<&OsStr, Option<&OsStr>> = git.get_envs().collect();
        let said = |name: &str| envs.get(OsStr::new(name)).copied();
        for (name, value) in [
            ("GIT_OBJECT_DIRECTORY", "/theirs/core.git/objects"),
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_NO_REPLACE_OBJECTS", "1"),
            ("GIT_NO_LAZY_FETCH", "1"),
        ] {
            assert_eq!(said(name), Some(Some(OsStr::new(value))), "{name} is set");
        }
        for name in CLEARED {
            assert_eq!(said(name), Some(None), "{name} is cleared from the child");
        }
        assert!(
            [
                "GIT_DIR",
                "GIT_WORK_TREE",
                "GIT_INDEX_FILE",
                "GIT_COMMON_DIR"
            ]
            .iter()
            .all(|name| CLEARED.contains(name)),
            "the names that would point git at another repository are among them"
        );
    }

    #[test]
    fn a_commits_merges_are_asked_of_git_once_and_a_missing_one_again() {
        let folder = std::env::temp_dir().join(format!("agents-once-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let upstream = folder.join("upstream");
        fs::create_dir_all(&upstream).expect("upstream's folder");
        git_here(&upstream, &["init", "-q"]);
        let commit = |subject: &str| {
            git_here(&upstream, &["commit", "-q", "--allow-empty", "-m", subject]);
            git_here(&upstream, &["rev-parse", "HEAD"])
        };
        commit("init");
        let ten = commit("Merge pull request #10 from x/ten");
        let clone = folder.join("core.git");
        fs::create_dir_all(&clone).expect("the clone's folder");
        git_here(&clone, &["init", "-q", "--bare"]);
        let fetch = || {
            git_here(
                &clone,
                &["fetch", "-q", &upstream.to_string_lossy(), "HEAD"],
            )
        };
        fetch();
        let eleven = commit("Merge pull request #11 from x/eleven");
        let answer = folder.join("last.json");
        let read = |core: &str| {
            fs::write(
                &answer,
                json!({"step": "done", "followed": {"core": core}}).to_string(),
            )
            .expect("an answer");
            Carried::read(Said {
                switched: Some(&answer),
                kept: &folder.join("kept.json"),
                clone: Some(&clone),
                harness: None,
                switches: None,
            })
        };
        let number = |n: u64| json!({"repo": "Jitsusama/core.nix", "ref": format!("core.nix#{n}")});
        // No commit merges #12, so a read that knows its history holds it
        // back, and so does one of a commit the clone doesn't hold yet,
        // as untold.
        let (eleventh, twelfth) = (number(11), number(12));

        assert!(
            !read(&ten).carries(&eleventh),
            "a commit before a merge doesn't carry it"
        );
        let unfetched = read(&eleven);
        assert!(
            !unfetched.carries(&twelfth) && unfetched.untold(&twelfth),
            "a commit not yet fetched can't say, so what it may hold isn't held back as untold"
        );
        fetch();
        let fetched = read(&eleven);
        assert!(
            fetched.carries(&eleventh) && !fetched.carries(&twelfth),
            "once fetched, the commit is asked again, not kept as unknown"
        );
        fs::remove_dir_all(&clone).expect("the clone gone, so git can say nothing");
        let kept = read(&eleven);
        assert_eq!(
            kept, fetched,
            "a commit read once is never asked of git again"
        );
        assert!(!kept.carries(&twelfth), "so what it holds is still known");
        assert!(
            read(&ten).carries(&twelfth),
            "only the latest commit read is kept, so another is asked again"
        );
        fs::remove_dir_all(&folder).expect("the test's folder gone");
    }

    #[test]
    fn a_done_asks_core_is_kept_for_when_the_answer_is_gone() {
        let folder = std::env::temp_dir().join(format!("agents-carried-{}", std::process::id()));
        let switched = folder.join("last.json");
        let kept = folder.join("agents").join("carried.json");
        fs::create_dir_all(&folder).expect("a folder for the test");
        fs::write(
            &switched,
            json!({"step": "done", "followed": {"core": CORE}}).to_string(),
        )
        .expect("an answer to read");
        let clone = folder.join("core.git");
        let _ = Carried::read(Said {
            switched: Some(&switched),
            kept: &kept,
            clone: Some(&clone),
            harness: None,
            switches: None,
        });
        fs::remove_file(&switched).expect("the answer gone, as at a boot");
        let said = file::read(&kept).expect("the core kept");
        assert_eq!(said["core"], CORE, "the done ask's core is kept");
        fs::remove_dir_all(&folder).expect("the test's folder gone");
    }
}
