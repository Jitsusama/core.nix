//! The cell Joel was in last: the address of the cell a window last
//! gave the keys to, kept in a file of the realm's under the state
//! folder. The node says nothing of where he was, so the portal keeps
//! it itself, and a bare portal that finds no cell needing him opens
//! on the cell this names. Once the node says where he was, this file
//! gives way to it.

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::node;
use crate::wrote;

/// The most of the file that is read, in bytes: far past any address
/// the node gives a cell.
const LONGEST: u64 = 256;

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
    /// isn't a plain one names no file, since such a name would be
    /// read here as a path out of the folder.
    pub fn of(state: Option<&Path>, realm: Option<&str>) -> Self {
        let realm = realm.filter(|realm| node::plain(realm));
        Self {
            file: state
                .zip(realm)
                .map(|(state, realm)| state.join("portal/last").join(realm)),
            kept: None,
        }
    }

    /// The realm's file of another `kind` the portal keeps, beside
    /// the folder this one is in: named wherever this one is, and
    /// nowhere else.
    pub fn beside(&self, kind: &str) -> Option<PathBuf> {
        let file = self.file.as_ref()?;
        let kinds = file.parent()?.parent()?;
        Some(kinds.join(kind).join(file.file_name()?))
    }

    /// The address kept, or none where none was or it can't be read.
    /// No more is read than an address could fill, so a file that
    /// holds something else, however long, holds a bare portal up no
    /// longer than one that holds a cell. A link at the file's name
    /// is read as no file: nothing of the portal's is one.
    pub fn read(&self) -> Option<String> {
        let mut kept = String::new();
        wrote::opened(self.file.as_ref()?)
            .ok()?
            .take(LONGEST)
            .read_to_string(&mut kept)
            .ok()?;
        Some(kept.trim().to_owned()).filter(|kept| !kept.is_empty())
    }

    /// Keeps `address` as the cell he is in, written so that a window
    /// that reads it meanwhile reads one address whole.
    pub fn keep(&mut self, address: &str) {
        if self.kept.as_deref() == Some(address) {
            return;
        }
        self.kept = Some(address.to_owned());
        if let Some(file) = &self.file {
            write_whole(file, &format!("{address}\n"));
        }
    }

    /// Notes that the keys were taken from the cell, or that he came
    /// back to its window: the next cell given them is written anew
    /// though it's the same one, since another window of the realm's
    /// may have kept its own meanwhile.
    pub fn taken(&mut self) {
        self.kept = None;
    }

    /// Forgets the cell at `address` where it's the one kept, as its
    /// join ends by itself: a cell that can't be stayed in is none to
    /// open the next bare portal on with no finder to leave it by, and
    /// one whose join fails once run would fail it each time. A cell
    /// another window of the realm's kept since is left as it is.
    pub fn forget(&mut self, address: &str) {
        self.kept = None;
        let kept = self.read();
        if let Some(file) = self
            .file
            .as_ref()
            .filter(|_| kept.as_deref() == Some(address))
        {
            // One that can't be removed is read again by the next bare
            // portal, which is what there was before anything forgot.
            let _ = fs::remove_file(file);
        }
    }
}

/// Writes `words` as all a file of the portal's own holds, its folder
/// made where there's none. They're written beside the file and moved
/// over it, so a window that reads it meanwhile reads the old words
/// or these, whole.
///
/// The file beside is one this makes, never one it finds: its name
/// can be told from the window's process, so whatever else may write
/// the folder could lay a link there to a file of Joel's, and words
/// written through it would be written into that file as him. What
/// lies at the name is taken away, the link and not what it names,
/// and the file is made only where nothing is.
pub(crate) fn write_whole(file: &Path, words: &str) {
    let beside = file.with_extension(std::process::id().to_string());
    let made = || {
        let mut new = OpenOptions::new();
        new.write(true).create_new(true);
        new.open(&beside).or_else(|_| {
            fs::remove_file(&beside)?;
            new.open(&beside)
        })
    };
    let written = file
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| made())
        .and_then(|mut made| made.write_all(words.as_bytes()))
        .and_then(|()| fs::rename(&beside, file));
    if written.is_err() {
        // What the portal keeps of him is a kindness to the next
        // window and nothing this one needs: a folder that can't be
        // written costs him that alone, and the next window opens as
        // it would with nothing kept. What was begun beside it isn't
        // left.
        let _ = fs::remove_file(&beside);
    }
}

/// A state folder of one test's own, gone again once the test is.
#[cfg(test)]
pub struct State(pub PathBuf);

#[cfg(test)]
impl State {
    /// An empty one, named for `test`.
    pub fn of(test: &str) -> Self {
        let named = format!("portal-where-he-was-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = fs::remove_dir_all(&folder);
        Self(folder)
    }

    /// Where a window of `realm` keeps the cell he was in last.
    pub fn last(&self, realm: &str) -> Last {
        Last::of(Some(&self.0), Some(realm))
    }
}

#[cfg(test)]
impl Drop for State {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cell_kept_is_read_back_by_the_realm_s_next_window_and_no_other_realm_s() {
        let state = State::of("kept");
        let mut last = state.last("home");
        assert_eq!(last.read(), None, "nothing was kept yet");
        last.keep("GATE01");
        last.keep("MIRROR");
        let next = state.last("home").read();
        assert_eq!(next.as_deref(), Some("MIRROR"), "the last kept");
        let other = state.last("work").read();
        assert_eq!(other, None, "another realm's cells aren't this one's");
        let left: Vec<_> = fs::read_dir(state.0.join("portal/last"))
            .expect("the folder kept in")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(left, ["home"], "nothing written beside the file is left");
    }

    #[test]
    fn a_cell_is_written_as_it_s_first_kept_and_not_at_each_time_after() {
        let state = State::of("once");
        let mut last = state.last("home");
        last.keep("GATE01");
        // Another window of the realm's keeps its own cell meanwhile.
        state.last("home").keep("MIRROR");
        last.keep("GATE01");
        assert_eq!(
            last.read().as_deref(),
            Some("MIRROR"),
            "the gate was written again though the window never left it"
        );
        last.taken();
        last.keep("GATE01");
        let again = last.read();
        assert_eq!(again.as_deref(), Some("GATE01"), "given the keys again");
    }

    #[test]
    fn nothing_is_kept_or_read_where_no_realm_or_state_folder_names_a_file() {
        let state = State::of("unnamed");
        for (folder, realm) in [
            (Some(state.0.as_path()), None),
            (Some(state.0.as_path()), Some("")),
            (Some(state.0.as_path()), Some("../elsewhere")),
            (None, Some("home")),
        ] {
            let mut last = Last::of(folder, realm);
            last.keep("GATE01");
            assert_eq!(last.read(), None, "{realm:?} under {folder:?} read a cell");
            last.forget("GATE01");
        }
        assert!(
            !state.0.exists(),
            "something was written with no file named"
        );
    }

    #[test]
    fn a_file_that_holds_no_address_or_can_t_be_written_keeps_no_cell() {
        let state = State::of("empty");
        let folder = state.0.join("portal/last");
        fs::create_dir_all(&folder).expect("the folder kept in");
        fs::write(folder.join("home"), " \n").expect("a file of blanks");
        let blank = state.last("home").read();
        assert_eq!(blank, None, "blanks were read as a cell");
        // What is longer than any address is read no further than one
        // could go, and so as no cell.
        let long = format!("{}GATE01\n", " ".repeat(300));
        fs::write(folder.join("home"), long).expect("a long file");
        let long = state.last("home").read();
        assert_eq!(long, None, "a long file was read to its end");
        // A folder where the realm's file would be can't be moved over.
        fs::create_dir_all(folder.join("work/held")).expect("a folder in the file's place");
        let mut last = state.last("work");
        last.keep("GATE01");
        assert_eq!(last.read(), None, "a folder was read as a cell");
        let beside = folder.join(format!("work.{}", std::process::id()));
        assert!(!beside.exists(), "what was written beside it was left");
    }

    #[test]
    fn a_link_laid_where_it_writes_beside_the_file_is_taken_away_and_not_written_through() {
        let state = State::of("linked");
        let folder = state.0.join("portal/last");
        fs::create_dir_all(&folder).expect("the folder kept in");
        // A file of his, and a link to it where the window's next
        // write goes before it's moved over the realm's file.
        let his = state.0.join("his-own");
        fs::write(&his, "his words\n").expect("a file of his");
        let beside = folder.join(format!("home.{}", std::process::id()));
        std::os::unix::fs::symlink(&his, &beside).expect("a link");
        let mut last = state.last("home");
        last.keep("GATE01");
        let held = fs::read_to_string(&his).expect("his file");
        assert_eq!(held, "his words\n", "the link was written through");
        assert_eq!(last.read().as_deref(), Some("GATE01"), "nothing kept");
        let kept = fs::symlink_metadata(folder.join("home")).expect("the file");
        assert!(kept.is_file(), "the realm's file is a link");
        assert!(fs::symlink_metadata(&beside).is_err(), "the link was left");
        // A link where the realm's file is isn't read through, so
        // no file of his is taken for what a window kept.
        fs::write(&his, "ROOMS1\n").expect("a file of his");
        fs::remove_file(folder.join("home")).expect("the file");
        std::os::unix::fs::symlink(&his, folder.join("home")).expect("a link");
        assert_eq!(state.last("home").read(), None, "a link was read through");
        // One that names nothing is no file there either.
        std::os::unix::fs::symlink(state.0.join("nowhere"), &beside).expect("a link");
        last.keep("MIRROR");
        assert_eq!(last.read().as_deref(), Some("MIRROR"), "nothing kept");
        assert!(
            !state.0.join("nowhere").exists(),
            "the link's file was made"
        );
    }

    #[test]
    fn a_cell_whose_join_ended_is_forgotten_and_one_another_window_kept_since_isn_t() {
        let state = State::of("forgotten");
        let mut last = state.last("home");
        last.keep("GATE01");
        last.forget("GATE01");
        assert_eq!(last.read(), None, "a cell that ended is where he was");
        last.keep("GATE01");
        let again = last.read();
        assert_eq!(again.as_deref(), Some("GATE01"), "joined again, unkept");
        state.last("home").keep("MIRROR");
        last.forget("GATE01");
        assert_eq!(
            last.read().as_deref(),
            Some("MIRROR"),
            "the gate's end forgot the cell another window is in"
        );
    }
}
