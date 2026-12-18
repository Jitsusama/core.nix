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
//! moved and of what stands as neither left it. It is left out too of
//! what lets a run made with an older main go, where main moved it
//! again since and the head moved it as well: no rules ran over what
//! git makes of those two, which the head is told (`merged.rs`).
//!
//! The list is main's and never the head's, so a head gives no file
//! of its own to the rules. Each pattern is handed to git as a
//! pathspec of its glob kind, where `*` stops at a slash and `**/`
//! crosses them, so no reading here decides what one names. A pattern
//! that could name a path beside the folder, or carry a pathspec's
//! own magic, makes the whole list unread, and the head is told which.
//! A main that holds no list gives nothing, and a head is then told
//! what it was before there was one.
//!
//! Main keeps a second list beside it, of the paths the tests that
//! reach them speak for (`by_tests.rs`), and both are read here, by
//! [`patterns`] and [`kept`], so no line means one thing in one list
//! and another in the other.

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

/// The patterns `text` names, the text of the list main keeps at
/// `list`: why the list is read by nothing, where a pattern of it is
/// no path under the folder.
pub(super) fn patterns<'a>(list: &str, text: &'a str) -> Result<Vec<&'a str>, String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|pattern| {
            if outside(pattern) {
                return Err(format!(
                    "origin's main's {list} holds the pattern {}, which is no path under \
                     {JUDGED}/, so the list is read by nothing",
                    super::super::plainly(pattern)
                ));
            }
            Ok(pattern)
        })
        .collect()
}

/// The text of the list `main` keeps at `list`, in the repository at
/// `repo`: none where main holds no such list, and why where it
/// wasn't read.
pub(super) fn kept(repo: &Path, main: &str, list: &str) -> Result<Option<String>, String> {
    let unread = |why: String| format!("git didn't say what one would: {why}");
    let Some(id) = super::merged::kept_at(repo, main, list).map_err(unread)? else {
        return Ok(None);
    };
    crate::said_at(repo, &["cat-file", "blob", &id])
        .map(Some)
        .map_err(unread)
}

/// The pathspecs that leave out what `main`'s list gives to the rules
/// alone, in the repository at `repo`: none where main holds no list,
/// and why where it wasn't read.
pub(super) fn given(repo: &Path, main: &str) -> Result<Vec<String>, String> {
    let Some(text) = kept(repo, main, LIST)? else {
        return Ok(Vec::new());
    };
    Ok(patterns(LIST, &text)?
        .into_iter()
        .map(|pattern| format!(":(top,exclude,glob){JUDGED}/{pattern}"))
        .collect())
}
