//! Scratch: directories whose entries are throwaway once nothing writes
//! to them, such as a quest workspace's `tmp/` and what lies beside it.

use crate::age::last_write;
use crate::clock::Awake;
use crate::plan::{Candidate, Class};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// One entry of a scratch directory.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: PathBuf,
    /// The last write within reach, in wall seconds; infinite when there
    /// was too much to read.
    pub written: f64,
}

/// How far down a last write is looked for, and how many entries may be
/// read on the way before one counts as written now.
const DEPTH: usize = 4;
const BUDGET: usize = 50_000;

/// Every entry of a scratch directory with its last write. A symlink is
/// an entry of its own, dated by itself, and removing it removes only it.
pub fn entries(dir: &Path) -> Vec<Entry> {
    listed(dir).into_iter().map(dated).collect()
}

/// The path of every entry of a scratch directory, none of them dated.
pub fn listed(dir: &Path) -> Vec<PathBuf> {
    listed_links(dir)
        .into_iter()
        .map(|(path, _)| path)
        .collect()
}

/// The path of every entry of a scratch directory and whether it's a
/// link, as its listing says, which reads no entry: none of them dated.
pub fn listed_links(dir: &Path) -> Vec<(PathBuf, bool)> {
    let Ok(listing) = fs::read_dir(dir) else {
        return Vec::new();
    };
    listing
        .filter_map(Result::ok)
        .map(|entry| {
            let link = entry.file_type().is_ok_and(|kind| kind.is_symlink());
            (entry.path(), link)
        })
        .collect()
}

/// The paths of the entries a quest's workspace holds beside its `tmp/`,
/// leaving out those it keeps whatever their age before any is dated: a
/// working quest's `tmp/` alone can hold tens of thousands of entries,
/// read to the budget on every pass for nothing.
pub fn listed_beside_tmp(workspace: &Path) -> Vec<PathBuf> {
    let mut listed = listed(workspace);
    listed.retain(|path| !kept_beside_tmp(path));
    listed
}

/// The entry at `path` with its last write.
pub fn dated(path: PathBuf) -> Entry {
    Entry {
        written: last_write(&path, DEPTH, BUDGET),
        path,
    }
}

/// When each entry of quests' scratch found too young to offer was last
/// written, in wall seconds, kept from one survey to the next, so an
/// entry is dated again only once it could be old enough. On 8 December
/// a laptop's guard read 3 GB an hourly survey dating every entry of
/// every working quest's scratch afresh, four levels down. Only a write
/// moves an entry's last write, and only later, so one found written at
/// some time stays too young until its window from then is up, whatever
/// is written to it since. An entry whose times are set back, or one
/// swapped for an older by its name, stays as young as the one found:
/// kept for longer, never shorter.
#[derive(Debug, Default)]
pub struct Young {
    /// Each entry's last write as a survey found it.
    written: BTreeMap<PathBuf, f64>,
    /// The entries asked of or found since the last whole survey ended.
    asked: BTreeSet<PathBuf>,
}

impl Young {
    /// Whether `path` was found last written less than `unwritten` awake
    /// seconds before `now`, so it needn't be dated to know it stays.
    pub fn still(&mut self, path: &Path, unwritten: f64, awake: &Awake, now: f64) -> bool {
        self.since(path, unwritten, awake, now).is_some()
    }

    /// The last write `path` was found with, while that is less than
    /// `unwritten` awake seconds before `now`, as [`Young::still`] asks.
    pub fn since(&mut self, path: &Path, unwritten: f64, awake: &Awake, now: f64) -> Option<f64> {
        let written = self
            .written
            .get(path)
            .copied()
            .filter(|written| awake.since(written.min(now), now) < unwritten)?;
        self.asked.insert(path.to_owned());
        Some(written)
    }

    /// Keeps `entry` as found too young to offer at `now`. One with more
    /// in it than could be read counts as written then.
    pub fn found(&mut self, entry: &Entry, now: f64) {
        self.asked.insert(entry.path.clone());
        self.written
            .insert(entry.path.clone(), entry.written.min(now));
    }

    /// Forgets every entry the whole survey just ended neither asked of
    /// nor found, gone or old enough to be dated each time.
    pub fn ended(&mut self) {
        let asked = std::mem::take(&mut self.asked);
        self.written.retain(|path, _| asked.contains(path));
    }

    /// Every entry kept and its last write, for the file a guard started
    /// again reads them from.
    pub fn kept(&self) -> impl Iterator<Item = (&Path, f64)> {
        self.written
            .iter()
            .map(|(path, written)| (path.as_path(), *written))
    }

    /// Takes up what an earlier guard kept, but a last write that isn't
    /// a time.
    pub fn keep(&mut self, path: PathBuf, written: f64) {
        if written.is_finite() {
            self.written.insert(path, written);
        }
    }
}

/// The candidate a scratch entry makes, idle for the awake time since its
/// last write. `healthy` is how long its source keeps it while the disk is
/// healthy, if it lets routine upkeep take it at all.
pub fn candidate(
    entry: &Entry,
    healthy: Option<f64>,
    size: u64,
    awake: &Awake,
    now: f64,
) -> Candidate {
    left(
        entry,
        Class::Scratch { healthy },
        size,
        awake.since(entry.written.min(now), now),
    )
}

/// How long an entry has gone unwritten, in awake seconds.
pub fn idle(entry: &Entry, awake: &Awake, now: f64) -> f64 {
    awake.since(entry.written.min(now), now)
}

/// How long a critically full disk waits for an entry of a quest at
/// work's `tmp/` that nothing writes to, in awake seconds.
pub const QUEST_UNWRITTEN: f64 = 6.0 * 3_600.0;

/// How long a quest at work keeps what lies unwritten in its `tmp/`, in
/// awake seconds, as its source says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempKeeps {
    /// On a disk no worse than filling.
    pub left: f64,
    /// On any disk, while a live session works on the quest: long
    /// enough that a session pausing over a weekend's work, or a script
    /// it wrote that evening, is never taken from under it.
    pub live: f64,
}

impl TempKeeps {
    /// How long an entry must go unwritten before it's offered: what a
    /// quest a live session works on keeps one, and for any other the
    /// plan's shortest window, so a younger one, which no band would
    /// take, is never sized.
    pub fn unwritten(self, live: bool) -> f64 {
        if live {
            self.live
        } else {
            QUEST_UNWRITTEN.min(self.left)
        }
    }
}

/// The candidate an entry of a quest at work's `tmp/` makes, once it's
/// gone as long awake with nothing written as the fullest disk waits
/// for one its source keeps `keeps`; none before. `size` is asked only
/// then, as sizing is a walk of all of it. A link into the store is a
/// root of a build, and goes by its own windows; `link` is whether its
/// listing says it's one, so no other is read.
pub fn quest_candidate(
    (entry, link, keeps): (&Entry, bool, f64),
    size: impl FnOnce() -> u64,
    awake: &Awake,
    now: f64,
) -> Option<Candidate> {
    let idle = idle(entry, awake, now);
    (idle >= QUEST_UNWRITTEN.min(keeps)).then(|| {
        let class = if link
            && std::fs::read_link(&entry.path).is_ok_and(|target| target.starts_with("/nix/store"))
        {
            Class::QuestRoot
        } else {
            Class::QuestTemp { keeps }
        };
        left(entry, class, size(), idle)
    })
}

/// How many entries a live quest's `tmp/` entry may hold before it's kept
/// as more than can be read: its walk goes as deep as the tree does, where
/// the shallow dating stops at `DEPTH`.
pub const LIVE_BUDGET: usize = 100_000;

/// How many entries one survey reads of all live quests' `tmp/` entries,
/// so the many a long-lived session leaves cost a pass a few seconds at
/// most; those past it are kept for a later survey to read.
pub const LIVE_SURVEY_BUDGET: usize = 1_000_000;

/// The folders whose opens date the quests' scratch under every one of
/// `workspaces`: each quest's `tmp/` and the folders right in it, never
/// through a link. A script or a tool a timer runs for seconds a minute
/// is opened or run from one of these, where the shallow dating can only
/// see its writes. What lies deeper goes unheard, dated by its writes as
/// before. Quests come newest written first, by the newest entry in their
/// `tmp/`, across all the roots: a root's idle quests come after another
/// root's quest at work, as they do within one.
pub fn heard_folders(workspaces: &[PathBuf]) -> Vec<PathBuf> {
    // Newest written first: the groups a watch may claim run out before
    // its marks do, and go in this order, so a quest at work now claims
    // one before a quest left for days. A quest is as new as the newest
    // entry in its tmp/, not tmp/ itself, whose time the guard's own
    // deletes there move: a quest it just found idle would sort first.
    // A write in a folder right in tmp/ moves that folder's time, so it
    // counts too. A tmp/ with nothing whose time can be read goes last,
    // since nothing says it's at work.
    let mut quests: Vec<(Option<std::time::SystemTime>, PathBuf)> = workspaces
        .iter()
        .flat_map(|root| folders(root))
        .map(|quest| quest.join("tmp"))
        .filter(|tmp| {
            // A quest with no tmp/, or one gone since the listing, has
            // nothing to hear.
            fs::symlink_metadata(tmp).is_ok_and(|meta| meta.is_dir())
        })
        .map(|tmp| (newest_entry(&tmp), tmp))
        .collect();
    quests.sort_by_key(|(written, _)| std::cmp::Reverse(*written));
    let mut heard = Vec::new();
    for (_, tmp) in quests {
        heard.extend(folders(&tmp));
        heard.push(tmp);
    }
    heard
}

/// The folders whose opens date what quests left beside their `tmp/`
/// under every one of `workspaces`: each quest's own folder and the
/// folders right in it but `tmp/`, never through a link. On a disk mounted
/// without access times, on 2 December, with it nearly full, a lab's
/// scripts beside a quest's `tmp/`, run by every upload but never written,
/// went as two days unwritten.
pub fn heard_beside(workspaces: &[PathBuf]) -> Vec<PathBuf> {
    let mut heard = Vec::new();
    for quest in workspaces.iter().flat_map(|root| folders(root)) {
        heard.extend(
            folders(&quest)
                .into_iter()
                .filter(|dir| !dir.ends_with("tmp")),
        );
        heard.push(quest);
    }
    heard
}

/// The folders right in `dir`, never through a link; none when it can't be
/// listed, as one gone since it was found.
fn folders(dir: &Path) -> Vec<PathBuf> {
    let Ok(listing) = fs::read_dir(dir) else {
        return Vec::new();
    };
    listing
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .collect()
}

/// When the newest entry right in `tmp/` was written, never through a
/// link; nothing when it holds none whose time can be read.
fn newest_entry(tmp: &Path) -> Option<std::time::SystemTime> {
    // A tmp/ gone or unreadable since it was found has nothing to date it,
    // so its quest goes last.
    let listing = fs::read_dir(tmp).ok()?;
    listing
        .filter_map(Result::ok)
        // An entry gone since the listing, or one whose time can't be read,
        // says nothing of when the quest last worked.
        .filter_map(|entry| entry.metadata().ok()?.modified().ok())
        .max()
}

/// The entry of a quest's workspace under `workspaces` that `opened` lies
/// in, as a survey names it: `<workspaces>/<quest>/tmp/<entry>` in its
/// `tmp/`, and `<workspaces>/<quest>/<entry>` beside it. Nothing for a path
/// in no quest's workspace, a quest's folder, or its `tmp/` itself.
pub fn heard_entry(workspaces: &Path, opened: &Path) -> Option<PathBuf> {
    let mut parts = opened.strip_prefix(workspaces).ok()?.components();
    let quest = workspaces.join(parts.next()?);
    let entry = parts.next()?;
    if entry.as_os_str() != "tmp" {
        return Some(quest.join(entry));
    }
    Some(quest.join(entry).join(parts.next()?))
}

/// The scratch entry under any of `workspaces` that an open of `opened`
/// dates, and whether it dates that entry alone: only an open right in a
/// folder the scratch marks cover does, as one deeper can only have come
/// through a build's mark, so it dates that build too.
pub fn heard_open(workspaces: &[PathBuf], opened: &Path) -> Option<(PathBuf, bool)> {
    workspaces.iter().find_map(|root| {
        let entry = heard_entry(root, opened)?;
        Some((entry, heard_through_scratch(root, opened)))
    })
}

/// Whether `opened` lies right in a folder the scratch marks cover: a
/// quest's own, one right in it, or one right in its `tmp/`.
fn heard_through_scratch(workspaces: &Path, opened: &Path) -> bool {
    let Some(Ok(folder)) = opened.parent().map(|dir| dir.strip_prefix(workspaces)) else {
        return false;
    };
    let parts: Vec<_> = folder.components().collect();
    match parts.as_slice() {
        [_] | [_, _] => true,
        [_, tmp, _] => tmp.as_os_str() == "tmp",
        _ => false,
    }
}

/// What a whole walk of a live quest's `tmp/` entry found.
#[derive(Clone, Debug, PartialEq)]
pub enum Live {
    /// Its newest change anywhere in it, in wall seconds.
    Written(f64),
    /// Why it stays whatever its age.
    Holds(String),
    /// Nothing is there now: its session took it away itself.
    Gone,
}

/// Reads a live quest's `tmp/` entry whole: its newest change at any
/// depth, since a session may edit a file in place far below where the
/// shallow dating looks, unless it holds what may be found nowhere else.
/// That is a handover a leaving machine packed, a repository, whose
/// commits may be on no remote and which the guard can't ask git about,
/// or a link into the store, whose build is the session's to drop. What
/// can't be judged is kept: a folder or entry that can't be read, another
/// filesystem mounted within, which may hang or be anything, or more than
/// `budget` entries, which counts down as it reads. A link is dated by
/// itself and never followed, as removing it removes only it.
pub fn live_reading(path: &Path, budget: &mut usize) -> Live {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == ErrorKind::NotFound => return Live::Gone,
        Err(error) => return Live::Holds(format!("it can't be read: {error}")),
    };
    if let Some(why) = path.file_name().and_then(named_work) {
        return Live::Holds(why.to_owned());
    }
    if !meta.is_dir() {
        return Live::Written(changed(&meta));
    }
    let mounted = |meta: &fs::Metadata, beside: u64| meta.dev() != beside;
    if path
        .parent()
        .and_then(|parent| fs::metadata(parent).ok())
        .is_none_or(|up| mounted(&meta, up.dev()))
    {
        return Live::Holds("it is another filesystem".to_owned());
    }
    let mut newest = changed(&meta);
    let mut level = vec![path.to_owned()];
    while !level.is_empty() {
        let mut deeper = Vec::new();
        for dir in level {
            match within(&dir, meta.dev(), budget, &mut newest) {
                Ok(more) => deeper.extend(more),
                Err(why) => return Live::Holds(why),
            }
        }
        level = deeper;
    }
    Live::Written(newest)
}

/// Reads one folder of a whole walk: the folders in it to read next, after
/// raising `newest` to its newest change, or why the entry holds.
fn within(
    dir: &Path,
    device: u64,
    budget: &mut usize,
    newest: &mut f64,
) -> Result<Vec<PathBuf>, String> {
    let unread =
        |path: &Path, error: std::io::Error| format!("{} can't be read: {error}", path.display());
    let listing = match fs::read_dir(dir) {
        Ok(listing) => listing,
        // Gone since it was listed: nothing in it to keep.
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(unread(dir, error)),
    };
    let (mut deeper, mut bare) = (Vec::new(), [false; 3]);
    for entry in listing {
        let entry = entry.map_err(|error| unread(dir, error))?;
        *budget = budget
            .checked_sub(1)
            .ok_or("it holds more than can be read")?;
        let name = entry.file_name();
        if let Some(why) = named_work(&name) {
            return Err(why.to_owned());
        }
        // Not followed: a link's own metadata. A folder listed but not
        // searchable fails here, and so holds rather than reading as empty.
        let meta = match entry.metadata() {
            Ok(meta) => meta,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(unread(&entry.path(), error)),
        };
        *newest = newest.max(changed(&meta));
        if meta.file_type().is_symlink() {
            if fs::read_link(entry.path()).is_ok_and(|to| to.starts_with("/nix/store")) {
                return Err("it holds a link into the store".to_owned());
            }
            continue;
        }
        match name.to_str() {
            Some("HEAD") => bare[0] |= meta.is_file(),
            Some("objects") => bare[1] |= meta.is_dir(),
            Some("refs") => bare[2] |= meta.is_dir(),
            _ => {}
        }
        if meta.is_dir() && meta.dev() != device {
            return Err(format!(
                "another filesystem is mounted at {}",
                entry.path().display()
            ));
        }
        if meta.is_dir() {
            deeper.push(entry.path());
        }
    }
    if bare == [true; 3] {
        return Err("it holds a bare repository".to_owned());
    }
    Ok(deeper)
}

/// Dates a live quest's `tmp/` entry by [`live_reading`], as the shallow
/// date can miss an edit far down, reading no more than [`LIVE_BUDGET`]
/// of what's `left` of the survey's [`LIVE_SURVEY_BUDGET`]: false, leaving
/// it as it was, when it holds work and so stays whatever its age, or is
/// gone.
pub fn dated_whole(entry: &mut Entry, left: &mut usize) -> bool {
    let mut each = (*left).min(LIVE_BUDGET);
    let before = each;
    let read = live_reading(&entry.path, &mut each);
    *left -= before - each;
    match read {
        Live::Written(written) => {
            entry.written = written;
            true
        }
        Live::Holds(_) | Live::Gone => false,
    }
}

/// Why an entry by this name is work, when it is: a handover, or a
/// repository of any of the version control systems a session may use.
fn named_work(name: &std::ffi::OsStr) -> Option<&'static str> {
    match name.to_str()? {
        "handover" => Some("it holds a handover"),
        ".git" | ".jj" | ".hg" | ".sl" | ".pijul" | ".svn" | ".fslckout" | "_FOSSIL_" => {
            Some("it holds a repository")
        }
        _ => None,
    }
}

/// When an entry last changed, in wall seconds: the later of when it was
/// written and when its inode changed. An archive unpacked or a tree
/// copied keeping its times carries old modification times, but its
/// inodes are new, and nothing can set a change time back.
fn changed(meta: &fs::Metadata) -> f64 {
    crate::units::wall(meta.mtime(), meta.mtime_nsec())
        .max(crate::units::wall(meta.ctime(), meta.ctime_nsec()))
}

/// When the entry at `path` itself last changed, in wall seconds, as one
/// look at it says, reading nothing beneath it; none where it can't be
/// looked at.
pub fn changed_at(path: &Path) -> Option<f64> {
    fs::symlink_metadata(path).ok().map(|meta| changed(&meta))
}

/// How long what a quest at work left beside its `tmp/` must go unwritten,
/// in awake seconds, before it's offered: the plan's shortest window for
/// one.
pub const QUEST_SCRATCH_UNWRITTEN: f64 = 12.0 * 3_600.0;

/// Whether an entry of a quest's workspace stays whatever its age: `tmp/`,
/// whose entries go by their own rule; the handover a leaving machine
/// packs for the share to take home; and a folder of GC roots, whose links
/// keep what running programs read.
fn kept_beside_tmp(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_none_or(|name| name == "tmp" || name == "handover" || name.starts_with("gcroots"))
}

/// The candidate what a quest at work left beside its `tmp/` makes, once
/// it's gone `QUEST_SCRATCH_UNWRITTEN` awake with nothing written; none
/// before, so `size`, a walk of all of it, is asked only then.
pub fn quest_scratch_candidate(
    entry: &Entry,
    size: impl FnOnce() -> u64,
    awake: &Awake,
    now: f64,
) -> Option<Candidate> {
    let idle = idle(entry, awake, now);
    (idle >= QUEST_SCRATCH_UNWRITTEN).then(|| left(entry, Class::QuestScratch, size(), idle))
}

fn left(entry: &Entry, class: Class, size: u64, idle: f64) -> Candidate {
    Candidate {
        path: entry.path.clone(),
        class,
        idle: idle.max(0.0),
        size,
        occupied: false,
        session_keeps: None,
        spent: false,
        checkout: None,
    }
}
