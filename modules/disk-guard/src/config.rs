//! What Nix tells the guard: its scope, its bands and its sources.
//!
//! Nix renders one JSON file per daemon, and the build runs `check-config`
//! over it, so a field this doesn't know, a path that isn't absolute or a
//! source the scope doesn't own fails the build rather than the daemon.
//! Long because it is that file's whole shape: every setting a machine
//! can write is read and checked here, in one place.

use crate::band::Band;
use crate::hours::Hours;
use crate::units::{Size, Span};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

/// What the store's collection, its commands and its candidates are
/// named for. No source's command may go by it.
pub const GARBAGE: &str = "garbage";

/// Refuses a source whose name a command of the guard's own goes by,
/// since two commands of one name share when each last ran and what
/// the guard says of each.
fn named_apart(
    name: &str,
    source: &Source,
    sources: &BTreeMap<String, Source>,
) -> Result<(), String> {
    // A command's candidate is named for its folder and its source,
    // the one after the other with a `#` between (`survey::named`),
    // and where its clear took from is read back out of that name. A
    // `/` or a `#` in the source's had the clear noted at a path no
    // place lies in, the place it ran in resting on its size from
    // before, with nothing said.
    let command = matches!(source, Source::Producer { .. } | Source::Podman { .. });
    if command && name.contains(['/', '#']) {
        return Err(
            "its command's candidate is named for its folder and this name, a `#` between, \
             so the name may hold no `/` or `#`: give this source another"
                .to_owned(),
        );
    }
    // The collection's step is held off by when `garbage` last ran, and
    // a producer's news is told by its name, so each would rest on the
    // other's run.
    if name == GARBAGE && matches!(source, Source::Producer { .. } | Source::Podman { .. }) {
        return Err(
            "the Nix store's collection goes by that name, so give this source another".to_owned(),
        );
    }
    // Whatever its kind, the name would be read as this source and
    // never as the prune, whose rest would be forgotten.
    let podmans = |podman: &&str| matches!(sources.get(*podman), Some(Source::Podman { .. }));
    if let Some(podman) = name.strip_suffix(":unused").filter(podmans) {
        return Err(format!(
            "the second prune of the podman source {podman} goes by that name, so give this \
             source another"
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    User,
    System,
}

/// Where each band starts, as free space under which it applies, and the free
/// space a pass reclaims towards. Each band still reads by the key it once
/// had, since machines' configs outside this repository set those keys.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bands {
    #[serde(default = "Bands::filling", alias = "pressure")]
    pub filling: Size,
    #[serde(default = "Bands::nearly_full", alias = "urgent")]
    pub nearly_full: Size,
    #[serde(default = "Bands::critically_full", alias = "critical")]
    pub critically_full: Size,
    #[serde(default = "Bands::target")]
    pub target: Size,
}

impl Bands {
    // Routine reclaiming starts at a quarter free and reaches for over a
    // third, so a workstation keeps room for its next builds, and the
    // nearly and critically full bands begin well before the disk is full.
    fn filling() -> Size {
        Size::Percent(25.0)
    }
    fn nearly_full() -> Size {
        Size::Percent(10.0)
    }
    fn critically_full() -> Size {
        Size::Percent(4.0)
    }
    /// Refuses bands out of order where their units let it show: each
    /// band under the one before, and the target over filling's. Bytes
    /// against a share are ordered on each filesystem, where the band
    /// thresholds fold them.
    fn check(&self) -> Result<(), String> {
        // Whether `a` is surely more than `b`.
        let over = |a: Size, b: Size| match (a, b) {
            (Size::Bytes(a), Size::Bytes(b)) => a > b,
            (Size::Percent(a), Size::Percent(b)) => a > b,
            _ => false,
        };
        let written = |size: Size| match size {
            Size::Bytes(bytes) => bytes.to_string(),
            Size::Percent(share) => format!("{share}%"),
        };
        if over(self.nearly_full, self.filling) {
            return Err(format!(
                "nearly_full {} is over filling {}",
                written(self.nearly_full),
                written(self.filling)
            ));
        }
        if over(self.critically_full, self.nearly_full) {
            return Err(format!(
                "critically_full {} is over nearly_full {}",
                written(self.critically_full),
                written(self.nearly_full)
            ));
        }
        if over(self.filling, self.target) {
            return Err(format!(
                "target {} is under filling {}",
                written(self.target),
                written(self.filling)
            ));
        }
        Ok(())
    }

    fn target() -> Size {
        Size::Percent(35.0)
    }
}

/// How a pass that can wait paces its deletes: a rest after every `files`
/// unlinks of at least `rest`. The default rest outlasts Btrfs's commit
/// interval of thirty seconds, so each batch goes in a commit of its own.
/// The rest is the only spacing a routine pass has: it waits out a commit
/// to measure once in a gigabyte, not after every batch.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pacing {
    #[serde(default = "Pacing::files")]
    pub files: usize,
    #[serde(default = "Pacing::rest")]
    pub rest: Span,
}

impl Pacing {
    fn files() -> usize {
        2000
    }

    fn rest() -> Span {
        Span(Duration::from_secs(30))
    }
}

impl Default for Pacing {
    fn default() -> Pacing {
        Pacing {
            files: Pacing::files(),
            rest: Pacing::rest(),
        }
    }
}

impl Default for Bands {
    fn default() -> Bands {
        Bands {
            filling: Bands::filling(),
            nearly_full: Bands::nearly_full(),
            critically_full: Bands::critically_full(),
            target: Bands::target(),
        }
    }
}

/// How a cache is trimmed short of emptying it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CacheProtocol {
    /// Go's build cache, whose entries' modification times say when each
    /// was last used, so the oldest go first, as Go's own trim takes them.
    GoBuild,
}

/// Something a source names as regenerable, and how to judge it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Source {
    /// Roots holding checkouts and the cargo targets built from them.
    Cargo {
        roots: Vec<PathBuf>,
        #[serde(default)]
        depth: Option<u32>,
        /// The most its builds nobody is running may hold, newest first;
        /// past it, the least recently used go in any band.
        #[serde(default)]
        budget: Option<Size>,
    },
    /// Roots holding `node_modules` and `.venv` installs.
    Installs {
        roots: Vec<PathBuf>,
        #[serde(default)]
        depth: Option<u32>,
    },
    /// A directory that refills on demand, emptied from a band on.
    Cache {
        path: PathBuf,
        #[serde(default = "nearly_full")]
        from: Band,
        #[serde(default)]
        protocol: Option<CacheProtocol>,
        /// Where it stands among caches, cheapest to refill first.
        #[serde(default = "middle_rank")]
        rank: u8,
    },
    /// Entries that go once nothing has written to them for the band's
    /// window, while healthy only with a window of their own.
    Scratch {
        path: PathBuf,
        #[serde(default)]
        healthy: Option<Span>,
    },
    /// Entries named for the process that made them, kept while it lives.
    Snapshots {
        path: PathBuf,
        pattern: String,
        command: String,
    },
    /// Quest workspaces, judged by their quest's README. `trees`, when
    /// given, is a tree broker's records, one JSON file per tree naming
    /// its `path` and the `owners` holding it: a tree none of them still
    /// holds, and no quest going lists, has its builds spent. `sessions`,
    /// when given, is the harness's record of each coding session and the
    /// quest it works on: a quest none of them still works on has its
    /// trees' builds spent. `rosters`, when given, is pi's hosts' rosters,
    /// one JSON file per host listing the conversations it holds: a quest
    /// one of them names is worked on even while its host is down.
    /// `parked`, when given, is the harness's markers of the sessions it
    /// parked, one JSON file named for each session and naming the
    /// `quest` it had loaded: a session one of this boot and the last
    /// week awake is named for goes on, and so does its quest
    /// (`parks::read`).
    /// `shared` is the folders of mycelium's ledgers, one for each realm
    /// the machine joins, each holding a JSON file per shared quest naming
    /// the folders of its scratch it shares: none of those is offered, nor
    /// a whole workspace sharing any.
    /// `machine`, when given, is the file the home realm's mycelium node
    /// records this machine's name in: a carry's mark then holds its
    /// quest only in a folder of handovers named for this machine, by
    /// that name or its hostname (`carried::Here`), where with none
    /// given a mark in any machine's folder does.
    /// `session_keeps` is how long unused a build or a store root in a
    /// tree a live session works in is kept on a disk that fills, where
    /// a tree nobody works in keeps one two hours or six: a first
    /// figure, to lengthen where a build goes and is made again inside
    /// it, and to shorten where a pass that kept builds only for
    /// sessions left its disk as full (`plan::windows`). A span
    /// shorter than a band's own clock, `0s` too, leaves that clock,
    /// and none keeps longer than a healthy disk does.
    /// `temp_keeps` is how long an entry of a quest at work's `tmp/` is
    /// kept with nothing written to it, awake, on a disk no worse than
    /// filling, a week unless said: a nearly full disk waits a day for
    /// one, or this where it is shorter, and a critically full one six
    /// hours. Where a live session works on the quest, an entry goes
    /// by the same clocks and never sooner than `live_temp_keeps`, two
    /// days unless said. Neither may be under those six hours: no disk
    /// takes one sooner, and a pass can reach an entry hours after the
    /// survey that dated it.
    Workspaces {
        path: PathBuf,
        quests: PathBuf,
        #[serde(default)]
        trees: Option<PathBuf>,
        #[serde(default)]
        sessions: Option<PathBuf>,
        #[serde(default)]
        rosters: Option<PathBuf>,
        #[serde(default)]
        parked: Option<PathBuf>,
        #[serde(default)]
        shared: Vec<PathBuf>,
        #[serde(default)]
        machine: Option<PathBuf>,
        #[serde(default = "a_day")]
        session_keeps: Span,
        #[serde(default = "a_week")]
        temp_keeps: Span,
        #[serde(default = "two_days")]
        live_temp_keeps: Span,
    },
    /// A temporary directory's per-run leftovers: the one named, or the
    /// account's own, which on a Mac is a folder of its own under
    /// /var/folders rather than /tmp.
    Temp {
        #[serde(default = "account_temp")]
        path: PathBuf,
    },
    /// A desktop trash, expired by its deletion dates.
    Trash { path: PathBuf },
    /// Logs, each kept to its last part once past a limit.
    Logs { path: PathBuf },
    /// podman's own prune commands, for the storage at `path`.
    Podman { command: PathBuf, path: PathBuf },
    /// A producer's own collection, run from a band or on a schedule.
    Producer {
        command: Vec<String>,
        /// Where it frees space, whose filesystem's passes run it, and
        /// what a keep holds it by: one on, around or inside this folder
        /// holds its command off, unless it sets `leaves_files`.
        path: PathBuf,
        #[serde(default)]
        every: Option<Span>,
        #[serde(default)]
        from: Option<Band>,
        /// Files or folders whose saying something new since it last ran
        /// makes it due in the next upkeep, looked at once a minute: what
        /// its own rule would let go is spent once what it watches says
        /// something new arrived, not when a schedule comes round. What
        /// they say is a link's target, a file's length and start, and a
        /// folder's names three levels down, so rewriting one unchanged is
        /// no news. Within an hour of its last run it isn't read at all.
        #[serde(default)]
        watch: Vec<PathBuf>,
        /// Whether its command leaves the files of `path` alone, freeing
        /// space another way, as thinning a disk's snapshots does. A keep
        /// on, around or inside `path` holds a command off, since most
        /// take what they like there; one that takes nothing there is
        /// held by no keep. The Mac's thinning names the whole disk, which
        /// holds every keep, so each keep made stopped it.
        #[serde(default)]
        leaves_files: bool,
        timeout: Span,
    },
    /// A command that says whether a checkout's work is finished, for
    /// checkouts whose remote matches.
    Finished {
        remote: String,
        command: Vec<String>,
        timeout: Span,
    },
    /// Git repositories, by their git directories, whose temporaries go
    /// once no git works on them.
    Git { repos: Vec<PathBuf> },
    /// systemd-coredump's cores.
    Coredumps { path: PathBuf },
    /// Build directories Nix left behind.
    NixBuilds { path: PathBuf },
    /// Links a tool keeps under `roots` to hold a build of its own from
    /// collection, which it makes again when next asked, as a development
    /// shell's is. They're found among Nix's indirect roots, those whose
    /// path `pattern` matches, and each goes once the folder its `place`
    /// group names, the whole link's folder without one, has had nothing
    /// written for `unused` of awake time, unless a process works in the
    /// folder straight under a root that holds it.
    StoreRoots {
        roots: Vec<PathBuf>,
        pattern: String,
        unused: Span,
    },
}

fn nearly_full() -> Band {
    Band::NearlyFull
}

fn middle_rank() -> u8 {
    50
}

fn a_day() -> Span {
    Span(Duration::from_hours(24))
}

fn two_days() -> Span {
    Span(Duration::from_hours(2 * 24))
}

fn a_week() -> Span {
    Span(Duration::from_hours(7 * 24))
}

/// The running account's own temporary folder: on a Mac the one the system
/// keeps for it, whatever TMPDIR says, so a plan read under a harness names
/// the folder the daemon sweeps; elsewhere TMPDIR's, or /tmp.
#[must_use]
pub fn account_temp() -> PathBuf {
    #[cfg(target_os = "macos")]
    if let Some(folder) = crate::macos::account_temp() {
        return folder;
    }
    std::env::temp_dir()
}

impl Source {
    /// The paths it lies under, which say what filesystems it's on and
    /// what folders it can offer from.
    pub fn under(&self) -> Vec<&Path> {
        match self {
            Source::Cargo { roots, .. }
            | Source::Installs { roots, .. }
            | Source::StoreRoots { roots, .. }
            | Source::Git { repos: roots } => roots.iter().map(PathBuf::as_path).collect(),
            Source::Cache { path, .. }
            | Source::Scratch { path, .. }
            | Source::Snapshots { path, .. }
            | Source::Workspaces { path, .. }
            | Source::Temp { path }
            | Source::Trash { path }
            | Source::Logs { path }
            | Source::Coredumps { path }
            | Source::NixBuilds { path }
            | Source::Producer { path, .. }
            | Source::Podman { path, .. } => vec![path.as_path()],
            Source::Finished { .. } => Vec::new(),
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Source::Cargo { .. } => "cargo",
            Source::Installs { .. } => "installs",
            Source::Cache { .. } => "cache",
            Source::Scratch { .. } => "scratch",
            Source::Snapshots { .. } => "snapshots",
            Source::Workspaces { .. } => "workspaces",
            Source::Temp { .. } => "temp",
            Source::Trash { .. } => "trash",
            Source::Logs { .. } => "logs",
            Source::Podman { .. } => "podman",
            Source::Producer { .. } => "producer",
            Source::Finished { .. } => "finished",
            Source::Git { .. } => "git",
            Source::Coredumps { .. } => "coredumps",
            Source::NixBuilds { .. } => "nix-builds",
            Source::StoreRoots { .. } => "store-roots",
        }
    }

    /// Whether a daemon of this scope may act on the source. Root never
    /// deletes inside a home, so the system daemon owns only what lies
    /// outside one, and an account's daemon only what its account owns.
    fn owned_by(&self, scope: Scope) -> bool {
        match self {
            Source::Cache { .. }
            | Source::Temp { .. }
            | Source::Logs { .. }
            | Source::Podman { .. }
            | Source::Producer { .. } => true,
            Source::Coredumps { .. } | Source::NixBuilds { .. } => scope == Scope::System,
            _ => scope == Scope::User,
        }
    }

    fn paths(&self) -> Vec<&Path> {
        match self {
            Source::Cargo { roots, .. }
            | Source::Installs { roots, .. }
            | Source::StoreRoots { roots, .. }
            | Source::Git { repos: roots } => roots.iter().map(PathBuf::as_path).collect(),
            Source::Workspaces {
                path,
                quests,
                trees,
                sessions,
                rosters,
                parked,
                shared,
                machine,
                session_keeps: _,
                temp_keeps: _,
                live_temp_keeps: _,
            } => [path, quests]
                .into_iter()
                .chain(trees)
                .chain(sessions)
                .chain(rosters)
                .chain(parked)
                .chain(machine)
                .chain(shared)
                .map(PathBuf::as_path)
                .collect(),
            Source::Cache { path, .. }
            | Source::Scratch { path, .. }
            | Source::Snapshots { path, .. }
            | Source::Temp { path }
            | Source::Trash { path }
            | Source::Logs { path }
            | Source::Coredumps { path }
            | Source::NixBuilds { path }
            | Source::Producer { path, .. } => vec![path],
            Source::Podman { command, path } => vec![command, path],
            Source::Finished { .. } => vec![],
        }
    }

    fn check(&self) -> Result<(), String> {
        for path in self.paths() {
            if !plain_absolute(path) {
                return Err(format!(
                    "{} is not an absolute path without . or ..",
                    path.display()
                ));
            }
        }
        match self {
            Source::Snapshots { pattern, .. } => {
                let pattern = regex_lite::Regex::new(pattern)
                    .map_err(|error| format!("its pattern doesn't compile: {error}"))?;
                if !pattern.capture_names().any(|name| name == Some("pid")) {
                    return Err("its pattern has no pid group".into());
                }
            }
            Source::StoreRoots { pattern, .. } => {
                regex_lite::Regex::new(pattern)
                    .map_err(|error| format!("its pattern doesn't compile: {error}"))?;
            }
            Source::Finished {
                remote, command, ..
            } => {
                regex_lite::Regex::new(remote)
                    .map_err(|error| format!("its remote doesn't compile: {error}"))?;
                check_command(command)?;
            }
            Source::Producer {
                command,
                every,
                from,
                watch,
                ..
            } => {
                check_command(command)?;
                if every.is_none() && from.is_none() {
                    return Err("it says neither when to run (every) nor from which band".into());
                }
                if let Some(path) = watch.iter().find(|path| !plain_absolute(path)) {
                    return Err(format!(
                        "it watches {}, which is not an absolute path",
                        path.display()
                    ));
                }
            }
            Source::Workspaces {
                temp_keeps,
                live_temp_keeps,
                ..
            } => {
                let terms = [
                    ("temp_keeps", temp_keeps),
                    ("live_temp_keeps", live_temp_keeps),
                ];
                if let Some((name, _)) = terms
                    .iter()
                    .find(|(_, term)| term.0 < Duration::from_hours(6))
                {
                    return Err(format!(
                        "its {name} is under six hours, which a critically full disk waits \
                         for what a hypha left in its tmp/"
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// A command runs by absolute path, so what runs is what Nix rendered.
fn check_command(command: &[String]) -> Result<(), String> {
    match command.first() {
        None => Err("its command is empty".into()),
        Some(program) if !plain_absolute(Path::new(program)) => {
            Err(format!("its command {program:?} is not an absolute path"))
        }
        Some(_) => Ok(()),
    }
}

/// Refuses a class of the account with a root that isn't a plain
/// absolute path, or with no name or the name of the count's own row for
/// what lies under no root, which is told from a class by its name, or
/// with a `/` in its name or in who makes it or what it's for, and
/// a budget on a class the account doesn't declare, or on each folder
/// of one that counts none apart, a root two classes declare, and a
/// kind of the store's holders that would hold nothing or can't be
/// told apart; and a share of stall to rest at that is no share.
fn plain_classes(account: &Counting) -> Result<(), String> {
    let Counting {
        classes, budgets, ..
    } = account;
    // No share of a minute is none of it, less, or more than all of
    // it: at none a count would rest for ever.
    let stalled = account.rests_while_stalled;
    if stalled.is_some_and(|share| share.is_nan() || share <= 0.0 || share > 100.0) {
        return Err("account.rests_while_stalled is not over 0 and at most 100".to_owned());
    }
    account.store.check()?;
    // A budget on a class renamed or dropped would hold nothing, with
    // nothing saying so. The count's own rows are held as classes are.
    let own = [crate::accounting::NO_CLASS, crate::accounting::SWAP];
    let held = |name: &&String| classes.contains_key(*name) || own.contains(&name.as_str());
    if let Some(name) = budgets.classes.keys().find(|name| !held(name)) {
        return Err(format!(
            "a budget is on {name:?}, which is no class of the account"
        ));
    }
    for name in budgets.each.keys() {
        if !classes.get(name).is_some_and(|class| class.each) {
            return Err(format!(
                "a budget is on each of {name:?}, which is no class of the account that \
                 counts each of its folders apart: only a class with `each` set does, \
                 which a class of every home has on a machine of one account alone"
            ));
        }
    }
    // Of two classes on one root one would count nothing, with only a
    // note in the account to say so: a machine that names a folder
    // core's modules already do is told as it is built.
    let mut declared: BTreeMap<&Path, &String> = BTreeMap::new();
    for (name, class) in classes {
        if name.trim().is_empty() || name == crate::accounting::NO_CLASS {
            return Err(format!("a class of the account can't be named {name:?}"));
        }
        for (what, word) in [
            ("the name of a class of the account".to_owned(), name),
            (format!("who makes the class {name:?}"), &class.made_by),
            (format!("what the class {name:?} is for"), &class.what_for),
        ] {
            crate::accounting::told_whole(&what, word)?;
        }
        if !class.part.bytes().all(|letter| letter.is_ascii_lowercase()) {
            return Err(format!(
                "the part of the class {name:?}, {:?}, isn't one word of the letters a to z",
                class.part
            ));
        }
        if let Some(root) = class.roots.iter().find(|root| !plain_absolute(root)) {
            return Err(format!("{} is not a plain absolute path", root.display()));
        }
        for root in &class.roots {
            let other = declared.insert(root, name).filter(|other| *other != name);
            if let Some(other) = other {
                return Err(format!(
                    "{} is a root of both {other:?} and {name:?}, and is counted as one \
                     class's alone: declare it in one, or set the other class to null",
                    root.display()
                ));
            }
        }
    }
    Ok(())
}

pub(crate) fn plain_absolute(path: &Path) -> bool {
    path.is_absolute()
        && path
            .components()
            .all(|part| matches!(part, Component::RootDir | Component::Normal(_)))
}

/// Nix's garbage, which a machine may keep as a rebuild cache with a
/// budget. Kept for three days, up to a tenth of the disk, it held 34 GiB
/// of the 43 nothing held on a laptop whose owner expected the disk far
/// emptier. Kept not at all, a stick writer's payload went ten minutes
/// after it was built, while the program that built it was still writing
/// it. So by default what was built in the last hour stays while the disk
/// is healthy, up to a twentieth of it, and everything older goes.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Garbage {
    /// Garbage younger than this stays while healthy, within the budget.
    #[serde(default = "Garbage::keep")]
    pub keep: Span,
    /// How much young garbage may stay before the largest goes.
    #[serde(default = "Garbage::budget")]
    pub budget: Size,
}

impl Garbage {
    fn keep() -> Span {
        Span(Duration::from_hours(1))
    }
    fn budget() -> Size {
        Size::Percent(5.0)
    }
}

impl Default for Garbage {
    fn default() -> Garbage {
        Garbage {
            keep: Garbage::keep(),
            budget: Garbage::budget(),
        }
    }
}

/// Where Nix is, for either daemon: what collects garbage and expires
/// generations, the store that frees, and the profiles whose generations
/// this daemon looks after.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nix {
    /// The `nix` that collects; `nix-store` and `nix-env` are beside it.
    #[serde(default = "Nix::bin")]
    pub bin: PathBuf,
    /// Where the store lies, whose filesystem collecting frees.
    #[serde(default = "Nix::store")]
    pub store: PathBuf,
    /// Where Nix keeps the temporary roots of each process using the
    /// store, which hold what a build or an evaluation has in hand.
    #[serde(default = "Nix::temp_roots")]
    pub temp_roots: PathBuf,
    /// Where Nix keeps the roots it was told of, whose `auto` folder links
    /// to each build's result: one going is garbage made, listed at once.
    #[serde(default = "Nix::roots")]
    pub roots: PathBuf,
    /// The directory of profiles whose generations expire: the machine's
    /// for the system daemon unless told, and an account's only if told.
    #[serde(default)]
    pub profiles: Option<PathBuf>,
    #[serde(default)]
    pub generations: Generations,
    /// Whether what running programs have open, mapped or named can be
    /// read here, which holds it back from collecting: from `/proc` on
    /// Linux and through libproc on a Mac. On 12 November a Mac's guard,
    /// reading only `/proc`, which a Mac hasn't got, deleted store files
    /// two running sessions had mapped, so where it can't be read the
    /// store is never collected.
    #[serde(default = "Nix::runtime_roots")]
    pub runtime_roots: bool,
}

impl Nix {
    fn runtime_roots() -> bool {
        true
    }
    fn bin() -> PathBuf {
        PathBuf::from("/run/current-system/sw/bin/nix")
    }
    fn store() -> PathBuf {
        PathBuf::from("/nix/store")
    }
    fn temp_roots() -> PathBuf {
        PathBuf::from("/nix/var/nix/temproots")
    }
    fn roots() -> PathBuf {
        PathBuf::from("/nix/var/nix/gcroots")
    }
}

impl Default for Nix {
    fn default() -> Nix {
        Nix {
            bin: Nix::bin(),
            store: Nix::store(),
            temp_roots: Nix::temp_roots(),
            roots: Nix::roots(),
            profiles: None,
            generations: Generations::default(),
            runtime_roots: Nix::runtime_roots(),
        }
    }
}

/// Which of a profile's generations stay.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generations {
    /// The newest this many always stay.
    #[serde(default = "Generations::keep")]
    pub keep: u32,
    /// Generations younger than this stay while their store's disk is
    /// healthy, by the guard's own reading of it: its level, or the
    /// rate that has held a quarter of an hour (`decide::sustained`),
    /// and never the band a pass is aimed in. The last made in each
    /// day among them stays until that disk is nearly full.
    #[serde(default = "Generations::young")]
    pub young: Span,
}

impl Generations {
    fn keep() -> u32 {
        5
    }
    fn young() -> Span {
        Span(Duration::from_hours(7 * 24))
    }
}

impl Default for Generations {
    fn default() -> Generations {
        Generations {
            keep: Generations::keep(),
            young: Generations::young(),
        }
    }
}

/// How often the store's identical files are linked together, and
/// whether they ever are.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dedupe {
    /// How long after a run that finished the next is due. Null for
    /// never: the guard links no file of the store, as on a Mac, where
    /// nothing confines a run and programs from outside the system
    /// wait to start while one goes.
    #[serde(default = "Dedupe::every")]
    pub every: Option<Span>,
    /// What confines a run to a scope of its own.
    #[serde(default = "Dedupe::systemd_run")]
    pub systemd_run: Option<PathBuf>,
    /// The local hours a run may start and go on in, as `HH:MM-HH:MM`;
    /// one still going when they end is stopped. Null for any hour.
    #[serde(default = "Dedupe::hours")]
    pub hours: Option<Hours>,
}

impl Dedupe {
    /// A week, where a run goes in a scope of its own.
    fn every() -> Option<Span> {
        Span::parse("7d").ok()
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "serde's default for an Option field must return the Option"
    )]
    fn systemd_run() -> Option<PathBuf> {
        Some(PathBuf::from("/run/current-system/systemd/bin/systemd-run"))
    }

    /// The night, when a run reads the store with nobody at the machine.
    fn hours() -> Option<Hours> {
        Hours::parse("01:30-07:00").ok()
    }
}

impl Default for Dedupe {
    fn default() -> Dedupe {
        Dedupe {
            every: Dedupe::every(),
            systemd_run: Dedupe::systemd_run(),
            hours: Dedupe::hours(),
        }
    }
}

/// What only the system daemon does.
#[derive(Clone, Debug, PartialEq)]
pub struct System {
    pub garbage: Garbage,
    pub dedupe: Dedupe,
    /// Where the boot partition is mounted, whose entries keep generations.
    pub boot: PathBuf,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub scope: Scope,
    pub bands: Bands,
    pub pacing: Pacing,
    pub notify: bool,
    pub status_file: bool,
    /// Whether a runaway writer may be frozen once critically full.
    pub freeze: bool,
    pub sources: BTreeMap<String, Source>,
    pub nix: Nix,
    pub system: Option<System>,
    /// The space used past which the guard says what holds each disk, as
    /// it does below healthy, though it takes nothing more for it: a disk
    /// can be far from filling and still hold more than anything on it has
    /// reason to, and a budget is a signal and a backstop, never a reason
    /// to take what an owner still holds.
    pub budget: Option<Size>,
    pub holders: Holders,
    /// What the machine keeps, by path, each with its reason: never
    /// offered to clear, and never asked about.
    pub keep: BTreeMap<PathBuf, String>,
    /// Marks another program leaves while the disk's writes must wait, as
    /// while Joel is on a call: while any holds, which one does for four
    /// hours from its last touch, the guard starts no pass, listing or
    /// collection short of nearly full. Named apart from
    /// `holders`, what fills a disk, and the processes holding the store.
    pub writer_holds: Vec<PathBuf>,
    /// The folder of the accounts' runtime folders, `/run/user`, in each
    /// of which calls-heard (modules/calls) keeps whether a call is on:
    /// while one says so, a writers' hold stands as a mark's does, and no
    /// measure of what holds the disks or hourly marks begins either.
    pub calls_heard: Option<PathBuf>,
    /// What the machine's guard divides its disks' account by.
    pub account: Counting,
    /// What the account's guard says a disk past its bound by, into the
    /// count of the machine's own pains (`pain.rs`); with none, nothing.
    pub pain: Option<crate::pain::By>,
}

/// One class of what a disk stores, as its machine declares it.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    /// The folders, or files, all beneath which is this class's, but
    /// what lies beneath another class's root nearer to it.
    pub roots: Vec<PathBuf>,
    /// Whether each folder straight in a root is counted apart, as a
    /// work tree or a quest's scratch is.
    #[serde(default)]
    pub each: bool,
    /// Who makes it, and what it's for: said beside its bytes, so
    /// whoever reads the account can judge them.
    #[serde(default)]
    pub made_by: String,
    #[serde(default, rename = "for")]
    pub what_for: String,
    /// Which part of the machine's disk it is, where the machine says:
    /// one word of the letters a to z, as `trees` or `store`, kept
    /// beside its bytes for a reader that sums the classes by part and
    /// knows none of their paths.
    #[serde(default)]
    pub part: String,
}

/// How the machine's guard counts its Btrfs disks for their account.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counting {
    /// The classes, by name. With none declared, nothing is counted.
    #[serde(default)]
    pub classes: BTreeMap<String, Class>,
    /// The local hours a count may start and go on in, as `HH:MM-HH:MM`;
    /// null for any hour. A count reads every changed subvolume's tree.
    #[serde(default = "Counting::hours")]
    pub hours: Option<Hours>,
    /// The most the disk and what it holds may come to, which the
    /// account says each is within or past. With none, nothing is held
    /// to one.
    #[serde(default)]
    pub budgets: Budgets,
    /// The kinds of holder the Nix store's roots are sorted into, so
    /// the account says what keeps the store.
    #[serde(default)]
    pub store: crate::store_holders::Declared,
    /// A file a count holds a `flock` on while it reads, where the
    /// machine names one: whatever else reads the disk hard by night
    /// locks it too, and neither reads beside the other. A count
    /// waits while another holds it, and reads with no lock where no
    /// file is there, as while its account is signed out; the guard
    /// never makes the file, and opens it through no link anywhere
    /// along its path. A pass asks once, as it begins: whoever names
    /// a lock makes the file before the night's first reader, as its
    /// account signs in, and never puts another in its place, or a
    /// reader that makes it later locks a file no count holds.
    #[serde(default)]
    pub reads_lock: Option<PathBuf>,
    /// Files another program holds locked while a count must read
    /// nothing, as a machine that runs work for others keeps one
    /// locked for each run in hand; a folder named stands for every
    /// file straight in it. A count, by night or by hand, rests where
    /// it is while any is locked and goes on from there, for as long
    /// as the lock is held and no longer: the kernel lets a lock go
    /// with its last holder. Read from the kernel's list of locks, on
    /// Linux, so the count opens none of them and takes no lock.
    /// Whoever may read one, or make a file in a folder named, can
    /// hold every count so, and with it the locks a count keeps while
    /// it rests, since reading a file is enough to lock it: name only
    /// files and folders closed to every account not trusted with
    /// that.
    #[serde(default)]
    pub rests_while_locked: Vec<PathBuf>,
    /// The share of the last minute, in hundredths, that all the
    /// machine's work stood waiting on a disk at or past which a
    /// count reads nothing, by the kernel's own word
    /// (`/proc/pressure/io`, on Linux): a count alone on a quiet
    /// machine is most of that share itself, so it holds the figure
    /// about there, for a machine that judges by it whether it has
    /// room for more work. Over none and at most a hundred; a count
    /// rests for no stall unless its machine names one.
    #[serde(default)]
    pub rests_while_stalled: Option<f64>,
    /// Whether a disk that keeps no trees a count can read, as any
    /// that isn't Btrfs, is counted by night too, by a walk of each
    /// class's roots on it. Off unless its machine asks: a walk lists
    /// every folder beneath the roots, a root disk's store among them,
    /// which no night has been measured at.
    #[serde(default)]
    pub walks: bool,
    /// Where the night's balance keeps its word while it left a disk
    /// short of room in no chunk, on a machine that runs one
    /// (../../disko/chunks-given-back.sh): the account of that disk
    /// says the word, which `df` doesn't show. The guard does nothing
    /// for it.
    #[serde(default)]
    pub chunks_short: Option<ChunksShort>,
}

/// The word of a night's balance that ended with a disk short of room
/// in no chunk: where it is kept, and which disk it is of.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChunksShort {
    /// The file the night keeps it in, there only while the disk is
    /// short.
    pub file: PathBuf,
    /// Anything on the disk the night balances.
    pub of: PathBuf,
}

/// What a disk's account is held to. A share is of the disk's size.
/// Said apart from the classes, so a machine holds a class another
/// module declares to a budget without declaring it again. The most of
/// the disk that may be in use is the guard's own `budget`, which the
/// account reads beside these.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budgets {
    /// The most that more than one class may hold between them.
    #[serde(default)]
    pub shared_between_classes: Option<Size>,
    /// The most that no class may have counted.
    #[serde(default)]
    pub uncounted: Option<Size>,
    /// The most a class may hold of its own, by the class's name, or
    /// by the name of one of the count's own rows: `swap files`, or
    /// `in no class` for what lies under no class's root.
    #[serde(default)]
    pub classes: BTreeMap<String, Size>,
    /// The most each folder in a class's roots may hold of its own, by
    /// the class's name, for a class that counts each apart.
    #[serde(default)]
    pub each: BTreeMap<String, Size>,
}

impl Counting {
    /// The night, as for linking the store's files.
    fn hours() -> Option<Hours> {
        Dedupe::hours()
    }
}

impl Default for Counting {
    fn default() -> Counting {
        Counting {
            classes: BTreeMap::new(),
            hours: Counting::hours(),
            budgets: Budgets::default(),
            store: crate::store_holders::Declared::default(),
            reads_lock: None,
            rests_while_locked: Vec::new(),
            rests_while_stalled: None,
            walks: false,
            chunks_short: None,
        }
    }
}

/// Where the guard looks for what holds a disk, beside its sources.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Holders {
    /// Folders whose every folder is a holder, so what no source names,
    /// such as a program's own data, is still sized and named. The guard
    /// clears nothing for being here.
    #[serde(default)]
    pub roots: Vec<PathBuf>,
    /// The local hours a measure of what holds the disks may begin in,
    /// as `HH:MM-HH:MM`, once in each; null for any hour, when it goes
    /// by how far the disks moved. It tells what holds a disk and takes
    /// nothing, so no state of a disk asks it by day: it read 7 GB in
    /// three minutes beside the person at the machine, twice on 10
    /// December. One a clear asked for begins at once, at any hour,
    /// where a disk had been short of room, since the last whole
    /// measure began, by the time the clear was made; on disks that
    /// owed none then it waits for these hours, or with none for the
    /// least spacing between measures, though a disk fills meanwhile.
    #[serde(default = "Holders::hours")]
    pub hours: Option<Hours>,
}

impl Holders {
    /// The night, as for linking the store's files, from seven minutes
    /// later: what a timer starts by the quarter hour reads the disk
    /// from its first second, and so do the night's count and linking
    /// from theirs. On 11 December a measure and a sweep of trees
    /// began in one second and read 13 GB between them.
    fn hours() -> Option<Hours> {
        Hours::parse("01:37-07:00").ok()
    }
}

impl Default for Holders {
    fn default() -> Holders {
        Holders {
            roots: Vec::new(),
            hours: Holders::hours(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rendered {
    version: u32,
    scope: Scope,
    #[serde(default)]
    bands: Bands,
    #[serde(default)]
    pacing: Pacing,
    #[serde(default = "yes")]
    notify: bool,
    #[serde(default)]
    status_file: bool,
    #[serde(default = "yes")]
    freeze: bool,
    sources: BTreeMap<String, Source>,
    #[serde(default)]
    nix: Nix,
    garbage: Option<Garbage>,
    dedupe: Option<Dedupe>,
    boot: Option<PathBuf>,
    budget: Option<Size>,
    #[serde(default)]
    holders: Holders,
    #[serde(default)]
    keep: BTreeMap<PathBuf, String>,
    #[serde(default)]
    writer_holds: Vec<PathBuf>,
    #[serde(default)]
    calls_heard: Option<PathBuf>,
    #[serde(default)]
    account: Counting,
    #[serde(default)]
    pain: Option<crate::pain::By>,
}

fn yes() -> bool {
    true
}

impl Config {
    /// Whether the source `name` is a producer whose command leaves its
    /// folder's files alone, so no keep holds it off.
    pub fn leaves_files(&self, name: &str) -> bool {
        matches!(
            self.sources.get(name),
            Some(Source::Producer {
                leaves_files: true,
                ..
            })
        )
    }

    /// The folder the command that goes by `name` runs on, and whether
    /// it is one of podman's prunes, which leave its volumes alone;
    /// none for a name no command goes by.
    pub fn runs_on(&self, name: &str) -> Option<(&Path, bool)> {
        match self.sources.get(name) {
            Some(Source::Producer { path, .. }) => Some((path, false)),
            Some(Source::Podman { path, .. }) => Some((path, true)),
            Some(_) => None,
            None => match self.sources.get(name.strip_suffix(":unused")?) {
                Some(Source::Podman { path, .. }) => Some((path, true)),
                _ => None,
            },
        }
    }

    /// Whether a command of this configuration's goes by `name`: a
    /// producer's, or one of podman's two prunes.
    pub fn names_command(&self, name: &str) -> bool {
        matches!(self.sources.get(name), Some(Source::Producer { .. })) || self.prunes_images(name)
    }

    /// Whether `name` is one of podman's two prunes, the second named
    /// for its source with `:unused` after it. A source's own name is
    /// read first, so a podman source whose name ends so has its first
    /// prune told as one, and no other source is told as a second.
    pub fn prunes_images(&self, name: &str) -> bool {
        let podman = |name: &str| matches!(self.sources.get(name), Some(Source::Podman { .. }));
        match self.sources.get(name) {
            Some(_) => podman(name),
            None => name.strip_suffix(":unused").is_some_and(podman),
        }
    }

    pub fn parse(text: &str) -> Result<Config, String> {
        let rendered: Rendered = serde_json::from_str(text).map_err(|error| error.to_string())?;
        if rendered.version != 1 {
            return Err(format!(
                "version {} is not one this guard reads",
                rendered.version
            ));
        }
        rendered.bands.check()?;
        if rendered.pacing.files == 0 {
            return Err("pacing needs at least one file a batch".to_owned());
        }
        for (name, source) in &rendered.sources {
            if !source.owned_by(rendered.scope) {
                return Err(format!(
                    "source {name}: a {:?} daemon doesn't own {} sources",
                    rendered.scope,
                    source.kind()
                ));
            }
            source
                .check()
                .map_err(|error| format!("source {name}: {error}"))?;
            named_apart(name, source, &rendered.sources)
                .map_err(|error| format!("source {name}: {error}"))?;
        }
        let system = match rendered.scope {
            Scope::User => {
                let sections = [
                    ("garbage", rendered.garbage.is_some()),
                    ("dedupe", rendered.dedupe.is_some()),
                    ("boot", rendered.boot.is_some()),
                ];
                if let Some((section, _)) = sections.iter().find(|(_, set)| *set) {
                    return Err(format!("{section} belongs to the system daemon"));
                }
                None
            }
            Scope::System => {
                let boot = rendered.boot.ok_or("the system daemon needs boot")?;
                let dedupe = rendered.dedupe.unwrap_or_default();
                for path in std::iter::once(&boot).chain(&dedupe.systemd_run) {
                    if !plain_absolute(path) {
                        return Err(format!("{} is not a plain absolute path", path.display()));
                    }
                }
                Some(System {
                    garbage: rendered.garbage.unwrap_or_default(),
                    dedupe,
                    boot,
                })
            }
        };
        let mut nix = rendered.nix;
        if rendered.scope == Scope::System && nix.profiles.is_none() {
            nix.profiles = Some(PathBuf::from("/nix/var/nix/profiles"));
        }
        let roots = &rendered.holders.roots;
        // A writers' mark the guard can't find never holds it, a lock
        // a count can't find is one it reads without, and a night's
        // word looked for where none is kept says a short disk has
        // room, so one named by no plain absolute path would pass
        // unseen; it is refused here instead. A plain path to the
        // wrong place parses: the module that names it holds it.
        let short = rendered.account.chunks_short.as_ref();
        for path in [&nix.bin, &nix.store]
            .into_iter()
            .chain(&nix.profiles)
            .chain(roots)
            .chain(&rendered.writer_holds)
            .chain(&rendered.account.rests_while_locked)
            .chain(&rendered.calls_heard)
            .chain(&rendered.account.reads_lock)
            .chain(short.into_iter().flat_map(|short| [&short.file, &short.of]))
        {
            if !plain_absolute(path) {
                return Err(format!("{} is not a plain absolute path", path.display()));
            }
        }
        plain_classes(&rendered.account)?;
        crate::pain::told(rendered.pain.as_ref(), rendered.scope)?;
        for (path, reason) in &rendered.keep {
            if !plain_absolute(path) {
                return Err(format!("{} is not a plain absolute path", path.display()));
            }
            if reason.trim().is_empty() {
                return Err(format!("{} is kept without a reason", path.display()));
            }
        }
        Ok(Config {
            scope: rendered.scope,
            bands: rendered.bands,
            pacing: rendered.pacing,
            notify: rendered.notify,
            status_file: rendered.status_file,
            freeze: rendered.freeze,
            sources: rendered.sources,
            nix,
            system,
            budget: rendered.budget,
            holders: rendered.holders,
            keep: rendered.keep,
            writer_holds: rendered.writer_holds,
            calls_heard: rendered.calls_heard,
            account: rendered.account,
            pain: rendered.pain,
        })
    }
}
