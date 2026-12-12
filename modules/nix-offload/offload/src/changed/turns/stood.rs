//! A line for each run that stood at the turns: one that waited for a
//! turn, and one turned away for want of one. Until 12 December a run
//! said that it waited only into its own log, so nothing told how many
//! runs stood in an hour or for how long: asked that day, the keeper of
//! a room's gates had no count to give.
//!
//! The lines are the file `stood` in the turns' folder, one a run, five
//! words each: the second the run came, the seconds it stood, `ran`
//! where it took a turn in the end or `away` where it was turned away,
//! the turns it stood at ([`HERE`] for this machine's own, and a
//! builder's as its turns are named), and the run's pid. A run that
//! takes a free turn at its first look stood for nothing and writes
//! none, nor does one whose turn couldn't be had at all; one that moves
//! on from a full builder to the next writes a line for each it was
//! turned away from. Past [`FULL`]
//! bytes the file becomes `stood.1` in place of the last one, so the
//! two never hold more than twice that.

use std::fs;
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// The file's name in the turns' folder.
const NAME: &str = "stood";

/// What the file is named once it is full.
const OLDER: &str = "stood.1";

/// The turns of a machine that builds for itself, as a line names them.
pub(super) const HERE: &str = "here";

/// How large the file grows before it is put aside: a line is some 40
/// bytes, so about 6,000 runs that stood, which at the 24 an hour of
/// the busiest hour measured (14 November) is ten days of them.
const FULL: u64 = 256 * 1024;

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

    /// Writes the run's line under `turns`: it stood from when it came
    /// until now at the turns named `of`, and `ran` in the end or was
    /// turned away. A line that can't be written is said and costs the
    /// run nothing else, since the count is nobody's turn.
    pub(super) fn wrote(&self, turns: &Path, of: &str, ran: bool) {
        if let Err(why) = self.written(&turns.join(NAME), &turns.join(OLDER), of, ran) {
            eprintln!("nix-offload: couldn't write that this run stood at its turn: {why}");
        }
    }

    /// [`Came::wrote`], or why the line wasn't written. The file is
    /// opened as a turn's is (`there::open_turn`), so no line goes to a
    /// link's file, and locked while the line is laid at its end, so two
    /// runs' lines never share one. A full file is put aside by the run
    /// that holds its lock, and only while it still lies at `at`, which
    /// then writes into a new one: a run that opened the full one before
    /// another put it aside writes its line into the older file and
    /// moves nothing.
    fn written(&self, at: &Path, older: &Path, of: &str, ran: bool) -> Result<(), String> {
        use std::os::unix::fs::MetadataExt;
        let said = |why: &dyn std::fmt::Display| format!("{}: {why}", at.display());
        let locked = || {
            let file = crate::there::open_turn(at, true)?;
            file.lock().map_err(|error| said(&error))?;
            let found = file.metadata().map_err(|error| said(&error))?;
            Ok::<_, String>((file, found))
        };
        let (mut file, found) = locked()?;
        let lies_there = fs::symlink_metadata(at)
            .is_ok_and(|named| named.ino() == found.ino() && named.dev() == found.dev());
        if found.len() >= FULL && lies_there {
            fs::rename(at, older).map_err(|error| said(&error))?;
            file = locked()?.0;
        }
        let came = self
            .at
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let line = format!(
            "{came} {} {} {} {}\n",
            self.clock.elapsed().as_secs(),
            if ran { "ran" } else { "away" },
            of.split_whitespace().collect::<Vec<_>>().join("_"),
            std::process::id()
        );
        file.seek(SeekFrom::End(0))
            .and_then(|_| file.write_all(line.as_bytes()))
            .map_err(|error| said(&error))
    }
}

#[cfg(test)]
mod tests;
