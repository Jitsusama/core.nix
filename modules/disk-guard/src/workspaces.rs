//! Quest workspaces: scratch kept beside a quest, spent once it's over.

use crate::activity::Process;
use crate::clock::{Awake, local};
use crate::parks::Parks;
use crate::plan::{Candidate, Class};
use crate::snapshots::Boot;
use regex_lite::Regex;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

mod holds;
mod quests;

pub use holds::{Holds, holds};
pub use quests::{Quest, Quests, Standing, Stood, Unread, cut_under, kept_under, standing};

/// A quest's workspace and what the quest's README says of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    pub path: PathBuf,
    pub status: String,
    /// The end of the day the quest was last updated, in wall seconds.
    pub finished: f64,
    /// When the workspace appeared.
    pub born: f64,
}

// A quest's id: `QEST-20261023-Y2YBTS`, or its short id alone, as every
// hypha is minted from 9 Dec 2026 (85PKB2). Either is read alike: its
// README has to say the quest is over before its workspace is taken whole,
// and while it's open only what its tmp/ left unwritten goes (survey's
// offer_workspaces).
pub(crate) static QUEST_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:QEST-\d{8}-)?[0-9A-Z]{6}$").unwrap());
static FIELD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^(status|updated|priority):[ \t]*(\S+)[ \t]*$").unwrap());
static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d{4})-(\d{2})-(\d{2})$").unwrap());

/// The end of a `YYYY-MM-DD` day in local time. A README has no
/// conclusion date, so its last update stands in, and any later edit only
/// keeps the workspace longer.
fn end_of(day: &str) -> Option<f64> {
    let found = DATE.captures(day)?;
    let field = |n: usize| found[n].parse::<i32>().ok();
    local([field(1)?, field(2)?, field(3)? + 1, 0, 0, 0])
}

/// When a directory appeared: its birth time where the filesystem keeps
/// one, else its change time, which only makes it younger.
fn born(path: &Path) -> Option<f64> {
    let meta = fs::symlink_metadata(path).ok()?;
    let at = meta.created().or_else(|_| meta.modified()).ok()?;
    Some(at.duration_since(UNIX_EPOCH).ok()?.as_secs_f64())
}

/// Every workspace named for a quest whose README can be read and says
/// both its status and when it was updated. One with no readable quest is
/// left alone: the quests may be missing, not the quest. So is one whose
/// README is cut short, which may not say yet what its quest has come to.
pub fn find(root: &Path, quests: &Path) -> Vec<Workspace> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name();
        let Some(id) = name.to_str().filter(|name| QUEST_ID.is_match(name)) else {
            continue;
        };
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let Ok(text) = fs::read(quests.join(id).join("README.md")) else {
            continue;
        };
        let Ok(frontmatter) = quests::whole(&text) else {
            continue;
        };
        let (mut status, mut updated) = (None, None);
        for field in FIELD.captures_iter(frontmatter) {
            let slot = match &field[1] {
                "status" => &mut status,
                "updated" => &mut updated,
                _ => continue,
            };
            *slot = Some(field[2].to_owned());
        }
        let (Some(status), Some(updated)) = (status, updated) else {
            continue;
        };
        let path = entry.path();
        let (Some(finished), Some(born)) = (end_of(&updated), born(&path)) else {
            continue;
        };
        found.push(Workspace {
            path,
            status,
            finished,
            born,
        });
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// The candidate a finished quest's workspace makes, idle for the awake
/// time since the last write in it, or since it appeared.
/// A quest retired before its workspace appeared has nothing to keep.
/// How deep a workspace is searched for linked worktrees, and how many
/// entries are read.
const LINK_DEPTH: usize = 8;
const LINK_BUDGET: usize = 50_000;

/// The repositories outside a workspace that have worktrees linked into
/// it: each `.git` file names `<repository>/worktrees/<name>`. Their
/// records outlive the workspace, keeping its branches from being checked
/// out elsewhere, until pruned. Repositories inside go with it.
pub fn linked(workspace: &Path) -> Vec<PathBuf> {
    let (Ok(top), Ok(inside)) = (fs::symlink_metadata(workspace), workspace.canonicalize()) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = Vec::new();
    let mut budget = LINK_BUDGET;
    let mut pending = vec![(workspace.to_path_buf(), 0)];
    while let Some((dir, depth)) = pending.pop() {
        let Ok(listing) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in listing.filter_map(Result::ok) {
            if budget == 0 {
                return found;
            }
            budget -= 1;
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            let named_git = entry.file_name() == ".git";
            if meta.dev() != top.dev() {
                continue;
            }
            if meta.is_dir() && !named_git && depth + 1 < LINK_DEPTH {
                pending.push((path, depth + 1));
            } else if meta.is_file()
                && named_git
                && let Some(common) = linked_from(&path)
                && !common.starts_with(&inside)
                && !found.contains(&common)
            {
                found.push(common);
            }
        }
    }
    found.sort();
    found
}

/// The repository a worktree's `.git` file links it from.
fn linked_from(dot_git: &Path) -> Option<PathBuf> {
    let text = fs::read(dot_git).ok().filter(|text| text.len() <= 4096)?;
    let line = std::str::from_utf8(&text).ok()?.lines().next()?;
    let gitdir = Path::new(line.strip_prefix("gitdir:")?.trim());
    // Relative paths, as worktree.useRelativePaths writes, are from the
    // worktree.
    let gitdir = dot_git.parent()?.join(gitdir);
    let worktrees = gitdir.parent()?;
    if worktrees.file_name()? != "worktrees" {
        return None;
    }
    worktrees.parent()?.canonicalize().ok()
}

/// Tells a repository to forget worktrees that no longer exist.
pub fn prune(common: &Path) -> std::io::Result<()> {
    let job = crate::commands::Job {
        argv: vec![
            "git".into(),
            format!("--git-dir={}", common.display()).into(),
            "worktree".into(),
            "prune".into(),
        ],
        cwd: None,
        env: Vec::new(),
        timeout: std::time::Duration::from_secs(60),
        limit: 64 << 10,
        idle: false,
    };
    match crate::commands::run(&job)? {
        crate::commands::Ran::Finished(output) if output.status == Some(0) => Ok(()),
        crate::commands::Ran::Finished(output) => Err(std::io::Error::other(format!(
            "git worktree prune failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))),
        crate::commands::Ran::TimedOut => {
            Err(std::io::Error::other("git worktree prune timed out"))
        }
        crate::commands::Ran::Stopped => Err(std::io::Error::other(
            "git worktree prune was stopped with the guard",
        )),
    }
}

/// Prunes each repository a gone workspace's trees were linked to, so none
/// still lists a tree that's gone, saying why of each it couldn't.
#[must_use]
pub fn prune_each(linked: &[PathBuf]) -> Vec<String> {
    linked
        .iter()
        .filter_map(|common| {
            let error = prune(common).err()?;
            Some(format!("pruning {}: {error}", common.display()))
        })
        .collect()
}

/// The trees every concluded or retired quest lists in its README's
/// frontmatter, as `trees:` entries of `- path: ...`: their builds are
/// spent with the quest. A README that can't be read lists nothing, and
/// its quest isn't over. Each is as its README spells it: whoever
/// clears by them takes only those `cut_under` passes.
#[must_use]
pub fn finished_trees(quests: &Quests) -> Vec<PathBuf> {
    let over = quests.read.iter().filter(|(_, quest)| quest.over);
    over.flat_map(|(_, quest)| &quest.trees).cloned().collect()
}

/// A process a tree broker's record names as holding its tree, and when it
/// started, in wall milliseconds.
#[derive(Deserialize)]
struct Owner {
    pid: u32,
    #[serde(rename = "startedAt")]
    started_at: f64,
}

/// A tree broker's record of one tree it cut: where, who holds it, and the
/// sessions it was cut for.
#[derive(Deserialize)]
struct Record {
    path: PathBuf,
    #[serde(default)]
    owners: Vec<Owner>,
    #[serde(default)]
    sessions: Vec<String>,
    /// What the broker says the tree is: a snapshot, pinned at a commit,
    /// is shareable between readers; a worktree is one holder's own. Read
    /// loosely, so an identity of another shape never loses the record,
    /// and with it who holds the tree.
    #[serde(default)]
    identity: serde_json::Value,
}

/// The trees a tree broker's records in `records` name that nobody holds:
/// every process a record names has ended, and no quest at work lists the
/// tree as its own, and no session it was cut for is a conversation a pi
/// host's roster in `rosters` holds or one `parks` says is parked. Their
/// builds were their holders', and
/// go with them. A quest parked on the bench or for someday isn't at work,
/// so keeps none: its builds are a cache nobody uses until it's picked up
/// again. `running` says whether a pid still runs as the process that
/// started at a wall second, so a pid the kernel has given another since
/// holds nothing. A record that can't be read names no tree, so keeps its
/// own. While a quest's README won't read, no tree is nobody's: that quest
/// may be at work and list any of them.
pub fn unheld_trees(
    records: &Path,
    quests: &Quests,
    (rosters, parks): (Option<&Path>, &Parks),
    running: impl Fn(u32, f64) -> bool,
) -> Vec<PathBuf> {
    if !quests.unread.is_empty() {
        return Vec::new();
    }
    let hosted = resting(rosters, parks);
    let at_work = quests
        .read
        .iter()
        .filter(|(_, quest)| !quest.over && !quest.parked);
    let going: Vec<&PathBuf> = at_work.flat_map(|(_, quest)| &quest.trees).collect();
    read_records(records)
        .into_iter()
        .filter(|record| !record.held(&running, &hosted) && !going.contains(&&record.path))
        .map(|record| record.path)
        .collect()
}

/// The trees a tree broker's records in `records` name a holder of that is
/// still `running`, as `unheld_trees` reads a pid, or a session of which a
/// host's roster in `rosters` holds or `parks` says is parked. A held
/// tree is in use whatever its
/// branch says: a session goes on in the tree whose branch it has just
/// merged, to cut its next branch there.
pub fn held_trees(
    records: &Path,
    (rosters, parks): (Option<&Path>, &Parks),
    running: impl Fn(u32, f64) -> bool,
) -> Vec<PathBuf> {
    let hosted = resting(rosters, parks);
    read_records(records)
        .into_iter()
        .filter(|record| record.held(&running, &hosted))
        .map(|record| record.path)
        .collect()
}

/// The trees a tree broker's records in `records` name as snapshots,
/// pinned at a commit and shareable between readers, held or not.
pub fn pinned_trees(records: &Path) -> Vec<PathBuf> {
    read_records(records)
        .into_iter()
        .filter(|record| record.identity["shareable"] == serde_json::Value::Bool(true))
        .map(|record| record.path)
        .collect()
}

/// Every record in `records` that reads, leaving out a torn one.
fn read_records(records: &Path) -> Vec<Record> {
    let Ok(entries) = fs::read_dir(records) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| fs::read(entry.path()).ok())
        .filter_map(|text| serde_json::from_slice::<Record>(&text).ok())
        .collect()
}

impl Record {
    /// Whether any process the record names still runs as it started, or
    /// any session it was cut for is among those `hosted`. A host that
    /// restarts resumes every conversation its roster holds under a new
    /// process, while the record goes on naming the old one; on 17
    /// November a tree read as nobody's for that reason lost its packages
    /// four times to a session working in it.
    fn held(&self, running: impl Fn(u32, f64) -> bool, hosted: &HashSet<String>) -> bool {
        self.owners
            .iter()
            .any(|owner| running(owner.pid, owner.started_at / 1000.0))
            || self.sessions.iter().any(|session| hosted.contains(session))
    }
}

/// A coding session the harness records as working on a quest, and its
/// process as the kernel started it.
#[derive(Deserialize)]
struct Session {
    /// The session's own name as its record says it, read loosely, so
    /// one of another shape never loses the record, and with it the
    /// quest of a session that runs.
    #[serde(rename = "sessionId", default)]
    id: serde_json::Value,
    /// The name its record's file goes by, which is the session's too.
    #[serde(skip)]
    file: Option<String>,
    quest: Option<String>,
    process: Option<Started>,
}

impl Session {
    /// The record `entry` holds, with the name its file goes by.
    fn recorded(entry: &fs::DirEntry) -> Option<Self> {
        let path = entry.path();
        // One that can't be read, or holds no record, is no session's:
        // the harness writes each whole, and a session that runs has one.
        let mut session: Self = serde_json::from_slice(&fs::read(&path).ok()?).ok()?;
        session.file = path
            .file_stem()
            .and_then(|name| name.to_str())
            .map(str::to_owned);
        Some(session)
    }

    /// Whether `parks` says the session is parked, by the name its
    /// record's file goes by or the one the record says: its record goes
    /// on naming the quest it had loaded, so a marker that says less of
    /// its quest than it should still holds it, by its session's record.
    fn rests(&self, parks: &Parks) -> bool {
        [self.file.as_deref(), self.id.as_str()]
            .into_iter()
            .flatten()
            .any(|session| parks.sessions.contains(session))
    }
}

/// A pi host's roster: the conversations it holds, each naming the quest
/// it works on, if any.
#[derive(Deserialize)]
struct Roster {
    #[serde(default)]
    sessions: Vec<Hosted>,
}

/// One conversation a host holds.
#[derive(Deserialize)]
struct Hosted {
    quest: Option<String>,
    #[serde(rename = "sessionId")]
    session: Option<String>,
}

/// The rosters in `rosters`, from each host's JSON file there, leaving out
/// its lock and any torn file.
fn rosters_in(rosters: &Path) -> Vec<Roster> {
    let Ok(entries) = fs::read_dir(rosters) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .filter_map(|path| serde_json::from_slice::<Roster>(&fs::read(path).ok()?).ok())
        .collect()
}

/// The sessions the rosters in `rosters` hold a conversation of.
fn hosted_sessions(rosters: &Path) -> HashSet<String> {
    rosters_in(rosters)
        .into_iter()
        .flat_map(|roster| roster.sessions)
        .filter_map(|hosted| hosted.session)
        .collect()
}

/// The quests the rosters in `rosters` hold a conversation of.
pub(crate) fn hosted(rosters: &Path) -> HashSet<String> {
    rosters_in(rosters)
        .into_iter()
        .flat_map(|roster| roster.sessions)
        .filter_map(|hosted| hosted.quest)
        .collect()
}

/// Whether what sessions left says a quest was made on this account:
/// a session's record in `sessions`, or a conversation a host's
/// roster in `rosters` holds, that names one. A folder of quests
/// that isn't there was then lost, not never made (`Quests::read`).
/// Only a session that goes on keeps a quest's tree from being
/// cleared as idle, and each such session's record names its quest:
/// so where none names one, a folder lost keeps no tree from the
/// idle that one that read would have. It does give up what a going
/// quest's listing keeps of a record's tree whose holder ended
/// (`unheld_trees`), which asks no session: a guard that never
/// listed the folder, as one first started with its volume not
/// mounted, clears such a tree as nobody's where nothing here
/// names a quest. From its first listing on, the guard's own note
/// of the folder holds. A folder of sessions that is there and
/// won't list may hold such a record, and says one was made.
#[must_use]
pub fn names_a_quest(sessions: Option<&Path>, rosters: Option<&Path>) -> bool {
    let recorded = |sessions: &Path| match fs::read_dir(sessions) {
        Ok(entries) => entries
            .filter_map(Result::ok)
            .filter_map(|entry| Session::recorded(&entry))
            .any(|session| session.quest.is_some()),
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    };
    sessions.is_some_and(recorded) || rosters.is_some_and(|rosters| !hosted(rosters).is_empty())
}

/// The sessions that run no process of their own yet go on: those a
/// host's roster in `rosters` holds, and those `parks` says are parked.
fn resting(rosters: Option<&Path>, parks: &Parks) -> HashSet<String> {
    let mut resting = rosters.map_or_default(hosted_sessions);
    resting.extend(parks.sessions.iter().cloned());
    resting
}

/// When a session's record says its process started: in clock ticks
/// since boot, as Linux keeps it, or in wall seconds, as the second a
/// Mac's record notes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Began {
    Ticks(u64),
    Wall(f64),
}

/// A session's process: its pid, the boot it ran in, and when it started,
/// in clock ticks since boot, as `/proc/<pid>/stat` gives it. Records from
/// before the harness kept the ticks have none.
#[derive(Deserialize)]
struct Started {
    pid: u32,
    #[serde(rename = "bootToken")]
    boot: Option<String>,
    #[serde(rename = "startTicks")]
    ticks: Option<u64>,
    /// When it started, to the second in local time, as a Mac's ps gives
    /// it: `Sun Nov 15 17:43:08 2026`.
    #[serde(rename = "startToken")]
    token: Option<String>,
}

impl Started {
    /// Whether the process lives in the boot `boot` as the one its
    /// record says started, which `alive` says of a pid and its start:
    /// by its ticks where the record keeps them, else by the second it
    /// noted, as `runs` reads one. Read by its boot alone, a record
    /// that keeps no ticks would live until the next boot whether its
    /// process ended or not, and one that names no boot, as a Mac's
    /// may, never would. So another boot's process is no live one's,
    /// and one that names no boot is judged by its start. One of this
    /// boot that says no start can't be ruled out, so lives; one that
    /// says neither says nothing to live by.
    fn lives(&self, boot: &str, alive: impl Fn(u32, Began) -> bool) -> bool {
        if self.boot.as_deref().is_some_and(|kept| kept != boot) {
            return false;
        }
        let noted = || self.token.as_deref().and_then(lstart).map(Began::Wall);
        match self.ticks.map(Began::Ticks).or_else(noted) {
            Some(began) => alive(self.pid, began),
            None => self.boot.is_some(),
        }
    }

    /// Whether the process runs as the one that started then: by its
    /// start ticks where the record keeps them, as on Linux, else by the
    /// second it noted, as on a Mac. One that can't be read can't be ruled
    /// out, so runs, as does a record that says neither.
    fn runs(&self, processes: &[Process], boot: &Boot) -> bool {
        let noted = self.token.as_deref().and_then(lstart);
        processes
            .iter()
            .filter(|process| process.pid == self.pid)
            .any(|process| {
                !process.readable
                    || match (self.ticks, noted) {
                        (Some(ticks), _) => process.start_ticks == ticks,
                        (None, Some(noted)) => {
                            let since =
                                boot.wall + crate::units::float(process.start_ticks) / boot.ticks;
                            // The note drops the fraction of its second.
                            (-1.0..2.0).contains(&(since - noted))
                        }
                        (None, None) => true,
                    }
            })
    }
}

/// The wall seconds of a local time as `ps -o lstart` gives it.
fn lstart(token: &str) -> Option<f64> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let [_, month, day, time, year] = token.split_whitespace().collect::<Vec<_>>()[..] else {
        return None;
    };
    let month = MONTHS.iter().position(|name| *name == month)?;
    let mut time = time.split(':').map(str::parse::<i32>);
    let (Some(Ok(hour)), Some(Ok(minute)), Some(Ok(second)), None) =
        (time.next(), time.next(), time.next(), time.next())
    else {
        return None;
    };
    let month = i32::try_from(month).ok()? + 1;
    crate::clock::local([
        year.parse().ok()?,
        month,
        day.parse().ok()?,
        hour,
        minute,
        second,
    ])
}

/// The quests a live session works on now, read from the harness's
/// session records in `sessions` and the hosts' rosters in `rosters`, with
/// those `parks` says a parked session had loaded and those the record
/// of a session parked names, or
/// none when the records are there but can't be read, since then any quest
/// may be. On 16 November a laptop's guard took 188 entries of a quest's
/// tmp/ while its session worked in it, a script written that evening among
/// them, so a quest one works on keeps what it wrote lately and what holds
/// work, as the survey says.
pub fn worked_on(
    sessions: &Path,
    (rosters, parks): (Option<&Path>, &Parks),
    processes: &[Process],
    boot: &Boot,
) -> Option<HashSet<String>> {
    let mut live = rosters.map_or_default(hosted);
    live.extend(parks.quests.iter().cloned());
    let entries = match fs::read_dir(sessions) {
        Ok(entries) => entries,
        // No folder holds no session, so none lives: a machine the harness
        // never ran on clears its scratch by age, as it did before.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(live),
        Err(_) => return None,
    };
    let working = entries
        .filter_map(Result::ok)
        .filter_map(|entry| Session::recorded(&entry))
        .filter(|session| {
            session.rests(parks)
                || session
                    .process
                    .as_ref()
                    .is_some_and(|process| process.runs(processes, boot))
        })
        .filter_map(|session| session.quest);
    live.extend(working);
    Some(live)
}

/// The trees quests still going list while none of their sessions lives,
/// read from the harness's session records in `sessions`, one JSON file per
/// session naming its `quest` and its `process`. A quest no session works
/// on leaves its trees' builds a cache nobody uses until one picks it up
/// again, so they go with the last session, as a tree's go with its
/// holders. A tree a quest with a live session lists too is kept. A
/// session lives while its process runs in this boot, `boot`, as the one
/// that started when its record says, which `alive` says
/// (`Started::lives`). A conversation a pi
/// host's roster in `rosters` holds lives too, whether its host runs or
/// not: its record names the host's process, which a crash or a restart
/// ends for a moment, and the host resumes everything its roster holds
/// when it starts. So does a session `parks` says is parked, which is
/// started again when something needs it, by the quest its marker names
/// and the one its record does. With no records to read, every quest may
/// be worked on, so none is idle; and while a quest's README won't read,
/// no tree is an idle quest's, since that quest may have a session and
/// list any of them.
pub fn idle_trees(
    quests: &Quests,
    sessions: &Path,
    (rosters, parks): (Option<&Path>, &Parks),
    boot: &str,
    alive: impl Fn(u32, Began) -> bool,
) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(sessions) else {
        return Vec::new();
    };
    if !quests.unread.is_empty() {
        return Vec::new();
    }
    let live = lived_on(
        entries.filter_map(Result::ok),
        (rosters, parks),
        boot,
        alive,
    );
    let going: Vec<(bool, &Vec<PathBuf>)> = quests
        .read
        .iter()
        .filter(|(_, quest)| !quest.over)
        .map(|(id, quest)| (live.contains(id), &quest.trees))
        .collect();
    let kept: HashSet<&PathBuf> = going
        .iter()
        .filter(|(live, _)| *live)
        .flat_map(|(_, trees)| *trees)
        .collect();
    let mut found: Vec<PathBuf> = going
        .iter()
        .filter(|(live, _)| !live)
        .flat_map(|(_, trees)| *trees)
        .filter(|tree| !kept.contains(tree))
        .cloned()
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The quests a session lives on, by the session records in `entries`,
/// the hosts' rosters and the markers of the parked, as `idle_trees`
/// says a session lives.
fn lived_on(
    entries: impl IntoIterator<Item = fs::DirEntry>,
    (rosters, parks): (Option<&Path>, &Parks),
    boot: &str,
    alive: impl Fn(u32, Began) -> bool,
) -> HashSet<String> {
    let mut live: HashSet<String> = entries
        .into_iter()
        .filter_map(|entry| Session::recorded(&entry))
        .filter(|session| {
            session.rests(parks)
                || session
                    .process
                    .as_ref()
                    .is_some_and(|process| process.lives(boot, &alive))
        })
        .filter_map(|session| session.quest)
        .collect();
    live.extend(rosters.map_or_default(hosted));
    live.extend(parks.quests.iter().cloned());
    live
}

/// The trees quests still going list while a session of theirs lives,
/// as `idle_trees` says one does: each its session's working set, by
/// the best sign there is of where a session builds, which a plan
/// keeps longer than a tree nobody works in (`plan::windows`). A quest
/// whose README won't read lists what nobody can say, so its trees
/// are told from no others. Session records that are there and won't
/// list, or list short of an entry, rule no quest out, so every quest
/// going is taken as lived on, which keeps for a while and loses
/// nothing, and why they won't is told with the trees, for the guard
/// to say. A source that names no folder of them, as a machine that
/// has none, has only what its hosts hold and what is parked.
pub fn session_trees(
    quests: &Quests,
    sessions: Option<&Path>,
    resting: (Option<&Path>, &Parks),
    boot: &str,
    alive: impl Fn(u32, Began) -> bool,
) -> Worked {
    let why =
        |sessions: &Path, error: &std::io::Error| format!("{}: {error}", crate::quoted(sessions));
    let listed = |sessions: &Path| match fs::read_dir(sessions) {
        Ok(entries) => entries
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| why(sessions, &error)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(why(sessions, &error)),
    };
    let (live, unlisted) = match sessions.map_or_else(|| Ok(Vec::new()), listed) {
        Ok(entries) => (Some(lived_on(entries, resting, boot, alive)), None),
        Err(why) => (None, Some(why)),
    };
    let lived = |id: &String| live.as_ref().is_none_or(|live| live.contains(id));
    let mut trees: Vec<PathBuf> = quests
        .read
        .iter()
        .filter(|(id, quest)| !quest.over && lived(id))
        .flat_map(|(_, quest)| quest.trees.iter().cloned())
        .collect();
    trees.sort();
    trees.dedup();
    let unsaid = quests.unsaid_to(live.as_ref());
    Worked {
        trees,
        unlisted,
        unsaid,
    }
}

/// The trees `session_trees` found a live session works in.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Worked {
    /// Each once, in order.
    pub trees: Vec<PathBuf>,
    /// Why the sessions' records wouldn't list, where they are there
    /// and wouldn't: every quest going is then among the lived on.
    pub unlisted: Option<String>,
    /// Whether a session lives on a quest that says nothing, or may:
    /// it works in trees nobody can name, a finished quest's perhaps
    /// among them.
    pub unsaid: bool,
}

/// Whether the workspace's quest is over, which a workspace has to be for
/// the guard to take it. Knowing this from the README alone spares sizing
/// the workspaces of quests still going, which hold most of the files.
pub fn over(workspace: &Workspace) -> bool {
    matches!(workspace.status.as_str(), "concluded" | "retired")
}

pub fn candidate(
    workspace: &Workspace,
    written: f64,
    size: u64,
    awake: &Awake,
    now: f64,
) -> Option<Candidate> {
    let idle = match workspace.status.as_str() {
        "retired" if workspace.born <= workspace.finished => f64::INFINITY,
        // Idle from the last write, or from when it appeared: a README
        // dates only the day it was updated, which kept a workspace until
        // that day's end, and a quest that's over owns nothing after it.
        "concluded" | "retired" => {
            let kept = workspace.born.max(written).min(now);
            awake.since(kept, now).max(0.0)
        }
        _ => return None,
    };
    Some(Candidate {
        path: workspace.path.clone(),
        class: Class::Workspace,
        idle,
        size,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    })
}
