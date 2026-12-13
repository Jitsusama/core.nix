//! The crossings a package made: each move of `current` to a commit of
//! a branch that didn't hold the one it left (follows.rs), kept as a
//! line each in a file beside its versions.
//!
//! The update that crosses says so once, to a stream the journal keeps
//! on Linux and nothing keeps under a Mac's agent, and not at all when
//! what follows the swap fails. A crossing is how an older tree can be
//! put on a machine by whoever may make a branch again, so it is kept
//! where the next `status` says the last of them, whenever it is asked.
//!
//! The line is written once the link has moved, so a crossing is noted
//! first, in a file of its own, and owed its line until the line is
//! kept: an update stopped between the two, or one whose line couldn't
//! be written, leaves the note, and the next run keeps the line by it.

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
        let cut = |commit: &str| commit.chars().take(marks).collect::<String>();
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
    let line = line(crossing);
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

/// The last crossing a package made, which status says.
///
/// # Errors
///
/// Says why a file that is there couldn't be read.
pub fn last(place: &Place) -> Result<Option<Crossing>, String> {
    kept(place).map(|mut kept| kept.pop())
}

/// Where a crossing about to be made is noted until its line is kept.
fn note(place: &Place) -> PathBuf {
    place.dir.join("crossing-owed")
}

/// Note `crossing` before the link moves, so its line is owed whatever
/// stops the update after.
///
/// # Errors
///
/// Says why it couldn't be noted, which is before anything moved.
pub fn owe(place: &Place, crossing: &Crossing) -> Result<(), String> {
    let note = note(place);
    fs::write(&note, format!("{}\n", line(crossing)))
        .map_err(|error| format!("{}: {error}", note.display()))
}

/// Keep the line of a crossing noted and landed, and note it no more:
/// one whose commit `current` doesn't read never landed, and keeps no
/// line. A line kept already, as where a run was stopped between the
/// line and the note's end, isn't kept twice.
///
/// # Errors
///
/// Says why the line couldn't be kept, or the note ended; the crossing
/// stays owed, for the next run.
pub fn settle(place: &Place) -> Result<(), String> {
    let note = note(place);
    let owed = match fs::read_to_string(&note) {
        Ok(noted) => read(noted.trim_end()),
        // Nothing is owed where nothing was noted.
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{}: {error}", note.display())),
    };
    let landed = owed.filter(|owed| place.current_commit().as_deref() == Some(&owed.to));
    if let Some(landed) = landed
        && last(place)?.as_ref() != Some(&landed)
    {
        keep(place, &landed)?;
    }
    fs::remove_file(&note).map_err(|error| format!("{}: {error}", note.display()))
}

fn line(crossing: &Crossing) -> Value {
    json!({
        "at": crossing.at,
        "from": crossing.from,
        "to": crossing.to,
        "branch": crossing.branch,
    })
}

/// A line as a crossing. Git lets no control character into a branch's
/// name and a commit holds none, so a line with one is a hand's, and
/// is left out as one that doesn't read: status writes what it reads
/// to a terminal.
fn read(line: &str) -> Option<Crossing> {
    let fields: Value = serde_json::from_str(line).ok()?;
    let text = |key: &str| -> Option<String> {
        let text = fields.get(key)?.as_str()?;
        (!text.chars().any(char::is_control)).then(|| text.to_owned())
    };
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
