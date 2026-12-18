//! What is left to the writers' gate and to the merge's own tree, case
//! by case, with git asked of nothing: the list's names, the paths and
//! lines that keep a check built here, and the words said either way.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::net::{Net, Pair};
use super::reach::{Judged, Outside};
use super::{
    Gate, Left, Sorted, Weighed, by_why, conditioned, named, parts, said_kept, said_left, unspoken,
    weighed,
};
use crate::reads::{Reads, Touched};

/// The three names a list of the crate's own holds in these cases.
const THREE: [&str; 3] = ["tests-as-shipped", "tests-in-dev", "tests-static"];

/// A change that moves the crate's lines and `outside`.
fn moving(outside: &[&str]) -> Vec<String> {
    let files = ["mycelium/src/a.rs"].iter().chain(outside);
    files.map(|file| (*file).to_owned()).collect()
}

/// A change judged from a record in which each of the three read the
/// flake and a crate beside the crate's own, with `moved` what moved
/// since that the gate's run doesn't speak for.
fn judged(moved: &[&str]) -> Outside<'static> {
    let read = ["flake.nix", "shared/src/lib.rs"];
    let reads = Reads {
        read: read.iter().map(|path| (*path).to_owned()).collect(),
        ..Reads::default()
    };
    let each = THREE.iter().map(|name| ((*name).to_owned(), reads.clone()));
    Outside::judged(Ok(Judged {
        head: "9876543210fe".to_owned(),
        each: each.collect::<BTreeMap<_, _>>(),
        moved: moved
            .iter()
            .map(|file| ((*file).to_owned(), Touched::Changed))
            .collect(),
        ..Judged::default()
    }))
}

/// What the lists at a base name, the first of the three left to the
/// merge's own tree with the second its twin, for a change of `files`
/// that stands as `gate` and `whole` say, judged as `outside` is.
fn left(
    files: Vec<String>,
    gate: Gate,
    whole: Option<&str>,
    outside: Outside<'static>,
) -> Left<'static> {
    let whole = whole.map(str::to_owned);
    Left {
        root: "/none",
        base: "base",
        commit: Some("0123456789abcdef0123"),
        names: THREE.iter().map(|&name| name.to_owned()).collect(),
        merge: vec![Pair {
            left: THREE[0].to_owned(),
            twin: THREE[1].to_owned(),
        }],
        weighed: OnceLock::from((files, Weighed { gate, whole })),
        outside,
        net: Net::none(),
    }
}

/// A change of the crate's lines alone that the gate speaks for.
fn spoken() -> Left<'static> {
    let gate = Gate::Speaks("0123456789ab".to_owned());
    left(moving(&[]), gate, None, judged(&[]))
}

/// A change's lines that must not be asked for.
fn unasked() -> Result<String, String> {
    panic!("the change's lines were asked for, which only a change of the crate's lines needs")
}

/// The checks a run is to build in these cases.
fn targets() -> Vec<String> {
    let names = ["a", "tests-as-shipped", "tests-in-dev", "b", "tests-static"];
    names.iter().map(|&name| name.to_owned()).collect()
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
fn a_path_of_the_crates_that_says_how_it_builds_is_unspoken_for_and_one_outside_is_not() {
    let spoken = [
        "mycelium/src/node/mod.rs",
        "mycelium/tests/ties.rs",
        "flake.lock",
        "modules/mycelium/callers.nix",
        "tools/merge-net/Cargo.lock",
    ];
    assert_eq!(
        unspoken(&spoken),
        None,
        "the crate's own source and tests are what the gate runs, and a path outside the \
         crate's folder is judged by what the checks read, not by its name"
    );
    for file in [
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
fn a_path_parts_the_builds_where_it_says_how_the_crate_is_built_or_locks_the_flake() {
    for file in [
        "flake.lock",
        "mycelium/Cargo.toml",
        "mycelium/Cargo.lock",
        "shared/Cargo.toml",
        "shared/build.rs",
        "rust-toolchain.toml",
        "mycelium/nix/package.nix",
        "mycelium/nix/tree.sh",
        "mycelium/checks.nix",
        "mycelium/.cargo/config.toml",
        ".cargo/config.toml",
    ] {
        assert!(
            parts(file),
            "{file} can make an optimised build differ from a debug one"
        );
    }
    for file in [
        "mycelium/src/node/mod.rs",
        "shared/src/lib.rs",
        "flake.nix",
        "modules/mycelium/callers.nix",
        "docs/net.md",
    ] {
        assert!(
            !parts(file),
            "{file} moves every build of the crate's tests alike"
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
        weighed(&["flake.nix", "docs/net.md"], Some("0123"), unasked),
        Weighed {
            gate: Gate::Unasked,
            whole: None
        },
        "a change that moves nothing under mycelium/ has no writers' gate, and one that \
         moves nothing that says how the crate is built parts no two builds of it"
    );
    assert_eq!(
        weighed(&["flake.lock", "docs/net.md"], Some("0123"), unasked).whole,
        Some("the change moves flake.lock".to_owned()),
        "the flake's lock says which Rust builds the crate, so each build is made here"
    );
    let dirty = "the tree holds changes no commit does".to_owned();
    assert_eq!(
        weighed(&["mycelium/src/a.rs"], None, unasked),
        Weighed {
            gate: Gate::Keeps(dirty.clone()),
            whole: Some(dirty.clone())
        },
        "the gate runs at a commit, so a tree that is none is spoken for by no run"
    );
    assert_eq!(
        weighed(&["docs/net.md"], None, unasked),
        Weighed {
            gate: Gate::Unasked,
            whole: Some(dirty)
        },
        "and nothing of a tree that is no commit is left to the merge's own tree"
    );
}

#[test]
fn the_gate_keeps_a_change_by_its_first_unspoken_path_or_cfg_line_and_speaks_for_the_rest() {
    let manifest = "the change moves mycelium/Cargo.lock".to_owned();
    assert_eq!(
        weighed(
            &["mycelium/src/a.rs", "mycelium/Cargo.lock", "flake.nix"],
            Some("0123"),
            unasked
        ),
        Weighed {
            gate: Gate::Keeps(manifest.clone()),
            whole: Some(manifest)
        },
        "the first path the gate doesn't speak for is named, and no line is asked for"
    );
    let lines = "diff --git a/mycelium/src/a.rs b/mycelium/src/a.rs\n\
                 --- a/mycelium/src/a.rs\n+++ b/mycelium/src/a.rs\n@@ -1 +1 @@\n";
    let cfg = "the change moves a cfg line in mycelium/src/a.rs".to_owned();
    assert_eq!(
        weighed(&["mycelium/src/a.rs"], Some("0123"), || Ok(format!(
            "{lines}+#[cfg(unix)]\n"
        ))),
        Weighed {
            gate: Gate::Keeps(cfg.clone()),
            whole: Some(cfg)
        },
        "a cfg line keeps the checks built here, and names its file"
    );
    let unread = "git couldn't give the change's lines: it ended 128".to_owned();
    assert_eq!(
        weighed(&["mycelium/src/a.rs"], Some("0123"), || Err(
            "it ended 128".to_owned()
        )),
        Weighed {
            gate: Gate::Keeps(unread.clone()),
            whole: Some(unread)
        },
        "lines that can't be read are taken for none read, and the checks are built"
    );
    let plain = || Ok(format!("{lines}+fn new() {{}}\n"));
    assert_eq!(
        weighed(
            &["mycelium/src/a.rs", "docs/net.md", "modules/x/checks.nix"],
            Some("0123456789abcdef0123"),
            plain
        ),
        Weighed {
            gate: Gate::Speaks("0123456789ab".to_owned()),
            whole: None
        },
        "a change of the crate's own lines is the gate's, at its commit said short, \
         whatever it moves outside the crate's folder"
    );
    assert_eq!(
        weighed(
            &["mycelium/src/a.rs", "tools/merge-net/left-to-the-merge.txt"],
            Some("0123456789abcdef0123"),
            plain
        )
        .whole,
        Some("the change moves tools/merge-net/left-to-the-merge.txt".to_owned()),
        "a change to the list of what is left to the merge's own tree leaves nothing to it"
    );
}

#[test]
fn what_is_left_to_the_gate_is_said_in_the_words_a_landing_line_quotes() {
    assert_eq!(
        said_left(&THREE, "0123456789ab", None),
        "left to the writers' gate: tests-as-shipped, tests-in-dev, tests-static; this change \
         moves only mycelium/, and no manifest, lock, mycelium/nix/ or cfg line, so that \
         gate's run at 0123456789ab speaks for them before the merge, by the library's tests \
         or, for a head that moves nothing compiled, by leaving them to the merge, and they \
         are built on the merge after it",
        "the line names each check left and the commit the gate ran"
    );
    assert_eq!(
        said_left(&THREE[..1], "0123456789ab", None),
        "left to the writers' gate: tests-as-shipped; this change moves only mycelium/, and \
         no manifest, lock, mycelium/nix/ or cfg line, so that gate's run at 0123456789ab \
         speaks for it before the merge, by the library's tests or, for a head that moves \
         nothing compiled, by leaving them to the merge, and it is built on the merge after it",
        "one check left is said as one"
    );
    assert_eq!(
        said_left(&THREE[1..], "0123456789ab", Some("9876543210fe")),
        "left to the writers' gate: tests-in-dev, tests-static; this change moves no \
         manifest, lock, mycelium/nix/ or cfg line under mycelium/, and nothing outside it \
         that they read at 9876543210fe, so that gate's run at 0123456789ab speaks for them \
         before the merge, by the library's tests or, for a head that moves nothing \
         compiled, by leaving them to the merge, and they are built on the merge after it",
        "a change that moves a path outside the crate's folder says what it was judged by"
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
fn checks_kept_for_one_reason_are_said_together_and_the_rest_each_with_its_own() {
    let kept = [
        ("a", "one".to_owned()),
        ("b", "one".to_owned()),
        ("c", "another".to_owned()),
    ];
    assert_eq!(
        by_why(&kept),
        [("one", vec!["a", "b"]), ("another", vec!["c"])],
        "checks that follow one another with one why are a line together"
    );
}

#[test]
fn a_run_leaves_the_listed_checks_where_the_gate_speaks_and_builds_the_rest() {
    let speaks = spoken();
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
}

#[test]
fn a_path_outside_the_crate_that_no_listed_check_read_leaves_them_to_the_gate_all_the_same() {
    let outside = ["docs/net.md", "tools/merge-net/his-side.txt"];
    let gate = Gate::Speaks("0123456789ab".to_owned());
    let speaks = left(moving(&outside), gate, None, judged(&outside));
    assert_eq!(
        speaks.apart(targets()),
        ["a", "b"],
        "a page and a list no listed check's evaluation read keep none of them built here"
    );
    assert_eq!(
        speaks.sorted(&THREE),
        Sorted {
            spoken: THREE.to_vec(),
            at: Some("0123456789ab".to_owned()),
            ..Sorted::default()
        },
        "each is left to the gate's run at the change's commit"
    );
}

#[test]
fn a_path_outside_the_crate_that_the_listed_checks_read_has_the_debug_tests_built_alone() {
    let outside = ["docs/net.md", "shared/src/lib.rs"];
    let gate = Gate::Speaks("0123456789ab".to_owned());
    let speaks = left(moving(&outside), gate, None, judged(&outside));
    assert_eq!(
        speaks.apart(targets()),
        ["a", "tests-in-dev", "b", "tests-static"],
        "a crate the tests are built with moved, so they are built here: in a debug \
         build, which stands for the optimised one main leaves to the merge's own tree, \
         and statically, which no line of that list names"
    );
    let why = |name: &str| {
        format!("the change moves shared/src/lib.rs, which {name} read at 9876543210fe")
    };
    assert_eq!(
        speaks.sorted(&THREE),
        Sorted {
            kept: THREE.iter().map(|&name| (name, why(name))).collect(),
            merged: vec![(THREE[0], THREE[1].to_owned())],
            ..Sorted::default()
        },
        "each listed check is kept from the gate with the path that reaches it, and the \
         one main leaves to the merge's own tree is left to it with its twin"
    );
    assert_eq!(
        speaks.of(&["tests-static", "tests-as-shipped", "a", "tests-in-dev"]),
        ["tests-as-shipped"],
        "the one left to the merge's own tree is named as left"
    );
}

#[test]
fn a_change_that_says_how_the_crate_is_built_has_every_listed_check_built() {
    for (gate, whole) in [
        (
            Gate::Keeps("the change moves mycelium/Cargo.toml".to_owned()),
            "the change moves mycelium/Cargo.toml",
        ),
        (
            Gate::Keeps("the change moves a cfg line in mycelium/src/a.rs".to_owned()),
            "the change moves a cfg line in mycelium/src/a.rs",
        ),
        (Gate::Unasked, "the change moves flake.lock"),
    ] {
        let kept = left(moving(&[]), gate.clone(), Some(whole), judged(&[]));
        assert_eq!(
            kept.apart(targets()),
            targets(),
            "{gate:?} with {whole} leaves nothing, so every check named is built"
        );
        assert!(
            kept.of(&["tests-static", "tests-as-shipped", "a"])
                .is_empty(),
            "{gate:?} with {whole} leaves nothing to say as left"
        );
        assert_eq!(
            kept.sorted(&THREE[..1]).whole,
            [(THREE[0], whole.to_owned())],
            "the check main leaves to the merge's own tree is built here, with why"
        );
    }
}

#[test]
fn a_change_the_gate_has_no_say_in_leaves_the_optimised_tests_to_the_merge_where_none_parts() {
    let files = vec!["flake.nix".to_owned(), "shared/src/lib.rs".to_owned()];
    let kept = left(files, Gate::Unasked, None, judged(&[]));
    assert_eq!(
        kept.apart(targets()),
        ["a", "tests-in-dev", "b", "tests-static"],
        "a change that moves nothing under mycelium/ and nothing that says how the crate \
         is built has the debug tests built in the optimised ones' place"
    );
}

#[test]
fn a_check_whose_twin_is_left_to_the_gate_is_built_here() {
    // The first of the three is kept from the gate by a record that
    // holds nothing of it, and its twin is left to the gate.
    let outside = ["docs/net.md"];
    let read = Reads::default();
    let each = THREE[1..]
        .iter()
        .map(|name| ((*name).to_owned(), read.clone()));
    let judged = Outside::judged(Ok(Judged {
        head: "9876543210fe".to_owned(),
        each: each.collect::<BTreeMap<_, _>>(),
        ..Judged::default()
    }));
    let gate = Gate::Speaks("0123456789ab".to_owned());
    let speaks = left(moving(&outside), gate, None, judged);
    assert_eq!(
        speaks.apart(targets()),
        ["a", "tests-as-shipped", "b"],
        "with its twin built by no run before the merge, the check is built here"
    );
    assert_eq!(
        speaks.sorted(&THREE[..1]).whole,
        [(
            THREE[0],
            "its twin tests-in-dev is left to the writers' gate".to_owned()
        )],
        "and why is said"
    );
}

#[test]
fn a_change_that_moved_no_listed_check_asks_git_nothing_of_the_gate() {
    let unread = Left {
        commit: None,
        weighed: OnceLock::new(),
        ..spoken()
    };
    let targets = vec!["a".to_owned(), "b".to_owned()];
    assert_eq!(
        unread.apart(targets.clone()),
        targets,
        "checks the lists don't name are built as named"
    );
    assert!(
        unread.of(&["a", "b"]).is_empty(),
        "and none of them is left"
    );
    assert!(
        unread.weighed.get().is_none(),
        "git was asked nothing of the change, since no listed check moved"
    );
}
