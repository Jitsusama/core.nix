//! Which of his chord's openings was the slowest to be on screen, and
//! what its frame's line says of it, so an hour past its bar names the
//! opening and its owner need not look for it. Most hours hold a
//! handful of openings, so the hour's p99 is its slowest: on
//! 15 December 2026 an hour of one opening read 59 ms against 50, and
//! it took three reads of the shell's journal to say that the one was a
//! shell's first, 35 ms to its frame and the rest from frame to screen.

use super::{LONGEST, Read, TOOK, ms_then};

/// What the frame's line says, past the rows it made, of the first
/// opening since the shell started (Launcher.qml).
const FIRST: &str = ", the first since the shell started";

/// The same of one drawn from what the shell kept of its place.
const KEPT: &str = ", drawn from what was kept";

/// What opens the place a chord opened into, in the same part.
const INTO: &str = ", into ";

/// The longest a place's name is said.
const NAMED: usize = 40;

/// What an opening's frame's line says of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// The ms to its frame, as the line says them.
    pub took: f64,
    /// Whether it was the first since the shell started.
    pub first: bool,
    /// Whether it was drawn from what the shell kept.
    pub kept: bool,
    /// The place it opened into, where the line names one.
    pub into: Option<String>,
}

impl Frame {
    /// What the frame's line `text` says: its time, and what follows
    /// the rows it made, up to the first `;`. Looked for only there, as
    /// a viewer's word is, so no source's name among the rows stands
    /// for any of it; a line that names no rows made says its time and
    /// nothing more. None where the line gives no time.
    fn of(text: &str) -> Option<Self> {
        let (_, past) = text.split_once(TOOK)?;
        let (took, past) = ms_then(past)?;
        let said = past
            .split_once(" rows made (")
            .and_then(|(_, made)| made.split_once(')'))
            .map_or("", |(_, said)| said.split(';').next().unwrap_or(""));
        let into = said.split_once(INTO).map(|(_, place)| {
            let name = place.split(',').next().unwrap_or("");
            let plain = |c: &char| c.is_alphanumeric() || *c == ' ' || *c == '-';
            name.chars().filter(plain).take(NAMED).collect::<String>()
        });
        Some(Self {
            took,
            first: said.contains(FIRST),
            kept: said.contains(KEPT),
            into: into.filter(|name| !name.is_empty()),
        })
    }
}

/// The slowest of his chord's openings to be on screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Slowest {
    /// When its line on screen was written, in s since the epoch.
    pub at: f64,
    /// The ms until it was on screen.
    pub shown: f64,
    /// What its frame's line said, where one was read just before.
    pub frame: Option<Frame>,
}

impl Slowest {
    /// The opening in one line: how long, when by the clock in UTC, and
    /// what its frame's line says, or that none was read. The time to
    /// its frame beside the time on screen shows how much of the wait
    /// lay between the shell's frame and the screen, which is niri's
    /// and the screen's and not the shell's.
    #[must_use]
    pub fn said(&self) -> String {
        let day = self.at.rem_euclid(86_400.0);
        let hours = (day / 3600.0).floor();
        let minutes = ((day - hours * 3600.0) / 60.0).floor();
        let seconds = (day - hours * 3600.0 - minutes * 60.0).floor();
        let opening = format!(
            "the slowest, {} ms, was on screen at {hours:02.0}:{minutes:02.0}:{seconds:02.0} UTC",
            self.shown
        );
        let Some(frame) = &self.frame else {
            return format!("{opening}: no frame's line of its own was read before it");
        };
        let first = if frame.first { FIRST } else { "" };
        let into = frame
            .into
            .as_ref()
            .map_or_else(String::new, |place| format!("{INTO}{place}"));
        let kept = if frame.kept {
            KEPT
        } else {
            ", not drawn from what was kept"
        };
        format!(
            "{opening}: its frame's line says {} ms to its frame{first}{into}{kept}",
            frame.took
        )
    }
}

impl Read {
    /// Keeps what the frame's line `text`, written at `at` s, says of
    /// one of his `chords` openings until its line on screen is read.
    /// A viewer's frame's line keeps nothing and ends the word of a
    /// chord's before it, whose line on screen never came.
    pub(super) fn framed(&mut self, at: f64, text: &str, chords: bool) {
        self.frame = Frame::of(text).filter(|_| chords).map(|frame| (at, frame));
    }

    /// Counts an opening of his chord's on screen in `ms`, its line
    /// written at `at` s, as the slowest where it is slower than each
    /// before it, with what its frame's line said. The frame's word is
    /// spent by the first line on screen after it, and is no word of
    /// one written past the longest an opening is watched, as where the
    /// shell started again between the two.
    pub(super) fn slower(&mut self, at: f64, ms: f64) {
        let frame = self
            .frame
            .take()
            .filter(|(took, _)| at - took <= LONGEST / 1000.0)
            .map(|(_, frame)| frame);
        if self.slowest.as_ref().is_none_or(|one| ms > one.shown) {
            self.slowest = Some(Slowest {
                at,
                shown: ms,
                frame,
            });
        }
    }
}

#[cfg(test)]
#[path = "launcher_slowest_tests.rs"]
mod tests;
