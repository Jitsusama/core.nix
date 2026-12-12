//! Ending a stop, which only Joel does: which stops stand, which of them a
//! scope he names reaches, and marking those resumed.
//!
//! A stop's record is never removed, two copies apart, each said
//! where it is taken away: one kept from an answer no second ask
//! agreed with (`keep_stop` in src/bin/pineapple-slack/round.rs), and
//! one carried to another machine that takes a run (`taken_away` in
//! src/pause/carry.rs; a machine whose node keeps its stops keeps
//! the copy, as resumed, src/pause/carry/node.rs).
//! What keeps a stop here writes over one only once it holds nothing:
//! Joel's press of Stop (src/acts.rs), or, where it doesn't say it is
//! live and nobody resumed it, the same stop said live (src/record.rs). A record
//! another machine gives, where its script writes one, is put in
//! place as given, whatever record is there (src/pause/stop.sh, and
//! the carrier's script in src/pause/carry.rs). Resuming a stop writes
//! when and by whom into its `resumed`, so the record says afterwards
//! what stood and for how long, and everything acting on stops (the
//! harness's write guard, parking and holds) takes a record with
//! `resumed` set for one that no longer stands. Resuming also clears its
//! thread's reply, so a stop said again there after Joel resumed is
//! answered as a new one.
//!
//! Each of Joel's resumes is also kept in resumes.jsonl beside the stops'
//! folder, whether or not it ended a stop, so a stop of his own that a
//! search indexes only after he resumed is kept as resumed when he said it
//! shortly before a resume that names it: what he ended stays ended. A
//! stop anyone else said stands however late it's heard, as Joel may
//! never have seen it. Only Slack's reader weighs one: on GitHub Joel's
//! account is his agents' too, so a stop from it stands however late.
//! Where in doubt a stop stands, which costs Joel one more press.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::pause::{self, one_line};
use crate::scope::Target;
use crate::slack::micros;

/// Microseconds in a millisecond.
const MICROS_A_MILLI: u128 = 1000;

/// Microseconds in a second.
const MICROS_A_SECOND: u128 = 1_000_000;

/// How long before a resume a stop of Joel's may have been said and still
/// be kept as that resume left it: past the eight and a half minutes a
/// search has been seen to index late, and well short of a reader away
/// for an afternoon.
const LATE_AT_MOST: u128 = 30 * 60 * MICROS_A_SECOND;

/// How long after a stop was said a resume must come to end it: a resume
/// is timed by this machine's clock and a stop by its platform's, which
/// writes whole seconds on GitHub, so one said in the same few seconds
/// stands, costing at most one more press. And how long after a time
/// this machine wrote of a stop (when it was heard, pressed or widened)
/// a resume of Joel's said on a platform must come to end it
/// ([`all_before`]): the two clocks the other way about.
const SKEW: u128 = 5 * MICROS_A_SECOND;

/// The file beside the stops' folder keeping each of Joel's resumes as a
/// line: when, by what, and the scope it named. It's kept outside the
/// folder, so nothing reading the folder's records meets it.
const RESUMES: &str = "resumes.jsonl";

/// Where the resumes are kept for the stops kept in `folder`.
fn resumes(folder: &Path) -> PathBuf {
    folder.with_file_name(RESUMES)
}

/// A stop standing, with the file it's kept in.
#[derive(Clone, Debug)]
pub struct Standing {
    /// Its id, as its record names it, or its file's when it names none.
    pub id: String,
    /// The file holding its record.
    pub file: PathBuf,
    /// The record as written.
    pub record: Value,
}

/// Every stop standing in `folder`, by file name; a record that can't be
/// read is left out, as it is wherever stops are acted on.
#[must_use]
pub fn standing(folder: &Path) -> Vec<Standing> {
    read(folder).0
}

/// What of the stops in a folder the machine couldn't read, which says
/// nothing of whether they stand: the folder, where it couldn't be
/// listed or its listing was cut short, and each record there that
/// couldn't be read, by its file's name without the `.json`. A record
/// that isn't there, whose link leads to nothing, or whose bytes are
/// no record, torn, no text or JSON that is no object, is none of
/// these: it was read, and stands for no stop. What is there and
/// gives any other error is
/// unread, something in a record's place that will never read among
/// them, a folder or a link that loops: no kind of error tells that
/// from a disk failing, and it is left as it is until someone takes
/// it away, as a stop kept again under its name leaves it. What gives
/// no error and no end, a pipe in a record's place, isn't read or
/// unread: it holds up whoever reads, as it ever did.
#[derive(Debug, Default)]
pub struct Unread {
    folder: Option<io::Error>,
    records: Vec<(String, io::Error)>,
    /// Each record that was read, standing or not, by its file's name.
    read: Vec<String>,
}

/// What of one stop's record went unread, and why.
#[derive(Clone, Copy, Debug)]
pub enum Missed<'a> {
    /// The record, which is there.
    Record(&'a io::Error),
    /// The folder it is kept in, whose listing didn't reach it.
    Folder(&'a io::Error),
}

impl Unread {
    /// What went unread first, so a stop may stand unseen, and why:
    /// the folder, or else a record by its file's name.
    #[must_use]
    pub fn first(&self) -> Option<(Option<&str>, &io::Error)> {
        let record = self.records.first();
        let record = record.map(|(stem, why)| (Some(stem.as_str()), why));
        self.folder.as_ref().map(|why| (None, why)).or(record)
    }

    /// What went unread of the record kept under the file name
    /// `stem`, where it couldn't be read: the record itself, and else
    /// the folder, where its listing failed or was cut short and this
    /// record wasn't among those read, since a record a listing didn't
    /// reach may be any. None for one that was read, whatever of its
    /// folder wasn't.
    #[must_use]
    pub fn of(&self, stem: &str) -> Option<Missed<'_>> {
        let own = self.records.iter().find(|(one, _)| one == stem);
        let folder = || {
            let reached = self.read.iter().any(|one| one == stem);
            self.folder.as_ref().filter(|_| !reached)
        };
        own.map(|(_, why)| Missed::Record(why))
            .or_else(|| folder().map(Missed::Folder))
    }
}

/// Whether `why`, which a record's read gave, says what is there is no
/// record, gone or bytes that are no text as one torn is, and not
/// that the machine failed to read it.
pub(crate) fn reads_as_none(why: &io::Error) -> bool {
    matches!(
        why.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::InvalidData
    )
}

/// Every stop standing in `folder`, as [`standing`] answers them, and
/// what of the folder couldn't be read, for whoever would otherwise
/// take a stop left out for one resumed.
#[must_use]
pub fn read(folder: &Path) -> (Vec<Standing>, Unread) {
    match fs::read_dir(folder) {
        Ok(entries) => listed(entries.map(|entry| entry.map(|entry| entry.path()))),
        // No folder holds no stop: it was read, and none stands.
        Err(why) if why.kind() == io::ErrorKind::NotFound => listed(std::iter::empty()),
        Err(why) => listed(std::iter::once(Err(why))),
    }
}

/// What [`read`] answers of a folder whose listing gave `entries`: one
/// that is an error is the listing cut short there, which leaves the
/// folder unread for each record it didn't reach.
fn listed(entries: impl Iterator<Item = io::Result<PathBuf>>) -> (Vec<Standing>, Unread) {
    let mut unread = Unread::default();
    let mut files = Vec::new();
    for entry in entries {
        match entry {
            Ok(file) => files.push(file),
            Err(why) => unread.folder = Some(why),
        }
    }
    files.retain(|path| path.extension().is_some_and(|kind| kind == "json"));
    files.sort();
    let mut standing = Vec::new();
    for file in files {
        let Some(stem) = file
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
        else {
            continue;
        };
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(why) if reads_as_none(&why) => {
                unread.read.push(stem);
                continue;
            }
            Err(why) => {
                unread.records.push((stem, why));
                continue;
            }
        };
        unread.read.push(stem.clone());
        // What isn't JSON, or is JSON and no object, is no record.
        let record = serde_json::from_str::<Value>(&text).ok();
        let Some(record) = record.filter(Value::is_object) else {
            continue;
        };
        if !record.get("resumed").is_none_or(Value::is_null) {
            continue;
        }
        let id = record
            .get("id")
            .and_then(Value::as_str)
            .map_or(stem, str::to_owned);
        standing.push(Standing { id, file, record });
    }
    (standing, unread)
}

/// What a stop reaches, as its record says.
#[must_use]
pub fn reaches(record: &Value) -> Vec<&str> {
    record
        .get("reaches")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

/// Whether the scope Joel names reaches a stop: `all` reaches every one,
/// and otherwise its id, or one of its reaches as the record writes it,
/// such as `pr:owner/name#12` or `quest:ID`, letter case aside.
#[must_use]
pub fn names(stop: &Standing, scope: &str) -> bool {
    named(&stop.id, &stop.record, scope)
}

/// As [`names`], of the stop `id` as `record` reads now.
fn named(id: &str, record: &Value, scope: &str) -> bool {
    let scope = scope.trim();
    scope.eq_ignore_ascii_case("all")
        || id == scope
        || reaches(record)
            .iter()
            .any(|reach| reach.eq_ignore_ascii_case(scope))
}

/// What one of Joel's resumes did.
#[derive(Debug)]
pub struct Resumed {
    /// The ids of the stops it ended.
    pub ended: Vec<String>,
    /// Why it couldn't be kept for a stop heard late, which then stands;
    /// none once it's kept.
    pub unkept: Option<String>,
    /// What of the stops the read its scope was matched against
    /// couldn't read, among which the stop meant may be.
    pub unread: Unread,
}

/// Marks each stop `scope` names resumed at `at` (milliseconds since the
/// epoch) by `by`, written whole, synced and renamed into place, and
/// answers the ids it resumed; none when the scope names none standing.
/// A record that only couldn't be synced is put in place all the same,
/// which is said on the error output: the stop is ended as asked, and
/// what a power loss leaves of it stands again or for no stop here,
/// a copy another machine was given standing on there. Once
/// they're all marked, the resume is kept beside them as the scope it
/// named, so a stop of Joel's that scope names, said before it and
/// heard late, is ended too. A resume of one stop by its id names no
/// stop heard after, as it leaves standing any other stop said where
/// it was.
///
/// # Errors
///
/// As [`resume_only`] fails; those before it stay resumed, and the
/// resume isn't kept, so a stop heard late stands.
pub fn resume(folder: &Path, scope: &str, at: u64, by: &str) -> io::Result<Resumed> {
    let (standing, unread) = read(folder);
    let ended = resume_among(folder, standing, scope, at, by, |_| true)?;
    let unkept = note(folder, scope, at, by);
    Ok(Resumed {
        ended,
        unkept,
        unread,
    })
}

/// Keeps one of Joel's resumes, of `scope` at `at` in milliseconds, in
/// the resumes beside `folder`, and answers why it couldn't be when it
/// couldn't. One unkept only lets a stop heard late stand: his resume
/// still ends what it named.
fn note(folder: &Path, scope: &str, at: u64, by: &str) -> Option<String> {
    let line = json!({ "at": at, "by": by, "scope": scope });
    crate::record::append(&resumes(folder), &line)
        .err()
        .map(|error| {
            format!(
                "couldn't keep a resume in {}, so a stop said before it and heard late \
                 stands: {error}",
                resumes(folder).display()
            )
        })
}

/// Whether a resume at `at` ends a stop said at `said` and heard at
/// `heard`, all in microseconds: it came at least [`SKEW`] after the stop
/// was said, and at most [`LATE_AT_MOST`], and no later than the stop was
/// heard, so a resume dated ahead ends nothing still to be said.
fn ends(said: u128, at: u128, heard: u128) -> bool {
    at <= heard && at >= said.saturating_add(SKEW) && at - said <= LATE_AT_MOST
}

/// How a stop about to be kept is marked when Joel already resumed it:
/// the first of his resumes kept beside it that names it and [`ends`] it,
/// as a search can index a stop only after he resumed what he'd said.
/// None for a stop someone else said, which he may never have seen, or
/// one whose record says only when it was heard, which is now.
#[must_use]
pub fn resumed_since(folder: &Path, stop: &Value) -> Option<Value> {
    if stop["by_joel"] != true {
        return None;
    }
    let said = stop["said_at"].as_str().and_then(micros)?;
    let heard = u128::from(stop["heard_at"].as_u64()?) * MICROS_A_MILLI;
    let id = stop.get("id").and_then(Value::as_str).unwrap_or_default();
    let kept = Standing {
        id: id.to_owned(),
        file: PathBuf::new(),
        record: stop.clone(),
    };
    crate::record::read(&resumes(folder))
        .into_iter()
        .find(|resume| {
            resume["at"]
                .as_u64()
                .is_some_and(|at| ends(said, u128::from(at) * MICROS_A_MILLI, heard))
                && resume["scope"]
                    .as_str()
                    .is_some_and(|scope| names(&kept, scope))
        })
        .map(|resume| json!({ "at": resume["at"], "by": resume["by"] }))
}

/// A stop's record `stop`, about to be kept in `folder`, as Joel left it:
/// marked resumed by [`resumed_since`] when he resumed it before it was
/// heard, and otherwise as it is.
#[must_use]
pub fn as_left(folder: &Path, mut stop: Value) -> Value {
    if let Some(resumed) = resumed_since(folder, &stop) {
        stop["resumed"] = resumed;
    }
    stop
}

/// Whether a stop's record says it's been resumed, so it no longer stands.
#[must_use]
pub fn ended(stop: &Value) -> bool {
    !stop.get("resumed").is_none_or(Value::is_null)
}

/// As [`resume`], but only the stops whose records `keep` picks, as
/// listed and again as read with the folder held, so a reader in shadow
/// ends only the stops it wrote in shadow, never one that stands for real.
///
/// # Errors
///
/// Why a record couldn't be read or rewritten; those before it stay
/// resumed, and are named after why ([`after`]).
pub fn resume_only(
    folder: &Path,
    scope: &str,
    at: u64,
    by: &str,
    keep: impl Fn(&Value) -> bool,
) -> io::Result<Vec<String>> {
    resume_among(folder, standing(folder), scope, at, by, keep)
}

/// Why a resume failed, `error`, with the stops it had `ended` by
/// then named after it, where it had ended any: they stay ended, and
/// a caller answered only why it failed is otherwise told of none of
/// them, nor is whoever reads its line. Each id is said as a journal
/// line says names ([`pause::named`]).
fn after(error: io::Error, ended: &[String]) -> io::Error {
    if ended.is_empty() {
        return error;
    }
    let part = PartWay {
        why: error.to_string(),
        ended: pause::named(ended),
    };
    io::Error::new(error.kind(), part)
}

/// Why a resume failed once it had ended stops ([`after`]): the cause
/// as it came, and the stops ended by then as a journal line names
/// them, kept apart so a line that cuts a long cause ([`told`]) cuts
/// none of the names, nor their count, with it.
#[derive(Debug)]
struct PartWay {
    why: String,
    ended: String,
}

impl PartWay {
    /// This as one line says it, its cause given as `why`.
    fn said(&self, why: &str) -> String {
        format!("{why}; ended before that and left so: {}", self.ended)
    }
}

impl std::fmt::Display for PartWay {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(&self.said(&self.why))
    }
}

impl std::error::Error for PartWay {}

/// As [`resume_only`], of the stops `standing` in `folder` as one read
/// of it answered them, so whoever reads what went unread beside them
/// has both of the one read.
fn resume_among(
    folder: &Path,
    standing: Vec<Standing>,
    scope: &str,
    at: u64,
    by: &str,
    keep: impl Fn(&Value) -> bool,
) -> io::Result<Vec<String>> {
    let mut resumed = Vec::new();
    for stop in standing
        .into_iter()
        .filter(|stop| names(stop, scope) && keep(&stop.record))
    {
        // Read again with the folder held (src/placed/hold.rs), and left
        // where it isn't the stop listed, as one pressed since, or isn't
        // one picked as it reads now, or is one the scope no longer
        // names: Joel's press may have widened it to everything since
        // it was listed, which a scope narrower than that doesn't end.
        let _alone = crate::placed::alone(folder);
        let same = |now: &Value| !ended(now) && now["heard_at"] == stop.record["heard_at"];
        let there = crate::placed::there(&stop.file).map_err(|error| after(error, &resumed))?;
        let Some(mut record) =
            there.filter(|now| same(now) && keep(now) && named(&stop.id, now, scope))
        else {
            continue;
        };
        // What reads there as no object is no record, so not the stop
        // listed: nothing of it is marked, and it isn't said ended.
        // A stop listed that says when it was heard is told from it
        // by `same` above; this holds for one that gives no such time.
        let Some(fields) = record.as_object_mut() else {
            continue;
        };
        fields.insert("resumed".to_owned(), json!({ "at": at, "by": by }));
        crate::placed::place(&stop.file, &record, crate::placed::Unsynced::Placed)
            .map_err(|error| after(error, &resumed))?;
        resumed.push(stop.id);
    }
    Ok(resumed)
}

/// Ends the stops Joel's own resume, said where a reader heard it, names
/// in `scope`, as his press in the launcher does. Only stops said by
/// `said` (in microseconds), since a search can index late and a round
/// can judge a resume beside a stop said after it (KP0L6A); a stop
/// whose record says neither when it was said nor heard is left for
/// his press. A stop he pressed is weighed by his
/// press, not by the saying it is of, and one he widened, or pressed
/// where it stood, by that too ([`all_before`]). With `only_shadow`, as
/// a reader in shadow or one whose resumes aren't let go live, it ends
/// only stops written in shadow, never one that stands for real. It
/// answers what it ended and, beside that, what `scope` names that it
/// didn't, and what of the folder its listing couldn't read, so
/// whoever journals it can say a resume that ended nothing was
/// weighed, and against what ([`told`]).
///
/// # Errors
///
/// As [`resume_only`] fails; those before it stay resumed.
pub fn as_joel(
    folder: &Path,
    scope: &str,
    at: u64,
    said: u128,
    only_shadow: bool,
) -> io::Result<Ends> {
    let (standing, unread) = read(folder);
    let unread = unread.first().map(|(record, why)| match record {
        Some(stem) => format!("the record {}: {why}", one_line(stem, " ")),
        None => format!("their folder: {why}"),
    });
    let named = standing.iter().filter(|stop| names(stop, scope));
    let named: Vec<String> = named.map(|stop| stop.id.clone()).collect();
    let ended = resume_among(folder, standing, scope, at, "joel", |record| {
        (!only_shadow || record["shadow"] != false) && all_before(record, said)
    })?;
    let left = named.into_iter().filter(|id| !ended.contains(id)).collect();
    let resumed = Ends {
        ended,
        left,
        unread,
    };
    if !only_shadow {
        // Kept as when it was said, which is what a stop said is
        // weighed against.
        let when = u64::try_from(said / MICROS_A_MILLI).unwrap_or(u64::MAX);
        if let Some(why) = note(folder, scope, when, "joel") {
            eprintln!("<3>{why}");
        }
    }
    Ok(resumed)
}

/// What a resume of Joel's that a reader heard came to ([`as_joel`]).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Ends {
    /// The stops it ended, by id.
    pub ended: Vec<String>,
    /// The stops its scope names that it didn't end, by id, as its
    /// one listing of the folder found them standing: each said,
    /// pressed or widened too late for it, kept with no time to weigh,
    /// standing for real where it ends only stops in shadow, or no
    /// longer the stop listed once it was read again to be ended, as
    /// one another resume ended meanwhile. They are told apart by id,
    /// so of two records kept under one id, one ended hides the other.
    pub left: Vec<String>,
    /// What of the stops' folder its listing couldn't read, the first
    /// of it with why: the folder, or a record by its file's name. A
    /// stop its scope names may stand there, neither ended nor among
    /// those it didn't end. None where all of it was read.
    pub unread: Option<String>,
}

/// The most reaches of one resume of Joel's, each ending no stop, that
/// the journal is told of one by one ([`told_each`]). His words may
/// name as many reaches as they have room for, and where his agents
/// post as him they may be an agent's: past this many, one line tells
/// of the rest together, so one saying can't bury the journal's other
/// lines under these. A reach that ended a stop is always told: there
/// are no more of those than stops standing.
const QUIET_MOST: usize = 8;

/// Ends, as [`as_joel`] does, the stops each of `reaches` names, for a
/// resume of Joel's a reader heard at `at.0`, in milliseconds, said at
/// `at.1`, in microseconds, and gives `tell` what the journal is told
/// of it. Each reach but those counted below has a line of its own
/// ([`told`]), told once that reach is weighed and before the next
/// is, so a reader stopped part-way has told each such reach it
/// finished weighing but, at most, the last. Of the reaches past
/// [`QUIET_MOST`] that ended no stop, one last line tells together,
/// once every reach is weighed: how many they were, the stops they
/// name that weren't ended, and the first thing one of them couldn't
/// read; a reader stopped before that line leaves those reaches
/// untold. A reach that failed tells what it ended before it failed
/// in why it failed ([`told`]); none of these lines tells what a
/// reach ended before a reader was stopped within it. A reach that
/// failed is told however many ended none, as it ever was.
pub fn told_each(
    folder: &Path,
    reaches: &[Target],
    at: (u64, u128),
    only_shadow: bool,
    named: &str,
    mut tell: impl FnMut(String),
) {
    let (mut quiet, mut left, mut unread) = (0_usize, Vec::new(), None);
    for reach in reaches {
        let scope = match reach {
            Target::Everything => "all".to_owned(),
            other => other.to_string(),
        };
        let ends = as_joel(folder, &scope, at.0, at.1, only_shadow);
        let ended_none = ends.as_ref().ok().filter(|ends| ends.ended.is_empty());
        if let Some(ends) = ended_none {
            quiet += 1;
            if quiet > QUIET_MOST {
                for id in &ends.left {
                    if !left.contains(id) {
                        left.push(id.clone());
                    }
                }
                if unread.is_none() {
                    unread.clone_from(&ends.unread);
                }
                continue;
            }
        }
        tell(told(&ends, &scope, only_shadow, named));
    }
    if quiet > QUIET_MOST {
        let whose = if only_shadow {
            ", in shadow,"
        } else {
            " of Joel's"
        };
        tell(format!(
            "<5>a resume{whose} ended no stop in {} more of the reaches it names, each \
             weighed and not told one by one: {named}{}",
            quiet - QUIET_MOST,
            beside(&left, unread.as_deref())
        ));
    }
}

/// What a line of a resume of Joel's says beside what it ended
/// ([`told`], [`told_each`]): the stops it names that it didn't end,
/// then what it couldn't read. A stop's id is its record's word for
/// it or its file's name, so ids are said as [`pause::named`] says
/// names: each on one short line, and past what a journal line keeps
/// whole only counted.
fn beside(left: &[String], unread: Option<&str>) -> String {
    let left = if left.is_empty() {
        String::new()
    } else {
        format!("; it didn't end: {}", pause::named(left))
    };
    let unread = unread.map_or_else(String::new, |unread| {
        format!("; it couldn't read {unread}, where a stop it names may stand")
    });
    format!("{left}{unread}")
}

/// What the journal is told of what a resume of Joel's came to, as
/// [`as_joel`] answered for the `scope` it named: the stops it ended,
/// beside them those it names that it didn't end, and what of the
/// stops' folder it couldn't read, so a resume that ended none is
/// seen to have been weighed, and against what. That none it names
/// stands is said only where all of the folder was read. `shadow` is
/// whether it could end only stops in shadow, and `named` what the
/// journal names the resume by. `scope` comes from the resume's own
/// words, so it is said on one short line, and so is each stop's id
/// ([`beside`]). Where the resume failed,
/// the line names the scope and the resume and says why, its cause
/// made one short line too, cut as any long cause is, and after it
/// what it ended before it failed, left ended ([`after`]), named as
/// stops are: as many as a line names, and the rest counted.
#[must_use]
pub fn told(ends: &io::Result<Ends>, scope: &str, shadow: bool, named: &str) -> String {
    let scope = one_line(scope, " ");
    let ends = match ends {
        Ok(ends) => ends,
        Err(why) => {
            let part = why
                .get_ref()
                .and_then(|part| part.downcast_ref::<PartWay>());
            let why = match part {
                Some(part) => part.said(&one_line(&part.why, " ")),
                None => one_line(&why.to_string(), " "),
            };
            return format!("<3>couldn't resume what Joel named ({scope}): {named}: {why}");
        }
    };
    let beside = beside(&ends.left, ends.unread.as_deref());
    let ended = pause::named(&ends.ended);
    match (ends.ended.is_empty(), shadow) {
        (false, true) => format!("<5>a resume, in shadow, of {ended}: {named}{beside}"),
        (false, false) => format!("<5>Joel resumed {ended}: {named}{beside}"),
        (true, _) => {
            let whose = if shadow { ", in shadow," } else { " of Joel's" };
            let none = if beside.is_empty() {
                ", and none it names stands"
            } else {
                ""
            };
            format!("<5>a resume{whose} ended no stop ({scope}){none}: {named}{beside}")
        }
    }
}

/// Whether a resume of Joel's said at `said`, in microseconds on its
/// platform's clock, came after `record`'s stop was said, and after
/// each time Joel pressed or widened it, so that it may end it. A stop
/// said is said at the time its record keeps of its saying, its
/// platform's timestamp, else when it was heard. That time is weighed
/// as it is written: it is
/// on the resume's clock where both were said on one platform, and on
/// another's, with nothing allowed between the two, where a resume said
/// on one is weighed against a stop said on the other. Nor is it always
/// a platform's: for a Slack message no second ask agreed with, the
/// reader writes this machine's clock there, to the second, unless the
/// stamp its one ask gave reads as earlier than that second, which it
/// then keeps, agreed with by nothing (`weigh` in
/// src/bin/pineapple-slack/round.rs). Either is weighed as written
/// too. When such a stop
/// was heard isn't weighed beside it: one said before the resume and
/// heard after it is ended. A stop Joel
/// pressed (src/acts.rs) is his from the press, which its record
/// keeps as when it was heard, beside when the saying it is of was
/// said: so it is said at his press, and a resume of his said after
/// that saying and before the press, weighed again once the stop
/// stands, doesn't end what he stopped after it. A stop he widened, or
/// pressed where it stood already, keeps when beside that mark; he
/// meant it to stand then, so it is weighed by that time as well.
///
/// When a stop was heard, pressed or widened is this machine's clock's
/// and a resume's time its platform's, so each such time must come at
/// least [`SKEW`] before the resume. Where the two clocks differ by
/// less, no resume ends a stop he made after it; and one said in the
/// few seconds after his press or widening leaves the stop standing,
/// costing him one more resume. A record that keeps no time of its
/// stop stands, as does one whose mark keeps no time that reads.
fn all_before(record: &Value, said: u128) -> bool {
    let here = |at: &Value| {
        at.as_u64()
            .is_some_and(|at| (u128::from(at) * MICROS_A_MILLI).saturating_add(SKEW) <= said)
    };
    let marked = |mark: &Value| mark.is_null() || here(&mark["at"]);
    let stopped = if record["stopped_by"].is_null() {
        record["said_at"]
            .as_str()
            .and_then(micros)
            .map_or_else(|| here(&record["heard_at"]), |at| at <= said)
    } else {
        here(&record["heard_at"])
    };
    stopped && marked(&record["widened"]) && marked(&record["pressed"])
}

/// The reply ledger without the what-stopped replies of stops since
/// resumed, so the gate answers a thread again once its stop is over; a
/// line naming no stop, or one never kept, is left as it is. Only a
/// record in its place says so, as [`standing`] reads them: one left
/// beside its place by a resume cut off before it took it says nothing.
#[must_use]
pub fn cleared(ledger: &str, folder: &Path) -> String {
    let over: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|kind| kind == "json"))
        .filter_map(|entry| {
            let record: Value =
                serde_json::from_str(&fs::read_to_string(entry.path()).ok()?).ok()?;
            if record.get("resumed").is_none_or(Value::is_null) {
                return None;
            }
            record.get("id").and_then(Value::as_str).map(str::to_owned)
        })
        .collect();
    let kept: Vec<&str> = ledger
        .lines()
        .filter(|line| {
            let Ok(one) = serde_json::from_str::<Value>(line) else {
                return true;
            };
            let stopped = one.get("reply").and_then(Value::as_str) == Some("what-stopped");
            let key = one.get("key").and_then(Value::as_str).unwrap_or_default();
            !(stopped && over.iter().any(|id| id == key))
        })
        .collect();
    kept.iter().map(|line| [line, "\n"].concat()).collect()
}

#[cfg(test)]
mod tests;
