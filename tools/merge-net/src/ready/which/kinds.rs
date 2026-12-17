//! What kind a file of mycelium's folder is, by its name alone: a
//! page, a folder's note, Rust, prose, and whether its moved id is
//! read once more by the file's own lines (`mod.rs`).
//!
//! Only the kinds named here are read so. A file of any other kind
//! is one a build, a check or a test may run, and no run the road
//! asks reads it once the two are joined, so its moved id remakes
//! the head: a name nobody thought of fails shut.

use std::path::Path;

use super::{JUDGED, NOTE, list};

/// The folder's binding. It is prose, and a script of the second
/// step holds one sentence of it to the tree
/// (`mycelium/scripts/protocol-pages-test.sh`).
pub(super) const BINDING: &str = "mycelium/AGENTS.md";

/// Whether `file` lies in one of `folders` of the crate's.
fn lies_in(file: &str, folders: &[&str]) -> bool {
    file.strip_prefix(JUDGED)
        .is_some_and(|within| folders.iter().any(|folder| within.starts_with(folder)))
}

/// Whether `file` lies in a folder of the crate's whose every file a
/// build or a check runs or is held to: its scripts and its Nix.
fn run_by_a_check(file: &str) -> bool {
    lies_in(file, &["scripts/", "nix/"])
}

/// Whether `file` lies under the crate's `src` or its `tests`: its
/// Rust there is what the library's tests and the test programs
/// build, and a test may read any other file there, as the
/// sources' program holds the page of the calls to the crate's
/// code.
fn among_tests(file: &str) -> bool {
    lies_in(file, &["src/", "tests/"])
}

/// Whether `file` is one of the folder's pages, which the three test
/// programs and the script the run of pages alone names read, and
/// rumdl, and which no Rust under the folder's `src` takes in. A
/// head made again is held to the same list (`writers/lent.rs`).
pub(in crate::ready) fn page(file: &str) -> bool {
    file.strip_prefix(JUDGED).is_some_and(|within| {
        within == "PROTOCOL.md"
            || within == "RETRIES.md"
            || within.starts_with("protocol/")
            || within.starts_with("retries/")
    })
}

/// Whether `file` is a file of the folder's Rust.
pub(super) fn rust(file: &str) -> bool {
    file.starts_with(JUDGED) && Path::new(file).extension().is_some_and(|kind| kind == "rs")
}

/// Whether `file` is a folder's note: a `README.md` under the
/// folder's `src` or `tests`, which says what its folder holds.
pub(in crate::ready) fn note(file: &str) -> bool {
    among_tests(file) && file.rsplit('/').next() == Some(NOTE)
}

/// Whether `file` is prose of the folder's by its name: Markdown
/// that is a folder's note, or that lies neither where a check runs
/// it nor where a test may read it, as a page and the folder's
/// binding do. A file among the pages that is no Markdown is none.
pub(super) fn prose(file: &str) -> bool {
    let markdown = Path::new(file).extension().is_some_and(|kind| kind == "md");
    let unrun = file.starts_with(JUDGED) && !run_by_a_check(file);
    markdown && unrun && (note(file) || !among_tests(file))
}

/// Whether `file`, its id moved, is read once more by its own lines
/// alone: Rust under the crate's `src` or `tests`, the old-words
/// list and the folder's prose. Any other file is one a build, a
/// check or a test runs, a manifest, a script, the folder's Nix,
/// and no run reads it once the two are joined, or none the road
/// asks, as of the page of the calls and of a bench, which no test
/// builds: two edits a line apart can break a build that nothing
/// then runs, so its moved id remakes the head, and so does that of
/// a file of a kind none of these names.
pub(super) fn by_own_lines(file: &str) -> bool {
    (rust(file) && among_tests(file)) || list::is(file) || prose(file)
}
