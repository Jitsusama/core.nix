//! A ledger's journey, left in the ledger's file until it is asked
//! for.
//!
//! The journey is the text both ends last held of a hypha's
//! `JOURNEY.md`, which a merge of two journeys written apart is
//! taken against. It runs to a megabyte a hypha, and a link to a
//! worker never reads it: a worker's link joins against the copy it
//! holds itself. A node keeps every ledger it shares as read, and
//! held in each the journeys were 15 MiB of the 68 that a recorded
//! home's ledgers took (`benches/shared`), read by nothing where
//! every link is a worker's.
//!
//! So a ledger read from its file holds its journey as left there
//! ([`Journey::Left`]): where it stands, and none of its text. The
//! text is read from the file the first time it is asked for
//! ([`Journey::read`]), and held from then on by the copies made of
//! that read. A journey changes only by a whole write
//! ([`super::since`]), so the whole that stands at a ledger's path
//! holds the journey of every copy read of it, and a holder, which
//! reads its ledger under the hypha's lock, reads the journey its
//! ledger was read with.
//!
//! Nothing is lost by not holding it. A ledger is written as text
//! with its journey whatever it holds of it: one left in a file is
//! read from that file as the ledger is written, and a ledger
//! whose journey can't be read then isn't written at all, so no
//! file is ever laid without a journey its ledger had. A journey a
//! holder sets is held as text until it is written, and left in
//! the file from then ([`kept_at`]).

use std::fs;
use std::io::{self, Read as _};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::stamp::Stamp;
use super::{Ledger, apart};

#[cfg(test)]
thread_local! {
    /// How many times this thread has read a journey from a
    /// ledger's file, so a test can tell an ask that read the file
    /// from one that didn't.
    static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has read a journey from a ledger's
/// file.
#[cfg(test)]
pub(crate) fn read_here() -> usize {
    READ.with(std::cell::Cell::get)
}

/// The journey both ends last held of a hypha, as a ledger holds
/// it.
#[derive(Debug, Clone, Default)]
pub enum Journey {
    /// The ledger has none.
    #[default]
    None,
    /// Its text: one a holder set and has yet to write, or one read
    /// from a text that is no ledger's file, as a stop's mark is.
    Held(String),
    /// It stands in the ledger's file, and is read from there once
    /// asked for.
    Left(Arc<Left>),
}

/// A journey left in a ledger's file.
#[derive(Debug)]
pub struct Left {
    /// The ledger's file.
    path: PathBuf,
    /// What that file held of it when it was first asked for.
    read: OnceLock<Option<String>>,
}

impl Left {
    /// The journey the file holds, read from it the first time this
    /// is asked and held from then on.
    fn read(&self) -> io::Result<Option<&str>> {
        if let Some(read) = self.read.get() {
            return Ok(read.as_deref());
        }
        let text = in_file(&self.path)?;
        Ok(self.read.get_or_init(|| text).as_deref())
    }
}

impl Journey {
    /// Whether the ledger has no journey: not where one is left in
    /// its file.
    #[must_use]
    pub const fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    /// The journey's text, read from the ledger's file where it was
    /// left there and not yet asked for.
    ///
    /// # Errors
    ///
    /// When it was left in the ledger's file and that file, or the
    /// file it names its journey to stand in, is gone or can't be
    /// read as a ledger's.
    pub fn read(&self) -> io::Result<Option<&str>> {
        match self {
            Self::None => Ok(None),
            Self::Held(text) => Ok(Some(text.as_str())),
            Self::Left(left) => left.read(),
        }
    }

    /// The journey's text, for a case that reads what a ledger
    /// says.
    #[cfg(test)]
    pub(crate) fn as_deref(&self) -> Option<&str> {
        self.read().expect("its journey is read")
    }

    /// Whether the ledger has a journey, held or left in its file.
    #[cfg(test)]
    pub(crate) const fn is_some(&self) -> bool {
        !self.is_none()
    }

    /// Whether this is a journey left in the file at `path`.
    fn left_at(&self, path: &Path) -> bool {
        matches!(self, Self::Left(left) if left.path == path)
    }

    /// Leaves the journey in the file at `path`, which the ledger
    /// that holds it was just read from: its text is held no
    /// longer.
    pub(super) fn leave_in(&mut self, path: &Path) {
        if !self.is_none() && !self.left_at(path) {
            *self = Self::Left(Arc::new(Left {
                path: path.to_owned(),
                read: OnceLock::new(),
            }));
        }
    }
}

impl From<Option<String>> for Journey {
    fn from(text: Option<String>) -> Self {
        text.map_or(Self::None, Self::Held)
    }
}

/// Two journeys are one where they hold the same text, or are left
/// in the same file: a journey changes only by a whole write, which
/// nothing takes two reads of one file's ledger across. One held
/// and one left are told apart without reading the file, so a keep
/// that set a journey writes the whole, whatever it set.
impl PartialEq for Journey {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, Self::None) => true,
            (Self::Held(ours), Self::Held(theirs)) => ours == theirs,
            (Self::Left(ours), Self::Left(theirs)) => ours.path == theirs.path,
            _ => false,
        }
    }
}

impl Eq for Journey {}

/// A journey is written as its text. One left in a file is read
/// from it to be written, and the text is held no longer than the
/// write: where it can't be read the write fails, so nothing is
/// written without it.
impl Serialize for Journey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let left = match self {
            Self::None => return serializer.serialize_none(),
            Self::Held(text) => return serializer.serialize_str(text),
            Self::Left(left) => left,
        };
        if let Some(read) = left.read.get() {
            return read.serialize(serializer);
        }
        let text = in_file(&left.path).map_err(serde::ser::Error::custom)?;
        text.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Journey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<String>::deserialize(deserializer).map(Self::from)
    }
}

/// `ledger`, just written whole to the file at `path`, as it is
/// kept as read from then: the one given where it holds no text of
/// a journey, and else a copy of it whose journey is left in that
/// file.
pub(super) fn kept_at(path: &Path, ledger: &Arc<Ledger>) -> Arc<Ledger> {
    if ledger.journey.is_none() || ledger.journey.left_at(path) {
        return Arc::clone(ledger);
    }
    let mut kept = Ledger::clone(ledger);
    kept.journey.leave_in(path);
    Arc::new(kept)
}

/// What a ledger's file says of its journey: the text, or the file
/// beside it that the text stands in ([`apart`]).
#[derive(Deserialize)]
struct Said {
    #[serde(default)]
    journey: Option<String>,
    #[serde(default, deserialize_with = "apart::named")]
    apart: Option<u64>,
}

/// The journey the ledger's file at `path` holds, read again while
/// the ledger is written under the read of it and of the file it
/// names ([`apart::read_standing`]).
fn in_file(path: &Path) -> io::Result<Option<String>> {
    #[cfg(test)]
    READ.with(|read| read.set(read.get() + 1));
    apart::read_standing(path, || once(path)).map_err(|error| {
        let said = format!(
            "the journey of {}, left in its file, can't be read: {error}",
            path.display()
        );
        io::Error::new(error.kind(), said)
    })
}

/// The journey the ledger's file at `path` holds as it stands, the
/// rest of the ledger passed over; from the file the ledger names
/// where its journey stands in one, and then nothing where the
/// ledger was written under the read of the two.
fn once(path: &Path) -> io::Result<ControlFlow<Option<String>>> {
    let mut file = fs::File::open(path)?;
    let stamp = Stamp::of(&file.metadata()?);
    let mut text = Vec::new();
    file.read_to_end(&mut text)?;
    let said: Said = serde_json::from_slice(&text)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    match said.apart {
        Some(named) => apart::journey_in(path, &file, &stamp, named),
        None => Ok(ControlFlow::Break(said.journey)),
    }
}
