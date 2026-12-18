//! What became of a package's swaps, kept beside its versions: each move
//! of `current`, each wait a guard put on one and each swap turned back,
//! a line each, and the commits turned back, a file each.
//!
//! A guarded swap is kept twice: that it goes, as the last thing before
//! `current` moves, with how it comes back, and then what became of it.
//! A swap that restarts what runs the package ends sessions, and until
//! 18 December 2026 nothing said, before one, whether anything would
//! turn it back: the first line of it was written once its reading
//! after had ended, minutes on, and never where the run died between.
//! So whoever reads the lines while a swap is being read, or after one
//! that never came to an end, finds that it went, when, and whether a
//! turn back stood behind it. A swap whose line can't be kept isn't
//! made, and one said to go whose link then didn't move is kept as
//! waiting, at once where the move failed and by the next run where the
//! run was stopped (swap.rs, owed.rs). A guarded swap's lines are timed
//! as each is written, not by when its update began.
//!
//! A session that waited for a version to reach a machine was told by a
//! message from whoever swapped it in, eight of them at one swap on 17
//! December 2026. The lines are that telling, for whoever reads them:
//! `pi-packages status` says the last. A wait is kept when it begins and
//! when its reason changes, not at each run that finds it standing.
//!
//! A commit turned back is kept apart, a file named for it holding why,
//! since it must outlast the lines: no update that follows a ref or a
//! branch takes it again, nor a commit that holds it, and one that
//! names it by hand does, which takes the file away (turned.rs).

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::version::Place;

/// The lines kept: past twice this, the oldest go.
pub const KEPT: usize = 200;

/// What a line says happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    /// `current` is about to move for a guarded swap: kept first, with
    /// how the swap comes back, and followed by what became of it.
    Goes,
    /// `current` moved, and nothing read after it said otherwise.
    Moved,
    /// A version was built and didn't go: its guard said it waits, or
    /// it was said to go and `current` couldn't be moved.
    Waits,
    /// `current` moved and was turned back.
    TurnedBack,
    /// `current` moved, and what read how it went couldn't tell.
    Unread,
}

impl What {
    /// The word a line says it by.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Goes => "goes",
            Self::Moved => "moved",
            Self::Waits => "waits",
            Self::TurnedBack => "turned_back",
            Self::Unread => "unread",
        }
    }

    fn of(word: &str) -> Option<Self> {
        [
            Self::Goes,
            Self::Moved,
            Self::Waits,
            Self::TurnedBack,
            Self::Unread,
        ]
        .into_iter()
        .find(|what| what.word() == word)
    }
}

/// One line: what became of a swap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    /// When, in seconds since 1970.
    pub at: u64,
    pub what: What,
    /// The commit `current` named before, where it named one.
    pub from: Option<String>,
    /// The commit built, which `current` moved to or didn't.
    pub to: String,
    /// Whether its guard said it restarts something its person meets,
    /// where a guard was asked.
    pub restarts: Option<bool>,
    /// Why it waits, was turned back or went unread, what its reading
    /// said as it kept a move, or how a swap that goes comes back.
    pub why: Option<String>,
}

impl Move {
    /// What became at `now` of a swap from `from` to `to`.
    #[must_use]
    pub fn of(now: SystemTime, what: What, from: Option<&str>, to: &str) -> Self {
        Self {
            at: now
                .duration_since(UNIX_EPOCH)
                .unwrap_or(Duration::ZERO)
                .as_secs(),
            what,
            from: from.map(str::to_owned),
            to: to.to_owned(),
            restarts: None,
            why: None,
        }
    }

    /// The same, with whether it restarts.
    #[must_use]
    pub fn restarting(mut self, restarts: Option<bool>) -> Self {
        self.restarts = restarts;
        self
    }

    /// The same, with why.
    #[must_use]
    pub fn because(mut self, why: &str) -> Self {
        self.why = Some(why.to_owned());
        self
    }

    /// The line as facts, its time as `at` says it.
    #[must_use]
    pub fn fact(&self, at: &str) -> Value {
        json!({
            "at": at,
            "what": self.what.word(),
            "from": self.from,
            "to": self.to,
            "restarts": self.restarts,
            "why": self.why,
        })
    }

    /// The line as a person reads it, each commit cut by `short`.
    #[must_use]
    pub fn told(&self, name: &str, at: &str, short: impl Fn(&str) -> &str) -> String {
        let to = short(&self.to);
        let from = self.from.as_deref().map_or("nothing", &short);
        let why = self.why.as_deref().unwrap_or("why wasn't said");
        match self.what {
            // The newest line only while the swap is being read, or
            // once a run was stopped there, until the next run.
            What::Goes => {
                format!("{name}: going since {at}, from {from} to {to}, and not read yet: {why}")
            }
            What::Moved => match &self.why {
                Some(said) => format!(
                    "{name}: last moved at {at}, from {from} to {to}, its reading saying: {said}"
                ),
                None => format!("{name}: last moved at {at}, from {from} to {to}"),
            },
            What::Waits => format!("{name}: {to} waits since {at}: {why}"),
            What::TurnedBack => {
                format!("{name}: turned back at {at}, from {to} to {from}: {why}")
            }
            What::Unread => format!(
                "{name}: moved at {at}, from {from} to {to}, and how it went wasn't read: {why}"
            ),
        }
    }
}

/// Where a package's lines are kept.
#[must_use]
pub fn file(place: &Place) -> PathBuf {
    place.dir.join("moves.jsonl")
}

pub(crate) fn line(moved: &Move) -> Value {
    json!({
        "at": moved.at,
        "what": moved.what.word(),
        "from": moved.from,
        "to": moved.to,
        "restarts": moved.restarts,
        "why": moved.why,
    })
}

/// The line of the file `line` is, where it reads as one.
#[must_use]
pub fn read(line: &str) -> Option<Move> {
    let value: Value = serde_json::from_str(line).ok()?;
    Some(Move {
        at: value["at"].as_u64()?,
        what: What::of(value["what"].as_str()?)?,
        from: value["from"].as_str().map(str::to_owned),
        to: value["to"].as_str()?.to_owned(),
        restarts: value["restarts"].as_bool(),
        why: value["why"].as_str().map(str::to_owned),
    })
}

/// Every line kept that reads as one, oldest first.
///
/// # Errors
///
/// Says why the file couldn't be read; one not there holds none.
pub fn kept(place: &Place) -> Result<Vec<Move>, String> {
    let path = file(place);
    // Read as bytes: one that is no text spoils its own line and no
    // other, where reading the file as text would lose them all.
    match fs::read(&path) {
        Ok(text) => Ok(String::from_utf8_lossy(&text)
            .lines()
            .filter_map(read)
            .collect()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

/// The newest line kept.
///
/// # Errors
///
/// Says why the file couldn't be read.
pub fn last(place: &Place) -> Result<Option<Move>, String> {
    kept(place).map(|mut kept| kept.pop())
}

/// Keep `moved` as the newest line, unless it is a wait the newest line
/// already says, for the same commit and the same reason.
///
/// # Errors
///
/// Says why the line couldn't be written.
pub fn keep(place: &Place, moved: &Move) -> Result<(), String> {
    let path = file(place);
    let shown = |error: std::io::Error| format!("{}: {error}", path.display());
    let before = kept(place)?;
    let standing = before.last().is_some_and(|last| {
        moved.what == What::Waits
            && last.what == What::Waits
            && last.to == moved.to
            && last.why == moved.why
    });
    if standing {
        return Ok(());
    }
    if before.len() >= KEPT * 2 {
        let newest = before
            .iter()
            .skip(before.len() - KEPT)
            .fold(String::new(), |newest, each| {
                newest + &line(each).to_string() + "\n"
            });
        let written = path.with_extension("new");
        fs::write(&written, newest)
            .and_then(|()| fs::rename(&written, &path))
            .map_err(shown)?;
    }
    // A line before it that a write cut short is ended first, so it
    // doesn't take this one with it (crossing.rs does the same).
    let torn = fs::read(&path).is_ok_and(|kept| kept.last().is_some_and(|last| *last != b'\n'));
    let ends = if torn { "\n" } else { "" };
    let mut lines = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(shown)?;
    writeln!(lines, "{ends}{}", line(moved)).map_err(shown)
}

/// Where a package's turned-back commits are kept, a file each.
#[must_use]
pub fn turned_back_dir(place: &Place) -> PathBuf {
    place.dir.join("turned-back")
}

/// Keep `commit` as turned back at `now`, for `why`.
///
/// # Errors
///
/// Says why its file couldn't be written.
pub fn turn_back(place: &Place, commit: &str, why: &str, now: SystemTime) -> Result<(), String> {
    let dir = turned_back_dir(place);
    let path = dir.join(commit);
    let shown = |error: std::io::Error| format!("{}: {error}", path.display());
    fs::create_dir_all(&dir).map_err(shown)?;
    fs::write(&path, format!("{}\n", why.trim())).map_err(shown)?;
    let file = fs::File::open(&path).map_err(shown)?;
    file.set_modified(now).map_err(shown)
}

/// Why `commit` was turned back, where it was. A file that can't be
/// read says so and still holds: what was turned back is not taken on
/// an unread file's word.
#[must_use]
pub fn turned_back(place: &Place, commit: &str) -> Option<String> {
    let path = turned_back_dir(place).join(commit);
    match fs::read_to_string(&path) {
        Ok(why) => Some(why.trim().to_owned()),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => Some(format!("why can't be read: {}: {error}", path.display())),
    }
}

/// Take `commit` out of those turned back, as an update that names it
/// by hand does; whether it was among them.
///
/// # Errors
///
/// Says why its file couldn't be removed.
pub fn take_again(place: &Place, commit: &str) -> Result<bool, String> {
    let path = turned_back_dir(place).join(commit);
    match fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short(commit: &str) -> &str {
        commit.get(..8).unwrap_or(commit)
    }

    #[test]
    fn a_line_reads_back_as_it_was_kept() {
        let moved = Move {
            at: 86_400,
            what: What::TurnedBack,
            from: Some("0123456789abcdef".to_owned()),
            to: "fedcba9876543210".to_owned(),
            restarts: Some(true),
            why: Some("a host didn't come back".to_owned()),
        };
        assert_eq!(read(&line(&moved).to_string()), Some(moved));
    }

    #[test]
    fn each_kind_of_line_is_said_by_its_commits_and_its_why() {
        let base = Move {
            at: 0,
            what: What::Moved,
            from: Some("0123456789abcdef".to_owned()),
            to: "fedcba9876543210".to_owned(),
            restarts: None,
            why: Some("a host didn't come back".to_owned()),
        };
        let said = |what| {
            Move {
                what,
                ..base.clone()
            }
            .told("a/b", "T", short)
        };
        assert_eq!(
            said(What::Moved),
            "a/b: last moved at T, from 01234567 to fedcba98, its reading saying: \
             a host didn't come back"
        );
        let unsaid = Move {
            why: None,
            ..base.clone()
        };
        assert_eq!(
            unsaid.told("a/b", "T", short),
            "a/b: last moved at T, from 01234567 to fedcba98"
        );
        assert_eq!(
            said(What::Waits),
            "a/b: fedcba98 waits since T: a host didn't come back"
        );
        assert_eq!(
            said(What::TurnedBack),
            "a/b: turned back at T, from fedcba98 to 01234567: a host didn't come back"
        );
        assert_eq!(
            said(What::Unread),
            "a/b: moved at T, from 01234567 to fedcba98, and how it went wasn't read: \
             a host didn't come back"
        );
        assert_eq!(
            said(What::Goes),
            "a/b: going since T, from 01234567 to fedcba98, and not read yet: \
             a host didn't come back"
        );
    }
}
