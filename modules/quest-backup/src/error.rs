//! What can stop a run, and how each says what went wrong.

use std::fmt;
use std::io;

use crate::run::Failure;

/// Something that stops a run, or the part of one that can't go ahead.
#[derive(Debug)]
pub enum Error {
    /// A tool ran and failed.
    Failed(Failure),
    /// A tool couldn't be started at all.
    Unstartable { program: String, source: io::Error },
    /// Why a restore, or carrying a chain on, can't go ahead.
    Refused(String),
    /// A bundle needing more pieces than a bundle may have.
    TooManyPieces(usize),
    /// A file or folder that couldn't be read or written.
    Io { doing: String, source: io::Error },
    /// The memory store, or a dump of it, that SQLite couldn't work with.
    Sqlite(rusqlite::Error),
    /// Rules, or a scan's report, that aren't the JSON they should be.
    Json {
        reading: String,
        source: serde_json::Error,
    },
    /// Something read that isn't what it should be, saying what.
    Unexpected(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Failed(failure) => write!(
                formatter,
                "{} failed: {}",
                failure.step(),
                failure.last_line()
            ),
            Error::Unstartable { program, source } => {
                write!(formatter, "can't run {program}: {source}")
            }
            Error::Refused(reason) | Error::Unexpected(reason) => formatter.write_str(reason),
            Error::TooManyPieces(most) => {
                write!(formatter, "a bundle needs more than {most} pieces")
            }
            Error::Io { doing, source } => write!(formatter, "{doing}: {source}"),
            Error::Sqlite(source) => write!(formatter, "memory: {source}"),
            Error::Json { reading, source } => write!(formatter, "reading {reading}: {source}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Unstartable { source, .. } | Error::Io { source, .. } => Some(source),
            Error::Sqlite(source) => Some(source),
            Error::Json { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(source: rusqlite::Error) -> Self {
        Error::Sqlite(source)
    }
}

/// Says what was being done when an I/O error came.
pub trait Doing<T> {
    fn doing(self, what: impl FnOnce() -> String) -> Result<T>;
}

impl<T> Doing<T> for io::Result<T> {
    fn doing(self, what: impl FnOnce() -> String) -> Result<T> {
        self.map_err(|source| Error::Io {
            doing: what(),
            source,
        })
    }
}
