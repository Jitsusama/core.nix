//! What is left to the writers' gate, case by case, with git asked of
//! nothing: the list's names, the paths and lines that keep a check
//! built here, and the words said either way.

use std::sync::OnceLock;

use super::net::Net;
use super::{Gate, Left, conditioned, named, said_kept, said_left, unspoken, weighed};

/// The three names a list of the crate's own holds in these cases.
const THREE: [&str; 3] = ["tests-as-shipped", "tests-in-dev", "tests-static"];

/// What a list at a base names, with `gate` already asked of git.
fn left(gate: Gate) -> Left<'static> {
    Left {
        root: "/none",
        base: "base",
        commit: Some("0123456789abcdef0123"),
        names: THREE.iter().map(|&name| name.to_owned()).collect(),
        gate: OnceLock::from(gate),
        net: Net::none(),
    }
}

/// A change's lines that must not be asked for.
fn unasked() -> Result<String, String> {
    panic!("the change's lines were asked for, which only a change of the crate alone needs")
}

#[test]
fn a_list_left_to_the_gate_names_a_check_a_line_past_comments_and_blanks() {
    let text = "# why\n\n  tests-in-dev  \n#tests-static\ntests-as-shipped\n";
    assert_eq!(
        named(text),
        ["tests-in-dev", "tests-as-shipped"],
        "each line that is no comment and not blank is a name, trimmed"
    );
    assert!(
        named("# only words\n").is_empty(),
        "a list of comments alone names nothing"
    );
}

#[test]
fn a_path_outside_the_crate_or_one_that_says_how_it_builds_is_unspoken_for() {
    let spoken = ["mycelium/src/node/mod.rs", "mycelium/tests/ties.rs"];
    assert_eq!(
        unspoken(&spoken),
        None,
        "the crate's own source and tests are what the gate runs"
    );
    for file in [
        "flake.lock",
        "modules/mycelium/callers.nix",
        "mycelium/Cargo.toml",
        "mycelium/Cargo.lock",
        "mycelium/kit/Cargo.toml",
        "mycelium/build.rs",
        "mycelium/rust-toolchain.toml",
        "mycelium/nix/checks.nix",
        "mycelium/nix/tree.sh",
        "mycelium/checks.nix",
        "mycelium/.cargo/config.toml",
    ] {
        assert_eq!(
            unspoken(&[spoken[0], file]),
            Some(file),
            "{file} can make a check build what the gate didn't"
        );
    }
}

#[test]
fn a_cfg_line_added_or_removed_is_found_with_its_file_and_one_for_tests_alone_is_not() {
    let plain = "diff --git a/mycelium/src/a.rs b/mycelium/src/a.rs\n\
                 --- a/mycelium/src/a.rs\n+++ b/mycelium/src/a.rs\n@@ -1 +1,3 @@\n\
                 -fn old() {}\n+#[cfg(test)]\n+mod tests;\n+    #[cfg(test)]\n";
    assert_eq!(
        conditioned(plain),
        None,
        "a line that is #[cfg(test)] alone is read alike by the gate and each check"
    );
    for line in [
        "+#[cfg(target_env = \"musl\")]",
        "-#[cfg(debug_assertions)]",
        "+    if cfg!(debug_assertions) {",
        "+#[cfg_attr(test, allow(dead_code))]",
        "+#![cfg(unix)]",
        "+#[cfg(all(test, target_os = \"linux\"))]",
    ] {
        let diff = format!(
            "{plain}diff --git a/mycelium/src/b.rs b/mycelium/src/b.rs\n\
                            --- a/mycelium/src/b.rs\n+++ b/mycelium/src/b.rs\n@@ -4 +4 @@\n{line}\n"
        );
        assert_eq!(
            conditioned(&diff),
            Some("mycelium/src/b.rs"),
            "{line} is a line of conditional compilation, in the second file"
        );
    }
}

#[test]
fn a_diffs_header_is_no_line_of_the_change_and_a_line_like_one_past_a_hunk_is() {
    let headers = "diff --git a/mycelium/src/cfg(x).rs b/mycelium/src/cfg(x).rs\n\
                   --- a/mycelium/src/cfg(x).rs\n+++ b/mycelium/src/cfg(x).rs\n@@ -1 +1 @@\n\
                   -a\n+b\n";
    assert_eq!(
        conditioned(headers),
        None,
        "a file's name in a header is no line the change adds or removes"
    );
    let removed = "diff --git a/mycelium/src/gone.rs b/mycelium/src/gone.rs\n\
                   deleted file mode 100644\n--- a/mycelium/src/gone.rs\n+++ /dev/null\n\
                   @@ -1,2 +0,0 @@\n--- cfg(unix) --\n-fn gone() {}\n";
    assert_eq!(
        conditioned(removed),
        Some("mycelium/src/gone.rs"),
        "past a hunk's opening a line opening --- is one removed, of the file removed"
    );
}

#[test]
fn the_gate_is_unasked_of_a_change_outside_the_crate_and_keeps_one_no_commit_holds() {
    assert_eq!(
        weighed(&["flake.lock", "docs/net.md"], Some("0123"), unasked),
        Gate::Unasked,
        "a change that moves nothing under mycelium/ has no writers' gate"
    );
    assert_eq!(
        weighed(&["mycelium/src/a.rs"], None, unasked),
        Gate::Keeps("the tree holds changes no commit does".to_owned()),
        "the gate runs at a commit, so a tree that is none is spoken for by no run"
    );
}

#[test]
fn the_gate_keeps_a_change_by_its_first_unspoken_path_or_cfg_line_and_speaks_for_the_rest() {
    assert_eq!(
        weighed(
            &["mycelium/src/a.rs", "mycelium/Cargo.lock", "flake.nix"],
            Some("0123"),
            unasked
        ),
        Gate::Keeps("the change moves mycelium/Cargo.lock".to_owned()),
        "the first path the gate doesn't speak for is named, and no line is asked for"
    );
    let lines = "diff --git a/mycelium/src/a.rs b/mycelium/src/a.rs\n\
                 --- a/mycelium/src/a.rs\n+++ b/mycelium/src/a.rs\n@@ -1 +1 @@\n";
    assert_eq!(
        weighed(&["mycelium/src/a.rs"], Some("0123"), || Ok(format!(
            "{lines}+#[cfg(unix)]\n"
        ))),
        Gate::Keeps("the change moves a cfg line in mycelium/src/a.rs".to_owned()),
        "a cfg line keeps the checks built here, and names its file"
    );
    assert_eq!(
        weighed(&["mycelium/src/a.rs"], Some("0123"), || Err(
            "it ended 128".to_owned()
        )),
        Gate::Keeps("git couldn't give the change's lines: it ended 128".to_owned()),
        "lines that can't be read are taken for none read, and the checks are built"
    );
    assert_eq!(
        weighed(&["mycelium/src/a.rs"], Some("0123456789abcdef0123"), || Ok(
            format!("{lines}+fn new() {{}}\n")
        )),
        Gate::Speaks("0123456789ab".to_owned()),
        "a change of the crate's own lines alone is the gate's, at its commit said short"
    );
}

#[test]
fn what_is_left_to_the_gate_is_said_in_the_words_a_landing_line_quotes() {
    assert_eq!(
        said_left(&THREE, "0123456789ab"),
        "left to the writers' gate: tests-as-shipped, tests-in-dev, tests-static; this change \
         moves only mycelium/, and no manifest, lock, mycelium/nix/ or cfg line, so that \
         gate's run of the library at 0123456789ab speaks for them before the merge, and they \
         are built on the merge after it",
        "the line names each check left and the commit the gate ran"
    );
    assert_eq!(
        said_left(&THREE[..1], "0123456789ab"),
        "left to the writers' gate: tests-as-shipped; this change moves only mycelium/, and \
         no manifest, lock, mycelium/nix/ or cfg line, so that gate's run of the library at \
         0123456789ab speaks for it before the merge, and it is built on the merge after it",
        "one check left is said as one"
    );
    assert_eq!(
        said_kept(&THREE[1..], "the change moves flake.lock"),
        "tests-in-dev, tests-static are built here, not left to the writers' gate, since the \
         change moves flake.lock",
        "checks kept are named with what keeps them"
    );
    assert_eq!(
        said_kept(&THREE[..1], "the change moves flake.lock"),
        "tests-as-shipped is built here, not left to the writers' gate, since the change \
         moves flake.lock",
        "one check kept is said as one"
    );
}

#[test]
fn a_run_builds_all_but_the_listed_checks_where_the_gate_speaks_and_every_one_where_not() {
    let targets = || -> Vec<String> {
        ["a", "tests-in-dev", "b", "tests-static"]
            .iter()
            .map(|&name| name.to_owned())
            .collect()
    };
    let speaks = left(Gate::Speaks("0123456789ab".to_owned()));
    assert_eq!(
        speaks.apart(targets()),
        ["a", "b"],
        "the listed checks are left, and the rest built in the order named"
    );
    assert_eq!(
        speaks.of(&["tests-static", "a", "tests-in-dev"]),
        ["tests-static", "tests-in-dev"],
        "those left are the listed ones the comparison named"
    );
    for gate in [
        Gate::Unasked,
        Gate::Keeps("the change moves flake.lock".to_owned()),
    ] {
        let kept = left(gate.clone());
        assert_eq!(
            kept.apart(targets()),
            targets(),
            "{gate:?} leaves nothing, so every check named is built"
        );
        assert!(
            kept.of(&["tests-static", "a"]).is_empty(),
            "{gate:?} leaves nothing to say as left"
        );
    }
}

#[test]
fn a_change_that_moved_no_listed_check_asks_git_nothing_of_the_gate() {
    let unread = Left {
        root: "/none",
        base: "base",
        commit: None,
        names: THREE.iter().map(|&name| name.to_owned()).collect(),
        gate: OnceLock::new(),
        net: Net::none(),
    };
    let targets = vec!["a".to_owned(), "b".to_owned()];
    assert_eq!(
        unread.apart(targets.clone()),
        targets,
        "checks the list doesn't name are built as named"
    );
    assert!(
        unread.of(&["a", "b"]).is_empty(),
        "and none of them is left"
    );
    assert!(
        unread.gate.get().is_none(),
        "git was asked nothing of the change, since no listed check moved"
    );
}
