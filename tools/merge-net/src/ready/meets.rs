//! A head that meets origin's main at more than one commit is refused
//! before anything else is asked of it.
//!
//! Such a head crosses main: it took main in, and main took in a
//! commit under it, neither by the other's merge. Git here merges the
//! two with no conflict by weighing every commit they meet at, and
//! GitHub has refused such a head as a conflict all the same. Until 16
//! December `ready` said so aside, where a round is asked after
//! (`tools/merge-net/src/earlier/under.rs`), and went on to its yes.
//! That day #13105 had ready's yes and GitHub refused the merge, and
//! #13217 came to its ask in the same shape: each had run its whole
//! gate for a merge that couldn't come, and was gated again once its
//! writer took main in.
//!
//! So the head is refused first, with the one step that mends it:
//! taking origin's main in by one merge leaves the head meeting main
//! at that commit alone.
//!
//! What this gives up is a crossing head GitHub would have merged,
//! which now takes main in and is gated once more. What it leaves is
//! the reading of such a head where a round is asked after, which a
//! head can't change unread and which holds one that pins code,
//! should one come there by another road.
//!
//! A head that meets main once may still be one GitHub won't merge,
//! so GitHub is asked too, as the yes is said (`meets/host.rs`).

pub mod host;

use std::path::Path;

use crate::state::short;

/// What `commit` is refused with where it meets origin's `main` at
/// more than one commit in the repository at `repo`, and nothing
/// where it meets it at one: `Err` where git didn't say, which judges
/// nothing of the head. Two that meet nowhere are left to what merges
/// them to refuse.
pub fn crossing(repo: &Path, commit: &str, main: &str) -> Result<Option<String>, String> {
    let at = short(commit);
    let met = crate::git_at(repo, &["merge-base", "--all", main, commit]).map_err(|why| {
        format!("where {at} meets origin's main couldn't be read ({why}): ask ready again")
    })?;
    let met: Vec<&str> = met.lines().map(short).collect();
    if met.len() < 2 {
        return Ok(None);
    }
    Ok(Some(format!(
        "{at} meets origin's main at {} commits ({}), and GitHub has refused such a head as \
         a conflict where git merges it with none: take origin's main in by one merge, \
         which leaves it meeting main at one commit, push, and ask merge-net ready of that \
         head",
        met.len(),
        met.join(", ")
    )))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::tests::{git_in, scratch};

    /// The commit made of `file` holding `text` where `repo` stands.
    fn wrote(repo: &Path, file: &str, text: &str) -> String {
        fs::write(repo.join(file), text).unwrap();
        git_in(repo, &["add", file]);
        git_in(repo, &["commit", "-qm", file]);
        git_in(repo, &["rev-parse", "HEAD"])
    }

    #[test]
    fn a_head_that_crosses_main_is_refused_until_it_takes_main_in_by_one_merge() {
        let repo = scratch("meets-crossed");
        wrote(&repo, "base", "b\n");
        git_in(&repo, &["checkout", "-q", "-b", "topic"]);
        let under = wrote(&repo, "topic", "t\n");
        git_in(&repo, &["checkout", "-q", "main"]);
        let older = wrote(&repo, "main", "m\n");
        let beside = crossing(&repo, &under, &older);
        // Main takes in the commit under the head, and the head takes
        // in the main before that: neither holds the other's merge.
        git_in(&repo, &["merge", "-q", "--no-ff", "-m", "main's", &under]);
        let main = git_in(&repo, &["rev-parse", "main"]);
        git_in(&repo, &["checkout", "-q", "topic"]);
        git_in(
            &repo,
            &["merge", "-q", "--no-ff", "-m", "the head's", &older],
        );
        let head = git_in(&repo, &["rev-parse", "topic"]);
        let crossed = crossing(&repo, &head, &main);
        git_in(&repo, &["merge", "-q", "--no-ff", "-m", "main in", "main"]);
        let mended = crossing(&repo, &git_in(&repo, &["rev-parse", "topic"]), &main);
        let unread = crossing(&repo, &"0".repeat(40), &main);
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            (beside, mended),
            (Ok(None), Ok(None)),
            "a head that meets main at one commit was refused"
        );
        let told = crossed
            .ok()
            .flatten()
            .expect("a head that meets main at two commits wasn't refused");
        assert!(
            told.starts_with(&format!(
                "{} meets origin's main at 2 commits (",
                short(&head)
            )) && told.contains(short(&under))
                && told.contains(short(&older))
                && told.contains(": take origin's main in by one merge, which leaves it")
                && told.ends_with("push, and ask merge-net ready of that head"),
            "a head that crosses main isn't told where it meets it, or the step that \
             mends it: {told}"
        );
        assert!(
            unread.as_ref().is_err_and(|why| why
                .starts_with("where 000000000000 meets origin's main couldn't be read (")
                && why.ends_with("): ask ready again")),
            "a head git can't read was let by, or refused without why: {unread:?}"
        );
    }
}
