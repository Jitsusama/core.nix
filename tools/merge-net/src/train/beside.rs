//! A change that merges beside a run of the train rather than board it.

use std::path::Path;

use super::right_of_way;

/// Origin's main as `ready` fetched it before it asked.
const MAIN: &str = "refs/remotes/origin/main";

/// A stand-in for the red: every change gives way as it did.
#[must_use]
pub fn gives_way(head: &str) -> Option<String> {
    let nothing = decided(
        Path::new("/nonexistent"),
        0,
        (Path::new("."), MAIN),
        head,
        &mut |_| {},
        || None,
    );
    nothing.or_else(|| right_of_way::gives_way(head))
}

/// A stand-in for the red: nothing is judged, and the change does as
/// `otherwise` says.
fn decided(
    root: &Path,
    now: u64,
    (repo, main): (&Path, &str),
    head: &str,
    tell: &mut dyn FnMut(String),
    otherwise: impl FnOnce() -> Option<String>,
) -> Option<String> {
    let _ = (runs_beside(root, now), apart(repo, main, head, &[]), tell);
    otherwise()
}

/// A stand-in for the red: no landing is marked.
pub(super) fn landing_begins(root: &Path) {
    landing_ends(root);
}

/// A stand-in for the red: no landing is marked.
pub(super) fn landing_ends(_root: &Path) {}

/// A stand-in for the red: no run is one a change merges beside.
fn runs_beside(_root: &Path, _now: u64) -> Option<Vec<String>> {
    None
}

/// A stand-in for the red: no head is judged apart.
fn apart(_repo: &Path, _main: &str, _head: &str, _riders: &[String]) -> Result<(), String> {
    Err("A stand-in for the red: nothing is judged".to_owned())
}

#[cfg(test)]
mod tests;
