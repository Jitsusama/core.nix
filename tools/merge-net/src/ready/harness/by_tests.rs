//! The paths of the harness that main gives to the tests that reach
//! them where main and a head both moved them.
//!
//! A merged run weighs the folder git makes of main and a head only
//! where the two moved no path of it both (`merged.rs`), and a path
//! the rules alone speak for is passed over (`by_rules.rs`). A file
//! a test loads by an import is no such path: a test itself, a helper
//! many tests import, or a file of the source, is judged by the tests
//! that load it, and the rules run none of those. So a head that
//! renamed one helper's export across many test files stood stale at
//! every landing that wrote to one of them, and a clean join of a few
//! lines in one file of the source cost a head a whole gate again.
//!
//! Main names such paths in a second list among its gate's scripts,
//! `scripts/both-moved-by-tests.txt`, read as the rules' list is
//! (`by_rules.rs`): one pattern a line, each a path under `harness/`
//! handed to git as a pathspec of its glob kind, a blank line and one
//! opening `#` passed over, main's copy and never the head's, and a
//! pattern that could name a path beside the folder leaves the whole
//! list unread. Over a path so named, where git joins the two, the
//! merged run runs each test that reaches it on what git made, once
//! main's rules have passed there, and leaves its file only where
//! those passed too, the file counting them in a line of its own
//! (`tests N rc=0`). A path so named is left out of what both moved
//! and of what stands as neither left it, and that line is asked of
//! the file (`merged.rs`): a list on a main whose run runs no test
//! lets nothing by.
//!
//! Which files may stand on the list is main's to say and no part of
//! this reading, which takes any path under the folder. Since 18
//! December the list names the source under `harness/extensions/`
//! and `harness/lib/` beside the tests and their helpers, and says
//! what that gives up: a test that reaches a file of the source
//! without importing it, as a host's or the browser's does, is run
//! by no merged run, and a file of the source no test imports
//! passes, beside one a test does, on the rules alone.
//!
//! Two kinds of path stay as they were, whatever this list names. A
//! path the rules' list names is the rules', so it is counted there.
//! And the folder of the rules themselves ([`RULES_OWN`]) is given to
//! no test: a rule both moved is a judge two changes wrote, and the
//! rules' list names singly each one it gives up.
//!
//! A main that holds no list gives nothing, and a head is then told
//! what it was before there was one.

use std::path::Path;

use super::{JUDGED, by_rules};

/// The list, as the tree keeps it.
pub(super) const LIST: &str = "harness/scripts/both-moved-by-tests.txt";

/// The folder of the rules that read the package whole, under the
/// harness's: no path in it is a test's to speak for.
const RULES_OWN: &str = "tests/package";

/// The pathspecs that name what `text`, such a list, gives to the
/// tests, but the rules' own folder: none where it names no path,
/// since a pathspec that only leaves out names every other path. Why
/// it is read by nothing, where a pattern of it is no path under the
/// folder.
fn named(text: &str) -> Result<Vec<String>, String> {
    let mut specs: Vec<String> = by_rules::patterns(LIST, text)?
        .into_iter()
        .map(|pattern| format!(":(top,glob){JUDGED}/{pattern}"))
        .collect();
    if !specs.is_empty() {
        specs.push(format!(":(top,exclude){JUDGED}/{RULES_OWN}"));
    }
    Ok(specs)
}

/// The pathspecs that name what `main`'s list gives to the tests that
/// reach a path, in the repository at `repo`: none where main holds
/// no list or it names no path, and why where it wasn't read.
pub(super) fn given(repo: &Path, main: &str) -> Result<Vec<String>, String> {
    by_rules::kept(repo, main, LIST)?.map_or_else(|| Ok(Vec::new()), |text| named(&text))
}

#[cfg(test)]
#[path = "by_tests_tests.rs"]
mod tests;
