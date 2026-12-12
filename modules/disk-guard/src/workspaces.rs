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
/// left alone: the quests may be missing, not the quest.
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
        let Ok(text) = fs::read_to_string(quests.join(id).join("README.md")) else {
            continue;
        };
        let Some(frontmatter) = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split("\n---").next())
        else {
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
/// spent with the quest. A README that can't be read lists nothing.
pub fn finished_trees(quests: &Path) -> Vec<PathBuf> {
    finished(quests)
        .iter()
        .flat_map(|(_, frontmatter)| listed(frontmatter))
        .collect()
}

/// The trees a README's frontmatter lists.
fn listed(frontmatter: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut listing = false;
    for line in frontmatter.lines() {
        if !line.starts_with(' ') {
            listing = line.trim_end() == "trees:";
        } else if listing && let Some(path) = line.trim_start().strip_prefix("- path:") {
            found.push(PathBuf::from(path.trim()));
        }
    }
    found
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
/// own.
pub fn unheld_trees(
    records: &Path,
    quests: &Path,
    (rosters, parks): (Option<&Path>, &Parks),
    running: impl Fn(u32, f64) -> bool,
) -> Vec<PathBuf> {
    let hosted = resting(rosters, parks);
    let going: Vec<PathBuf> = quest_frontmatters(quests)
        .iter()
        .filter(|(_, frontmatter, over)| !over && !parked(frontmatter))
        .flat_map(|(_, frontmatter, _)| listed(frontmatter))
        .collect();
    read_records(records)
        .into_iter()
        .filter(|record| !record.held(&running, &hosted) && !going.contains(&record.path))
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

/// The sessions that run no process of their own yet go on: those a
/// host's roster in `rosters` holds, and those `parks` says are parked.
fn resting(rosters: Option<&Path>, parks: &Parks) -> HashSet<String> {
    let mut resting = rosters.map_or_default(hosted_sessions);
    resting.extend(parks.sessions.iter().cloned());
    resting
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
/// that started at its ticks, which `alive` says; one of this boot whose
/// ticks weren't kept can't be ruled out, so lives. A conversation a pi
/// host's roster in `rosters` holds lives too, whether its host runs or
/// not: its record names the host's process, which a crash or a restart
/// ends for a moment, and the host resumes everything its roster holds
/// when it starts. So does a session `parks` says is parked, which is
/// started again when something needs it, by the quest its marker names
/// and the one its record does. With no records to read, every quest may
/// be worked on, so none is idle.
pub fn idle_trees(
    quests: &Path,
    sessions: &Path,
    (rosters, parks): (Option<&Path>, &Parks),
    boot: &str,
    alive: impl Fn(u32, u64) -> bool,
) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(sessions) else {
        return Vec::new();
    };
    let mut live: HashSet<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| Session::recorded(&entry))
        .filter(|session| {
            session.rests(parks)
                || session.process.as_ref().is_some_and(|process| {
                    process.boot.as_deref() == Some(boot)
                        && process.ticks.is_none_or(|ticks| alive(process.pid, ticks))
                })
        })
        .filter_map(|session| session.quest)
        .collect();
    live.extend(rosters.map_or_default(hosted));
    live.extend(parks.quests.iter().cloned());
    let going: Vec<(bool, Vec<PathBuf>)> = quest_frontmatters(quests)
        .into_iter()
        .filter(|(_, _, over)| !over)
        .map(|(id, frontmatter, _)| (live.contains(&id), listed(&frontmatter)))
        .collect();
    let kept: HashSet<&PathBuf> = going
        .iter()
        .filter(|(live, _)| *live)
        .flat_map(|(_, trees)| trees)
        .collect();
    let mut found: Vec<PathBuf> = going
        .iter()
        .filter(|(live, _)| !live)
        .flat_map(|(_, trees)| trees)
        .filter(|tree| !kept.contains(tree))
        .cloned()
        .collect();
    found.sort();
    found.dedup();
    found
}

/// Whether a quest's frontmatter parks it, on the bench or for someday.
fn parked(frontmatter: &str) -> bool {
    FIELD
        .captures_iter(frontmatter)
        .any(|field| &field[1] == "priority" && matches!(&field[2], "bench" | "someday"))
}

/// Each concluded or retired quest, by its id, with its README's
/// frontmatter. A README that can't be read is no quest's.
pub fn finished(quests: &Path) -> Vec<(String, String)> {
    quest_frontmatters(quests)
        .into_iter()
        .filter(|(_, _, over)| *over)
        .map(|(id, frontmatter, _)| (id, frontmatter))
        .collect()
}

/// What a quest's README says of it: whether the quest is over, and
/// the trees it lists.
pub type Standing = (bool, Vec<PathBuf>);

/// Each quest, by its id, with whether it's over and the trees its
/// README lists, or neither where its README won't read as one, whole
/// between its two fences: what says whether the owner of a store's
/// roots has ended (`crate::cli::store`). A folder of quests that
/// isn't there holds none.
///
/// # Errors
///
/// Why the folder, or an entry of it, couldn't be listed, where it is
/// there and couldn't: the quests in it may be going and may list any
/// tree.
pub fn standing(quests: &Path) -> std::io::Result<Vec<(String, Option<Standing>)>> {
    let folder = quest_readmes(quests);
    if let Some(error) = folder.unlisted {
        return Err(error);
    }
    // One cut short as it was written says nothing yet: read as far
    // as it goes, a going quest would list fewer trees than it has.
    let said = |(frontmatter, whole): (String, bool)| {
        whole.then(|| (ended(&frontmatter), listed(&frontmatter)))
    };
    let quests = folder.quests.into_iter();
    Ok(quests
        .map(|(id, readme)| (id, readme.and_then(said)))
        .collect())
}

/// Each quest, by its id, with its README's frontmatter and whether it's
/// over: concluded or retired. One whose README won't read as one is
/// left out, so nothing of it is taken and no tree waits on it. What
/// the guard clears by takes a frontmatter with no closing fence as
/// far as it goes, and a folder by what of it listed: held to the
/// whole, a going quest caught mid-write would keep none of its trees.
fn quest_frontmatters(quests: &Path) -> Vec<(String, String, bool)> {
    quest_readmes(quests)
        .quests
        .into_iter()
        .filter_map(|(id, readme)| {
            let (frontmatter, _) = readme?;
            let over = ended(&frontmatter);
            Some((id, frontmatter, over))
        })
        .collect()
}

/// Whether a README's frontmatter says its quest is concluded or
/// retired.
fn ended(frontmatter: &str) -> bool {
    FIELD
        .captures_iter(frontmatter)
        .any(|field| &field[1] == "status" && matches!(&field[2], "concluded" | "retired"))
}

/// A folder of quests as it listed.
#[derive(Default)]
struct Folder {
    /// Each quest, by its id, with its README's frontmatter and whether
    /// that is whole, between its two fences, or neither where the
    /// README can't be read or opens with none.
    quests: Vec<(String, Option<(String, bool)>)>,
    /// Why the folder, or the first entry of it that wouldn't,
    /// couldn't be listed, where it is there and couldn't.
    unlisted: Option<std::io::Error>,
}

/// The quests in a folder of them. Only a folder, or a link to one, is
/// a quest, and a folder of quests that isn't there holds none.
fn quest_readmes(quests: &Path) -> Folder {
    let mut found = Folder::default();
    let entries = match fs::read_dir(quests) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return found,
        Err(error) => {
            found.unlisted = Some(error);
            return found;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                found.unlisted.get_or_insert(error);
                continue;
            }
        };
        let name = entry.file_name();
        let Some(id) = name.to_str().filter(|name| QUEST_ID.is_match(name)) else {
            continue;
        };
        // A README that can't be read says nothing of its quest, which
        // is kept by its id with no frontmatter: whoever asks decides
        // what a quest that said nothing means. A file named as a
        // quest is none, and read through the entry a quest's folder
        // may be a link to one.
        let text = match fs::read_to_string(entry.path().join("README.md")) {
            Ok(text) => Some(text),
            Err(error) if error.kind() == std::io::ErrorKind::NotADirectory => continue,
            Err(_) => None,
        };
        let opened = text.as_deref().and_then(|text| text.strip_prefix("---\n"));
        let readme = opened.map(|rest| match rest.split_once("\n---") {
            Some((frontmatter, _)) => (frontmatter.to_owned(), true),
            None => (rest.to_owned(), false),
        });
        found.quests.push((id.to_owned(), readme));
    }
    found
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
        spent: false,
        checkout: None,
    })
}
