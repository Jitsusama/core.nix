//! That this portal runs, in which terminal and on which cell, said
//! to the desktop's shell from the portal's start to its end, with
//! the focus or without it. After a boot nothing is left of the
//! windows Joel had: the shell opens them again only if it knew, as
//! each one stood, that it was a portal and where it was, and so
//! keeps what it read here (Joel, 2026-12-10: "I thought the reboot
//! was supposed to auto-restart sessions?").
//!
//! It is one line in a file under the login's runtime folder,
//! `portal/open/PID`, the name this portal's own process id: the
//! process id kitty gives every program in it as `KITTY_PID`, one
//! space, the address of the cell the window is on in capitals, and
//! a newline. A terminal that says no process is said as `-`, and
//! so is a portal on no cell yet, which is one still waiting for its
//! node or its session (`coming`). It is written whole by a move
//! over the name, so a reader never reads part of one, and written
//! again as the window comes to be on another cell. The node is
//! asked nothing and told nothing, and no other program is run.
//!
//! The file goes as the portal ends by itself. One killed outright
//! leaves its file, which names a process the shell finds gone.
//!
//! Which cell he is looking at is another thing, said beside this
//! one and only while the terminal has the focus (`shows`).

use std::fs;
use std::path::{Path, PathBuf};

use crate::last::write_whole;
use crate::node;

/// What stands in for a terminal that says no process, and for a
/// portal on no cell.
const NONE: &str = "-";

/// Where this portal says it runs, and what it last said there.
#[derive(Debug, Default)]
pub struct Stands {
    /// The file, or none where the login names no runtime folder:
    /// nothing is said then.
    file: Option<PathBuf>,
    /// The terminal's process as it says it, or `-`.
    terminal: String,
    /// The line the file holds, or none while none stands.
    said: Option<String>,
}

impl Stands {
    /// A portal that runs from now, in the login's runtime `folder`
    /// and the `terminal` of that process, each as `shows` read it
    /// from the login's own variables: on no cell yet, which is said
    /// at once.
    #[must_use]
    pub fn of(folder: Option<&Path>, terminal: Option<&str>) -> Self {
        let named = std::process::id().to_string();
        let mut stands = Self {
            file: folder.map(|folder| folder.join("portal/open").join(named)),
            terminal: terminal.unwrap_or(NONE).to_owned(),
            said: None,
        };
        stands.on(None);
        stands
    }

    /// Says the window is on the cell at `address`, or on none yet,
    /// written once as it comes to be and not again at each thing
    /// the window hears. An address that isn't a plain one is said
    /// as none, since the line is two words exactly.
    pub fn on(&mut self, address: Option<&str>) {
        let Some(file) = &self.file else {
            return;
        };
        let cell = address
            .filter(|address| node::plain(address))
            .map_or_else(|| NONE.to_owned(), str::to_ascii_uppercase);
        let line = format!("{} {cell}\n", self.terminal);
        if self.said.as_deref() == Some(line.as_str()) {
            return;
        }
        write_whole(file, &line);
        self.said = Some(line);
    }
}

impl Drop for Stands {
    fn drop(&mut self) {
        if let (Some(file), Some(_)) = (&self.file, self.said.take()) {
            // One that can't be removed names a process that the
            // shell finds gone once this portal is.
            let _ = fs::remove_file(file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::last::State;

    /// The line this portal's file holds under `state`, or none
    /// where there's no such file.
    fn held(state: &State) -> Option<String> {
        let named = std::process::id().to_string();
        fs::read_to_string(state.0.join("portal/open").join(named)).ok()
    }

    #[test]
    fn a_portal_says_it_runs_from_its_start_and_which_cell_it_is_on_as_that_changes() {
        let state = State::of("stands-said");
        let mut stands = Stands::of(Some(&state.0), Some("4242"));
        assert_eq!(held(&state).as_deref(), Some("4242 -\n"), "on no cell yet");
        stands.on(Some("gate01"));
        assert_eq!(held(&state).as_deref(), Some("4242 GATE01\n"));
        stands.on(Some("MIRROR"));
        assert_eq!(held(&state).as_deref(), Some("4242 MIRROR\n"));
        // Nothing but its own file is left in the folder.
        let left = fs::read_dir(state.0.join("portal/open")).map(Iterator::count);
        assert_eq!(left.unwrap_or(0), 1, "more than the one file is left");
        // A cell it is already on is not said again.
        let file = state
            .0
            .join("portal/open")
            .join(std::process::id().to_string());
        fs::write(&file, "another's\n").expect("the file is written over");
        stands.on(Some("MIRROR"));
        assert_eq!(held(&state).as_deref(), Some("another's\n"));
        stands.on(None);
        assert_eq!(held(&state).as_deref(), Some("4242 -\n"), "on none again");
    }

    #[test]
    fn a_portal_that_ends_takes_its_file_with_it() {
        let state = State::of("stands-ended");
        let mut stands = Stands::of(Some(&state.0), Some("4242"));
        stands.on(Some("GATE01"));
        drop(stands);
        assert_eq!(held(&state), None, "an ended portal is still said");
    }

    #[test]
    fn a_terminal_that_says_no_process_and_a_cell_no_plain_address_are_said_as_none() {
        let state = State::of("stands-none");
        let mut stands = Stands::of(Some(&state.0), None);
        stands.on(Some("GATE01"));
        assert_eq!(held(&state).as_deref(), Some("- GATE01\n"));
        stands.on(Some("GATE 01"));
        assert_eq!(
            held(&state).as_deref(),
            Some("- -\n"),
            "a line of three words"
        );
        stands.on(Some("../GATE01"));
        assert_eq!(held(&state).as_deref(), Some("- -\n"), "a path was said");
    }

    #[test]
    fn a_login_that_names_no_runtime_folder_has_nothing_said() {
        let mut stands = Stands::of(None, Some("4242"));
        stands.on(Some("GATE01"));
        assert_eq!(stands.said, None, "a line was held with no file");
        assert_eq!(
            Stands::default().file,
            None,
            "one made of nothing names a file"
        );
    }
}
