//! The one way this program starts git, so what git answers doesn't
//! turn on its asker's config.
//!
//! With `diff.relative` set, a diff asked below the repository's top
//! names only the files under that folder, from there. A kept weighing
//! asked so said main had moved nothing (`ready/weighed.rs`), and the
//! id two commits are told as the same change by was cut from the
//! files under the folder alone, so two changes alike there read as
//! one. Each git was started where it was needed, and the setting was
//! turned off in one of them.

use std::process::Command;

/// Git, set to name a diff's files from the repository's top whatever
/// its asker's config says.
pub fn git() -> Command {
    let mut git = Command::new("git");
    git.args(["-c", "diff.relative=false"]);
    git
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::tests::git_in;

    #[test]
    fn a_change_has_one_id_wherever_in_the_tree_it_is_asked_of_whatever_diff_relative_says() {
        let repo = std::env::temp_dir().join(format!("merge-net-gits-{}", std::process::id()));
        let _ = fs::remove_dir_all(&repo);
        for folder in ["a", "b"] {
            fs::create_dir_all(repo.join(folder)).unwrap();
        }
        git_in(&repo, &["init", "-q", "-b", "main"]);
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
            crate::patch_id(&repo, &base, &one),
            crate::patch_id(&below, &base, &one),
            crate::patch_id(&below, &base, &other),
        ];
        fs::remove_dir_all(&repo).unwrap();
        assert!(
            ids[0].is_some() && ids[0] == ids[1] && ids[1] != ids[2],
            "a change's id asked below the top isn't the one asked at the top, or two \
             changes alike under that folder alone have one id: {ids:?}"
        );
    }
}
