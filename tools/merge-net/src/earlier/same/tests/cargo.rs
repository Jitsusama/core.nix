//! The tests of taking a crate's Cargo tests as tests, which only the
//! crate's own files beside them can tell from code.

use std::{env, fs};

use super::super::*;
use crate::tests::git_in;

// A head moved past its round only by a crate's integration test, or by
// a module of a test module, is read; one moved by a Rust file under a
// tests folder no crate or test module holds is not, as core's planted
// crates aren't, nor one beside a tests.rs no crate holds, as core's own
// rules would be beside a tests.rs at its root.
#[test]
fn a_head_moved_past_its_round_by_cargo_tests_alone_is_read() {
    let repo = env::temp_dir().join(format!("merge-net-cargo-tests-{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    for folder in [
        "relay/tests/deep",
        "relay/src/far/tests",
        "relay/src/near/tests",
        "planted/tests",
        "faked/Cargo.toml",
        "faked/tests",
        "tests/rules",
    ] {
        fs::create_dir_all(repo.join(folder)).unwrap();
    }
    for (file, words) in [
        ("relay/Cargo.toml", "[package]\n"),
        ("relay/src/lib.rs", "pub fn a() {}\n"),
        ("relay/src/far.rs", "mod tests;\n"),
        ("relay/src/far/tests.rs", "mod case;\n"),
        ("relay/src/far/tests/case.rs", "one\n"),
        ("relay/tests/relay.rs", "one\n"),
        ("relay/tests/deep/case.rs", "one\n"),
        ("relay/src/near/tests/x.rs", "one\n"),
        ("planted/tests/lib.rs", "one\n"),
        // A folder named as a crate's file is no crate.
        ("faked/Cargo.toml/x", "one\n"),
        ("faked/tests/lib.rs", "one\n"),
        ("tests.rs", ""),
        ("tests/rules/x.rs", "one\n"),
    ] {
        fs::write(repo.join(file), words).unwrap();
    }
    git_in(&repo, &["init", "-q", "-b", "main"]);
    git_in(&repo, &["add", "."]);
    git_in(&repo, &["commit", "-qm", "base"]);
    let base = git_in(&repo, &["rev-parse", "HEAD"]);
    fs::write(repo.join("relay/src/lib.rs"), "pub fn b() {}\n").unwrap();
    git_in(&repo, &["commit", "-qam", "code"]);
    let reviewed = git_in(&repo, &["rev-parse", "HEAD"]);
    let moved = |file: &str| {
        git_in(&repo, &["checkout", "-q", &reviewed]);
        fs::write(repo.join(file), "one\ntwo\n").unwrap();
        git_in(&repo, &["commit", "-qam", file]);
        git_in(&repo, &["rev-parse", "HEAD"])
    };
    let past = |head: &str| {
        same_or_past_tests(
            &repo,
            (head, &base, &[]),
            vec![reviewed.clone()],
            &HashMap::new(),
        )
    };
    for file in ["relay/tests/relay.rs", "relay/src/far/tests/case.rs"] {
        let head = moved(file);
        assert_eq!(
            past(&head),
            vec![reviewed.clone()],
            "a head moved by {file} was refused"
        );
    }
    let planted = moved("planted/tests/lib.rs");
    assert!(
        past(&planted).is_empty(),
        "a head moved by a planted crate's file was read"
    );
    let rules = moved("tests/rules/x.rs");
    assert!(
        past(&rules).is_empty(),
        "a head moved by a rule beside a tests.rs no crate holds was read"
    );
    a_head_adding_its_own_marker_is_refused(&repo, &reviewed, past);
    each_path_is_taken_as_its_layout_says(&repo, (&base, &planted));
    fs::remove_dir_all(&repo).unwrap();
}

/// A head that adds the marker itself, a test left out of the patch id,
/// can't make the code beside it a test: not beside planted code, which
/// no crate holds, and not inside a crate, where only the rule that the
/// marker stands at both commits refuses it. Each head moves by one
/// marker alone, so each case fails without its own rule.
fn a_head_adding_its_own_marker_is_refused(
    repo: &Path,
    reviewed: &str,
    past: impl Fn(&str) -> Vec<String>,
) {
    let marked = |marker: &str, words: &str, beside: &str| {
        git_in(repo, &["checkout", "-q", reviewed]);
        fs::write(repo.join(marker), words).unwrap();
        fs::write(repo.join(beside), "one\ntwo\n").unwrap();
        git_in(repo, &["add", "."]);
        git_in(repo, &["commit", "-qm", marker]);
        git_in(repo, &["rev-parse", "HEAD"])
    };
    let planted = marked("planted/tests.rs", "", "planted/tests/lib.rs");
    assert!(
        past(&planted).is_empty(),
        "a head that added its own tests.rs beside planted code was read"
    );
    assert!(
        !cargo_test(repo, (reviewed, &planted), "planted/tests/lib.rs"),
        "a marker standing only at the later commit made code a test"
    );
    let near = marked(
        "relay/src/near/tests.rs",
        "mod x;\n",
        "relay/src/near/tests/x.rs",
    );
    assert!(
        past(&near).is_empty(),
        "a head that added its own tests.rs inside a crate was read"
    );
    // It stands for both once it's at both, and at neither commit alone,
    // the earlier included.
    assert!(
        !cargo_test(repo, (reviewed, &near), "relay/src/near/tests/x.rs")
            && !cargo_test(repo, (&near, reviewed), "relay/src/near/tests/x.rs")
            && cargo_test(repo, (&near, &near), "relay/src/near/tests/x.rs"),
        "a test module's marker in a crate counted at one commit, or not at both"
    );
}

/// Each path the repo at `repo` holds at both of `commits`, taken as a
/// Cargo test or not as the case above lays them out.
fn each_path_is_taken_as_its_layout_says(repo: &Path, commits: (&str, &str)) {
    for (path, cargo) in [
        ("relay/tests/relay.rs", true),
        ("relay/tests/deep/case.rs", true),
        ("relay/src/far/tests/case.rs", true),
        ("planted/tests/lib.rs", false),
        ("faked/tests/lib.rs", false),
        ("tests/rules/x.rs", false),
        ("relay/src/lib.rs", false),
        ("relay/tests/relay.txt", false),
        // Only the folder right above a tests folder says what it holds,
        // never one further up.
        ("relay/src/tests/helper.rs", false),
        ("relay/src/far/deep/tests/x.rs", false),
    ] {
        assert_eq!(
            cargo_test(repo, commits, path),
            cargo,
            "{path} was {} as a Cargo test",
            if cargo { "not taken" } else { "taken" }
        );
    }
}

// The tests left out of a change's id are named from the repository's
// top, a crate's own by their whole paths, so a head past its round by
// tests alone is the same change wherever the ask is made.
#[test]
fn tests_are_left_out_of_a_change_wherever_in_the_tree_it_is_asked_of() {
    let repo = env::temp_dir().join(format!("merge-net-tests-below-{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    for folder in ["a", "b", "relay/tests"] {
        fs::create_dir_all(repo.join(folder)).unwrap();
    }
    for (file, words) in [
        ("w", "a\n"),
        ("a/tests.rs", "one\n"),
        ("a/x.test.ts", "one\n"),
        ("a/test_x.py", "one\n"),
        ("b/kept", "one\n"),
        ("relay/Cargo.toml", "[package]\n"),
        ("relay/tests/relay.rs", "one\n"),
    ] {
        fs::write(repo.join(file), words).unwrap();
    }
    git_in(&repo, &["init", "-q", "-b", "main"]);
    git_in(&repo, &["add", "."]);
    git_in(&repo, &["commit", "-qm", "base"]);
    let base = git_in(&repo, &["rev-parse", "HEAD"]);
    let moved = |files: &[&str]| {
        for file in files {
            fs::write(repo.join(file), "one\ntwo\n").unwrap();
        }
        git_in(&repo, &["commit", "-qam", "moved"]);
        git_in(&repo, &["rev-parse", "HEAD"])
    };
    let read = moved(&["w"]);
    let named = moved(&["a/tests.rs"]);
    let scripts = moved(&["a/x.test.ts"]);
    let pythons = moved(&["a/test_x.py"]);
    let cargos = moved(&["relay/tests/relay.rs"]);
    let below = repo.join("b");
    let ids = [
        untested_patch_id(&repo, &base, &read),
        untested_patch_id(&repo, &base, &cargos),
        untested_patch_id(&below, &base, &named),
        untested_patch_id(&below, &base, &scripts),
        untested_patch_id(&below, &base, &pythons),
        untested_patch_id(&below, &base, &cargos),
    ];
    fs::remove_dir_all(&repo).unwrap();
    assert!(
        ids[0].is_some() && ids.iter().all(|id| *id == ids[0]),
        "a head past its round by a test named so, or by a crate's own, isn't the \
         change its round read at the top, or isn't below it: {ids:?}"
    );
}
