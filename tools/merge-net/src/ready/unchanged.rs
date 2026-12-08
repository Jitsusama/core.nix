//! A head that changes no file.
//!
//! On 8 December #8769's head was a merge whose tree was its merge
//! base's, a commit main already held. Its gate passed in 0.2 s with
//! nothing to build, and `ready` then refused it as never gated: a
//! change with no diff has no patch id, so no run was matched to it,
//! its own included (`earlier/mod.rs`). Merging such a head makes
//! main's own tree, so its own run, which built nothing, is its pass,
//! and what is left of it to judge is its own steps and main itself.

use std::path::Path;
use std::process::{Command, ExitCode};

use crate::state::State;

/// The tree `rev` holds in the repository at `folder`, where git says.
fn tree_of(folder: &Path, rev: &str) -> Option<String> {
    let said = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(["rev-parse", "--verify", "--quiet"])
        .arg(format!("{rev}^{{tree}}"))
        .output()
        .ok()?;
    let tree = String::from_utf8_lossy(&said.stdout).trim().to_owned();
    (said.status.success() && !tree.is_empty()).then_some(tree)
}

/// Whether merging `commit` into `main`, in the repository at
/// `folder`, makes the tree `main` holds. A merge that conflicts, or
/// that git couldn't make, makes no tree and so not main's.
fn lands_as_mains(folder: &Path, main: &str, commit: &str) -> bool {
    let lands = crate::earlier::merged_tree(folder, main, commit);
    lands.is_some() && lands == tree_of(folder, main)
}

/// What `ready` says of a head that `stands` so against main and
/// changed these `files` since it left it, where it changed none, a
/// changed-checks run passed at it (`gated`) and merging it makes
/// main's own tree (`same`); nothing of any other head. The run is
/// asked for all the same: it took a fifth of a second, and a head
/// nobody ran anything at is its writer's to gate.
fn said(
    stands: &str,
    files: &[String],
    gated: &dyn Fn() -> bool,
    same: &dyn Fn() -> bool,
) -> Option<String> {
    (files.is_empty() && gated() && same()).then(|| {
        format!(
            "ready: {stands} and it changes no file, so it lands as origin's main's own tree; \
             changed-checks passed at it with nothing to build"
        )
    })
}

/// What `ready` answers for `commit`, which no run of its change is
/// matched to: what `passes` makes of the line `said` gives where it
/// changes no file, and else the refusal of a head never gated.
pub fn or_ungated(
    commit: &str,
    main: &str,
    stands: &str,
    files: &[String],
    on_main: &dyn Fn(&str) -> bool,
    passes: &dyn Fn(&str) -> ExitCode,
) -> ExitCode {
    let gated = || super::built_there(&super::record(commit), on_main);
    let same = || lands_as_mains(Path::new("."), main, commit);
    if let Some(said) = said(stands, files, &gated, &same) {
        return passes(&said);
    }
    let root = State::from_env().root;
    eprintln!("merge-net: {}", super::passes::ungated(&root, commit));
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready::merged::tests::apart;
    use crate::tests::git_in;

    #[test]
    fn a_head_that_changes_no_file_lands_as_mains_own_tree() {
        // 8 December, #8769: a merge whose tree was its merge base's.
        let (repo, main, head) = apart("unchanged", ("m", "main's\n"), ("h", "the head's\n"));
        let base = git_in(&repo, &["merge-base", &main, &head]);
        git_in(&repo, &["checkout", "-q", "-b", "empty", &base]);
        git_in(&repo, &["commit", "-q", "--allow-empty", "-m", "nothing"]);
        let empty = git_in(&repo, &["rev-parse", "HEAD"]);
        assert_eq!(
            (
                lands_as_mains(&repo, &main, &empty),
                lands_as_mains(&repo, &main, &head),
                lands_as_mains(&repo, &main, "no-such-commit"),
                lands_as_mains(&repo, "no-such-main", &empty),
            ),
            (true, false, false, false),
            "a head with no change of its own didn't land as main's tree, or a head with \
             one, or one git couldn't merge, did"
        );
    }

    #[test]
    fn only_a_gated_head_that_changes_no_file_and_lands_as_main_passes_so() {
        let stands = "abc is behind origin's main, def, and merges as it stands,";
        let moved = ["a-file".to_owned()];
        let (yes, no): (&dyn Fn() -> bool, &dyn Fn() -> bool) = (&|| true, &|| false);
        let line = "ready: abc is behind origin's main, def, and merges as it stands, and it \
                    changes no file, so it lands as origin's main's own tree; changed-checks \
                    passed at it with nothing to build";
        for (files, gated, same, says) in [
            (&[][..], yes, yes, Some(line.to_owned())),
            (&moved[..], yes, yes, None),
            (&[][..], no, yes, None),
            (&[][..], yes, no, None),
        ] {
            assert_eq!(
                said(stands, files, gated, same),
                says,
                "wrongly said of a head that changed {files:?}"
            );
        }
    }
}
