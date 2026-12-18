//! Which cell this window shows, said to the desktop's shell while
//! the window's terminal has the focus. The shell rings its bell for
//! a cell that wants Joel unless he is looking at it, and a cell he
//! watches through a portal was one it could not see him looking at,
//! on his own machine or a cloud one alike (Joel, 2026-12-10: "cloud
//! machines and non cloud machines need to be treated the same").
//!
//! It is one line in a file under the login's runtime folder,
//! `portal/shows/NAME`: the cell's address, one space, this portal's
//! process id and a newline, written whole by a move over the name
//! so a reader never reads part of one. The node is asked nothing
//! and told nothing, and no other program is run.
//!
//! The file has two names, each written where it holds. One is the
//! terminal's own, `kitty-` and the process id kitty gives every
//! program in it as `KITTY_PID`, for a portal typed into a terminal
//! of his: the shell knows a window by its process. The other is the
//! address of the cell he named as the portal began, in capitals,
//! which the shell reads back out of the name of a window its
//! launcher opened. A terminal that says neither has no name here,
//! and its portal says nothing.
//!
//! The file stands only while the terminal has the focus and the
//! window is open on a cell: it goes as the focus leaves, as the
//! window ends and as the join ends by itself, so a line there says
//! both that the cell is shown and that he is looking at it. It
//! stands for a cell's screen alone: none stands while he reads a
//! record, over a cell or as the cell itself, since a record's
//! page writes nothing its session asks him and a look silences a
//! bell only for what is in front of him (window/recording.rs). A
//! focus the terminal gains is that only once it has stood two
//! seconds, or at once at a key, a press or a paste of his, since
//! the focus passes over a window on its way to another
//! (window/focus.rs). A terminal says nothing of the focus as the portal begins, so one
//! begun in a terminal that never had it says so until it's focused
//! and left once; the shell asks only of the window that has the
//! focus, so that is wrong only for a tab begun behind another tab
//! of one terminal.
//!
//! That the portal runs at all, and on which cell, is said beside
//! it from the portal's start to its end, whatever has the focus
//! (`stands`).

use std::fs;
use std::path::PathBuf;

use crate::last::write_whole;
use crate::node;
use crate::served::Served;
use crate::stands::Stands;

/// Where the cell shown is said, and what was last said there.
#[derive(Debug, Default)]
pub struct Shows {
    /// The folder the files are in, or none where the login names no
    /// runtime folder: nothing is said then.
    folder: Option<PathBuf>,
    /// The names of the files: the terminal's where it says one,
    /// and the cell's he named as the portal began.
    names: Vec<String>,
    /// The line the files hold, or none while none stands.
    said: Option<String>,
    /// That the portal runs and on which cell, said with the focus
    /// or without it.
    stands: Stands,
    /// How the window stands, said to each program that asks it
    /// (`served`): nothing until the portal says where.
    served: Served,
}

impl Shows {
    /// What the login's own variables name, each read by `var`: the
    /// runtime folder as the shell reads it, which is the login's
    /// and never the agents' own, and the terminal's process. A
    /// folder that isn't a whole path, and a process that isn't
    /// figures alone, name nothing.
    pub fn of<Value: AsRef<str>>(var: impl Fn(&str) -> Option<Value>) -> Self {
        let folder = var("XDG_RUNTIME_DIR")
            .map(|folder| PathBuf::from(folder.as_ref()))
            .filter(|folder| folder.is_absolute());
        let figures = |pid: &Value| pid.as_ref().chars().all(|figure| figure.is_ascii_digit());
        let terminal = var("KITTY_PID").filter(figures);
        Self {
            stands: Stands::of(folder.as_deref(), terminal.as_ref().map(AsRef::as_ref)),
            folder: folder.map(|folder| folder.join("portal/shows")),
            names: terminal
                .map(|pid| format!("kitty-{}", pid.as_ref()))
                .into_iter()
                .collect(),
            said: None,
            served: Served::default(),
        }
    }

    /// Has how the window stands said through `served` from here to
    /// the portal's end.
    pub fn serves(&mut self, served: Served) {
        self.served = served;
    }

    /// Where the window says how it stands.
    pub fn served(&mut self) -> &mut Served {
        &mut self.served
    }

    /// Names a file by the cell he named as the portal began, in
    /// capitals, as the shell reads an address back from a window's
    /// name, which keeps no case. An address that isn't a plain one
    /// names none, since it would be read here as a path.
    pub fn begun_on(&mut self, address: &str) {
        if node::plain(address) {
            self.names.push(address.to_ascii_uppercase());
        }
    }

    /// Says the window is on the cell at `address`, looked at or
    /// not.
    pub fn runs_on(&mut self, address: &str) {
        self.stands.on(Some(address));
    }

    /// Says the window shows the cell at `address` and that he is
    /// looking at it, written once as it comes to and not again at
    /// each thing the window hears. An address that isn't a plain
    /// one is said by no line, since the line is two words exactly.
    /// Gives whether what is said changed by it.
    pub fn keep(&mut self, address: &str) -> bool {
        self.runs_on(address);
        if !node::plain(address) {
            return self.gone();
        }
        let line = format!("{address} {}\n", std::process::id());
        if self.said.as_deref() == Some(line.as_str()) {
            return false;
        }
        for file in self.files() {
            write_whole(&file, &line);
        }
        self.said = Some(line);
        true
    }

    /// Whether a line stands that says he looks at a cell.
    #[must_use]
    pub fn looked(&self) -> bool {
        self.said.is_some()
    }

    /// Says nothing more: the focus left the terminal, or the window
    /// ended. A file another portal has written since, as one in the
    /// next tab of the same terminal does when the focus comes to it,
    /// is that one's and is left. Gives whether a line stood until
    /// now.
    pub fn gone(&mut self) -> bool {
        let Some(said) = self.said.take() else {
            return false;
        };
        for file in self.files() {
            // A file gone, or one that can't be read, isn't known to
            // hold this portal's line, and is left as it is.
            if fs::read_to_string(&file).is_ok_and(|holds| holds == said) {
                // One that can't be removed names a process that the
                // shell finds gone once this portal is.
                let _ = fs::remove_file(file);
            }
        }
        true
    }

    /// Each file the line is written in.
    fn files(&self) -> Vec<PathBuf> {
        let Some(folder) = &self.folder else {
            return Vec::new();
        };
        self.names.iter().map(|name| folder.join(name)).collect()
    }
}

impl Drop for Shows {
    fn drop(&mut self) {
        self.gone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::last::State;

    /// The line a file holds, or none where there's no such file.
    fn held(state: &State, name: &str) -> Option<String> {
        fs::read_to_string(state.0.join("portal/shows").join(name)).ok()
    }

    /// What a login with a runtime folder of `state`'s and a terminal
    /// of process 4242 names, begun on the cell `begun`.
    fn shows(state: &State, begun: &str) -> Shows {
        let folder = state.0.to_str().expect("a folder named in letters");
        let mut shows = Shows::of(|name| match name {
            "XDG_RUNTIME_DIR" => Some(folder),
            "KITTY_PID" => Some("4242"),
            _ => None,
        });
        shows.begun_on(begun);
        shows
    }

    #[test]
    fn the_cell_shown_is_said_under_the_terminal_s_name_and_the_cell_s_he_named() {
        let state = State::of("shows-said");
        let mut shows = shows(&state, "gate01");
        assert_eq!(held(&state, "kitty-4242"), None, "nothing is said yet");
        shows.keep("GATE01");
        let line = format!("GATE01 {}\n", std::process::id());
        assert_eq!(held(&state, "kitty-4242").as_deref(), Some(line.as_str()));
        assert_eq!(held(&state, "GATE01").as_deref(), Some(line.as_str()));
        // Another cell shown is said under the same two names.
        shows.keep("MIRROR");
        let line = format!("MIRROR {}\n", std::process::id());
        assert_eq!(held(&state, "kitty-4242").as_deref(), Some(line.as_str()));
        assert_eq!(held(&state, "GATE01").as_deref(), Some(line.as_str()));
        let mut left: Vec<_> = fs::read_dir(state.0.join("portal/shows"))
            .expect("the folder said in")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        left.sort();
        assert_eq!(
            left,
            ["GATE01", "kitty-4242"],
            "nothing beside them is left"
        );
    }

    #[test]
    fn a_cell_is_said_once_as_it_comes_to_be_shown_and_not_at_each_thing_heard() {
        let state = State::of("shows-once");
        let mut shows = shows(&state, "GATE01");
        shows.keep("GATE01");
        let file = state.0.join("portal/shows/GATE01");
        fs::write(&file, "another's\n").expect("the file is written over");
        shows.keep("GATE01");
        assert_eq!(held(&state, "GATE01").as_deref(), Some("another's\n"));
    }

    #[test]
    fn nothing_is_said_once_the_focus_leaves_and_it_is_said_again_as_it_comes_back() {
        let state = State::of("shows-gone");
        let mut shows = shows(&state, "GATE01");
        shows.keep("GATE01");
        shows.gone();
        assert_eq!(held(&state, "kitty-4242"), None, "the terminal's is gone");
        assert_eq!(held(&state, "GATE01"), None, "the cell's is gone");
        shows.gone();
        shows.keep("GATE01");
        assert!(held(&state, "kitty-4242").is_some(), "said again");
        assert!(held(&state, "GATE01").is_some(), "under both");
    }

    #[test]
    fn what_is_said_changing_is_told_once_and_a_line_standing_is_known() {
        let state = State::of("shows-changed");
        let mut shows = shows(&state, "GATE01");
        assert!(!shows.looked(), "a line stood before any was said");
        assert!(!shows.gone(), "nothing said was taken away");
        assert!(shows.keep("GATE01"), "the first line changed nothing");
        assert!(shows.looked(), "no line stood once one was said");
        assert!(!shows.keep("GATE01"), "the same line said twice was news");
        assert!(shows.keep("MIRROR"), "another cell changed nothing");
        // An address that is no plain one takes the line away.
        assert!(shows.keep("GATE 01"), "a line taken away changed nothing");
        assert!(!shows.looked(), "a line stood for an address that is none");
        assert!(!shows.keep("GATE 01"), "no line twice over was news");
        assert!(shows.keep("GATE01"), "said again, nothing changed");
        assert!(shows.gone(), "the line going changed nothing");
        assert!(!shows.gone(), "gone twice was news");
    }

    #[test]
    fn a_file_another_portal_wrote_since_is_left_as_the_focus_leaves_this_one() {
        let state = State::of("shows-other");
        let mut shows = shows(&state, "GATE01");
        shows.keep("GATE01");
        let file = state.0.join("portal/shows/kitty-4242");
        fs::write(&file, "MIRROR 77\n").expect("the next tab's portal writes");
        shows.gone();
        assert_eq!(held(&state, "kitty-4242").as_deref(), Some("MIRROR 77\n"));
        assert_eq!(held(&state, "GATE01"), None, "its own is gone");
    }

    #[test]
    fn a_window_that_ends_says_nothing_more() {
        let state = State::of("shows-ended");
        let mut shows = shows(&state, "GATE01");
        shows.keep("GATE01");
        drop(shows);
        assert_eq!(held(&state, "kitty-4242"), None, "the terminal's is gone");
        assert_eq!(held(&state, "GATE01"), None, "the cell's is gone");
    }

    #[test]
    fn only_what_the_login_names_is_a_file_and_a_login_that_names_no_folder_has_none() {
        let state = State::of("shows-named");
        let folder = state.0.to_str().expect("a folder named in letters");
        // A terminal that says no process, or one that isn't figures.
        for terminal in [None, Some("42a"), Some("../4242")] {
            let mut shows = Shows::of(|name| match name {
                "XDG_RUNTIME_DIR" => Some(folder),
                "KITTY_PID" => terminal,
                _ => None,
            });
            shows.keep("GATE01");
            let left = fs::read_dir(state.0.join("portal/shows")).map(Iterator::count);
            assert_eq!(left.unwrap_or(0), 0, "{terminal:?} names no file");
        }
        // A cell named by what isn't a plain address names none.
        let mut shows = shows(&state, "../GATE01");
        assert_eq!(shows.files().len(), 1, "a path names no file");
        shows.keep("GATE01");
        assert!(held(&state, "kitty-4242").is_some(), "the terminal's alone");
        assert_eq!(held(&state, "GATE01"), None, "and none by the cell");
        // A cell whose address isn't a plain one is said by no line.
        shows.keep("GATE 01");
        assert_eq!(held(&state, "kitty-4242"), None, "no line of three words");
        // No runtime folder, or one that is no whole path.
        for runtime in [None, Some("run/user")] {
            let mut shows = Shows::of(|name| match name {
                "XDG_RUNTIME_DIR" => runtime,
                "KITTY_PID" => Some("4242"),
                _ => None,
            });
            shows.begun_on("GATE01");
            assert!(shows.files().is_empty(), "{runtime:?} names no file");
        }
    }

    #[test]
    fn the_agents_own_runtime_folder_is_never_the_one_said_in() {
        let state = State::of("shows-agents");
        let folder = state.0.to_str().expect("a folder named in letters");
        let mut shows = Shows::of(|name| match name {
            "AGENTS_RUNTIME_DIR" => Some(folder),
            "KITTY_PID" => Some("4242"),
            _ => None,
        });
        shows.keep("GATE01");
        assert_eq!(
            held(&state, "kitty-4242"),
            None,
            "the shell never reads there"
        );
    }
}
