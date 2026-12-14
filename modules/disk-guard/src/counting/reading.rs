//! One subvolume being read: its runs gathered as its tree gives them,
//! and written a file at a time, so a subvolume of any size is read in
//! the memory one file's runs take.

use super::file;
use crate::runs::{self, Partly, Place, Run};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// How many runs of one subvolume are held before they're written as a
/// file of their own: 24 MB of them. A run its place reads a part of
/// is held with that part and counts as two, since it takes 40 bytes
/// where a run read whole takes 24.
const FILE_RUNS: usize = 1 << 20;

/// One subvolume being read: its runs gathered, and written a file at a
/// time under a name that marks them unfinished.
pub(super) struct Reading<'a> {
    folder: &'a Path,
    tree: u64,
    marked: bool,
    /// The runs a file of their place reads whole, and each part read
    /// of a run by a file that reads less.
    pub(super) runs: Vec<Run>,
    pub(super) partly: Vec<Partly>,
    pub(super) files: u32,
}

impl<'a> Reading<'a> {
    /// The subvolume `tree`, nothing read of it yet, its files of runs
    /// to be kept in `folder`; `marked` where a root lies in it, so each
    /// run says which place it lies in.
    pub(super) fn of(folder: &'a Path, tree: u64, marked: bool) -> Reading<'a> {
        Reading {
            folder,
            tree,
            marked,
            runs: Vec::new(),
            partly: Vec::new(),
            files: 0,
        }
    }

    /// Whether as many runs are held as a file keeps.
    pub(super) fn full(&self) -> bool {
        self.runs.len() + 2 * self.partly.len() >= FILE_RUNS
    }

    fn unfinished(&self, index: u32) -> PathBuf {
        file(self.folder, self.tree, index).with_extension("new")
    }

    /// Writes the runs gathered as the next file. A marked subvolume's
    /// names, by `named`, the places its own runs lie in and no other,
    /// each run numbered among them: a file that named every place the
    /// count had met would number a thing again after it was deleted,
    /// for as long as the file stood.
    pub(super) fn write(&mut self, named: &dyn Fn(u32) -> Place) -> io::Result<()> {
        let path = self.unfinished(self.files);
        let places = self.marked.then(|| {
            let read_whole = self.runs.iter_mut();
            let read_partly = self.partly.iter_mut().map(|read| &mut read.run);
            let mut all: Vec<&mut Run> = read_whole.chain(read_partly).collect();
            let mut lain_in: Vec<u32> = all.iter().map(|run| run.place).collect();
            lain_in.sort_unstable();
            lain_in.dedup();
            for run in &mut all {
                let among = lain_in.binary_search(&run.place).unwrap_or_default();
                run.place = u32::try_from(among).unwrap_or(u32::MAX);
            }
            lain_in.into_iter().map(named).collect::<Vec<Place>>()
        });
        runs::write(&path, places.as_deref(), &mut self.runs, &mut self.partly)?;
        self.runs.clear();
        self.partly.clear();
        self.files += 1;
        Ok(())
    }

    /// Lets go of what was written, the read having stopped or failed.
    pub(super) fn abandon(&self) {
        for index in 0..=self.files {
            // One that isn't there was never written.
            let _ = fs::remove_file(self.unfinished(index));
        }
    }

    /// Puts what was written in place of the files kept before, of
    /// which there were `before`.
    pub(super) fn keep(&self, before: u32) -> io::Result<()> {
        for index in 0..self.files {
            fs::rename(self.unfinished(index), file(self.folder, self.tree, index))?;
        }
        for index in self.files..before {
            // One already gone leaves nothing to remove.
            let _ = fs::remove_file(file(self.folder, self.tree, index));
        }
        Ok(())
    }
}
