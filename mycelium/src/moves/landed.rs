//! How a move landed, as the machine it landed on says it of a carry
//! whose arrival's file comes to the reading machine by no road.
//!
//! Nothing is said, kept or read here: the names stand for the
//! cases that ask for them.

use std::io;
use std::path::Path;

use serde_json::Value;

use crate::carry::kept::MOST_TOLD;

/// The folder of a node's state that holds how the carries each
/// machine it made told it of landed, a file a machine.
pub const TOLD: &str = "landed-told";

/// The most carries a machine keeps the landing of from one machine
/// it made.
pub const KEPT_OF_ONE: usize = MOST_TOLD;

/// What a link remembers of the lines it told the machine that made
/// its own.
#[derive(Debug, Default)]
pub struct Said;

impl Said {
    /// `lines`, the sworn lines this machine keeps, as they are
    /// kept: `scratch`, the quests' scratch folders, is read of
    /// nothing.
    #[must_use]
    pub fn with_words(&mut self, scratch: &Path, lines: Vec<Value>) -> Vec<Value> {
        let _ = (self, scratch);
        lines
    }
}

/// Keeps nothing in `state` of what `teller` said beside `lines` at
/// `now`, and answers that no word was written.
///
/// # Errors
///
/// Never.
pub fn keep(
    state: &Path,
    teller: &str,
    lines: &[Value],
    now: jiff::Timestamp,
) -> io::Result<usize> {
    let _ = (state, teller, lines, now);
    Ok(0)
}
