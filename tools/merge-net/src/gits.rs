//! The one way this program starts git, and the id it tells two
//! commits to be the same change by, so neither turns on its asker's
//! config, environment or folder.
//!
//! With `diff.relative` set, a diff asked below the repository's top
//! names only the files under that folder, from there. A kept weighing
//! asked so said main had moved nothing (`ready/weighed.rs`), and the
//! id two commits are told as the same change by was cut from the
//! files under the folder alone, so two changes alike there read as
//! one. Each git was started where it was needed, and the setting was
//! turned off in one of them.
//!
//! The id was read loosely in two more ways, found by the round on
//! that mend. Its diff went through whatever `textconv` or external
//! diff the asker's config names, so two changes a lossy filter shows
//! alike had one id. And it was taken `--stable`, which drops
//! whitespace: a head amended by whitespace alone, which is code
//! inside a string and in Python or YAML, was the change its earlier
//! run passed. So the diff names its own shape and the id is read
//! verbatim, as a review's already was (`earlier/same.rs`).
//!
//! Two gits are started elsewhere, and neither reads a diff:
//! crate-reach's search for manifests and the build script's hash.

use std::path::Path;
use std::process::{Command, Stdio};

/// Git, set to name a diff's files from the repository's top whatever
/// its asker's config says, and to answer for the folder it is sent
/// to: run under a hook, git names its own repository in these
/// variables, and a git sent elsewhere would answer for that one.
pub fn git() -> Command {
    let mut git = Command::new("git");
    git.args(["-c", "diff.relative=false"]);
    for named in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        git.env_remove(named);
    }
    git
}

/// The shape of the diff a pass's id is read from: no lines of
/// context, and nothing of the asker's colour, external diff or
/// `textconv`.
const PASS_SHAPE: [&str; 4] = [
    "--unified=0",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
];

/// The patch id of the change from `base` to `head`, in the repo at
/// `repo`, which stays the same when a rebase moves the change without
/// changing it. The diff carries no lines of context: with git's three, a
/// rebase over a commit that edits only the lines beside the change gave
/// it a new id, as happened to #2504 in a busy words.json, so its earlier
/// run stopped counting. What main moved in the change's files is caught
/// by the files it shares, not by the id.
pub fn patch_id(repo: &Path, base: &str, head: &str) -> Option<String> {
    // Verbatim ids are stable ones too; git takes only one of the two.
    patch_of(repo, (base, head), &PASS_SHAPE, "--verbatim", &[])
}

/// The id `git patch-id` gives, taken `kind`, of the diff from `base` to
/// `head` with `options`, over the `paths` named, or every path when none
/// are.
pub fn patch_of(
    repo: &Path,
    (base, head): (&str, &str),
    options: &[&str],
    kind: &str,
    paths: &[&str],
) -> Option<String> {
    let diff = git()
        .arg("-C")
        .arg(repo)
        .arg("diff")
        .args(options)
        .args([base, head, "--"])
        .args(paths)
        .output()
        .ok()
        .filter(|ran| ran.status.success())?
        .stdout;
    let mut id = git()
        .arg("-C")
        .arg(repo)
        .args(["patch-id", kind])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    {
        use std::io::Write;
        id.stdin.take()?.write_all(&diff).ok()?;
    }
    let said = id.wait_with_output().ok()?;
    String::from_utf8_lossy(&said.stdout)
        .split_whitespace()
        .next()
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::tests::{commit, git_in};

    /// An empty repository in a folder of the temporary one named for
    /// `name`, on main.
    fn scratch(name: &str) -> PathBuf {
        let repo = std::env::temp_dir().join(format!("merge-net-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&repo);
        fs::create_dir_all(&repo).unwrap();
        git_in(&repo, &["init", "-q", "-b", "main"]);
        repo
    }

    #[test]
    fn a_change_has_one_id_wherever_in_the_tree_it_is_asked_of_whatever_diff_relative_says() {
        let repo = scratch("gits");
        for folder in ["a", "b"] {
            fs::create_dir_all(repo.join(folder)).unwrap();
        }
        git_in(&repo, &["config", "diff.relative", "true"]);
        let commit = |words: [&str; 2]| {
            fs::write(repo.join("a/x"), words[0]).unwrap();
            fs::write(repo.join("b/y"), words[1]).unwrap();
            git_in(&repo, &["add", "-A"]);
            git_in(&repo, &["commit", "-qm", "moved"]);
            git_in(&repo, &["rev-parse", "HEAD"])
        };
        let base = commit(["a's\n", "b's\n"]);
        let one = commit(["one's\n", "moved\n"]);
        git_in(&repo, &["checkout", "-q", "--detach", &base]);
        let other = commit(["another's\n", "moved\n"]);
        let below = repo.join("b");
        let ids = [
            patch_id(&repo, &base, &one),
            patch_id(&below, &base, &one),
            patch_id(&below, &base, &other),
        ];
        let commits = std::slice::from_ref(&one);
        let changed = |from: &Path| crate::logged(from, commits, &["--format=", "--name-only"]);
        let names = [changed(&repo), changed(&below)];
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            ids.iter().all(Option::is_some) && ids[0] == ids[1] && ids[1] != ids[2],
            "a change's id asked below the top isn't the one asked at the top, or two \
             changes alike under that folder alone have one id: {ids:?}"
        );
        assert!(
            names[0]
                .as_deref()
                .is_some_and(|names| names.contains("a/x"))
                && names[0] == names[1],
            "the files a commit changed aren't named from the top where they are asked \
             for below it: {names:?}"
        );
    }

    #[test]
    fn a_change_rebased_over_an_edit_beside_it_keeps_its_id_and_one_of_whitespace_is_another() {
        let repo = scratch("patch");
        fs::write(repo.join("w"), "a\nb\nc\nd\ne\n").unwrap();
        git_in(&repo, &["add", "w"]);
        git_in(&repo, &["commit", "-qm", "w"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        let change = commit(&repo, "a\nb\nC\nd\ne\n");
        git_in(&repo, &["checkout", "-q", &base]);
        let spaced = commit(&repo, "a\nb\n  C\nd\ne\n");
        git_in(&repo, &["checkout", "-q", &base]);
        let moved = commit(&repo, "a\nB\nc\nd\ne\n");
        let rebased = commit(&repo, "a\nB\nC\nd\ne\n");
        let other = commit(&repo, "a\nB\nc\nD\ne\n");
        let id = patch_id(&repo, &base, &change);
        let ids = [
            patch_id(&repo, &moved, &rebased),
            patch_id(&repo, &rebased, &other),
            patch_id(&repo, &base, &spaced),
        ];
        fs::remove_dir_all(&repo).unwrap();
        assert!(id.is_some(), "git gave the change no id");
        assert_eq!(
            id, ids[0],
            "main's edit beside the change leaves it the same change"
        );
        assert_ne!(id, ids[1], "a change of other lines is another change");
        assert_ne!(
            id, ids[2],
            "a change that differs by whitespace alone is another change"
        );
    }

    #[test]
    fn a_change_is_told_by_its_own_bytes_whatever_filter_its_asker_reads_diffs_through() {
        // The filter shows a file as its count of lines, so two files
        // of as many lines read alike through it.
        let repo = scratch("textconv");
        git_in(&repo, &["config", "diff.count.textconv", "wc -l <"]);
        fs::create_dir_all(repo.join(".git/info")).unwrap();
        fs::write(repo.join(".git/info/attributes"), "* diff=count\n").unwrap();
        fs::write(repo.join("w"), "a\n").unwrap();
        git_in(&repo, &["add", "w"]);
        git_in(&repo, &["commit", "-qm", "w"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        let one = commit(&repo, "a\none\n");
        git_in(&repo, &["checkout", "-q", &base]);
        let other = commit(&repo, "a\nother\n");
        let ids = [patch_id(&repo, &base, &one), patch_id(&repo, &base, &other)];
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            ids[0].is_some() && ids[1].is_some() && ids[0] != ids[1],
            "two changes a filter of the asker's shows alike have one id, or none: {ids:?}"
        );
    }

    #[test]
    fn a_git_started_under_a_hook_answers_for_the_folder_it_is_sent_to() {
        let git = git();
        let unset: Vec<String> = git
            .get_envs()
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            unset,
            ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"],
            "a git started here still takes its repository from a hook's environment"
        );
    }
}
