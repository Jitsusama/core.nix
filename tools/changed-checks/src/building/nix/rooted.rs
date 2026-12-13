//! Holding the derivations a build is handed by their files, so the
//! store keeps them for the build's length.
//!
//! A derivation only evaluated has no root, and Nix collects by itself
//! as a build starts where the disk is short. So a build's own start
//! can take the files that build was handed and hasn't read yet. On 13
//! December one did, twice in a run: the build once more (`once_more`)
//! was handed the rest again by their files and lost those too, and
//! the run failed with no build failed.
//!
//! So each file is held by a link before the build is asked for.
//! Handed a derivation's file with no `^` after it, `nix build` builds
//! nothing: it takes the file for a path the store holds and, told
//! `--out-link`, registers a link to it as a root (nix 2.35.6 names
//! them `held`, `held-1` and so on). The links are in a folder of this
//! build's own, removed when the build ends; a root whose link is gone
//! holds nothing.
//!
//! A run ended by a signal removes nothing, and its links would hold
//! their files, and every source those name, for as long as the
//! temporary folder stands. So a build holds its folder by a lock,
//! which goes with the run however it ends, and each hold first
//! removes the folders no run holds any more. A lock says so on any
//! machine and between runs that can't see each other's programs,
//! where a program's number says it only to those that share its list.
//!
//! A hold that can't be made is said, and the build goes on as it did
//! before there was one: what a collection then takes is `once_more`'s
//! to read.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::super::compared::again_said;
use super::super::{standing, within};
use crate::evaluating::PURE;

/// How long Nix is given to make the links. It builds nothing for
/// them. What answers to `nix` may wait for room before it runs
/// anything (`nix.rs`), and the build would then wait a second time
/// behind its own hold, so one that takes longer is done without.
const HELD_WITHIN: Duration = Duration::from_secs(60);

/// The folder every build's links are under, in the temporary folder.
const UNDER: &str = "changed-checks-held";

/// How many holds this run has asked for, so each has its own folder.
static ASKED: AtomicUsize = AtomicUsize::new(0);

/// The files a build was handed, held until this is dropped.
pub struct Rooted {
    folder: PathBuf,
    /// The lock on the folder, which says a run still holds it.
    _alive: File,
}

/// The files among `words`: each a derivation's file with `^*` after
/// it, as a build is handed one.
fn files(words: &[String]) -> Vec<&str> {
    let files = words.iter().filter_map(|word| word.strip_suffix("^*"));
    files.collect()
}

impl Rooted {
    /// Hold the files among `words`. None where no word is a file's,
    /// or where they couldn't be held, why being said here.
    pub fn of(words: &[String]) -> Option<Self> {
        let files = files(words);
        if files.is_empty() {
            return None;
        }
        match Self::under(&std::env::temp_dir().join(UNDER), &files) {
            Ok(held) => Some(held),
            Err(why) => {
                let of = match files.len() {
                    1 => "the one derivation this build is handed by its file".to_owned(),
                    many => format!("the {many} derivations this build is handed by their files"),
                };
                eprintln!(
                    "changed-checks: {of} couldn't be held against a collection, so it is \
                     built without: {}",
                    again_said(&why)
                );
                None
            }
        }
    }

    /// Hold `files` in a folder of this build's own in `under`, having
    /// removed from it what no run holds, or say why they aren't held.
    fn under(under: &Path, files: &[&str]) -> Result<Self, String> {
        let unmade = |folder: &Path, error: &io::Error| {
            format!("{} couldn't be made or held: {error}", folder.display())
        };
        fs::create_dir_all(under).map_err(|error| unmade(under, &error))?;
        // A link there would have the sweep remove folders elsewhere,
        // and the temporary folder is one others can write in.
        if !fs::symlink_metadata(under).is_ok_and(|found| found.is_dir()) {
            return Err(format!("{} is no folder of its own", under.display()));
        }
        left_behind(under);
        let folder = under.join(own_name());
        fs::create_dir(&folder).map_err(|error| unmade(&folder, &error))?;
        // Waited for: only a sweep holds a folder this new, for the
        // moment it takes to find it empty.
        let locked = File::open(&folder).and_then(|alive| alive.lock().map(|()| alive));
        let alive = locked.map_err(|error| {
            // Empty, so nothing is held by it: left where it can't go.
            let _ = fs::remove_dir(&folder);
            unmade(&folder, &error)
        })?;
        let held = Self {
            folder,
            _alive: alive,
        };
        held.linked(files)?;
        Ok(held)
    }

    /// Have Nix register a link to each of `files` in this hold's
    /// folder, or say why none was. Nix's end is no proof of one, so
    /// the first link is looked for.
    fn linked(&self, files: &[&str]) -> Result<(), String> {
        let link = self.folder.join("held");
        let mut asking = Command::new("nix");
        asking
            .args(["build", "--out-link"])
            .arg(&link)
            .args(PURE)
            .args(standing())
            .args(files)
            .stdin(Stdio::null());
        let ended = within(asking, HELD_WITHIN).map_err(|error| match error.kind() {
            io::ErrorKind::TimedOut => format!(
                "the ask for the links wasn't over within {} s",
                HELD_WITHIN.as_secs()
            ),
            _ => format!("running nix: {error}"),
        })?;
        if !ended.status.success() {
            let said = String::from_utf8_lossy(&ended.stderr);
            let last = said.lines().rev().find(|line| !line.trim().is_empty());
            return Err(last.map_or_else(|| format!("nix {}", ended.status), str::to_owned));
        }
        if fs::symlink_metadata(&link).is_err() {
            return Err(format!(
                "Nix ended well and made no link at {}",
                link.display()
            ));
        }
        Ok(())
    }
}

impl Drop for Rooted {
    fn drop(&mut self) {
        // A folder that stays holds its files until `left_behind`
        // takes it, and a build can do nothing more about it here.
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// A name no other hold has: this run's number, the time and how many
/// holds the run had asked for. Runs that can't see each other's
/// programs can share a number and a temporary folder, so the number
/// alone names nothing.
fn own_name() -> String {
    let nth = ASKED.fetch_add(1, Ordering::Relaxed);
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let nanos = now.map_or(0, |since| since.as_nanos());
    format!("{}-{nanos}-{nth}", std::process::id())
}

/// Remove each folder in `under` that holds something and that no run
/// holds by a lock. A link or a file there is left: only a folder is a
/// hold's. An empty folder is left too, since one being made is empty
/// until its run has locked it, and an empty one holds no file.
fn left_behind(under: &Path) {
    // One that can't be listed is left for the run that can.
    let Ok(folders) = fs::read_dir(under) else {
        return;
    };
    for folder in folders.filter_map(Result::ok) {
        if !folder.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let Ok(held) = File::open(folder.path()) else {
            continue;
        };
        // Held by a run, or by nothing this can tell: left as it is.
        if !matches!(held.try_lock(), Ok(())) {
            continue;
        }
        let holds = fs::read_dir(folder.path()).is_ok_and(|mut within| within.next().is_some());
        if holds {
            // Left where it can't be removed: the next hold tries it.
            let _ = fs::remove_dir_all(folder.path());
        }
    }
}

#[cfg(test)]
mod tests;
