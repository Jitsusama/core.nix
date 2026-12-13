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
//! A hold that can't be made is said, and the build goes on as it did
//! before there was one: what a collection then takes is `once_more`'s
//! to read.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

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

/// Where the machine names the programs that run, each by its number.
const RUNNING: &str = "/proc";

/// How many holds this run has asked for, so each has its own folder.
static ASKED: AtomicUsize = AtomicUsize::new(0);

/// The files a build was handed, held until this is dropped.
pub struct Rooted {
    folder: PathBuf,
}

impl Rooted {
    /// Hold the files among `words`, each a derivation's file with
    /// `^*` after it. None where no word is a file's, or where they
    /// couldn't be held, why being said here.
    pub fn of(words: &[String]) -> Option<Self> {
        let files: Vec<&str> = words
            .iter()
            .filter_map(|word| word.strip_suffix("^*"))
            .collect();
        if files.is_empty() {
            return None;
        }
        let under = std::env::temp_dir().join(UNDER);
        left_behind(&under, Path::new(RUNNING));
        let nth = ASKED.fetch_add(1, Ordering::Relaxed);
        let held = Self {
            folder: under.join(format!("{}-{nth}", std::process::id())),
        };
        match held.hold(&files) {
            Ok(()) => Some(held),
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

    /// Have Nix register a link to each of `files` in this hold's
    /// folder, or say why none was.
    fn hold(&self, files: &[&str]) -> Result<(), String> {
        fs::create_dir_all(&self.folder)
            .map_err(|error| format!("{} couldn't be made: {error}", self.folder.display()))?;
        let mut asking = Command::new("nix");
        asking
            .args(["build", "--out-link"])
            .arg(self.folder.join("held"))
            .args(PURE)
            .args(standing())
            .args(files)
            .stdin(Stdio::null());
        let ended = within(asking, HELD_WITHIN).map_err(|error| match error.kind() {
            io::ErrorKind::TimedOut => {
                format!("Nix made no link within {} s", HELD_WITHIN.as_secs())
            }
            _ => format!("running nix: {error}"),
        })?;
        if ended.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&ended.stderr);
        let last = said.lines().rev().find(|line| !line.trim().is_empty());
        Err(last.map_or_else(|| format!("nix {}", ended.status), str::to_owned))
    }
}

impl Drop for Rooted {
    fn drop(&mut self) {
        // A folder that stays holds its files until `left_behind`
        // takes it, and a build can do nothing more about it here.
        let _ = fs::remove_dir_all(&self.folder);
    }
}

/// Remove each folder `under` whose run is gone, by `running`, where
/// the machine names the programs that run. A run ended by a signal
/// removes nothing, and its links would hold their files, and every
/// source those name, for as long as the temporary folder stands.
///
/// A folder is named for its run's number and a count. One whose name
/// isn't so is left, and so is every folder where `running` names no
/// program at all, as on a machine that has no such place: there
/// nothing says which run is gone.
fn left_behind(under: &Path, running: &Path) {
    if !running.join(std::process::id().to_string()).exists() {
        return;
    }
    // No folder yet is no hold left behind, and one that can't be
    // listed is left for the run that can.
    let Ok(folders) = fs::read_dir(under) else {
        return;
    };
    for folder in folders.filter_map(Result::ok) {
        let name = folder.file_name();
        let run = name.to_str().and_then(|name| name.split_once('-'));
        let gone = run.is_some_and(|(run, nth)| {
            let numbers = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
            numbers(run) && numbers(nth) && !running.join(run).exists()
        });
        if gone {
            // Left where it can't be removed: the next hold tries it.
            let _ = fs::remove_dir_all(folder.path());
        }
    }
}

#[cfg(test)]
mod tests;
