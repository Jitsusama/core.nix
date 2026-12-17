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
    /// The quest it was laid for, as the node it was asked of said.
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

/// The machine and the letters `name` says, where it is a laid run's.
#[must_use]
pub fn named(_name: &str) -> Option<(&str, &str)> {
    None
}

/// Sixteen small letters no other run of this machine was given.
fn drawn() -> String {
    String::new()
}

/// The file of the run `letters` name in `kept` whose name ends
/// `kind`.
fn file(kept: &Path, letters: &str, kind: &str) -> PathBuf {
    kept.join(format!("{letters}.{kind}"))
}

/// The record of the run `letters` name, or nothing where none is
/// kept or it doesn't read.
#[must_use]
pub fn record(_kept: &Path, _letters: &str) -> Option<Kept> {
    None
}

/// Writes `record` whole in the place of the one before.
///
/// # Errors
///
/// When the folder can't be written.
pub fn keep(_kept: &Path, _letters: &str, _record: &Kept) -> io::Result<()> {
    Ok(())
}

/// Whether a holder holds the run `letters` name.
#[must_use]
pub fn held(_kept: &Path, _letters: &str) -> bool {
    false
}

/// How many bytes of what the run `letters` name said are kept.
fn kept_bytes(_kept: &Path, _letters: &str) -> u64 {
    0
}

/// How the run `letters` name on `machine` stands, or nothing where
/// no record is kept under them.
#[must_use]
pub fn stands(_kept: &Path, _machine: &str, _letters: &str) -> Option<LaidStands> {
    None
}

/// What an ask of a run that stands as `stands` ends with.
#[must_use]
pub fn code(_stands: &LaidStands) -> i32 {
    0
}

/// How the run `letters` name stands once it has ended or `within`
/// has passed.
pub async fn stands_once_ended(
    _kept: &Path,
    _machine: &str,
    _letters: &str,
    _within: Duration,
) -> Option<LaidStands> {
    None
}

/// Tells `ran` what the run `letters` name said and is kept.
///
/// # Errors
///
/// When a file of it can't be read, or `ran`'s reader let go.
pub async fn tell_said(
    _kept: &Path,
    _letters: &str,
    _ran: &tokio::sync::mpsc::Sender<crate::wire::Ran>,
) -> io::Result<()> {
    Ok(())
}

/// Asks the end of the run `letters` name.
pub fn end(_kept: &Path, _letters: &str) {}

/// Why `asker`, judged `by` and working on `quest`, is told nothing
/// of the run `record` is of, or nothing where it may be.
#[must_use]
pub fn refuses(_record: &Kept, _by: By, _quest: Option<&str>) -> Option<String> {
    None
}

/// Why a run isn't laid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unlaid {
    /// Its machine holds as many as it keeps, each still running.
    Full(String),
    /// It couldn't be laid, and why.
    Failed(String),
}

/// What the machine `machine` answers a laying while it holds
/// [`KEPT_MOST`] laid runs that all still run.
#[must_use]
pub fn full(_machine: &str) -> String {
    String::new()
}

/// The laid runs kept in `kept`, each by its letters, when its record
/// was last written and whether it still runs.
fn all(_kept: &Path) -> Vec<(String, SystemTime, bool)> {
    Vec::new()
}

/// Makes a place in `kept` for one more laid run.
///
/// # Errors
///
/// When [`KEPT_MOST`] are kept and every one still runs.
fn place(_kept: &Path) -> Result<(), ()> {
    Ok(())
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

/// The words that start `program` as the holder of the run `letters`
/// name.
fn scoped(_scope: Scope, _program: &Path, _letters: &str) -> Vec<String> {
    Vec::new()
}

/// Lays `words` as `laying` says.
///
/// # Errors
///
/// When it isn't laid, and why.
pub async fn lay(
    _laying: Laying<'_>,
    _words: Vec<String>,
    _folder: impl Into<Folder>,
    _told: (Option<String>, Option<PathBuf>),
    _by: By,
    _unset: &[&str],
) -> Result<LaidAs, Unlaid> {
    Err(Unlaid::Failed(String::new()))
}

/// The line `said` is, to write as a run's own output.
///
/// # Errors
///
/// When it can't be written as JSON.
pub fn line(_said: &impl Serialize) -> io::Result<Vec<u8>> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests;
