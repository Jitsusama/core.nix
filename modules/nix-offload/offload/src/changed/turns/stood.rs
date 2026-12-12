//! A line for each run that stood at the turns: one that waited for a
//! turn, and one turned away for want of one. Until 12 December a run
//! said that it waited only into its own log, so nothing told how many
//! runs stood in an hour or for how long: asked that day, the keeper of
//! a room's gates had no count to give.
//!
//! The lines are the file `stood` in the turns' folder, five words
//! each: the second the run came, the seconds it had stood by then, how
//! it stands ([`Stand`]), the turns it stood at, and the run's pid. The
//! turns are [`HERE`] for this machine's own four, `changed` for the
//! eight runs it sends to builders at once, and `changed-HOST` for the
//! builder HOST's four. A run turned away at once writes one line,
//! `away`. A run that waits writes `waits` as its wait begins and `ran`
//! or `left` as it ends, the two alike in their first, fourth and fifth
//! words, so a `waits` with no line after it is a run that still stands
//! or was ended as it stood, which a deadline's signal does to the
//! longest waits. So the runs that stood are the `waits` and the `away`
//! lines, and how long each waited is on its `ran` or `left`.
//!
//! A run that takes a free turn at its first look stood for nothing and
//! writes none, nor does one whose turn couldn't be had at all, nor one
//! that moves on from a full builder to ask the next, which stands
//! nowhere until it comes back to wait. A run that waits for the
//! machine's eight and then for a builder's four stood twice and says
//! each. The pid is the run's as it sees itself, so inside a fence it
//! names nothing outside: it tells one machine's lines apart and is no
//! key to a run. Any program of the account can write the file, so it
//! is a measure for a reader and nothing a tool may decide by.
//!
//! Past [`FULL`] bytes the file becomes `stood.1` in place of the last
//! one, so the two never hold more than twice that.

use std::fs;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The file's name in the turns' folder.
const NAME: &str = "stood";

/// What the file is named once it is full.
const OLDER: &str = "stood.1";

/// The turns of a machine that builds for itself, as a line names them.
pub(super) const HERE: &str = "here";

/// How large the file grows before it is put aside: a line is some 40
/// bytes, so about 6,000 of them, two for a run that waited, which at
/// the 24 runs an hour of the busiest hour measured (14 November) is
/// five days of them.
const FULL: u64 = 256 * 1024;

/// How often a run asks again for a file of lines another holds, and
/// how many times before it gives its line up: half a second in all,
/// where a holder keeps it for one short write. A holder stopped while
/// it wrote would otherwise hold every run behind it for good, each
/// with a turn in hand.
const AGAIN: Duration = Duration::from_millis(10);
const LOOKS: u32 = 50;

/// How a run stands at its turns, as its line's third word says.
#[derive(Clone, Copy, Debug)]
pub(super) enum Stand {
    /// It begins to wait.
    Waits,
    /// Its wait ended with a turn.
    Ran,
    /// Its wait ended with none.
    Left,
    /// It was turned away at once and never waited.
    Away,
}

impl Stand {
    /// The word a line says it by.
    const fn word(self) -> &'static str {
        match self {
            Self::Waits => "waits",
            Self::Ran => "ran",
            Self::Left => "left",
            Self::Away => "away",
        }
    }
}

/// When a run came to turns it found held.
pub(super) struct Came {
    at: SystemTime,
    clock: Instant,
}

impl Came {
    /// A run that came now.
    pub(super) fn now() -> Self {
        Self {
            at: SystemTime::now(),
            clock: Instant::now(),
        }
    }

    /// Writes a line of the run under `turns`: it has stood from when
    /// it came until now at the turns named `of`, and stands as `stand`
    /// says. A line that can't be written is said and costs the run
    /// nothing else, since the count is nobody's turn.
    pub(super) fn wrote(&self, turns: &Path, of: &str, stand: Stand) {
        if let Err(why) = self.written(&turns.join(NAME), &turns.join(OLDER), of, stand) {
            eprintln!("nix-offload: couldn't write that this run stood at its turn: {why}");
        }
    }

    /// [`Came::wrote`], or why the line wasn't written. The file is
    /// opened as a turn's is (`there::open_turn`), so no line goes to a
    /// link's file.
    fn written(&self, at: &Path, older: &Path, of: &str, stand: Stand) -> Result<(), String> {
        let file = crate::there::open_turn(at, true)?;
        self.laid(file, at, older, of, stand)
    }

    /// Lays the line at the end of `file`, opened from `at`, which is
    /// held while it is written so two runs' lines never share one. A
    /// full file is put aside by the run that holds it, and only while
    /// it still lies at `at`, which then writes into a new one: a run
    /// that opened the full one before another put it aside writes its
    /// line into the older file and moves nothing.
    fn laid(
        &self,
        mut file: fs::File,
        at: &Path,
        older: &Path,
        of: &str,
        stand: Stand,
    ) -> Result<(), String> {
        use std::os::unix::fs::MetadataExt;
        let said = |why: &dyn std::fmt::Display| format!("{}: {why}", at.display());
        held(&file).map_err(|why| said(&why))?;
        let found = file.metadata().map_err(|error| said(&error))?;
        let lies_there = fs::symlink_metadata(at)
            .is_ok_and(|named| named.ino() == found.ino() && named.dev() == found.dev());
        if found.len() >= FULL && lies_there {
            fs::rename(at, older).map_err(|error| said(&error))?;
            file = crate::there::open_turn(at, true)?;
            held(&file).map_err(|why| said(&why))?;
        }
        let came = self
            .at
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let line = format!(
            "{came} {} {} {} {}\n",
            self.clock.elapsed().as_secs(),
            stand.word(),
            of.split_whitespace().collect::<Vec<_>>().join("_"),
            std::process::id()
        );
        file.seek(SeekFrom::End(0))
            .and_then(|_| file.write_all(line.as_bytes()))
            .map_err(|error| said(&error))
    }
}

/// Holds `file` for this run's line, or says why it isn't held: asked
/// for [`LOOKS`] times, [`AGAIN`] apart, and then given up, as no turn
/// here is ever waited for without an end.
fn held(file: &fs::File) -> Result<(), String> {
    for _ in 0..LOOKS {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(fs::TryLockError::WouldBlock) => thread::sleep(AGAIN),
            Err(fs::TryLockError::Error(error)) => return Err(error.to_string()),
        }
    }
    Err(format!(
        "another run held it for the {} ms this one asked",
        AGAIN.as_millis() * u128::from(LOOKS)
    ))
}

#[cfg(test)]
mod tests;
