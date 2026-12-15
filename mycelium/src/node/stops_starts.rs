//! A node's look at what it would stop or start among the machines
//! that cost money, by demand, and nothing more: it asks no machine
//! and no provider anything. It is a dry run of the node that will
//! stop and start them, so a day of its kept lines says which node
//! would have acted and on what, before any does.
//!
//! A stand-in until the change that says it: its cases are laid
//! first, and each is red on this.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use crate::balance::{Reading, Would};
use crate::facts::{self, HEARD_WITHIN, StopsAndStarts};

/// How often a node that looks does: as often as a follower reads
/// the realm, so the verdict it holds counts the minutes a
/// follower's does.
pub(super) const LOOKS_EVERY: Duration = Duration::from_secs(60);

/// The file of the folder that holds the word.
const WORD_FILE: &str = "word";

/// The word that has a node look and act on nothing.
const DRY: &str = "dry";

/// How many bytes a day's file of kept lines holds at most: a line a
/// minute is under half of it, and a line past it is let go.
const DAY_HOLDS: u64 = 1 << 20;

/// When this node last looked, where it looks, for its measure to
/// say in its machine's record: none while the word is off.
#[derive(Debug, Default, Clone)]
pub(super) struct Slot(Arc<Mutex<Option<Timestamp>>>);

impl Slot {
    /// What the machine's record says of it now.
    pub(super) fn said(&self) -> Option<StopsAndStarts> {
        todo!("said by the change these cases are laid for")
    }
}

/// What a folder's word says at a look.
#[derive(Debug, PartialEq, Eq)]
enum Word {
    /// [`DRY`], whole: the node looks.
    Dry,
    /// No file: off.
    None,
    /// A file that isn't taken as the word, and why: off.
    Untaken(String),
    /// A file that couldn't be read at this look, and why.
    Unread(String),
}

/// What `folder`'s word says: [`DRY`] alone, or followed by one
/// line's end, has a node look.
fn word(_folder: &Path) -> Word {
    todo!("read by the change these cases are laid for")
}

/// What one look found, as its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Line {
    /// When it looked.
    at: String,
    /// The machine whose node looked.
    machine: String,
    /// The word it looked by: [`DRY`], so nothing was asked.
    word: &'static str,
    /// Whether this node was the one to act ([`facts::acts`]).
    acts: bool,
    /// The machines that kept it from acting, unknown still.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unknown: Vec<String>,
    /// How many more were unknown than `unknown` names.
    unknown_more: usize,
    /// What its watch would do by the pack's verdict it holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    would: Option<Would>,
}

/// What a node that looks keeps from look to look.
#[derive(Debug, Default)]
pub(super) struct Looking {}

impl Looking {
    /// One look by the node on `own`, at `now`, answering the line
    /// to keep and what its log is told of standing back.
    pub(super) fn look(
        &mut self,
        _own: &str,
        _machines: &[facts::Machine],
        _reading: Reading,
        _now: Instant,
    ) -> (Line, Option<String>) {
        todo!("looked by the change these cases are laid for")
    }
}

/// Keeps `line` in `folder` as a line of its day's file, answering
/// false where the day's file would hold more than [`DAY_HOLDS`]
/// with it.
fn keep(_folder: &Path, _line: &Line) -> io::Result<bool> {
    todo!("kept by the change these cases are laid for")
}

/// What a node's looks keep from one to the next, and what its log
/// is told as that changes.
#[derive(Debug, Default)]
struct Looped {
    /// Where it lays when it looked, for its machine's record.
    slot: Slot,
}

impl Looped {
    /// Takes what `folder`'s `word` says at a look made at `now`,
    /// answering what the node holds from look to look where it
    /// looks at this one, and what its log is told.
    fn take(
        &mut self,
        _folder: &Path,
        _word: Word,
        _now: Timestamp,
    ) -> (Option<&mut Looking>, Option<String>) {
        todo!("taken by the change these cases are laid for")
    }

    /// A look's line was `kept`, let go as its day's file is full
    /// (false), or failed: what its log is told.
    fn kept(&mut self, _kept: Result<bool, String>) -> Option<String> {
        todo!("told by the change these cases are laid for")
    }
}

#[cfg(test)]
mod tests;
