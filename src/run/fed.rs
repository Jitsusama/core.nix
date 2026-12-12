//! A run's input: its asker's standard input, carried to the command.
//!
//! What the cases beside this file name, each standing in for what it
//! is to do until it does.

use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use super::{Folder, PIECE, Shell};
use crate::placement::Work;
use crate::wire::{By, Ran, Run};

/// The most bytes of input one run is fed.
pub const INPUT_MOST: u64 = 16 * 1024 * 1024;

/// The most bytes a line that carries a piece is read to on a socket:
/// a whole piece in base64, and room for the few words around it. No
/// other line of a node's socket is read to a most.
pub const LINE_MOST: usize = PIECE.div_ceil(3) * 4 + 64;

/// The command of a run that is fed its asker's input, and how many
/// bytes of it follow the ask.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fed {
    /// The command and its arguments, as a run's own are where it
    /// isn't fed.
    pub command: Vec<String>,
    /// How many bytes of input follow, before their end is said.
    pub bytes: u64,
}

/// A line that follows a fed run's ask: a piece of its input, or that
/// the input ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Feed {
    /// Bytes of the input, [`super::PIECE`] at most, in base64.
    Piece(String),
    /// The input ended: the command reads end of file.
    End,
}

/// How much of a run's input one step has taken, held to the count
/// its ask said.
#[derive(Debug)]
pub struct Counted;

impl Counted {
    /// The count of a run asked as `fed` says, with nothing taken yet.
    ///
    /// # Errors
    ///
    /// When it says more bytes follow than a run is fed.
    pub fn of(_fed: &Fed) -> Result<Self, String> {
        todo!()
    }

    /// How many bytes its ask said follow.
    #[must_use]
    pub fn said(&self) -> u64 {
        todo!()
    }

    /// The bytes `feed` carries, or nothing where it says the input
    /// ended, as it may only once every byte its ask said has come.
    ///
    /// # Errors
    ///
    /// When the input isn't as its ask said: why the run is stopped.
    pub fn takes(&mut self, _feed: Feed) -> Result<Option<Vec<u8>>, String> {
        todo!()
    }
}

/// What refuses input of `bytes` bytes, more than a run is fed,
/// before anything is asked or started.
#[must_use]
pub fn past(_bytes: u64) -> String {
    todo!()
}

/// What a run asked with input says where `whose` node is from before
/// the word.
#[must_use]
pub fn from_before(_whose: &str) -> String {
    todo!()
}

/// A run of `command` for `work`, fed `bytes` bytes of its asker's
/// input.
#[must_use]
pub fn asked(_work: Work, _folder: Option<PathBuf>, _command: Vec<String>, _bytes: u64) -> Run {
    todo!()
}

/// All of `input`, read to its end before anything is asked.
///
/// # Errors
///
/// When it can't be read; and, inside, in the words that refuse it,
/// when it is longer than a run is fed.
pub fn whole(_input: impl Read) -> io::Result<Result<Vec<u8>, String>> {
    todo!()
}

/// Writes `input` to a node at `to` as the lines that follow a fed
/// run's ask: its pieces, then its end.
///
/// # Errors
///
/// When a line isn't written, as to a node that hung up.
pub fn sent(_to: impl Write, _input: &[u8]) -> io::Result<()> {
    todo!()
}

/// A run's input as the step that runs it takes it: each piece, then
/// nothing, which says it ended. No more than one waits.
pub type Pieces = mpsc::Receiver<Option<Vec<u8>>>;

/// The two ends a step's input goes by ([`Pieces`]).
#[must_use]
pub fn pieces() -> (mpsc::Sender<Option<Vec<u8>>>, Pieces) {
    todo!()
}

/// The words that run `command` as [`super::words`] says, and, where
/// it is `fed`, so that the profile a login shell reads never sees
/// its input.
#[must_use]
pub fn words(
    _launcher: Vec<String>,
    _realm: &str,
    _kit: Option<&Path>,
    (_command, _fed): (Vec<String>, bool),
    _shell: Shell<'_>,
) -> Vec<String> {
    todo!()
}

/// Runs `words` as [`super::here_without`] does and, where it has
/// `pieces`, with its standard input fed from them as they come and
/// closed once they say it ended.
pub async fn here(
    _words: Vec<String>,
    _folder: impl Into<Folder>,
    _told: (Option<String>, Option<PathBuf>),
    _by: By,
    (_unset, _whole): (&[&str], bool),
    _pieces: Option<Pieces>,
    _ran: mpsc::Sender<Ran>,
) {
    todo!()
}

#[cfg(test)]
mod tests;
