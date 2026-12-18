//! A run that is laid: held on its machine as a session is, so it
//! outlives its asker, that asker's session and the node's own
//! restart, and read later by its name from any node of the realm.
//!
//! The node of the machine a laid run is placed on starts it through
//! what it starts sessions' holders with ([`Starter`]: a user scope
//! of its own where the account has a service manager, beside the
//! node elsewhere, as on a Mac), as a holder of its own
//! ([`holder`]): the `mycelium` program, which starts the run's
//! words, keeps what they say in a file and writes how they ended.
//! Its scope is named apart from a session's, which other programs
//! read as a session. Unlike a held session it has no terminal, is
//! never started again, has a longest life, and no presence or carry
//! reads it.
//!
//! What is kept of each lies in one folder beside the record of runs
//! ([`kept_in`]), under the sixteen letters of its name: its record
//! (`.json`), written by the node as it lays the run and from then on
//! by its holder alone; what it said (`.out`, and `.out.1` before
//! it); a lock its holder holds for as long as it lives (`.lock`),
//! so a holder killed whole is told from one that still runs with no
//! process id trusted; and the word that it was asked to end
//! (`.end`).

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rustix::fs::FlockOperation;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt as _, AsyncReadExt as _};

use super::Folder;
use crate::hold::start::{Scope, Starter};
use crate::wire::{By, LaidAs, LaidStands};

pub mod holder;
pub mod scratch;

/// How many seconds a laid run may run where its ask says none.
pub const LIFE_UNSAID: u64 = 3600;

/// The most seconds a laid run may run, whatever its ask says.
pub const LIFE_MOST: u64 = 14_400;

/// The most bytes kept of what one laid run said, its newest. They
/// are kept in two files of half this each, the older let go whole as
/// the newer fills, so once any were cut at least half this is kept.
pub const SAID_KEPT: u64 = 16 * 1024 * 1024;

/// The most laid runs a machine keeps a record of, running or ended.
pub const KEPT_MOST: usize = 256;

/// How long a laid run's record and what it said are kept past its
/// end: seven days.
pub const KEPT_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// How many seconds an ask that waits for a laid run's end waits
/// where it says none.
pub const WAIT_UNSAID: u64 = 600;

/// The most seconds an ask waits for a laid run's end.
pub const WAIT_MOST: u64 = 14_400;

/// How long a laid run's holder has to say it holds, and how long a
/// run not yet held is taken as still being laid.
pub const HOLDS_WITHIN: Duration = Duration::from_secs(30);

/// How often a laid run is looked at while its end is waited for.
pub const LOOKS_EVERY: Duration = Duration::from_secs(1);

/// How many letters follow the machine in a laid run's name.
const LETTERS: usize = 16;

/// The most of its holder's own words a failed laying says.
const SAID_OF_A_FAILURE: u64 = 4096;

/// What a laid run that ended 0 is asked of ends with.
pub const ENDED_WELL: i32 = 0;

/// What an ask of a laid run that still runs ends with.
pub const STILL_RUNS: i32 = 3;

/// What an ask of a name nothing is kept under ends with.
pub const NOT_KEPT: i32 = 4;

/// What an ask of a laid run ends with where it is to be asked again:
/// its machine is out of reach now, its wait passed, or nothing kept
/// how it ended. What a laying ends with where its machine holds as
/// many as it keeps, all running.
pub const ASK_AGAIN: i32 = 75;

/// What ended a laid run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    /// It ended by itself.
    #[serde(rename = "its own")]
    ItsOwn,
    /// Its machine ended it as its life passed.
    #[serde(rename = "its life")]
    ItsLife,
    /// Whoever laid it, or the person, asked its end.
    #[serde(rename = "asked")]
    Asked,
    /// Its holder was stopped by something that left no word, as a
    /// machine shutting down does, or was killed whole.
    #[serde(rename = "not known")]
    NotKnown,
}

impl How {
    /// The word a line says it by.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::ItsOwn => "its own",
            Self::ItsLife => "its life",
            Self::Asked => "asked",
            Self::NotKnown => "not known",
        }
    }
}

/// How a laid run ended, as its holder kept it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ended {
    /// The second it ended, by its machine's clock.
    pub at: i64,
    /// The code it ended with, where it ended with one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    /// The signal that ended it, where one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// What ended it.
    pub how: How,
    /// How many bytes it said in all.
    pub said: u64,
}

/// A laid run's record: who laid it, as the node that laid it judged
/// them, what it runs and how it went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// Its name: its machine, a colon and its letters.
    pub name: String,
    /// Who laid it.
    pub by: By,
    /// The hypha it was laid for, as the node it was asked of said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// The machine it was asked of.
    pub from: String,
    /// The sessions that asked it, where its machine proved any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sessions: Vec<String>,
    /// The word its asker laid it under, where it said one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
    /// Its command, as the record of runs keeps one.
    pub command: Vec<String>,
    /// How many seconds it may run.
    pub life: u64,
    /// Its holder's process, or 0 until one holds it.
    #[serde(default)]
    pub holder: u32,
    /// The second its holder said it holds, or 0 until one does.
    #[serde(default)]
    pub began_at: i64,
    /// How many bytes of what it said, its first, are kept no longer.
    #[serde(default)]
    pub cut_bytes: u64,
    /// How it ended, once it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Ended>,
}

/// Where a node whose record of runs is `journal` keeps its laid
/// runs: the folder `laid` beside it.
#[must_use]
pub fn kept_in(journal: &Path) -> PathBuf {
    journal.with_file_name("laid")
}

/// The machine and the letters `name` says, where it is a laid run's:
/// a machine's name, a colon and sixteen small letters. The letters
/// name its files, so nothing else is taken for them.
#[must_use]
pub fn named(name: &str) -> Option<(&str, &str)> {
    let (machine, letters) = name.rsplit_once(':')?;
    let small = letters.len() == LETTERS && letters.bytes().all(|one| one.is_ascii_lowercase());
    (small && !machine.is_empty()).then_some((machine, letters))
}

/// Sixteen small letters no other run of this machine was given:
/// drawn from the instant, this process and how many it drew before.
/// An act asked kept is named by them too ([`crate::acts::kept`]),
/// so one name is never a laid run's and a kept act's both.
pub(crate) fn drawn() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static DRAWN: AtomicU64 = AtomicU64::new(0);
    let seed = format!(
        "{}-{}-{}",
        jiff::Timestamp::now().as_nanosecond(),
        std::process::id(),
        DRAWN.fetch_add(1, Ordering::Relaxed)
    );
    let hash = blake3::hash(seed.as_bytes());
    (hash.as_bytes().iter().take(LETTERS))
        .map(|byte| char::from(b'a' + byte % 26))
        .collect()
}

/// The file of the run `letters` name in `kept` whose name ends
/// `kind`.
fn file(kept: &Path, letters: &str, kind: &str) -> PathBuf {
    kept.join(format!("{letters}.{kind}"))
}

/// The record of the run `letters` name, or nothing where none is
/// kept or it doesn't read.
#[must_use]
pub fn record(kept: &Path, letters: &str) -> Option<Kept> {
    // No file is no record: a run never laid here, or one let go.
    let said = fs::read(file(kept, letters, "json")).ok()?;
    serde_json::from_slice(&said).ok()
}

/// Writes `record` whole in the place of the one before, so a reader
/// finds one or the other and never a part.
///
/// # Errors
///
/// When the folder can't be written.
pub fn keep(kept: &Path, letters: &str, record: &Kept) -> io::Result<()> {
    let new = file(kept, letters, "json.new");
    fs::write(&new, serde_json::to_vec(record).map_err(io::Error::other)?)?;
    fs::rename(new, file(kept, letters, "json"))
}

/// Whether a holder holds the run `letters` name: its lock is held.
#[must_use]
pub fn held(kept: &Path, letters: &str) -> bool {
    let Ok(lock) = fs::File::open(file(kept, letters, "lock")) else {
        return false;
    };
    rustix::fs::flock(&lock, FlockOperation::NonBlockingLockShared).is_err()
}

/// How many bytes of what the run `letters` name said are kept.
fn kept_bytes(kept: &Path, letters: &str) -> u64 {
    ["out.1", "out"]
        .iter()
        .filter_map(|kind| fs::metadata(file(kept, letters, kind)).ok())
        .map(|one| one.len())
        .sum()
}

/// How the run `letters` name on `machine` stands, or nothing where
/// no record is kept under them. One with no end kept whose holder
/// holds it no longer ended, nobody knows how.
#[must_use]
pub fn stands(kept: &Path, machine: &str, letters: &str) -> Option<LaidStands> {
    let record = record(kept, letters)?;
    let cut_bytes = (record.cut_bytes > 0).then_some(record.cut_bytes);
    let mut stands = LaidStands {
        name: record.name,
        machine: machine.to_owned(),
        state: "ended".to_owned(),
        began_at: record.began_at,
        ended_at: None,
        code: None,
        signal: None,
        how: Some(How::NotKnown.word().to_owned()),
        said: record.cut_bytes + kept_bytes(kept, letters),
        cut_bytes,
    };
    match record.ended {
        Some(ended) => {
            stands.ended_at = Some(ended.at);
            (stands.code, stands.signal) = (ended.code, ended.signal);
            stands.how = Some(ended.how.word().to_owned());
            stands.said = ended.said;
        }
        None if held(kept, letters) || being_laid(kept, letters, record.holder) => {
            "runs".clone_into(&mut stands.state);
            stands.how = None;
        }
        None => {}
    }
    Some(stands)
}

/// Whether the run `letters` name, whose record names `holder`, is
/// one a node laid so lately that its holder may yet take it up.
fn being_laid(kept: &Path, letters: &str, holder: u32) -> bool {
    holder == 0 && age(&file(kept, letters, "json")).is_some_and(|age| age < HOLDS_WITHIN * 2)
}

/// How long ago the file at `path` was last written.
fn age(path: &Path) -> Option<Duration> {
    let written = fs::metadata(path).and_then(|one| one.modified()).ok()?;
    Some(
        SystemTime::now()
            .duration_since(written)
            .unwrap_or_default(),
    )
}

/// What an ask of a run that stands as `stands` ends with: 0 where it
/// ended 0, its own code or 128 and its signal where it ended
/// otherwise, [`STILL_RUNS`] while it runs, and [`ASK_AGAIN`] where
/// nothing kept how it ended.
#[must_use]
pub fn code(stands: &LaidStands) -> i32 {
    match (stands.state.as_str(), stands.code, stands.signal) {
        ("runs", ..) => STILL_RUNS,
        (_, Some(code), _) => code,
        (_, None, Some(signal)) => 128 + signal,
        _ => ASK_AGAIN,
    }
}

/// How the run `letters` name stands once it has ended or `within`
/// has passed, looked at each [`LOOKS_EVERY`]; nothing where no
/// record is kept.
pub async fn stands_once_ended(
    kept: &Path,
    machine: &str,
    letters: &str,
    within: Duration,
) -> Option<LaidStands> {
    let until = tokio::time::Instant::now() + within;
    loop {
        let stands = stands(kept, machine, letters)?;
        if stands.state != "runs" || tokio::time::Instant::now() >= until {
            return Some(stands);
        }
        tokio::time::sleep(LOOKS_EVERY).await;
    }
}

/// How many bytes of the end of what a run said its last line is
/// read from.
const LAST_WITHIN: u64 = 4096;

/// The last line the run `letters` name said that says anything, of
/// the last [`LAST_WITHIN`] bytes kept of what it said on either
/// output; nothing where it said none there.
#[must_use]
pub fn said_last(kept: &Path, letters: &str) -> Option<String> {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let mut said = fs::File::open(file(kept, letters, "out")).ok()?;
    let long = said.metadata().ok()?.len();
    let from = long.saturating_sub(LAST_WITHIN);
    said.seek(SeekFrom::Start(from)).ok()?;
    let mut tail = Vec::new();
    said.take(LAST_WITHIN).read_to_end(&mut tail).ok()?;
    let tail = String::from_utf8_lossy(&tail);
    let last = tail
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty());
    last.map(str::to_owned)
}

/// Tells `ran` what the run `letters` name said and is kept, oldest
/// first, a piece at a time as a run's own output.
///
/// # Errors
///
/// When a file of it can't be read, or `ran`'s reader let go.
pub async fn tell_said(
    kept: &Path,
    letters: &str,
    ran: &tokio::sync::mpsc::Sender<crate::wire::Ran>,
) -> io::Result<()> {
    use base64::Engine as _;
    let mut piece = vec![0; super::PIECE];
    for kind in ["out.1", "out"] {
        let mut said = match tokio::fs::File::open(file(kept, letters, kind)).await {
            Ok(said) => said,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        loop {
            let read = said.read(&mut piece).await?;
            if read == 0 {
                break;
            }
            let out = base64::engine::general_purpose::STANDARD.encode(&piece[..read]);
            (ran.send(crate::wire::Ran::Out(out)).await)
                .map_err(|_| io::Error::other("its reader let go"))?;
        }
    }
    Ok(())
}

/// Asks the end of the run `letters` name: the word that it was asked
/// is kept for its holder to read, and its holder told to stop. One
/// no holder holds is asked nothing.
pub fn end(kept: &Path, letters: &str) {
    let Some(record) = record(kept, letters) else {
        return;
    };
    if record.ended.is_some() || !held(kept, letters) {
        return;
    }
    let _ = fs::write(file(kept, letters, "end"), b"");
    let holder = i32::try_from(record.holder).ok();
    if let Some(holder) = holder.and_then(rustix::process::Pid::from_raw) {
        // Its lock is held, so the process its record names lives.
        let _ = rustix::process::kill_process(holder, rustix::process::Signal::TERM);
    }
}

/// Why an asker judged `by`, working on the hypha `quest` names,
/// may not end the run `record` is of, or nothing where it may: the
/// person may, and so may a session of the hypha it was laid for.
/// How a run stands and what it said are told to any session of its
/// realm, so this is asked of an end alone, and says who laid it.
#[must_use]
pub fn refuses(record: &Kept, by: By, quest: Option<&str>) -> Option<String> {
    if by == By::Person || (quest.is_some() && record.quest.as_deref() == quest) {
        return None;
    }
    let laid_by = match (&record.by, &record.quest) {
        (By::Person, _) => "the person".to_owned(),
        (_, Some(quest)) => format!("a session of {quest}"),
        (_, None) => "an agent that named no hypha".to_owned(),
    };
    Some(format!(
        "{} was laid by {laid_by}, asked on {}: only a session of the hypha a run was laid \
         for, and the person, end it, so it runs on",
        record.name, record.from
    ))
}

/// Why a run isn't laid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unlaid {
    /// Its machine holds as many as it keeps, each still running: to
    /// be asked again, as a run a full queue turns away.
    Full(String),
    /// It couldn't be laid, and why.
    Failed(String),
}

/// What the machine `machine` answers a laying while it holds
/// [`KEPT_MOST`] laid runs that all still run.
#[must_use]
pub fn full(machine: &str) -> String {
    format!(
        "{machine} holds {KEPT_MOST} laid runs that still run, the most it keeps, so this one \
         isn't laid: wait for one to end, or end one with `mycelium ran NAME --end`, and lay \
         it again"
    )
}

/// The laid runs kept in `kept`, each by its letters, when its record
/// was last written and whether it still runs.
fn all(kept: &Path) -> Vec<(String, SystemTime, bool)> {
    let Ok(entries) = fs::read_dir(kept) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let letters = name.strip_suffix(".json")?.to_owned();
            let written = entry.metadata().and_then(|one| one.modified()).ok()?;
            let record = record(kept, &letters)?;
            let runs = record.ended.is_none()
                && (held(kept, &letters) || being_laid(kept, &letters, record.holder));
            Some((letters, written, runs))
        })
        .collect()
}

/// Lets go of all that is kept of the run `letters` name.
fn let_go(kept: &Path, letters: &str) {
    for kind in ["json", "out", "out.1", "lock", "end", scratch::KIND] {
        let _ = fs::remove_file(file(kept, letters, kind));
    }
}

/// Makes a place in `kept` for one more laid run: each that ended
/// more than [`KEPT_FOR`] ago is let go, and where [`KEPT_MOST`] are
/// kept still, the one that ended longest ago. A record is written
/// last as its run ends, so its age is how long ago that was.
///
/// # Errors
///
/// When [`KEPT_MOST`] are kept and every one still runs.
fn place(kept: &Path) -> Result<(), ()> {
    let mut all = all(kept);
    all.retain(|(letters, written, runs)| {
        let old = !runs && written.elapsed().is_ok_and(|age| age > KEPT_FOR);
        if old {
            let_go(kept, letters);
        }
        !old
    });
    if all.len() < KEPT_MOST {
        return Ok(());
    }
    let oldest = (all.iter().filter(|(.., runs)| !runs)).min_by_key(|(_, written, _)| *written);
    let (letters, ..) = oldest.ok_or(())?;
    let_go(kept, letters);
    Ok(())
}

/// The run laid before under `word` by the asker `record` is of, on
/// this machine, where one is kept, with its letters: one a holder
/// took up, or may yet. One no holder ever took up is none.
fn laid_before(kept: &Path, record: &Kept) -> Option<(String, Kept)> {
    record.word.as_ref()?;
    (all(kept).into_iter())
        .filter_map(|(letters, ..)| Some((self::record(kept, &letters)?, letters)))
        .find(|(one, letters)| {
            one.word == record.word
                && one.by == record.by
                && one.quest == record.quest
                && one.from == record.from
                && (one.holder != 0 || being_laid(kept, letters, one.holder))
        })
        .map(|(one, letters)| (letters, one))
}

/// The line of `before`, a run laid before under its asker's word
/// and kept under `letters`, once its holder has taken it up: a
/// second laying asked while the first is still being laid waits
/// for that, as the first does.
async fn taken_up(
    kept: &Path,
    machine: &str,
    letters: &str,
    mut before: Kept,
) -> Result<LaidAs, Unlaid> {
    let until = tokio::time::Instant::now() + HOLDS_WITHIN;
    while before.holder == 0 {
        let gone = "the run laid before under that word wasn't held, so none is laid: lay it again";
        if tokio::time::Instant::now() >= until {
            return Err(Unlaid::Failed(gone.to_owned()));
        }
        tokio::time::sleep(LOOKS_EVERY).await;
        before = record(kept, letters).ok_or_else(|| Unlaid::Failed(gone.to_owned()))?;
    }
    Ok(LaidAs {
        laid: before.name,
        machine: machine.to_owned(),
        began_at: before.began_at,
    })
}

/// What a run is laid with, past its words: who holds it, where it is
/// kept, and what its record says of it before a holder has it.
pub struct Laying<'a> {
    /// How this machine's holders are started.
    pub starter: &'a Starter,
    /// The realm it is laid in.
    pub realm: &'a str,
    /// The machine it is laid on.
    pub machine: &'a str,
    /// Where this machine keeps its laid runs.
    pub kept: &'a Path,
    /// Its record, its name, holder and beginning yet to be said.
    pub record: Kept,
}

/// How the scope that holds a run laid `by` is named, ahead of the
/// run's letters: an agent's apart from one the person lays. A node
/// reads who asks at its socket by the unit the asker runs in
/// (`node::asker`), and its name is all a scope keeps of who laid
/// its run. Both open alike, so what finds a run's scope by that
/// opening finds either, and no letters hold a dash, so neither name
/// is ever the other's.
const fn scope_opens(by: By) -> &'static str {
    match by {
        By::Person => "mycelium-run-",
        By::Agent(_) => "mycelium-run-a-",
    }
}

/// The words that start `program` as the holder of the run `letters`
/// name in `scope`, laid `by`: a user scope of its own in the slice
/// the machine runs its agents in, named apart from a session's and
/// by who laid it ([`scope_opens`]), or the program beside what
/// starts it where nothing has a service manager.
pub(crate) fn scoped(scope: Scope, program: &Path, letters: &str, by: By) -> Vec<String> {
    let program = program.to_string_lossy().into_owned();
    if scope == Scope::None {
        return vec![program];
    }
    let mut words: Vec<String> = [
        "systemd-run",
        "--user",
        "--scope",
        "--collect",
        "--quiet",
        "--expand-environment=no",
        "--property=OOMPolicy=continue",
        "--slice=agents.slice",
    ]
    .map(str::to_owned)
    .into();
    let unit = format!("--unit={}{letters}", scope_opens(by));
    words.extend([unit, "--".to_owned()]);
    words.push(program);
    words
}

/// Lays `words` as a run of its own in `folder`, `told` its session
/// and temporary folder, signing as `by` asks and with none of the
/// variables `unset` names, as a run asked to wait on is started
/// ([`super::here_without`]); and answers its name, its machine and
/// the second its holder said it holds. A run laid before under the
/// same word by the same asker is answered in its place, and nothing
/// is laid.
///
/// # Errors
///
/// When this machine holds as many laid runs as it keeps, each still
/// running; and when its holder can't be started, ends without
/// holding it or says nothing within [`HOLDS_WITHIN`], with why where
/// it said.
pub async fn lay(
    laying: Laying<'_>,
    words: Vec<String>,
    folder: impl Into<Folder>,
    told: (Option<String>, Option<PathBuf>),
    by: By,
    unset: &[&str],
) -> Result<LaidAs, Unlaid> {
    let laid = lay_in(laying, None, words, folder.into(), told, by, unset).await;
    laid.map(|(laid, _)| laid)
}

/// Lays a run as [`lay`] does, the `scratch` made for the run
/// alone, where one was, kept beside its record as its own for as
/// long as it runs ([`scratch`]); and answers beside the run
/// whether this laid it, which it didn't where one laid before was
/// answered.
///
/// # Errors
///
/// As [`lay`] does.
pub async fn lay_in(
    laying: Laying<'_>,
    scratch: Option<&Path>,
    words: Vec<String>,
    folder: Folder,
    told: (Option<String>, Option<PathBuf>),
    by: By,
    unset: &[&str],
) -> Result<(LaidAs, bool), Unlaid> {
    let Laying {
        starter,
        realm,
        machine,
        kept,
        mut record,
    } = laying;
    let failed = |why: String| Unlaid::Failed(why);
    let unkept = |error: io::Error| failed(format!("its record can't be kept: {error}"));
    make(kept).map_err(unkept)?;
    // One laying at a time finds its place and keeps its record, so
    // two asked at once take neither the last place both nor one
    // word twice.
    let one = fs::File::create(kept.join("laying")).map_err(unkept)?;
    rustix::fs::flock(&one, FlockOperation::LockExclusive).map_err(|error| unkept(error.into()))?;
    if let Some((letters, before)) = laid_before(kept, &record) {
        drop(one);
        let before = taken_up(kept, machine, &letters, before).await;
        return before.map(|laid| (laid, false));
    }
    place(kept).map_err(|()| Unlaid::Full(full(machine)))?;
    let letters = drawn();
    record.name = format!("{machine}:{letters}");
    let whole = keep(kept, &letters, &record).and_then(|()| match scratch {
        Some(scratch) => scratch::keep(kept, &letters, scratch),
        None => Ok(()),
    });
    let whole = whole.inspect_err(|_| let_go(kept, &letters));
    whole.map_err(unkept)?;
    drop(one);
    let mut holder = scoped(starter.scope, &starter.program, &letters, by);
    holder.extend(["--realm", realm, "run-holder", "--record"].map(str::to_owned));
    holder.push(file(kept, &letters, "json").to_string_lossy().into_owned());
    holder.push("--".to_owned());
    holder.extend(words);
    let told = (told.0.as_deref(), told.1.as_deref());
    let began = match super::command(&holder, folder, told, by, unset) {
        Ok(mut holder) => began(&mut holder).await,
        Err(error) => Err(format!("its holder didn't start: {error}")),
    };
    match began {
        Ok(began_at) => {
            let laid = LaidAs {
                laid: record.name,
                machine: machine.to_owned(),
                began_at,
            };
            Ok((laid, true))
        }
        Err(why) => {
            let_go(kept, &letters);
            Err(failed(why))
        }
    }
}

/// Makes the folder `kept`, the account's alone.
fn make(kept: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt as _;
    match fs::DirBuilder::new().mode(0o700).create(kept) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
        _ => Ok(()),
    }
}

/// Starts `holder` and answers the second it said it holds its run,
/// read from its one line; it is left to run on, tied to nothing of
/// this.
async fn began(holder: &mut tokio::process::Command) -> Result<i64, String> {
    let mut holder = holder
        .spawn()
        .map_err(|error| format!("its holder didn't start: {error}"))?;
    let (out, err) = (holder.stdout.take(), holder.stderr.take());
    let mut line = String::new();
    let read = async {
        match out {
            Some(out) => tokio::io::BufReader::new(out).read_line(&mut line).await,
            None => Ok(0),
        }
    };
    if tokio::time::timeout(HOLDS_WITHIN, read).await.is_err() {
        let _ = holder.start_kill();
        return Err(format!(
            "its holder said nothing within {} s, so it was given up on",
            HOLDS_WITHIN.as_secs()
        ));
    }
    if let Some(began_at) = line.trim().strip_prefix(holder::HELD) {
        return (began_at.trim().parse())
            .map_err(|_| format!("its holder said what is no second: {}", line.trim()));
    }
    if let Some(why) = line.trim().strip_prefix(holder::FAILED) {
        return Err(why.trim().to_owned());
    }
    // One that said neither never came to hold: what started it, as
    // a service manager that makes no scope, says why on its error.
    let mut why = String::new();
    if let Some(err) = err {
        let mut said = err.take(SAID_OF_A_FAILURE);
        let _ = tokio::time::timeout(HOLDS_WITHIN, said.read_to_string(&mut why)).await;
    }
    Err(match why.trim() {
        "" => "its holder ended saying nothing".to_owned(),
        why => format!("its holder ended saying: {why}"),
    })
}

/// The line `said` is, to write as a run's own output.
///
/// # Errors
///
/// When it can't be written as JSON.
pub fn line(said: &impl Serialize) -> io::Result<Vec<u8>> {
    let mut line = serde_json::to_vec(said).map_err(io::Error::other)?;
    line.write_all(b"\n")?;
    Ok(line)
}

#[cfg(test)]
mod tests;
