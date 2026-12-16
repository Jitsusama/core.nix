//! What the sources offer: every candidate, with how it's reclaimed and
//! the filesystem it lies on, so a pass runs on one filesystem with only
//! what lies there.
//!
//! The trees a cargo or installs source walks to, and the budget a cargo
//! source's builds are held to, are in `builds`; what every other kind of
//! source offers is in `sources`. What they all share, the offer itself,
//! what a survey judges by, and how an entry is sized, is here.

mod builds;
mod quests;
mod reads;
mod scope;
mod sources;

pub use builds::{
    BUDGET_LOOKS_EVERY, BUDGET_RECENT, BUDGET_UNHEARD, REPLACED_UNUSED, budget_bytes, past_budget,
};
use builds::{Walks, hold_to_budget, trees_under};
use quests::offer_quests;
pub use reads::Reads;
pub use scope::{inside, within};
use sources::{
    offer_cache, offer_coredumps, offer_git, offer_logs, offer_nix_builds, offer_podman,
    offer_producer, offer_scratch, offer_snapshots, offer_store_roots, offer_temp, offer_trash,
};

use crate::activity::{Process, Use};
use crate::anchor::{Counted, Dir};
use crate::carried::Here;
use crate::clock::Awake;
use crate::config::{Config, Source};
use crate::discover::Kind;
use crate::plan::{Candidate, Class};
use crate::replaced::Uses;
use crate::shared::Ledgers;
use crate::sizes::Sizes;
use crate::snapshots::Boot;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How a candidate is reclaimed, under the root it was found beneath,
/// which every delete is anchored to.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// A cargo target, with its locks held.
    Target { root: PathBuf },
    /// An incremental variant inside a target, with rustc's locks held.
    Variant { root: PathBuf },
    /// An older build of a crate inside `target`, with cargo's locks held:
    /// its libraries, dep-info and fingerprint.
    Build { root: PathBuf, target: PathBuf },
    /// One entry, judged, moved aside, judged again and removed.
    Entry { root: PathBuf },
    /// A folder beside a quest's `tmp/`, under its workspace `root`, as an
    /// `Entry` then, but kept if the quest's `ledgers` name it by then.
    /// One offered as an earlier survey found it carries the `written`
    /// found then, and is read whole again first, as a `LiveEntry` is.
    Scratch {
        root: PathBuf,
        ledgers: Ledgers,
        here: Here,
        written: Option<f64>,
    },
    /// An entry of a live quest's `tmp/`, read whole again just before it
    /// goes, as an `Entry` then: kept if anything in it was written after
    /// `written`, the newest write its survey found, or it holds work now.
    LiveEntry { root: PathBuf, written: f64 },
    /// One entry of a cache that refills itself and trims itself by age,
    /// as Go's build cache does: removed without judging who uses it.
    CacheEntry { root: PathBuf },
    /// An item of a desktop trash and its info file.
    Trash { trash: PathBuf },
    /// A quest workspace, whose repositories prune its worktrees after,
    /// kept if its quest's `ledgers` name anything by then.
    Workspace { root: PathBuf, ledgers: Ledgers },
    /// A log, trimmed in place to its last part.
    Trim { root: PathBuf },
    /// A source's command, run where it frees space.
    Run {
        root: PathBuf,
        source: String,
        argv: Vec<String>,
        timeout: Duration,
    },
    /// A batch of Nix's garbage, deleted by `nix store delete`.
    Collect {
        root: PathBuf,
        nix: PathBuf,
        /// Where Nix's clients keep their temporary roots, read again just
        /// before each delete.
        roots: PathBuf,
        /// Where Nix keeps its database, whose write lock another process
        /// holding puts a delete off.
        database: PathBuf,
        paths: Vec<String>,
        /// The files running programs hold known only by Nix's hard link
        /// to them, so a path holding one is left out of the delete.
        links: std::collections::BTreeSet<crate::held::File>,
    },
    /// The system daemon's garbage on the filesystem mounted at `root`,
    /// asked of it at `socket` in the pass's band.
    Ask { root: PathBuf, socket: PathBuf },
    /// A profile's generations, expired by `nix-env` beside `nix`; `root`
    /// is the directory holding the profile.
    Expire {
        root: PathBuf,
        nix: PathBuf,
        profile: PathBuf,
        numbers: Vec<u32>,
    },
}

impl Action {
    /// The directory its delete is anchored to.
    pub fn root(&self) -> &Path {
        match self {
            Action::Target { root }
            | Action::Variant { root }
            | Action::Build { root, .. }
            | Action::Entry { root }
            | Action::Scratch { root, .. }
            | Action::LiveEntry { root, .. }
            | Action::CacheEntry { root }
            | Action::Workspace { root, .. }
            | Action::Trim { root }
            | Action::Run { root, .. }
            | Action::Collect { root, .. }
            | Action::Ask { root, .. }
            | Action::Expire { root, .. } => root,
            Action::Trash { trash } => trash,
        }
    }

    /// The newest write its survey found, for an entry read again before
    /// it goes; none for any other.
    pub fn surveyed_write(&self) -> Option<f64> {
        match self {
            Action::LiveEntry { written, .. } => Some(*written),
            Action::Scratch { written, .. } => *written,
            _ => None,
        }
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

#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub candidate: Candidate,
    pub action: Action,
    /// The filesystem it lies on.
    pub device: u64,
}

/// What a survey says of one of mycelium's ledgers, or a folder of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerNote {
    /// Whether it keeps what the guard would otherwise take, which is
    /// worth a warning; a folder not there is ordinary on a machine that
    /// never shared anything.
    pub keeps: bool,
    /// The rest of the sentence after the path.
    pub tail: String,
    /// Where in a ledger its reader stopped, said after `tail` but not
    /// judged by, since a ledger rewritten at a new length moves it; empty
    /// where there's no place to say.
    pub place: String,
}

impl LedgerNote {
    /// The line said of `path`, all but its level mark: what a person
    /// reads, so it's what a test holds.
    #[must_use]
    pub fn said_of(&self, path: &Path) -> String {
        format!("disk-guard: {} {}{}", path.display(), self.tail, self.place)
    }

    /// The line said of `path` as the guard says it, with a warning's level
    /// mark where it keeps something.
    #[must_use]
    pub fn line(&self, path: &Path) -> String {
        let level = if self.keeps { crate::WARNING_LEVEL } else { "" };
        format!("{level}{}", self.said_of(path))
    }

    /// Whether this says what `other` says, all but where.
    #[must_use]
    pub fn says_as(&self, other: &LedgerNote) -> bool {
        self.keeps == other.keeps && self.tail == other.tail
    }
}

/// What a survey found of mycelium's ledgers: what it noted of each it
/// couldn't read and each folder of them not there, and each it read
/// whole or found gone, which mends what was noted of it before.
#[derive(Debug, Default)]
pub struct LedgerNotes {
    /// What it noted, by the ledger or folder of them.
    pub noted: BTreeMap<PathBuf, LedgerNote>,
    /// Each ledger it read whole or found gone, and each folder of them
    /// it found there.
    pub mended: BTreeSet<PathBuf>,
}

impl LedgerNotes {
    /// What of these is new to say, given what was `said` before, which it
    /// brings up to date. A note is said once, until a survey finds its
    /// ledger or folder mended or it says something else of it; one a
    /// survey didn't reach stays said, since a quest's ledger is read only
    /// when no session works on it and something it left is old enough to
    /// go, and a quest taken up and left again would be warned of each
    /// time.
    #[must_use]
    pub fn anew(self, said: &mut BTreeMap<PathBuf, LedgerNote>) -> Vec<(PathBuf, LedgerNote)> {
        for path in &self.mended {
            said.remove(path);
        }
        let mut anew = Vec::new();
        for (path, note) in self.noted {
            if said.get(&path).is_none_or(|was| !note.says_as(was)) {
                said.insert(path.clone(), note.clone());
                anew.push((path, note));
            }
        }
        anew
    }
}

/// What a survey judges by.
pub struct World<'a> {
    pub processes: &'a [Process],
    /// The guard's own pid, whose opens judge nothing.
    pub me: u32,
    /// The account the guard reclaims for.
    pub uid: u32,
    /// The account's home, for the account's guard: a checkout missing
    /// from its filesystem was deleted, since that filesystem is here.
    pub home: Option<&'a Path>,
    pub boot: Boot,
    pub awake: &'a Awake,
    /// Wall seconds.
    pub now: f64,
    /// Whether a checkout's work is finished, as its predicate says.
    pub finished: &'a mut dyn FnMut(&Path) -> bool,
    /// Whether git tracks a file in a folder of a checkout, each given.
    pub tracked: &'a dyn Fn(&Path, &Path) -> bool,
    /// Whether a checkout is a snapshot a broker pinned at a commit.
    pub pinned: &'a dyn Fn(&Path) -> bool,
    /// When each source's command last ran, in wall seconds, by name.
    pub ran: &'a BTreeMap<String, f64>,
    /// What each producer's watch said when it last ran, by name.
    pub said: &'a BTreeMap<String, u64>,
    /// When each build's artifacts were last opened, as far as the watch
    /// on their `deps` has seen.
    pub uses: &'a Uses,
    /// The trees found and kept for their use without being offered, as
    /// the survey goes, so a plan or explanation can say why.
    pub kept: Vec<(PathBuf, Use)>,
    /// What the survey found of mycelium's ledgers that changes what it
    /// can take, by the ledger or folder of them, for the daemon to say: a
    /// ledger that can't be read keeps its quest whole, and a folder of
    /// them that isn't there lets what its node shares go by age, and
    /// neither shows otherwise.
    pub ledger_notes: RefCell<LedgerNotes>,
    /// Why each command the survey offers nothing has none, as the
    /// survey found its folder, by the name its offer goes by: gone,
    /// unreadable, no folder, or on a disk that couldn't be named.
    pub unoffered: RefCell<BTreeMap<String, String>>,
    /// What the survey's sizes have counted, so blocks several candidates
    /// share, as trees cloned with their builds inside do, count once:
    /// deleting them all frees those once.
    pub counted: RefCell<Counted>,
    /// What earlier surveys sized, kept between them.
    pub sizes: RefCell<Sizes>,
    /// How many times the survey walked a root for targets and installs.
    pub walked: usize,
    /// How many folders straight under a root those walks went no further
    /// into, unchanged since a walk kept what they held.
    pub spared: usize,
    /// What the survey read from disk, as far as that can be told.
    pub reads: Reads,
    /// The folders, resolved, each root is walked within, when only they
    /// are surveyed: a folder straight under a root that neither holds one
    /// nor lies in one isn't gone into, and the walk keeps no marks, which
    /// would read what it spared as holding nothing.
    pub only: Option<&'a [PathBuf]>,
    /// The targets each walk that finished found, by its root and by each
    /// folder straight under it, kept for the marks a daemon places
    /// hourly, so they walk only what changed.
    pub marks: &'a mut crate::marks::Marks,
    /// The devices of the disks nearly full or worse, so the walks of
    /// the roots on them spare a folder an hour and no longer: a build
    /// no walk has found is one the pass such a disk needs can't take.
    pub pressed: &'a std::collections::BTreeSet<u64>,
    /// The devices of the disks no pass reaches past filling for, by
    /// their band or a forecast's: on them what of quests' `tmp/` no such
    /// pass takes is offered as an earlier survey found it, undated
    /// (`sources::dated_after`), and a folder under a root that changed
    /// waits six hours from its walk for the next
    /// (`marks::WALK_AGAIN_CHANGED`).
    pub calm: &'a std::collections::BTreeSet<u64>,
    /// The folders those walks couldn't list, or list all of, which the
    /// journal names: what lies past one is offered by nobody.
    pub unread: Vec<PathBuf>,
    /// What the harness's park markers said as the survey began, beside
    /// the processes, by the source naming them (`parks::read_each`).
    pub parks: &'a std::collections::BTreeMap<String, crate::parks::Parks>,
    /// How many quests they held as worked on, in the sources walked,
    /// and those that told less than one should, for the journal.
    pub parked: (usize, Vec<PathBuf>),
    /// What the quests a carry's mark holds were counted as, in the
    /// sources walked, for the journal.
    pub carried: crate::carried::Held,
    /// Whether the daemon has been told to stop, asked as the survey walks,
    /// so a stop never waits on a walk. A stopped survey offers nothing
    /// more, and what it offered is acted on by nobody.
    pub stop: &'a dyn Fn() -> bool,
}

/// Every candidate the sources offer now.
pub fn survey(config: &Config, world: &mut World) -> Vec<Offer> {
    let mut offers = Vec::new();
    // One walk finds targets and installs both, so a root the two sources
    // share is walked once a survey, not once a source.
    let mut walks = Walks::new();
    for (name, source) in &config.sources {
        if (world.stop)() {
            return offers;
        }
        let (began, walked) = (crate::disk_reads::so_far(), world.reads.walks);
        offer_source((name, source), config, &mut walks, world, &mut offers);
        let read = (began, crate::disk_reads::so_far());
        world.reads.count(name, read, walked);
    }
    offers
}

/// Adds to `offers` what the source `name` offers now, walking a root
/// through `walks` so two sources that share one walk it once.
fn offer_source(
    (name, source): (&str, &Source),
    config: &Config,
    walks: &mut Walks,
    world: &mut World,
    offers: &mut Vec<Offer>,
) {
    match source {
        Source::Cargo {
            roots,
            depth,
            budget,
        } => {
            let start = offers.len();
            let bytes = budget_bytes(*budget, roots);
            for root in roots {
                let budgeted = bytes.is_some();
                if let Some((root, device, found)) = walks.under((root, *depth), budgeted, world) {
                    let at = (root.as_path(), device);
                    trees_under(at, &found, Kind::Target, budgeted, world, offers);
                }
            }
            if let Some(bytes) = bytes {
                hold_to_budget(
                    &mut offers[start..],
                    bytes,
                    world.uses,
                    world.awake,
                    world.now,
                );
            }
        }
        Source::Installs { roots, depth } => {
            for root in roots {
                if let Some((root, device, found)) = walks.under((root, *depth), false, world) {
                    let at = (root.as_path(), device);
                    trees_under(at, &found, Kind::Install, false, world, offers);
                }
            }
        }
        Source::Cache {
            path,
            from,
            protocol,
            rank,
        } => offer_cache(path, *from, *protocol, *rank, world, offers),
        Source::Scratch { path, healthy } => {
            offer_scratch(path, *healthy, world, offers);
        }
        Source::Snapshots {
            path,
            pattern,
            command,
        } => offer_snapshots(path, pattern, command, world, offers),
        Source::Git { repos } => {
            for repo in repos {
                offer_git(repo, world, offers);
            }
        }
        Source::Workspaces { .. } => offer_quests(name, source, world, offers),
        Source::Temp { path } => offer_temp(path, world, offers),
        Source::Trash { path } => offer_trash(path, world, offers),
        Source::Coredumps { path } => offer_coredumps(path, world, offers),
        Source::NixBuilds { path } => offer_nix_builds(path, world, offers),
        Source::StoreRoots {
            roots,
            pattern,
            unused,
        } => offer_store_roots(roots, pattern, *unused, &config.nix, world, offers),
        Source::Logs { path } => offer_logs(path, offers),
        Source::Producer { .. } => offer_producer(name, source, world, offers),
        Source::Podman { command, path } => {
            offer_podman(name, command, path, world, offers);
        }
        Source::Finished { .. } => {}
    }
}

/// A command's candidate, named for where it runs and what it is, since
/// it is no file of its own.
pub(crate) fn named(path: &Path, source: &str) -> PathBuf {
    let mut named = path.as_os_str().to_owned();
    named.push("#");
    named.push(source);
    PathBuf::from(named)
}

/// Whether a candidate is gone already, as the pass on the disk beneath an
/// image may be offered what the image's own pass took: one of `tried`,
/// what this round's passes tried, or else no longer there. A command is
/// no file, so only `tried` says. A build's offer names a file only an
/// executable has, so its own files say.
pub fn gone(candidate: &Candidate, tried: &BTreeSet<crate::plan::Key>) -> bool {
    if tried.contains(&candidate.key()) {
        true
    } else if candidate.class.command() {
        false
    } else if candidate.class == Class::Replaced {
        !crate::replaced::stands(&candidate.path)
    } else {
        fs::symlink_metadata(&candidate.path).is_err()
    }
}

/// Whether what a producer watches says something new since it ran:
/// against what it said then, where that was noted, or else whether any
/// of it was written since. Writing alone isn't news: a janitor that
/// rewrites its marker and its links each time it looks, finding nothing
/// new, set off a walk of every source every ten minutes on 29 October.
fn changed(watch: &[PathBuf], ran: Option<f64>, said_then: Option<u64>) -> bool {
    if watch.is_empty() {
        return false;
    }
    match said_then {
        Some(then) => said(watch) != then,
        None => written_since(watch, ran),
    }
}

/// The least time, in wall seconds, between a producer's runs that its
/// news alone sets off.
const NEWS_REST: f64 = 3600.0;

/// Whether a producer has news to run on: what it watches said something
/// new, and it last ran `NEWS_REST` or more before `now`. On a workstation
/// one build cache gained a build every 12 minutes or so, and from 29 November
/// to 6 December 638 of the 856 runs that set off freed nothing, at about
/// a minute each, while its rule lets a build go only once it is a day
/// old, so a run an hour later loses nothing. The hour holds in a pressed
/// pass too, whose own window for a producer is an hour. What it watches
/// is read again once the hour is up, and the clock is read first, so
/// within the hour nothing is walked. A run stamped ahead of `now`, by a
/// clock set back since, doesn't bar news: the schedule reads that run as
/// just now, so news is the one way it runs again, and the run stamps a
/// time that holds.
#[must_use]
pub fn news(watch: &[PathBuf], ran: Option<f64>, said_then: Option<u64>, now: f64) -> bool {
    // The clock first is the saving: the other order answers the same and
    // walks every watched folder at each minute's look.
    rested(ran, now) && changed(watch, ran, said_then)
}

/// Whether `since`, a producer's run or a pass its news set off that
/// didn't run it, is none or was `NEWS_REST` or more before `now`. One
/// ahead of `now`, by a clock set back since, holds nothing off.
#[must_use]
pub fn rested(since: Option<f64>, now: f64) -> bool {
    since.is_none_or(|since| !(0.0..NEWS_REST).contains(&(now - since)))
}

/// How many levels below a watched folder are read.
const WATCH_DEPTH: usize = 3;

/// How much of a watched file is read.
const WATCH_BYTES: u64 = 64 << 10;

/// What `watch` says now, as one number: each link's target, the length
/// of anything else and the start of each regular file, and each folder's
/// names and links `WATCH_DEPTH` levels down, so the same written again
/// says the same.
pub fn said(watch: &[PathBuf]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::hash::DefaultHasher::new();
    for path in watch {
        path.hash(&mut hasher);
        say(path, WATCH_DEPTH, &mut hasher);
    }
    hasher.finish()
}

fn say(path: &Path, depth: usize, hasher: &mut impl std::hash::Hasher) {
    use std::hash::Hash;
    let Ok(meta) = fs::symlink_metadata(path) else {
        "gone".hash(hasher);
        return;
    };
    if meta.is_symlink() {
        fs::read_link(path).ok().hash(hasher);
    } else if meta.is_dir() {
        let mut names: Vec<_> = fs::read_dir(path)
            .map_or_default(|entries| entries.flatten().map(|entry| entry.file_name()).collect());
        names.sort();
        for name in names {
            name.hash(hasher);
            if depth > 0 {
                say(&path.join(&name), depth - 1, hasher);
            }
        }
    } else {
        meta.len().hash(hasher);
        // Anything else says an empty start, as it did before a FIFO was
        // kept from the read, so no watch reads as news across the upgrade.
        let start = if meta.is_file() {
            start_of(path)
        } else {
            Vec::new()
        };
        start.hash(hasher);
    }
}

/// The first `WATCH_BYTES` of the regular file at `path`, or nothing. A
/// FIFO opened to read waits for a writer, and a device may never end, so
/// either under a watched folder, which other programs write, would hold
/// the guard's step for good. `say` reads only what its listing called a
/// file, and this opens it without waiting or following a link and reads
/// it only once it proves one, for an entry swapped in between. Nor does
/// a terminal swapped in become the guard's own, which would let whoever
/// holds its other end signal the guard.
fn start_of(path: &Path) -> Vec<u8> {
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    let mut start = Vec::new();
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path);
    if let Ok(file) = file
        && file.metadata().is_ok_and(|meta| meta.is_file())
    {
        let _ = file.take(WATCH_BYTES).read_to_end(&mut start);
    }
    start
}

/// Whether any of `watch` was written since `ran`.
fn written_since(watch: &[PathBuf], ran: Option<f64>) -> bool {
    let Some(ran) = ran else { return false };
    watch.iter().any(|path| {
        fs::metadata(path)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
            .is_some_and(|at| at.as_secs_f64() > ran)
    })
}

/// The awake time since a source's command last ran, or forever.
fn since_ran(world: &World, source: &str) -> f64 {
    world.ran.get(source).map_or(f64::INFINITY, |&at| {
        world.awake.since(at.min(world.now), world.now)
    })
}

/// The filesystem a source's directory is on, as its space is shared.
fn device(path: &Path) -> Option<u64> {
    folder_device(path).ok()
}

/// The filesystem the folder at `path` is on, or why a command there is
/// offered nothing: its folder gone, unreadable, no folder, or on a
/// disk that couldn't be named, with the error that said so. Read
/// through a link, so a link to a folder isn't said to be no folder.
fn folder_device(path: &Path) -> Result<u64, String> {
    match fs::metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err("its folder gone".to_owned())
        }
        Err(error) => Err(format!("its folder unreadable: {error}")),
        Ok(meta) if !meta.is_dir() => Err("its path not a folder".to_owned()),
        Ok(_) => crate::pool::pool(path).map_err(|error| format!("its disk unknown: {error}")),
    }
}

/// The filesystem the commands `names` go by run on, in the folder at
/// `path`, noting for each why the survey offers it nothing when it has
/// none: the daemon says it, rather than guess it from the folder once
/// the survey is done, which read one gone and back as something else.
fn command_device(path: &Path, names: &[&str], world: &World) -> Option<u64> {
    folder_device(path)
        .map_err(|why| {
            let mut unoffered = world.unoffered.borrow_mut();
            for name in names {
                unoffered.insert((*name).to_owned(), why.clone());
            }
        })
        .ok()
}

/// How the reason of a command one keep holds off begins.
const HELD_BY: &str = "held by the keep on ";

/// What follows the count in the reason of a command several hold off.
const HELD_BY_MANY: &str = " keeps, first the one on ";

/// What the status says of a command a keep held and none holds now,
/// until the survey that offers it again.
pub(crate) const NO_KEEP_NOW: &str = "no keep holds it now; it waits for its next survey";

/// Whether `why`, as a command's reason was last said, is that a keep
/// holds it: the one reason that changes between surveys, as a person
/// lets the keep go.
pub(crate) fn says_a_keep(why: &str) -> bool {
    let counted = || {
        let (count, _) = why.strip_prefix("held by ")?.split_once(HELD_BY_MANY)?;
        count.parse::<usize>().ok()
    };
    why.starts_with(HELD_BY) || counted().is_some()
}

/// Why a command is held off by the keep on `kept`, a folder its own
/// lies in or holds, and by `more` keeps besides: the keep to let go
/// first for it to run. A person names a kept folder, and the log and
/// the status say this to a terminal, so the name is said on one line
/// that names that folder alone: a backslash doubled, and escaped each
/// byte that isn't UTF-8 and each character the terminal kit wouldn't
/// draw as it is, a control, a mark that turns text about or breaks its
/// line, or one that draws nothing, by the kit's own word of which
/// those are, and a blank that ends the name, a space or what the kit
/// counts as one, which the end of a line hides. The kit is asked of
/// each run of text whole, since it draws a tag character only where
/// one spells a flag's region, straight after the flag. How many keeps
/// is said before the name, which could otherwise say it.
pub fn held_by(kept: &Path, more: usize) -> String {
    let mut name = String::new();
    for chunk in kept.as_os_str().as_encoded_bytes().utf8_chunks() {
        // Each character the kit keeps from the terminal comes back a
        // space, in its own place.
        let drawn = terminal_kit::layout::blanked(chunk.valid());
        for (character, drawn) in chunk.valid().chars().zip(drawn.chars()) {
            if character == '\\' || drawn != character {
                name.extend(character.escape_default());
            } else {
                name.push(character);
            }
        }
        for byte in chunk.invalid() {
            // Writing to a String can't fail.
            _ = write!(name, "\\x{byte:02x}");
        }
    }
    let blank = |last: &char| last.is_whitespace() || matches!(last, '\u{115f}' | '\u{2800}');
    if let Some(last) = name.chars().next_back().filter(blank) {
        name.truncate(name.len() - last.len_utf8());
        name.extend(last.escape_unicode());
    }
    if more == 0 {
        format!("{HELD_BY}{name}")
    } else {
        format!("held by {}{HELD_BY_MANY}{name}", more + 1)
    }
}

/// A root as the entries found beneath it are named: where it lives, so a
/// root named through a link, as a Mac names /var/folders through
/// /var -> /private/var, still holds what it offers. A root that can't be
/// resolved is kept as named and offers nothing anyway.
pub(crate) fn resolved(root: &Path) -> PathBuf {
    fs::canonicalize(root).unwrap_or_else(|_| root.to_owned())
}

/// What an entry holds, less what the survey has counted already, unless
/// an earlier survey sized it at the stamp it has now.
fn size(path: &Path, world: &World) -> u64 {
    sized(path, crate::sizes::stamp(path), world)
}

/// What an entry stamped `stamp` holds, less what the survey has counted
/// already, unless an earlier survey sized it at that stamp. A walk a stop
/// cut short counted only part of it, so it gives no size to keep.
fn sized(path: &Path, stamp: f64, world: &World) -> u64 {
    world.sizes.borrow_mut().of(path, stamp, || {
        let size = measured(path, &mut world.counted.borrow_mut(), world.stop);
        (!(world.stop)()).then_some(size)
    })
}

/// What an entry holds: a directory's allocated size beneath it, a file's
/// own, nothing when unread or told to stop, less what's in `counted`.
fn measured(path: &Path, counted: &mut Counted, stop: &dyn Fn() -> bool) -> u64 {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => {
            Dir::open(path).map_or(0, |dir| dir.size_until(counted, stop).unwrap_or(0))
        }
        Ok(meta) => meta.blocks() * 512,
        Err(_) => 0,
    }
}

/// What an entry takes beneath the directory holding it: itself too, as a
/// directory's own blocks count among its parent's, where a filesystem
/// gives a directory any. It's measured alone, as what a reclaim keeps
/// holds all it holds, whatever else shares it.
fn whole(path: &Path) -> u64 {
    let mut counted = Counted::default();
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => meta.blocks() * 512 + measured(path, &mut counted, &|| false),
        _ => measured(path, &mut counted, &|| false),
    }
}

// What `start_of` refuses of an entry swapped in after `say` looked, which
// `say` itself never hands it.
#[cfg(test)]
mod tests {
    use std::fs;

    /// A FIFO in a file's place, with bytes waiting in it, is not read:
    /// what its writer sent would read as news, and the read would take
    /// it from the FIFO's own reader. Both ends are held, so no open
    /// waits and the bytes stay until something reads them.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_fifo_in_a_files_place_is_not_read() {
        use rustix::fs::{CWD, Mode, OFlags};
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("stamp");
        rustix::fs::mkfifoat(CWD, &fifo, Mode::RUSR | Mode::WUSR).unwrap();
        let reader =
            rustix::fs::open(&fifo, OFlags::RDONLY | OFlags::NONBLOCK, Mode::empty()).unwrap();
        let writer =
            rustix::fs::open(&fifo, OFlags::WRONLY | OFlags::NONBLOCK, Mode::empty()).unwrap();
        let mut writer = fs::File::from(writer);
        writer.write_all(b"a build").unwrap();
        let start = super::start_of(&fifo);
        assert!(
            start.is_empty(),
            "read {start:?} from a FIFO in a file's place"
        );
        drop((reader, writer));
    }

    /// A link in a file's place is not followed, so what a watch reads is
    /// what stands in its own place.
    #[test]
    fn a_link_in_a_files_place_is_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let elsewhere = dir.path().join("elsewhere");
        fs::write(&elsewhere, "not the watch's").unwrap();
        let link = dir.path().join("stamp");
        std::os::unix::fs::symlink(&elsewhere, &link).unwrap();
        let start = super::start_of(&link);
        assert!(
            start.is_empty(),
            "read {start:?} through a link in a file's place"
        );
    }
}
