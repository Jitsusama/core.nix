//! What nix said of a VM test at an earlier commit and at the head,
//! kept under the net's state folder in a file named for the head.
//!
//! A test's derivation at a commit never changes, and `ready` asked
//! nix for it afresh at every ask: a head whose pass stood from an
//! earlier commit paid two evaluations each time, 8 seconds for two
//! tests on a quiet machine and 488 for 32 under load (`carried.rs`),
//! before a stale head's run was started and at each weighing of one
//! ask. Kept, the first ask alone pays them.
//!
//! The file is the trace of a yes that stood on another commit's
//! pass, too: the head's own record holds no line for such a test,
//! and all that told a carried pass from a forgotten one was a line
//! on the standard error of the ask. Each line names the test, the
//! earlier commit and the derivation at each, so a pass stood where
//! the two are one and that commit's record keeps the pass. It is
//! unsigned, as the records are (`passes.rs`): whoever writes it
//! could write a pass outright.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use super::Built;

/// The folder under the net's state folder.
const FOLDER: &str = "built-before";

/// How long a file is kept after it was last written: a week, long
/// past the day a record stands for, so whoever asks after a merge
/// the net broke on still finds it.
const KEPT_FOR: Duration = Duration::from_hours(7 * 24);

/// The file for the head `head` under `root`: none where that is no
/// commit's own name, which alone is a file's here.
fn file(root: &Path, head: &str) -> Option<PathBuf> {
    let named = !head.is_empty() && head.bytes().all(|byte| byte.is_ascii_hexdigit());
    named.then(|| root.join(FOLDER).join(head))
}

/// The derivation of each of `tests` at the earlier commit `revs.0`,
/// then of each at the head `revs.1`, as kept under `root`: nothing
/// where one of them was never kept there.
pub fn read(root: &Path, revs: (&str, &str), tests: &[&str]) -> Option<Built> {
    let (earlier, head) = revs;
    // A file never written keeps nothing, and one that doesn't read
    // keeps nothing to this ask: nix is asked, as with none.
    let kept = fs::read_to_string(file(root, head)?).ok()?;
    let lines: Vec<Value> = kept
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let of = |test: &&str| {
        let line = lines
            .iter()
            .rev()
            .find(|line| line["earlier"] == earlier && line["test"] == *test)?;
        let drv = |at: &str| line[at].as_str().map(str::to_owned);
        Some((drv("there")?, drv("here")?))
    };
    let each: Option<Vec<(String, String)>> = tests.iter().map(of).collect();
    Some(each?.into_iter().unzip())
}

/// Keep under `root` what nix said of `tests` at the earlier commit
/// `revs.0` and at the head `revs.1`, `built`, beside what the file
/// already holds, and remove each file no ask reads again. An answer
/// that isn't a derivation for each test at both is not kept.
pub fn keep(root: &Path, revs: (&str, &str), tests: &[&str], built: &Built) -> Result<(), String> {
    let ((earlier, head), (there, here)) = (revs, built);
    let Some(file) = file(root, head) else {
        return Ok(());
    };
    if there.len() != tests.len() || here.len() != tests.len() {
        return Ok(());
    }
    let folder = root.join(FOLDER);
    fs::create_dir_all(&folder).map_err(|error| format!("making {}: {error}", folder.display()))?;
    // A file never written holds no line yet, and one that doesn't
    // read is written anew: nix answers again for what it held.
    let mut kept = fs::read_to_string(&file).unwrap_or_default();
    let both = tests.iter().zip(there.iter().zip(here));
    kept.extend(both.map(|(test, (there, here))| {
        let line = json!({ "test": test, "earlier": earlier, "there": there, "here": here });
        format!("{line}\n")
    }));
    crate::whole::write(&file, &kept)?;
    forget_old(&folder);
    Ok(())
}

/// Remove each file in `folder` last written more than [`KEPT_FOR`]
/// ago. Until one is, a file stays for every head ever asked of.
fn forget_old(folder: &Path) {
    // A folder that doesn't list holds nothing to remove.
    let Ok(kept) = fs::read_dir(folder) else {
        return;
    };
    let old = |file: &fs::DirEntry| {
        // One whose time doesn't read is left: the next ask reads it.
        let written = file.metadata().and_then(|about| about.modified()).ok();
        let age = written.and_then(|at| at.elapsed().ok());
        age.is_some_and(|age| age > KEPT_FOR)
    };
    for file in kept.flatten().filter(old) {
        // One that stays is asked of again when the next is kept.
        let _ = fs::remove_file(file.path());
    }
}
