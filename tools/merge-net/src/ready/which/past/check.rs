//! The fourth term, run: `cargo check --all-targets --locked` in the
//! merge's `mycelium/`, in that tree's own shell.
//!
//! The folder is laid afresh each ask in the net's state, as
//! `fourth/tree`, and cargo builds into `fourth/target` beside it,
//! which is kept, so the crates the lock names are checked once and
//! not at every ask. The shell is the flake's at the commit of the
//! merge, the one `ready` weighs (`merged.rs`): a head that moves the
//! toolchain is checked by the compiler it lands with, and nix reads
//! that commit once for both. One ask at a time holds the folder, and
//! the whole of it, shell and fetch and check, is ended at [`WITHIN`]
//! seconds.
//!
//! Only a check that ran and failed is a failure: cargo ends
//! [`FAILED`] where a target doesn't compile. Any other end but 0, a
//! shell nix couldn't make, crates that couldn't be fetched, a stop
//! at the bound, is a check that couldn't run, which is said with its
//! why and stays the writer's.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use super::super::JUDGED;
use crate::state::State;

/// What is run, as a head is told it.
pub const ASKED: &str = "`cargo check --all-targets --locked`";

/// The folder of the net's state the check keeps its own in.
const FOLDER: &str = "fourth";

/// The seconds the shell, the fetch and the check have between them.
pub const WITHIN: u64 = 900;

/// How many of a failed check's lines are said, and how many bytes of
/// each.
pub const SAID: (usize, usize) = (8, 200);

/// What cargo ends with where a target doesn't compile.
const FAILED: i32 = 101;

/// What [`SCRIPT`] ends with where cargo couldn't fetch the crates.
const UNFETCHED: i32 = 90;

/// What the shell runs in the folder. The crates are fetched first
/// and the check made with no fetch of its own, so a machine that
/// can't reach them ends apart from a tree that doesn't compile.
const SCRIPT: &str = "cargo fetch --locked >&2 || exit 90; \
     exec cargo check --all-targets --locked --offline";

/// A merge the check is asked of.
pub struct Merge<'a> {
    /// The repository that holds it.
    pub repo: &'a Path,
    /// The main merged into.
    pub main: &'a str,
    /// The head merged.
    pub commit: &'a str,
    /// The tree git merges the two as.
    pub tree: &'a str,
}

/// How a check ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Checked {
    /// It ended 0, in this many seconds.
    Passed(u64),
    /// A target didn't compile.
    Failed {
        /// The seconds it took.
        seconds: u64,
        /// The last lines cargo said of an error and where it lies.
        said: String,
    },
    /// It couldn't run, and why.
    Unrun(String),
}

/// What runs the check of a merge.
pub type Runs<'a> = &'a dyn Fn(&Merge) -> Checked;

/// The check of `merge`, run in the net's state by nix and cargo.
pub fn ran(merge: &Merge) -> Checked {
    let root = State::from_env().root.join(FOLDER);
    over(&root, merge, &shell).unwrap_or_else(Checked::Unrun)
}

/// The command that runs [`SCRIPT`] in the shell of the flake `at`,
/// stopped at the bound and killed ten seconds on where it doesn't
/// stop: it and all it started, as one group, so nothing a fetch or
/// a build left running holds the read of what it said past the
/// bound. A Ctrl-C at ready's terminal leaves it its bound at most
/// (`own/asks.rs`).
fn shell(at: &str) -> Command {
    let mut nix = Command::new("timeout");
    nix.args(["-k", "10", &WITHIN.to_string()])
        .args(["nix", "develop", at, "-c", "sh", "-c", SCRIPT]);
    nix
}

/// The check of `merge` with its folders under `root`, run by what
/// `shell` makes of the flake it names: why it couldn't run, where
/// the folder couldn't be held or laid.
pub(super) fn over(
    root: &Path,
    merge: &Merge,
    shell: &dyn Fn(&str) -> Command,
) -> Result<Checked, String> {
    let root = std::path::absolute(root)
        .map_err(|error| format!("the folder {} couldn't be named: {error}", root.display()))?;
    fs::create_dir_all(&root)
        .map_err(|error| format!("the folder {} couldn't be made: {error}", root.display()))?;
    let lock = root.join("lock");
    let held = File::create(&lock)
        .map_err(|error| format!("{} couldn't be written: {error}", lock.display()))?;
    if held.try_lock().is_err() {
        return Err(format!(
            "another ask's check holds {}, one at a time",
            root.display()
        ));
    }
    let lands = crate::ready::merged::lands_as(merge.repo, merge.main, merge.commit)?;
    // A repository with no tree is named by its own folder.
    let top = crate::git_at(merge.repo, &["rev-parse", "--show-toplevel"])
        .unwrap_or_else(|_| merge.repo.display().to_string());
    let folder = lay(merge, &root)?;
    let began = Instant::now();
    let ended = shell(&format!("git+file://{top}?rev={lands}#mycelium"))
        .current_dir(&folder)
        .env("CARGO_TARGET_DIR", root.join("target"))
        // A session's cargo sends its work to another machine, and
        // this check is of the folder laid here.
        .env_remove("PI_CODING_AGENT")
        .stdin(Stdio::null())
        .output();
    let seconds = began.elapsed().as_secs();
    let ended = ended.map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => "this machine has no timeout program to end it by".to_owned(),
        _ => format!("it didn't start: {error}"),
    })?;
    let said = String::from_utf8_lossy(&ended.stderr);
    Ok(read(ended.status.code(), seconds, &said))
}

/// What an end of `code` after `seconds` is, cargo and nix having
/// said `said`.
fn read(code: Option<i32>, seconds: u64, said: &str) -> Checked {
    let last = || {
        let line = said.lines().rev().find(|line| !line.trim().is_empty());
        cut(line.unwrap_or("it said nothing").trim()).to_owned()
    };
    match code {
        Some(0) => Checked::Passed(seconds),
        Some(FAILED) => Checked::Failed {
            seconds,
            said: errors(said),
        },
        // `timeout` ends 124 where it stopped what it ran, and 137
        // where it had to kill it.
        Some(124 | 137) => Checked::Unrun(format!(
            "it wasn't done within {WITHIN} seconds and was stopped"
        )),
        Some(UNFETCHED) => Checked::Unrun(format!(
            "cargo couldn't fetch the crates that tree's lock names: {}",
            last()
        )),
        Some(code) => Checked::Unrun(format!(
            "what ran it ended {code} in {seconds} s, which is no end of a check: {}",
            last()
        )),
        None => Checked::Unrun(format!(
            "what ran it was ended by a signal after {seconds} s"
        )),
    }
}

/// `line`, its first bytes alone where it is longer than is said.
fn cut(line: &str) -> &str {
    let mut end = line.len().min(SAID.1);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    &line[..end]
}

/// The last lines of `said` that name an error or where one lies, as
/// many as are said and each no longer than is.
fn errors(said: &str) -> String {
    let mut lines: Vec<&str> = said
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("error") || line.starts_with("-->"))
        .rev()
        .take(SAID.0)
        .map(cut)
        .collect();
    lines.reverse();
    if lines.is_empty() {
        "cargo named no error".to_owned()
    } else {
        lines.join("; ")
    }
}

/// Lays `merge`'s tree of the folder under `root`, afresh, and says
/// where: a file the last ask's tree held and this one doesn't would
/// be compiled wherever a `mod` still named it.
fn lay(merge: &Merge, root: &Path) -> Result<PathBuf, String> {
    let (index, tree) = (root.join("index"), root.join("tree"));
    let gone = |removed: io::Result<()>, what: &Path| match removed {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(format!(
            "{} of an earlier ask couldn't be removed: {error}",
            what.display()
        )),
        _ => Ok(()),
    };
    gone(fs::remove_file(&index), &index)?;
    gone(fs::remove_dir_all(&tree), &tree)?;
    let folder = tree.join(JUDGED);
    fs::create_dir_all(&folder)
        .map_err(|error| format!("{} couldn't be made: {error}", folder.display()))?;
    let within = format!("{}:{}", merge.tree, JUDGED.trim_end_matches('/'));
    let git = |asked: &[&str]| {
        let ran = crate::gits::git()
            .arg("-C")
            .arg(merge.repo)
            .arg(format!("--work-tree={}", folder.display()))
            .args(asked)
            .env("GIT_INDEX_FILE", &index)
            .output()
            .map_err(|error| format!("git didn't run: {error}"))?;
        if ran.status.success() {
            Ok(())
        } else {
            Err(format!(
                "git {} failed, laying that tree: {}",
                asked.join(" "),
                String::from_utf8_lossy(&ran.stderr).trim()
            ))
        }
    };
    git(&["read-tree", &within])?;
    git(&["checkout-index", "--all", "--force"])?;
    Ok(folder)
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
