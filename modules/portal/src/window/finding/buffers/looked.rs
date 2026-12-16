//! The ended buffers he has not looked at, as the line counts them
//! after a mark of their own. The row under the line says an end
//! once and is gone at his next key, or unseen while he types to a
//! cell; the count stays until he asks for the buffer, which tells
//! him what it was, or takes it off the list. A session that begins
//! again is counted no more, and one he was on as it ended never:
//! the window said so as it turned from it.
//!
//! A look is a key of his answered with what the buffer was,
//! whatever the node says became of it: one it let go as much as
//! one that ended by itself. A key answered that the buffer is
//! waited for told him nothing of it, and what the window says
//! once that wait is given up comes at no key of his, who may not
//! be looking: neither is a look.
//!
//! Which he has looked at is kept for the realm beside its buffers,
//! since he starts the portal again at each update and the ends he
//! had read would else all be counted anew. Two windows of a realm
//! each keep what they saw, the last to write winning.

use std::io::{Read, Write};
use std::path::PathBuf;

use crate::window::Window;
use crate::{last, wrote};

/// The most of the file that is read, in bytes: far past what the
/// addresses of the buffers he keeps could fill.
const LONGEST: u64 = 16 * 1024;

/// The ended buffers he has looked at since they ended, by their
/// cells' addresses, and the realm's file that keeps them.
#[derive(Debug, Default)]
pub(in crate::window::finding) struct Looked {
    at: Vec<String>,
    kept: Option<PathBuf>,
}

impl Looked {
    /// What the realm's last window kept in `file`, an address a
    /// line, and kept there from now on; nothing where none was.
    pub(super) fn kept(file: Option<PathBuf>) -> Self {
        let mut lines = String::new();
        if let Some(file) = &file {
            // A file that can't be read whole holds nothing he is
            // owed: every end is counted again, none lost.
            let _ =
                wrote::opened(file).and_then(|file| file.take(LONGEST).read_to_string(&mut lines));
        }
        let at = lines.lines().map(str::to_owned).collect();
        Self { at, kept: file }
    }

    /// Notes that he looked at the ended buffer at `address`.
    pub(super) fn looks(&mut self, address: &str) {
        if !self.has(address) {
            self.at.push(address.to_owned());
            self.keep();
        }
    }

    /// Forgets every look but those at the buffers `ended`: one
    /// that began again or left the list is news at its next end.
    pub(super) fn keeps(&mut self, ended: &[String]) {
        let before = self.at.len();
        self.at.retain(|address| ended.contains(address));
        if self.at.len() != before {
            self.keep();
        }
    }

    pub(super) fn has(&self, address: &str) -> bool {
        self.at.iter().any(|looked| looked == address)
    }

    fn keep(&self) {
        if let Some(file) = &self.kept {
            last::write_whole(file, &self.at.join("\n"));
        }
    }
}

impl<Out: Write> Window<Out> {
    /// What the line says of a buffer the node holds no cell for
    /// (`no_cell`), at a key of his that asks for it: his look at
    /// it, where that says what the buffer was and not that it is
    /// waited for. A look at one that hasn't ended is forgotten as
    /// the node next answers.
    pub(in crate::window) fn asked_for(&mut self, address: &str) -> Option<Vec<String>> {
        let waits = match self.brings_back(address) {
            Some(returns) => returns.coming(),
            None => self.coming_up() && self.buffers.number(address).is_some(),
        };
        let said = self.no_cell(address)?;
        if !waits {
            self.rejoins.looked.looks(address);
        }
        Some(said)
    }

    /// How many listed buffers' sessions ended that he hasn't looked
    /// at since, for the line to count.
    pub(in crate::window) fn unlooked(&self) -> usize {
        let unlooked = |address: &String| !self.rejoins.looked.has(address);
        self.ended().into_iter().filter(unlooked).count()
    }
}
