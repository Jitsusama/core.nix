//! The cell Joel was in last: the address of the cell a window last
//! gave the keys to, kept in a file of the realm's under the state
//! folder. The node says nothing of where he was, so the portal keeps
//! it itself, and a bare portal that finds no cell needing him opens
//! on the cell this names. Once the node says where he was, this file
//! gives way to it.

use std::fs;
use std::path::{Path, PathBuf};

use crate::node;

/// Where the cell he was in last is kept, and what this window last
/// wrote there.
#[derive(Debug, Default)]
pub struct Last {
    /// The realm's file, or none where nothing names a state folder or
    /// a realm: nothing is kept then, and nothing read.
    file: Option<PathBuf>,
    /// The address last written while the cell has had the keys, so
    /// it's written once as a cell is given them and not again at each
    /// thing the window hears.
    kept: Option<String>,
}

impl Last {
    /// The file of `realm` under the state folder. A realm whose name
    /// isn't a plain one names no file: a socket named outright is
    /// reached whatever the realm is called, and such a name would be
    /// read here as a path out of the folder.
    pub fn of(state: Option<&Path>, realm: Option<&str>) -> Self {
        let realm = realm.filter(|realm| !realm.is_empty() && node::plain(realm));
        Self {
            file: state
                .zip(realm)
                .map(|(state, realm)| state.join("portal/last").join(realm)),
            kept: None,
        }
    }

    /// The address kept, or none where none was or it can't be read.
    pub fn read(&self) -> Option<String> {
        let kept = fs::read_to_string(self.file.as_ref()?).ok()?;
        Some(kept.trim().to_owned()).filter(|kept| !kept.is_empty())
    }

    /// Keeps `address` as the cell he is in. It's written beside the
    /// file and moved over it, so a window that reads it meanwhile
    /// reads one address whole.
    pub fn keep(&mut self, address: &str) {
        if self.kept.as_deref() == Some(address) {
            return;
        }
        self.kept = Some(address.to_owned());
        let Some(file) = &self.file else { return };
        let beside = file.with_extension(std::process::id().to_string());
        let written = file
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&beside, format!("{address}\n")))
            .and_then(|()| fs::rename(&beside, file));
        if written.is_err() {
            // Where he was is a kindness to the next window and nothing
            // this one needs: a folder that can't be written costs him
            // that alone, and the next bare portal opens as it would
            // with nothing kept. What was begun beside it isn't left.
            let _ = fs::remove_file(&beside);
        }
    }

    /// Notes that the keys were taken from the cell: the next cell
    /// given them is written anew though it's the same one, since
    /// another window of the realm's may have kept its own meanwhile.
    pub fn taken(&mut self) {
        self.kept = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A state folder of this test's own, empty.
    fn state(test: &str) -> PathBuf {
        let named = format!("portal-where-he-was-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn the_cell_kept_is_read_back_by_the_realm_s_next_window_and_no_other_realm_s() {
        let state = state("kept");
        let mut last = Last::of(Some(&state), Some("home"));
        assert_eq!(last.read(), None, "nothing was kept yet");
        last.keep("GATE01");
        last.keep("MIRROR");
        let next = Last::of(Some(&state), Some("home"));
        assert_eq!(next.read().as_deref(), Some("MIRROR"), "the last kept");
        let other = Last::of(Some(&state), Some("work"));
        assert_eq!(
            other.read(),
            None,
            "another realm's cells aren't this one's"
        );
        let left: Vec<_> = fs::read_dir(state.join("portal/last"))
            .expect("the folder kept in")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(left, ["home"], "nothing written beside the file is left");
    }

    #[test]
    fn a_cell_is_written_as_it_s_first_kept_and_not_at_each_time_after() {
        let state = state("once");
        let mut last = Last::of(Some(&state), Some("home"));
        last.keep("GATE01");
        // Another window of the realm's keeps its own cell meanwhile.
        Last::of(Some(&state), Some("home")).keep("MIRROR");
        last.keep("GATE01");
        assert_eq!(
            last.read().as_deref(),
            Some("MIRROR"),
            "the gate was written again though the window never left it"
        );
        last.taken();
        last.keep("GATE01");
        assert_eq!(
            last.read().as_deref(),
            Some("GATE01"),
            "given the keys again"
        );
    }

    #[test]
    fn nothing_is_kept_or_read_where_no_realm_or_state_folder_names_a_file() {
        let state = state("unnamed");
        for (folder, realm) in [
            (Some(state.as_path()), None),
            (Some(state.as_path()), Some("")),
            (Some(state.as_path()), Some("../elsewhere")),
            (None, Some("home")),
        ] {
            let mut last = Last::of(folder, realm);
            last.keep("GATE01");
            assert_eq!(last.read(), None, "{realm:?} under {folder:?} read a cell");
        }
        assert!(!state.exists(), "something was written with no file named");
    }

    #[test]
    fn a_file_that_holds_no_address_or_can_t_be_written_keeps_no_cell() {
        let state = state("empty");
        let folder = state.join("portal/last");
        fs::create_dir_all(&folder).expect("the folder kept in");
        fs::write(folder.join("home"), " \n").expect("a file of blanks");
        assert_eq!(Last::of(Some(&state), Some("home")).read(), None);
        // A folder where the realm's file would be can't be moved over.
        fs::create_dir_all(folder.join("work/held")).expect("a folder in the file's place");
        let mut last = Last::of(Some(&state), Some("work"));
        last.keep("GATE01");
        assert_eq!(last.read(), None, "a folder was read as a cell");
        let beside = folder.join(format!("work.{}", std::process::id()));
        assert!(!beside.exists(), "what was written beside it was left");
    }
}
