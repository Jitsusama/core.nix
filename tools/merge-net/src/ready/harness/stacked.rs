//! A pass made early, over an older main, stands once main holds what
//! lay under the head.
//!
//! A head cut on another that is not yet main is gated against the
//! main of then. Once the head under it lands, main's `harness/` is no
//! longer that base's, though every move of it is one the head holds
//! and its gate ran: the head left main at the landed head, and main's
//! folder is that commit's still, which is asked before any pass is
//! read. What such a pass never met is main's own copies of what the
//! gate judges by: its scripts, its counting rules and their lists.
//! Main names them, a path a line as git reads a glob from the top of
//! the tree, in `judged-by-main.txt` among the harness's scripts; a
//! line opening `#` is a comment and a blank one is passed over.
//!
//! The pass stands where the base is a commit the head left main at
//! or before, its log says its run held nothing against the base, and
//! main has moved none of those paths nor the list since. The log's
//! line is asked for since a gate excuses a failure the base's own
//! checkout shares, and an older main may share one that the head
//! under this one mended.
//!
//! The list is read from origin's main, never from the head. A main
//! with no list lets no such pass stand and says nothing of one, and
//! one whose list names no path lets none stand either.

use std::path::Path;

use super::{Based, JUDGED, merged};
use crate::state::short;

/// The list of what the harness's gate judges by main's own copy, as
/// the tree keeps it.
const LIST: &str = "harness/scripts/judged-by-main.txt";

/// The line a gate writes in its log where its run held nothing
/// against the base it judged the head beside, whole: its run never
/// checked the base out, so excused nothing by it.
pub(super) const UNHELD: &str = "held against the base: nothing";

/// The paths `text`, main's list, names.
pub(super) fn listed(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// What origin's `main` has moved since `base` of the `paths` its
/// list names, and of the list, in the repository at `repo`, in
/// order.
fn judges_moved(
    repo: &Path,
    base: &str,
    main: &str,
    paths: &[&str],
) -> Result<Vec<String>, String> {
    let named = [format!(":(top){LIST}")]
        .into_iter()
        .chain(paths.iter().map(|path| format!(":(top,glob){path}")));
    let asked: Vec<String> = [
        "diff",
        "--name-only",
        "--no-renames",
        "-z",
        base,
        main,
        "--",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain(named)
    .collect();
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    let mut moved: Vec<String> = crate::gits::names(repo, &asked)?.into_iter().collect();
    moved.sort_unstable();
    Ok(moved)
}

/// How a pass over `based`, a base whose `harness` main no longer has,
/// stands all the same for `commit` on `main` in the repository at
/// `repo`: nothing where main keeps no list, so offers no such
/// reading, and why not where it keeps one.
pub(super) fn stands(
    repo: &Path,
    based: &Based,
    main: &str,
    commit: &str,
) -> Result<String, Option<String>> {
    let unread =
        |what: &'static str| move |why: String| Some(format!("git didn't say {what}: {why}"));
    let held = merged::kept_at(repo, main, LIST).map_err(unread(
        "whether origin's main keeps a list of what its gate judges by",
    ))?;
    let Some(list) = held else {
        return Err(None);
    };
    let text = crate::said_at(repo, &["cat-file", "blob", &list])
        .map_err(unread("what origin's main's list holds"))?;
    let paths = listed(&text);
    if paths.is_empty() {
        return Err(Some(format!("origin's main's {LIST} names no path")));
    }
    let base = based.name;
    let left = crate::git_at(repo, &["merge-base", main, commit])
        .map_err(unread("where the head left origin's main"))?;
    if crate::git_at(repo, &["merge-base", "--is-ancestor", base, &left]).is_err() {
        return Err(Some(format!(
            "{} is no commit the head left origin's main at or before",
            short(base)
        )));
    }
    if !based.unheld {
        return Err(Some(format!(
            "its log holds no line «{UNHELD}», so its run may have excused a failure {} \
             shares and origin's main has mended",
            short(base)
        )));
    }
    let moved = judges_moved(repo, base, main, &paths)
        .map_err(unread("what origin's main moved of its list"))?;
    if let Some(such) = moved.first() {
        return Err(Some(format!(
            "origin's main has moved {} path(s) its gate judges by main's own copy ({LIST}) \
             since {}, such as {}",
            moved.len(),
            short(base),
            super::super::plainly(such)
        )));
    }
    Ok(format!(
        "over {}, an older main, since which origin's main has moved nothing its gate \
         judges by main's own copy ({LIST}), every move of {JUDGED}/ since being one the \
         head holds; its run held nothing against that base",
        short(base)
    ))
}

#[cfg(test)]
#[path = "stacked_tests.rs"]
mod tests;
