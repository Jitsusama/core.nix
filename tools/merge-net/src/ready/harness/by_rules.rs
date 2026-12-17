//! The paths of the harness that main gives to the rules alone where
//! main and a head both moved them.
//!
//! A merged run weighs the folder git makes of main and a head only
//! where the two moved no path of it both (`merged.rs`), since which
//! gate judged the file that lands is then no longer said by its
//! path. Some files no gate judges by their lines: a list two heads
//! each add a line to, a folder's note, a row of data, each held by a
//! rule that reads the folder whole, which the merged run runs over
//! what git made. Main names such paths in
//! `scripts/both-moved-by-rules.txt` among its gate's scripts, one
//! pattern a line, each a path under `harness/`, a blank line and one
//! opening `#` passed over. A path so named is left out of what both
//! moved and of what stands as neither left it.
//!
//! The list is main's and never the head's, so a head gives no file
//! of its own to the rules. Each pattern is handed to git as a
//! pathspec of its glob kind, where `*` stops at a slash and `**/`
//! crosses them, so no reading here decides what one names. A pattern
//! that could name a path beside the folder, or carry a pathspec's
//! own magic, makes the whole list unread, and the head is told which.
//! A main that holds no list gives nothing, and a head is then told
//! what it was before there was one.

use std::path::Path;

use super::JUDGED;

/// The list, as the tree keeps it.
pub(super) const LIST: &str = "harness/scripts/both-moved-by-rules.txt";

/// Whether `pattern` could name a path beside the harness's folder,
/// or be read by git as more than a path: one from the top, one that
/// opens a pathspec's magic, or one that climbs.
fn outside(pattern: &str) -> bool {
    pattern.starts_with(['/', ':', '!', '^']) || pattern.split('/').any(|part| part == "..")
}

/// The pathspecs that leave out what `text`, such a list, names: why
/// it is read by nothing, where a pattern of it is no path under the
/// folder.
pub(super) fn left_out(text: &str) -> Result<Vec<String>, String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|pattern| {
            if outside(pattern) {
                return Err(format!(
                    "origin's main's {LIST} holds the pattern {}, which is no path under \
                     {JUDGED}/, so the list is read by nothing",
                    super::super::plainly(pattern)
                ));
            }
            Ok(format!(":(top,exclude,glob){JUDGED}/{pattern}"))
        })
        .collect()
}

/// The pathspecs that leave out what `main`'s list gives to the rules
/// alone, in the repository at `repo`: none where main holds no list,
/// and why where it wasn't read.
pub(super) fn given(repo: &Path, main: &str) -> Result<Vec<String>, String> {
    let unread = |why: String| format!("git didn't say what one would: {why}");
    let Some(id) = super::merged::kept_at(repo, main, LIST).map_err(unread)? else {
        return Ok(Vec::new());
    };
    left_out(&crate::said_at(repo, &["cat-file", "blob", &id]).map_err(unread)?)
}
