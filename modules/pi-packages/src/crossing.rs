//! The crossings a package made: each move of `current` to a commit of
//! a branch that didn't hold the one it left (follows.rs), kept as a
//! line each in a file beside its versions.
//!
//! The update that crosses says so once, to a stream the journal keeps
//! on Linux and nothing keeps under a Mac's agent, and not at all when
//! what follows the swap fails. A crossing is how an older tree can be
//! put on a machine by whoever may make a branch again, so it is kept
//! where the next `status` says the last of them, whenever it is asked.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::version::Place;

/// One move of `current` across a branch that didn't hold what it left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crossing {
    /// When `current` moved, in seconds since 1970.
    pub at: u64,
    /// The commit it left.
    pub from: String,
    /// The commit it took.
    pub to: String,
    /// The branch that held the commit taken and not the one left.
    pub branch: String,
}

impl Crossing {
    /// The crossing made at `now` from `from` to `to` of `branch`.
    #[must_use]
    pub fn of(now: SystemTime, from: &str, to: &str, branch: &str) -> Self {
        Self {
            at: now
                .duration_since(UNIX_EPOCH)
                .unwrap_or(Duration::ZERO)
                .as_secs(),
            from: from.to_owned(),
            to: to.to_owned(),
            branch: branch.to_owned(),
        }
    }

    /// The same, each commit cut to its first `marks` characters, as a
    /// line shows one.
    #[must_use]
    pub fn cut(&self, marks: usize) -> Self {
        let cut = |commit: &str| commit.get(..marks).unwrap_or(commit).to_owned();
        Self {
            from: cut(&self.from),
            to: cut(&self.to),
            ..self.clone()
        }
    }
}

/// Where a package's crossings are kept.
#[must_use]
pub fn file(place: &Place) -> PathBuf {
    place.dir.join("crossings")
}

/// Keep `crossing` after those the package made before, on a line of
/// its own: a line before it that a write cut short is ended first, so
/// it doesn't take this one with it.
///
/// # Errors
///
/// Says why the line couldn't be written.
pub fn keep(place: &Place, crossing: &Crossing) -> Result<(), String> {
    let file = file(place);
    let line = json!({
        "at": crossing.at,
        "from": crossing.from,
        "to": crossing.to,
        "branch": crossing.branch,
    });
    // A file that isn't there, or can't be read, holds no torn line to
    // end; one that can't be written is said below.
    let torn = fs::read(&file).is_ok_and(|kept| kept.last().is_some_and(|last| *last != b'\n'));
    let ends = if torn { "\n" } else { "" };
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut kept| writeln!(kept, "{ends}{line}"))
        .map_err(|error| format!("{}: {error}", file.display()))
}

/// The crossings a package made, oldest first: none where no file is
/// kept, and a line that doesn't read as one is left out.
///
/// # Errors
///
/// Says why a file that is there couldn't be read.
pub fn kept(place: &Place) -> Result<Vec<Crossing>, String> {
    let file = file(place);
    match fs::read_to_string(&file) {
        Ok(lines) => Ok(lines.lines().filter_map(read).collect()),
        // A package that never crossed keeps no file.
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("{}: {error}", file.display())),
    }
}

fn read(line: &str) -> Option<Crossing> {
    let fields: Value = serde_json::from_str(line).ok()?;
    let text = |key: &str| -> Option<String> { fields.get(key)?.as_str().map(str::to_owned) };
    Some(Crossing {
        at: fields.get("at")?.as_u64()?,
        from: text("from")?,
        to: text("to")?,
        branch: text("branch")?,
    })
}

/// What status says of the last crossing the package `name` made, at
/// the time `at` as a line shows one.
#[must_use]
pub fn told(name: &str, crossing: &Crossing, at: &str) -> String {
    format!(
        "{name}: last crossed at {at}, from {} to {} of {}, which didn't hold {}",
        crossing.from, crossing.to, crossing.branch, crossing.from
    )
}
