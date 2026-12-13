//! When a merge's last commit was made, read from repositories whose
//! commits a rebase kept or whose pull took the line in.

use super::*;

/// The time each merge of `checkout`'s main since its start was read as
/// written and as landed, in seconds after `START`, newest first.
fn times(checkout: &std::path::Path) -> Vec<(i64, i64)> {
    let checkout = checkout.to_str().expect("the folder's path isn't text");
    merged(checkout, "main", START + 1_500, 0, 0)
        .expect("the merges weren't read")
        .iter()
        .map(|change| (change.written - START, change.landed - START))
        .collect()
}

#[test]
fn a_commit_kept_through_a_rebase_is_timed_from_when_it_was_made_anew() {
    let folder = tempfile::tempdir().expect("no folder for the repository");
    let path = folder.path();
    let empty = ["commit", "-q", "--allow-empty", "-m"];
    commit_at(path, 1_000, &["init", "-q", "-b", "main"]);
    commit_at(path, 1_000, &[empty.as_slice(), &["start"]].concat());
    commit_at(path, 4_000, &["checkout", "-q", "-b", "change"]);
    // Written at 2,000 and replayed onto the line at 4,000, as a rebase
    // leaves it: its author's time kept, its own made anew.
    let replayed = [empty.as_slice(), &["an edit a rebase kept"]].concat();
    commit_between(path, 2_000, 4_000, &replayed);
    commit_at(path, 4_100, &["checkout", "-q", "main"]);
    let merge = ["merge", "-q", "--no-ff", "-m", "Merge change", "change"];
    commit_at(path, 4_500, &merge);
    assert_eq!(
        times(path),
        [(4_000, 4_500)],
        "a commit a rebase kept was timed from when it was first written, so the time it \
         sat written read as a wait to merge"
    );
}

#[test]
fn a_pull_that_took_the_line_in_is_timed_from_its_own_last_commit() {
    let folder = tempfile::tempdir().expect("no folder for the repository");
    let path = folder.path();
    let empty = ["commit", "-q", "--allow-empty", "-m"];
    let merge = ["merge", "-q", "--no-ff", "-m"];
    commit_at(path, 1_000, &["init", "-q", "-b", "main"]);
    commit_at(path, 1_000, &[empty.as_slice(), &["start"]].concat());
    // A pull's one edit, then main moved under it and the pull took main
    // in, as a gate does before it runs.
    commit_at(path, 2_000, &["checkout", "-q", "-b", "pull"]);
    commit_at(path, 2_000, &[empty.as_slice(), &["an edit"]].concat());
    commit_at(path, 2_200, &["checkout", "-q", "main"]);
    commit_at(path, 2_200, &[empty.as_slice(), &["meanwhile"]].concat());
    commit_at(path, 2_300, &["checkout", "-q", "pull"]);
    commit_at(
        path,
        2_300,
        &[merge.as_slice(), &["Take main in", "main"]].concat(),
    );
    commit_at(path, 2_400, &["checkout", "-q", "main"]);
    commit_at(
        path,
        2_400,
        &[merge.as_slice(), &["Merge pull", "pull"]].concat(),
    );
    // One that brought nothing but its taking of main in.
    commit_at(path, 2_900, &["checkout", "-q", "-b", "only"]);
    commit_at(path, 2_950, &["checkout", "-q", "main"]);
    commit_at(path, 2_950, &[empty.as_slice(), &["main moves"]].concat());
    commit_at(path, 3_100, &["checkout", "-q", "only"]);
    commit_at(
        path,
        3_100,
        &[merge.as_slice(), &["Take main in", "main"]].concat(),
    );
    commit_at(path, 3_200, &["checkout", "-q", "main"]);
    commit_at(
        path,
        3_200,
        &[merge.as_slice(), &["Merge only", "only"]].concat(),
    );
    assert_eq!(
        times(path),
        [(3_100, 3_200), (2_000, 2_400)],
        "a pull that took main in wasn't timed from its own last commit, hiding its wait \
         before that, or one that brought only a merge wasn't timed from the merge"
    );
}
