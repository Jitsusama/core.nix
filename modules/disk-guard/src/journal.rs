//! What the guard did, a JSON line at a time, so `disk-guard journal` and
//! anyone reading after a surprise can see each delete and why. A journal
//! past its limit is set aside as one earlier file, replacing the one
//! before, so it never grows without end.

use crate::band::Band;
use crate::holders::Taken;
use crate::pass::{Outcome, Reclaimer};
use crate::plan::Candidate;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{FileExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

/// Where a journal starts again, and keeps one earlier file.
pub const LIMIT: u64 = 16 << 20;

/// The kinds of action a journal keeps that no candidate's class
/// names, each written and read by the one name: a writer frozen and
/// one let go on, which take nothing; what a guard that died mid
/// clear left moved aside, emptied as the next starts; and the
/// store's identical files linked.
pub const FREEZE: &str = "freeze";
pub const THAW: &str = "thaw";
pub const RESUMED: &str = "resumed";
pub const DEDUPE: &str = "dedupe";

/// How many of the things it cleared a journal keeps to hand, for the
/// status file's list.
const CLEARED: usize = 20;

/// How many of the folders its walks couldn't read a survey's line names,
/// beside how many there were: enough to go and look, and a tree full of
/// another account's folders doesn't fill the journal.
const UNREAD_NAMED: usize = 3;

/// Says in a survey's `line` how many folders its walks left `unread`
/// and which the first few were, where there were any.
fn say_unread(line: &mut Value, unread: &[PathBuf]) {
    if !unread.is_empty() {
        let first = unread.iter().take(UNREAD_NAMED);
        line["unread"] = json!(unread.len());
        line["unread_first"] = first.map(|dir| dir.to_string_lossy()).collect();
    }
}

/// Says in a survey's `line` how many quests the markers of parked
/// sessions `held` and how many markers told less than one should, each
/// where it isn't none, and which the first few `untold` were.
fn say_parked(line: &mut Value, (held, untold): &(usize, Vec<PathBuf>)) {
    if *held > 0 {
        line["parked"] = json!(held);
    }
    if !untold.is_empty() {
        let first = untold.iter().take(UNREAD_NAMED);
        line["parked_untold"] = json!(untold.len());
        line["parked_untold_first"] = first.map(|marker| marker.to_string_lossy()).collect();
    }
}

/// Adds to a survey's `line`, where it's a guard's first whole one, how
/// many entries were sized again that changed since the sizes it read
/// were kept and before the guard before it last surveyed.
fn say_unkept(line: &mut Value, unkept: Option<usize>) {
    if let Some(unkept) = unkept {
        line["sized_unkept"] = json!(unkept);
    }
}

/// A survey's line: when it began, how many roots it `walked` and how
/// many folders it spared, and what it read of what.
fn surveyed(at: f64, [walked, spared]: [usize; 2], reads: &crate::survey::Reads) -> Value {
    json!({
        "event": "survey", "at": at, "walked": walked, "spared": spared,
        "walk_read": reads.walks, "reads": reads.sources,
    })
}

/// A walk's `line` saying too how many places it `spared`, how many it
/// `rested` and how many a fault left short, where it tells, and that a
/// hold cut it short, where one did.
fn said_spared(mut line: Value, spared: [Option<usize>; 3], cut_short: bool) -> Value {
    let [spared, rested, short] = spared;
    if let Some(short) = short {
        line["short"] = json!(short);
    }
    if let Some(spared) = spared {
        line["spared"] = json!(spared);
    }
    if let Some(rested) = rested {
        line["rested"] = json!(rested);
    }
    if cut_short {
        line["cut_short"] = json!(true);
    }
    line
}

/// A place a measure sized, as its line says it but for its path: the
/// measure's `at`, and what the walk gave and cost.
fn sized(at: f64, walk: &crate::holders::LastWalk) -> Value {
    json!({
        "event": "sized", "at": at, "bytes": walk.bytes, "seconds": walk.seconds,
        "read": walk.read, "unkept": walk.unkept,
    })
}

/// What came of an action, as its line says it, and why where it says.
fn came(outcome: &Outcome) -> (&'static str, Option<&String>) {
    match outcome {
        Outcome::Reclaimed => ("reclaimed", None),
        Outcome::Kept(reason) => ("kept", Some(reason)),
        Outcome::Failed(reason) => ("failed", Some(reason)),
    }
}

/// One thing the guard cleared: when, what kind of thing, where, and how
/// big it was.
#[derive(Clone, Debug, PartialEq)]
pub struct Cleared {
    pub at: f64,
    pub kind: String,
    pub path: PathBuf,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// One candidate, and what became of it.
    Action {
        at: f64,
        band: Band,
        path: PathBuf,
        kind: String,
        size: u64,
        outcome: Outcome,
    },
    /// A directory about to be moved aside, beneath `root`.
    Begin {
        at: f64,
        path: PathBuf,
        root: PathBuf,
    },
    /// A pass, how it ended, and how long it took; what set it going, how
    /// many things it was handed, how many of those its windows made due
    /// and it judged, each once, taken, kept or failed, and how long the
    /// survey that offered them took, or none when no survey did. One that
    /// ended exhausted having judged none had nothing due, so it can be
    /// told from one that kept all it judged; a reach that ended reached
    /// having judged none was at its target already. Every pass one survey
    /// served carries its seconds, so passes of one step at the same
    /// seconds shared one walk. Each says too what it read from disk, and
    /// what its survey did, where that can be told, so the walk that costs
    /// the disk most is named; and what the whole guard read while it ran,
    /// the commands it ran and waited for among them, which its own count
    /// leaves out: on 9 December three passes collecting Nix's garbage
    /// said they read 6 MB while their deletes read 8 GB.
    Pass {
        at: f64,
        band: Band,
        end: String,
        freed: u64,
        seconds: f64,
        why: &'static str,
        offered: usize,
        judged: usize,
        surveyed: Option<f64>,
        read: Option<u64>,
        survey_read: Option<u64>,
        whole_read: Option<u64>,
    },
    /// A pass at work, written once as its survey begins, or its judging
    /// when another's survey served it, on the disk mounted at `path`, in
    /// `band`, for `why`. Its own line comes only as it ends, and one on 6
    /// December surveyed and judged for 18 minutes with nothing to say it
    /// was at work. One with no pass line after it was cut short, its
    /// survey failed (the keeps, `/proc/stat` or the processes unread), or
    /// its disk needed no pass once surveyed. `at` is its step's, as its pass
    /// line's is, so the journal sorted by time keeps it first, and
    /// `began` when it truly began: a step's second disk waits out the
    /// first one's pass.
    Start {
        at: f64,
        began: f64,
        band: Band,
        path: PathBuf,
        why: &'static str,
    },
    /// A walk no pass took, `step` naming it (what holds the disks, the
    /// builds' marks, or a survey for a clear, producers or ended trees whose
    /// start no pass followed), how long it took and what it read from disk.
    /// A survey's may stand beside a pass on another disk, whose `surveyed`
    /// and `survey_read` are this same walk's again.
    Walk {
        at: f64,
        step: &'static str,
        seconds: f64,
        read: Option<u64>,
        /// The folders straight under a root it went no further into,
        /// unchanged since a walk kept what they held, or for `holders`
        /// the places sized from what the last measure kept, their
        /// subvolumes unchanged; none where the step spares nothing, or
        /// where it was cut short.
        spared: Option<usize>,
        /// For `holders`, the places it left at the size their last walk
        /// gave, costly to walk and under a day old; none for any other
        /// step, or where it was cut short.
        rested: Option<usize>,
        /// For `holders`, the places a fault left short or with no size,
        /// where any were: the guard's log names the first few with why.
        short: Option<usize>,
        /// Whether a writers' hold beginning cut it short, as it does a
        /// measure of the holders, which begins again as the hold ends;
        /// for `store`, whether the read failed or was stopped.
        cut_short: bool,
    },
    /// One of the costliest walks a measure of the holders made, of the
    /// place at `path`: the size it gave, how long it took, what it read
    /// from disk, and why no stamp keeps its size, where none does. A
    /// measure's walk line says 8 GB read and not of what; these name
    /// the few places it went on, the measure's own `at` beside them.
    Sized {
        at: f64,
        path: PathBuf,
        walk: crate::holders::LastWalk,
    },
    /// What a survey that walked a root, or read anything it can tell of,
    /// did: how many roots it walked for targets and installs, how many
    /// folders straight under them it went no further into, unchanged
    /// since a walk kept what they held, and what it read from disk,
    /// walking them and for each source by name beside. A pass or a walk
    /// line says the survey's seconds and all it read; this says of what,
    /// which on 8 December nothing did of 10 GB a survey. It says too
    /// which folders the walks couldn't read, whose trees are walked
    /// again until two walks in a row miss the same.
    Survey {
        at: f64,
        walked: usize,
        spared: usize,
        reads: crate::survey::Reads,
        /// The folders its walks couldn't list, or list all of: the
        /// line counts them and names the first few, where there are any.
        unread: Vec<PathBuf>,
        /// How many quests a parked session's marker held as worked on,
        /// and the markers that told less than one should: the line says
        /// each where it isn't none, counting those and naming the first
        /// few.
        parked: (usize, Vec<PathBuf>),
        /// On a guard's first whole survey, how many entries it and the
        /// surveys before it since the start walked again that changed
        /// after the sizes read were kept and before the guard before
        /// last surveyed, as sizes are kept once an hour at most: at
        /// most what that guard sized and never kept, the part of what
        /// the wait costs in walks that can be counted
        /// (`Sizes::after_a_guard_surveyed`), none among them said as
        /// none.
        unkept: Option<usize>,
    },
    /// A filling disk mounted at `path` left with nothing to clear twice
    /// running, and how long it rests before it's surveyed again: until
    /// enough of what it was offered ripens when `ripens`, or the longest
    /// it rests when too little ever would. Without it a rest that holds
    /// off a filling disk for hours says nothing of itself. Its band is
    /// the pass's, as a pass line's is, so the journal reads it as of that
    /// disk rather than as a line missing one.
    Rest {
        at: f64,
        band: Band,
        path: PathBuf,
        seconds: f64,
        ripens: bool,
    },
    /// How many replaced builds a pass took from one target, and their
    /// bytes, so how fast a build fills can be read beside what each
    /// sweep took from it.
    Replaced {
        at: f64,
        band: Band,
        target: PathBuf,
        count: u64,
        bytes: u64,
    },
}

impl Line {
    fn json(&self) -> Value {
        let mut line = match self {
            Line::Action {
                at,
                band,
                kind,
                size,
                outcome,
                ..
            } => {
                let (outcome, reason) = came(outcome);
                json!({
                    "event": "action", "at": at, "band": band, "kind": kind, "size": size,
                    "outcome": outcome, "reason": reason,
                })
            }
            Line::Pass {
                at,
                band,
                end,
                freed,
                seconds,
                why,
                offered,
                judged,
                surveyed,
                read,
                survey_read,
                whole_read,
            } => json!({
                "event": "pass", "at": at, "band": band, "end": end, "freed": freed,
                "seconds": seconds, "why": why, "offered": offered, "judged": judged,
                "surveyed": surveyed, "read": read, "survey_read": survey_read,
                "whole_read": whole_read,
            }),
            Line::Walk {
                at,
                step,
                seconds,
                read,
                spared,
                rested,
                short,
                cut_short,
            } => {
                let line = json!({
                    "event": "walk", "at": at, "step": step, "seconds": seconds, "read": read,
                });
                said_spared(line, [*spared, *rested, *short], *cut_short)
            }
            Line::Sized { at, walk, .. } => sized(*at, walk),
            Line::Survey {
                at,
                walked,
                spared,
                reads,
                unread,
                parked,
                unkept,
            } => {
                let mut line = surveyed(*at, [*walked, *spared], reads);
                say_unread(&mut line, unread);
                say_parked(&mut line, parked);
                say_unkept(&mut line, *unkept);
                line
            }
            Line::Start {
                at,
                began,
                band,
                why,
                ..
            } => json!({
                "event": "start", "at": at, "began": began, "band": band, "why": why,
            }),
            Line::Begin { at, .. } => json!({ "event": "begin", "at": at }),
            Line::Rest {
                at,
                band,
                seconds,
                ripens,
                ..
            } => json!({
                "event": "rest", "at": at, "band": band, "seconds": seconds,
                "ripens": ripens,
            }),
            Line::Replaced {
                at,
                band,
                count,
                bytes,
                ..
            } => json!({
                "event": "replaced", "at": at, "band": band, "count": count, "bytes": bytes,
            }),
        };
        for (key, path) in self.paths() {
            put_path(&mut line, key, path);
        }
        line
    }

    /// Each path the line names, with the key it goes under.
    fn paths(&self) -> Vec<(&'static str, &Path)> {
        match self {
            Line::Action { path, .. }
            | Line::Start { path, .. }
            | Line::Rest { path, .. }
            | Line::Sized { path, .. } => {
                vec![("path", path.as_path())]
            }
            Line::Begin { path, root, .. } => {
                vec![("path", path.as_path()), ("root", root.as_path())]
            }
            Line::Replaced { target, .. } => vec![("target", target.as_path())],
            Line::Pass { .. } | Line::Walk { .. } | Line::Survey { .. } => Vec::new(),
        }
    }
}

/// Puts `path` in a journal line under `key` as text every reader shows,
/// with U+FFFD where it isn't UTF-8, and then, only there, its bytes
/// exactly under `key` and `_raw`, so the guard reading its journal
/// again finds the very folder it named; `_bytes` would read as a size,
/// as every other key ending so does. Serde refuses a path that isn't
/// UTF-8, and `json!` panics on the refusal, so a trashed folder named in
/// another encoding stopped the guard at each pass that came to it.
fn put_path(line: &mut Value, key: &str, path: &Path) {
    line[key] = Value::from(path.to_string_lossy().into_owned());
    if path.to_str().is_none() {
        line[format!("{key}_raw")] = Value::from(path.as_os_str().as_bytes().to_vec());
    }
}

/// The path a journal line holds under `key`, as [`put_path`] put it: its
/// bytes where they stand beside it, else its text, which is the path
/// itself wherever it is UTF-8, and in every line written before bytes
/// were kept.
fn path_at(line: &Value, key: &str) -> Option<PathBuf> {
    let Some(bytes) = line[format!("{key}_raw")].as_array() else {
        return line[key].as_str().map(PathBuf::from);
    };
    let bytes: Option<Vec<u8>> = bytes
        .iter()
        .map(|byte| byte.as_u64().and_then(|byte| u8::try_from(byte).ok()))
        .collect();
    bytes.map(|bytes| PathBuf::from(OsString::from_vec(bytes)))
}

/// The lines of a journal's bytes that are text. A byte that isn't UTF-8
/// costs its own line at most: a line a power cut tore can end inside a
/// character, and read as UTF-8 or not at all, one such byte cost the
/// whole journal. A line holding such a byte says nothing, whole or
/// not: the guard writes none, and read with a replacement character
/// there it named another folder.
pub fn lines(bytes: &[u8]) -> impl Iterator<Item = &str> {
    bytes
        .split(|byte| *byte == b'\n')
        .filter_map(|line| std::str::from_utf8(line).ok())
}

/// How much of the end of each journal file is read for what was last
/// cleared: thousands of lines, so a guard starting reads a little rather
/// than the whole of its journal.
const TAIL: u64 = 1 << 20;

/// The last `most` bytes of a file, from the first whole line in them.
fn tail(path: &Path, most: u64) -> io::Result<Vec<u8>> {
    let mut file = fs::File::open(path)?;
    let length = file.metadata()?.len();
    let start = length.saturating_sub(most);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(match bytes.iter().position(|byte| *byte == b'\n') {
        Some(end) if start > 0 => bytes.split_off(end + 1),
        _ => bytes,
    })
}

/// What a journal line says was cleared, if it says something was: a
/// candidate reclaimed that held anything.
fn cleared(line: &Value) -> Option<Cleared> {
    if line["event"] != "action" || line["outcome"] != "reclaimed" {
        return None;
    }
    let bytes = line["size"].as_u64().filter(|bytes| *bytes > 0)?;
    Some(Cleared {
        at: line["at"].as_f64()?,
        kind: line["kind"].as_str()?.to_owned(),
        path: path_at(line, "path")?,
        bytes,
    })
}

/// What a journal line says a clear may have taken, and when: an
/// action whose outcome `Outcome::took` says so of, as its kind names
/// what it took. Only a kind named here takes: a candidate's class,
/// what a guard that died left moved aside, or the store's files
/// linked. A writer frozen or let go on is journalled as an action
/// too and took nothing, so its line is none, as is the line of any
/// kind added without a word here: read as a clear until refused by
/// name, each such line ended rests at a restart that the guard
/// running had never ended.
fn took(line: &Value) -> Option<(Taken, f64)> {
    let kind = line["kind"].as_str().unwrap_or_default();
    if !takes(kind) {
        return None;
    }
    let at = taking(line)?;
    Some((Taken::of(kind, &path_at(line, "path")?), at))
}

/// Whether a line of `kind` is one a clear writes, as `took` reads it.
fn takes(kind: &str) -> bool {
    crate::plan::Class::names(kind) || matches!(kind, RESUMED | DEDUPE)
}

/// When the action a journal line tells of may have taken something,
/// where its outcome says it may have, whatever its kind.
fn taking(line: &Value) -> Option<f64> {
    if line["event"] != "action" {
        return None;
    }
    let taken = match line["outcome"].as_str()? {
        "reclaimed" | "failed" => true,
        "kept" => line["reason"].as_str().is_some_and(crate::pass::kept_took),
        _ => false,
    };
    line["at"].as_f64().filter(|_| taken)
}

/// The kind of a journal line `took` passes over that may be a clear's
/// all the same: an action that may have taken something, of a kind
/// this guard neither knows as a clear's nor writes of a writer. A
/// guard of another version wrote it, one booted back from or a kind
/// renamed since, and the place it took from rests on its size from
/// before with nothing to show for it unless this is said. With its
/// time: a line a day old leaves no place resting.
fn passed_over(line: &Value) -> Option<(String, f64)> {
    let kind = line["kind"].as_str().unwrap_or_default();
    if takes(kind) || matches!(kind, FREEZE | THAW) {
        return None;
    }
    taking(line).map(|at| (kind.to_owned(), at))
}

/// Whether `line` tells of a linking of the store's files, and if so
/// whether it ends one: every line of one but its beginning's does.
fn ends_linking(line: &Value) -> Option<bool> {
    let of_one = line["event"] == "action" && line["kind"] == DEDUPE;
    of_one.then(|| line["reason"] != crate::pass::LINKING)
}

/// A reclaimer that journals each candidate as it's taken: a directory
/// is begun first, durably, so a guard that dies with it moved aside
/// knows where to look when it starts again. A file goes in one unlink
/// and needs no beginning. Journalling never stands in the way of
/// reclaiming: a full disk refuses the journal just when a pass matters
/// most, so what can't be written is told of and the pass goes on.
pub struct Journaled<'a, R> {
    pub inner: R,
    pub journal: &'a mut Journal,
    /// The root each candidate's delete is anchored to.
    pub roots: HashMap<crate::plan::Key, PathBuf>,
    /// A wall time, as the step's tick read it, and the same moment on the
    /// monotonic clock. Each line is stamped that far on from it: a pass on
    /// 16 November ran from 20:44 to 23:34, and its lines all saying 20:44
    /// hid what it took at 22:46 from the one reading that hour.
    pub at: f64,
    pub since: std::time::Instant,
    pub band: Band,
}

impl<R> Journaled<'_, R> {
    fn now(&self) -> f64 {
        self.at + self.since.elapsed().as_secs_f64()
    }
}

impl<R: Reclaimer> Reclaimer for Journaled<'_, R> {
    fn reclaim(&mut self, candidate: &Candidate) -> Outcome {
        // A command deletes nothing at its candidate's name, which is
        // its folder and its source's: a folder standing at that name
        // is another offer's, and begun for the command it was handed
        // to a guard started again as a delete left unfinished.
        let directory = !candidate.class.command()
            && fs::symlink_metadata(&candidate.path).is_ok_and(|meta| meta.is_dir());
        if directory && let Some(root) = self.roots.get(&candidate.key()) {
            let begun = self.journal.write(&Line::Begin {
                at: self.now(),
                path: candidate.path.clone(),
                root: root.clone(),
            });
            if let Err(error) = begun {
                say!(
                    "disk-guard: journalling {}: {error}",
                    candidate.path.display()
                );
            }
        }
        let outcome = self.inner.reclaim(candidate);
        let done = self.journal.write(&Line::Action {
            at: self.now(),
            band: self.band,
            path: candidate.path.clone(),
            kind: candidate.class.kind().to_owned(),
            size: candidate.size,
            outcome: outcome.clone(),
        });
        if let Err(error) = done {
            say!(
                "disk-guard: journalling {}: {error}",
                candidate.path.display()
            );
        }
        outcome
    }

    fn stopping(&self) -> bool {
        self.inner.stopping()
    }

    fn waiting(&self) -> bool {
        self.inner.waiting()
    }
}

pub struct Journal {
    path: PathBuf,
    limit: u64,
    /// The last things cleared, newest at the back.
    cleared: VecDeque<Cleared>,
    /// Where each clear an earlier run journalled may have taken from,
    /// and when, until the guard starting takes them.
    took: Vec<(Taken, f64)>,
    /// The kinds of the lines an earlier run journalled that `took`
    /// passed over and may be a clear's, each with when its newest
    /// was written, until the guard starting takes them.
    passed: BTreeMap<String, f64>,
}

impl Journal {
    /// The journal at `path`, remembering what it last cleared from what an
    /// earlier run wrote there.
    pub fn new(path: &Path, limit: u64) -> Self {
        let mut journal = Journal {
            path: path.to_owned(),
            limit,
            cleared: VecDeque::with_capacity(CLEARED + 1),
            took: Vec::new(),
            passed: BTreeMap::new(),
        };
        let mut unended = None;
        for file in [journal.earlier(), journal.path.clone()] {
            // A journal that can't be read remembers nothing, and the
            // guard goes on: it's for the status file's list, and for
            // which places a clear took from, which then rest as walked.
            let Ok(bytes) = tail(&file, TAIL) else {
                continue;
            };
            // Through the one reader of a journal's lines: read with a
            // replacement character, a line holding a byte that isn't
            // UTF-8 told the status of a folder cleared that never was.
            for line in lines(&bytes) {
                let Ok(line) = serde_json::from_str::<Value>(line) else {
                    continue;
                };
                if let Some(ends) = ends_linking(&line) {
                    unended = (!ends).then_some(journal.took.len());
                }
                journal.took.extend(took(&line));
                if let Some((kind, at)) = passed_over(&line) {
                    let newest = journal.passed.entry(kind).or_insert(at);
                    *newest = newest.max(at);
                }
                if let Some(cleared) = cleared(&line) {
                    journal.remember(cleared);
                }
            }
        }
        // A linking no line ends went on with nothing to say how
        // long, its guard gone: it is taken as linking for as long as
        // a guard lets one, and so until the guard starting where
        // that is sooner (`Again::clears`). Dated at its beginning,
        // it left the store resting on a walk made while it linked.
        if let Some((_, at)) = unended.and_then(|begun| journal.took.get_mut(begun)) {
            *at += crate::dedupe::TIMEOUT.as_secs_f64();
        }
        journal
    }

    /// What each clear an earlier run journalled may have taken, and
    /// when, in wall seconds, by the end of each file as `new` read
    /// it: given once, to the guard starting.
    pub fn took(&mut self) -> Vec<(Taken, f64)> {
        std::mem::take(&mut self.took)
    }

    /// The kinds of the lines an earlier run journalled that may be a
    /// clear's and that `took` gives nothing for, this guard not
    /// knowing them, by name, each with when its newest line was
    /// written, in wall seconds: given once, to the guard starting.
    pub fn passed_over(&mut self) -> Vec<(String, f64)> {
        std::mem::take(&mut self.passed).into_iter().collect()
    }

    /// The last things cleared, newest first.
    pub fn cleared(&self) -> Vec<Cleared> {
        self.cleared.iter().rev().cloned().collect()
    }

    fn remember(&mut self, cleared: Cleared) {
        if self.cleared.len() == CLEARED {
            self.cleared.pop_front();
        }
        self.cleared.push_back(cleared);
    }

    /// Each directory begun and never ended with an action, oldest first,
    /// with the root it was reached through: what a guard that died mid
    /// reclaim left moved aside.
    pub fn unfinished(&self) -> io::Result<Vec<(PathBuf, PathBuf)>> {
        let mut begun: Vec<(PathBuf, PathBuf)> = Vec::new();
        for path in [self.earlier(), self.path.clone()] {
            // Read as text or not at all, one byte that isn't UTF-8 left
            // everything moved aside where it stood.
            let bytes = match fs::read(&path) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            for line in lines(&bytes) {
                // A line cut short by the crash says nothing.
                let Ok(line) = serde_json::from_str::<Value>(line) else {
                    continue;
                };
                let Some(path) = path_at(&line, "path") else {
                    continue;
                };
                begun.retain(|(seen, _)| *seen != path);
                if line["event"] == "begin"
                    && let Some(root) = path_at(&line, "root")
                {
                    begun.push((path, root));
                }
            }
        }
        Ok(begun)
    }

    fn earlier(&self) -> PathBuf {
        let mut earlier = self.path.clone().into_os_string();
        earlier.push(".1");
        PathBuf::from(earlier)
    }

    /// Appends one line, setting the journal aside first if the line would
    /// take it past its limit.
    pub fn write(&mut self, line: &Line) -> io::Result<()> {
        let mut text = line.json().to_string();
        text.push('\n');
        let size = match fs::metadata(&self.path) {
            Ok(meta) => meta.len(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => 0,
            Err(error) => return Err(error),
        };
        if size > 0 && size + text.len() as u64 > self.limit {
            fs::rename(&self.path, self.earlier())?;
        }
        // Readable by every account, whose `disk-guard journal` shows the
        // machine's guard's beside its own.
        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .mode(0o644)
            .open(&self.path)?;
        // A line a power cut or a full disk tore has no newline after
        // it. Written straight after, this line joined it, the two read
        // as one that says nothing, and a `begin` so lost left what it
        // moved aside for no guard to find.
        let end = file.metadata()?.len();
        let mut last = *b"\n";
        if end > 0 && file.read_exact_at(&mut last, end - 1).is_ok() && last != *b"\n" {
            text.insert(0, '\n');
        }
        file.write_all(text.as_bytes())?;
        if let Some(cleared) = cleared(&line.json()) {
            self.remember(cleared);
        }
        if let Line::Begin { .. } = line {
            // On the disk before the move it announces, so even a power cut
            // can't leave a moved directory nobody knows of.
            file.sync_data()?;
        }
        Ok(())
    }
}
