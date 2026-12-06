//! A run of the train, said on the remote for every other checkout.
//!
//! A stand-in for the red: the shapes the train calls, a name kept
//! and nothing put up on any remote or taken back.

use std::fs;
use std::path::{Path, PathBuf};

use super::right_of_way::Ended;

/// Git in the train's checkout: what it says, or why it failed.
type Git<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

/// Where on the remote a train's run is said, a ref each.
pub(super) const RUNS: &str = "refs/merge-net/runs/";

/// The names this room's train put up and hasn't taken back, a line
/// each.
fn kept_file(root: &Path) -> PathBuf {
    super::folder(root).join("runs-up")
}

/// A stand-in for the red: all of a name after the runs' folder is
/// read as when its run began.
pub(super) fn began(name: &str) -> Option<u64> {
    name.strip_prefix(RUNS)?.parse().ok()
}

/// The names kept for the train under `root`.
fn kept(root: &Path) -> Vec<String> {
    // No file is a room whose train put no ref up, and one that
    // can't be read names none to take back: a ref left so is
    // another reader's to hold to its age.
    let said = fs::read_to_string(kept_file(root)).unwrap_or_default();
    let names = said.lines().filter(|name| began(name).is_some());
    names.map(str::to_owned).collect()
}

/// Keep `names` as those the train under `root` has up.
fn keep(root: &Path, names: &[String]) -> Result<(), String> {
    let lines: String = names.iter().flat_map(|name| [name, "\n"]).collect();
    crate::whole::write(&kept_file(root), &lines)
}

/// A stand-in for the red: the name is kept and nothing is put up.
pub(super) fn put_up(root: &Path, _git: Git, _base: &str, now: u64) -> Result<String, String> {
    let name = format!("{RUNS}{now}");
    let mut names = kept(root);
    names.push(name.clone());
    keep(root, &names)?;
    Ok(name)
}

/// A stand-in for the red: nothing is taken back.
pub(super) fn follow(_root: &Path, _ended: &Ended, _git: Git) -> Option<String> {
    None
}

#[cfg(test)]
mod tests;
