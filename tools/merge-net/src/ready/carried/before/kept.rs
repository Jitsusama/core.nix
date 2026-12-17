//! What nix said of a VM test at an earlier commit and at the head,
//! to be kept under the net's state folder in a file named for the
//! head: the seam alone, which keeps nothing yet.

use std::path::Path;

use super::Built;

/// The derivation of each of `tests` at the earlier commit `revs.0`,
/// then of each at the head `revs.1`, as kept under `root`: nothing
/// where one of them was never kept there.
pub fn read(root: &Path, revs: (&str, &str), tests: &[&str]) -> Option<Built> {
    let _ = (root, revs, tests);
    None
}

/// Keep under `root` what nix said of `tests` at the earlier commit
/// `revs.0` and at the head `revs.1`, `built`.
pub fn keep(root: &Path, revs: (&str, &str), tests: &[&str], built: &Built) -> Result<(), String> {
    let _ = (root, revs, tests, built);
    Ok(())
}
