//! What a run that builds leaves to the writers' gate (`src/left.rs`),
//! to the net at main (`src/left/net.rs`) and to the merge's own tree
//! (`src/left/merge.rs`), through the whole program: which checks it
//! builds and which it doesn't, what it says and names of those left,
//! and what it asks git.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::{BASE, GATING, KEEPING, StandIn, TRACE, WORKING, text};

/// git as such a run asks it, before the stand-in every case shares:
/// the list at the base is `left-list`, where a case wrote one, and no
/// other file is read from a commit; the paths the change moves are
/// `moved` and its lines `lines`, each ask for either kept as a line of
/// `gate-asks`. The net's list at the base is `net-list`, and whether
/// the change moves that list is `net-moved`, each ask kept as a line
/// of `net-asks`. The list of what is left to the merge's own tree is
/// `merge-list` at the base.
const GIT: &str = r#"#!/bin/sh
if [ "$1" = -C ] && [ "$3" = cat-file ]; then
  case "$5" in
    *:tools/merge-net/left-to-the-gate.txt) list=left-list ;;
    *:tools/merge-net/left-to-the-net.txt) list=net-list ;;
    *:tools/merge-net/left-to-the-merge.txt) list=merge-list ;;
    *) exit 128 ;;
  esac
  cat "$STAND_IN/$list" 2>/dev/null || exit 128
elif [ "$1" = -C ] && [ "$3 $4" = "diff --no-renames" ]; then
  echo "$*" >> "$STAND_IN/net-asks"
  cat "$STAND_IN/net-moved" 2>/dev/null || true
elif [ "$1" = -C ] && [ "$3 $4" = "diff --no-ext-diff" ]; then
  echo "$*" >> "$STAND_IN/gate-asks"
  case " $* " in
    *" --name-only "*) cat "$STAND_IN/moved" ;;
    *) cat "$STAND_IN/lines" 2>/dev/null ;;
  esac
else
  exec "$STAND_IN/bin/git-standing" "$@"
fi
"#;

/// What a run that only names says of the tree every case shares: each
/// check as it moved, the listed `a` as changed.
const MOVED: &str = "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n";

/// What a run in `stand_in` that only names says, which succeeds.
fn named(stand_in: &StandIn) -> String {
    let ran = stand_in.run(&["--system", "x86_64-linux", "--name-only"]);
    assert!(
        ran.status.success(),
        "the run failed: {}",
        text(&ran.stderr)
    );
    text(&ran.stdout)
}

/// The lines of a change to one file of the crate's that adds `line`.
fn lines_adding(line: &str) -> String {
    format!(
        "diff --git a/mycelium/src/a.rs b/mycelium/src/a.rs\n--- a/mycelium/src/a.rs\n\
         +++ b/mycelium/src/a.rs\n@@ -1 +1 @@\n-fn old() {{}}\n+{line}\n"
    )
}

/// A tree that is its commit, whose change moved the check `a` and
/// added `new`, where the list at the base names `a`, the change
/// moves the paths `moved` and adds the line `line`.
fn listing_a(test: &str, moved: &str, line: &str) -> StandIn {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", BASE);
    listed_a(&stand_in, moved, line);
    stand_in
}

/// Make the tree of `stand_in` its commit, whose change moved the
/// check `a` and added `new`, where the list at the base names `a`,
/// the change moves the paths `moved` and adds the line `line`.
fn listed_a(stand_in: &StandIn, moved: &str, line: &str) {
    stand_in.checks("working", WORKING);
    let git = stand_in.path("bin/git");
    fs::rename(&git, stand_in.path("bin/git-standing")).expect("the stand-in every case shares");
    fs::write(&git, GIT).expect("a stand-in before it");
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).expect("it runs");
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("left-list"), "# why\na\n").expect("written");
    fs::write(stand_in.path("moved"), moved).expect("written");
    fs::write(stand_in.path("lines"), lines_adding(line)).expect("written");
}

/// A tree that is its commit, whose change moved the check `a` and
/// added `new`, where the list at the base names `a` and the change
/// moves the paths `moved`, each changed in place; the base is kept
/// with what each of its checks read alone, `a` a file of the crate's
/// and one of a crate beside it, `shared/lib.rs`.
fn recorded_a(test: &str, moved: &str) -> StandIn {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", BASE);
    fs::write(stand_in.path("trace"), TRACE).expect("written");
    let read = |file: &str| {
        format!("openat(AT_FDCWD</tmp>, \"SOURCE/{file}\", O_RDONLY) = 7<SOURCE/{file}>\n")
    };
    let traced: [(&str, &[&str]); 3] = [
        ("a", &["flake.nix", "mycelium/src/a.rs", "shared/lib.rs"]),
        ("b", &["flake.nix", "b.nix"]),
        ("gone", &["flake.nix", "gone.nix"]),
    ];
    for (name, files) in traced {
        let trace: String = files.iter().copied().map(read).collect();
        fs::write(stand_in.path(&format!("trace.{name}")), trace).expect("written");
    }
    let ran = stand_in.run(&KEEPING);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let diff: String = moved.lines().flat_map(|file| ["M\t", file, "\n"]).collect();
    fs::write(stand_in.path("diff"), diff).expect("written");
    listed_a(&stand_in, moved, "fn new() {}");
    stand_in
}

/// What a run says of a check left to the merge's own tree, `a`, with
/// its twin `new` built.
const MERGED: &str = "changed-checks: left to the net at main: a; its twin new is built here, \
                      and the change moves nothing that says how the crate is built: no \
                      manifest, lock, mycelium/nix/ or cfg line\n";

/// Have main's list at the base leave `a` to the merge's own tree,
/// with `new` its twin.
fn merging(stand_in: &StandIn) {
    fs::write(stand_in.path("merge-list"), "# why\na new\n").expect("written");
}

/// The checks the stand-in nix was asked to build, by name.
fn asked_to_build(stand_in: &StandIn) -> Vec<String> {
    stand_in
        .built()
        .split_whitespace()
        .filter_map(|word| word.split_once("#checks.x86_64-linux."))
        .map(|(_, name)| name.to_owned())
        .collect()
}

/// What a gating run in `stand_in`, the case `label`, said and printed,
/// having built each check the change moved, `new` and `a`.
fn built_both(label: &str, stand_in: &StandIn) -> (String, String) {
    let ran = stand_in.run(&GATING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{label}: the run failed: {said}");
    assert_eq!(
        asked_to_build(stand_in),
        ["new", "a"],
        "{label}: each check the change moved is built: {said}"
    );
    (said, text(&ran.stdout))
}

/// How many lines the stand-in git kept in `file`, one for each ask.
fn asks(stand_in: &StandIn, file: &str) -> usize {
    // A file never written is one git was never asked for.
    let kept = fs::read_to_string(stand_in.path(file));
    kept.unwrap_or_default().lines().count()
}

/// How many times git was asked what the change moves or for its lines.
fn gate_asks(stand_in: &StandIn) -> usize {
    asks(stand_in, "gate-asks")
}

/// A tree that is its commit, whose change moved the check `a` and
/// added `new`, where main's list at the base leaves `a` to the net
/// with `new` its twin, and the writers' gate's list names nothing.
fn netting(test: &str) -> StandIn {
    let stand_in = listing_a(test, "modules/x.nix\n", "fn new() {}");
    fs::remove_file(stand_in.path("left-list")).expect("the gate's list names nothing");
    fs::write(stand_in.path("net-list"), "# why\na new\n").expect("written");
    stand_in
}

#[test]
fn a_check_main_leaves_to_the_net_is_unbuilt_whatever_moved_and_named_on_standard_output() {
    let stand_in = netting("nets");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&stand_in),
        ["new"],
        "the check left was built, or its twin wasn't: {said}"
    );
    assert_eq!(
        text(&ran.stdout),
        "changed-checks: left to the net at main: a; its twin new is built here, where the \
         change moved it\nKIND     CHECK\nadded    new\nleft     a\nchanged  vm-x\nremoved  gone\n",
        "what is left is said where a record of the pass keeps it, and named as left"
    );
    let runs = stand_in.runs();
    assert_eq!(
        runs.last().map(|run| run["left"].clone()),
        Some(serde_json::json!(["a"])),
        "the run's line in the log names what it left: {runs:?}"
    );
    assert_eq!(
        asks(&stand_in, "net-asks"),
        1,
        "git is asked once whether the change moves the list"
    );
}

#[test]
fn a_change_that_moves_the_nets_list_has_the_listed_check_built() {
    let stand_in = netting("nets-moved");
    fs::write(
        stand_in.path("net-moved"),
        "tools/merge-net/left-to-the-net.txt\n",
    )
    .expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&stand_in),
        ["new", "a"],
        "a change to the list itself has each check it names built: {said}"
    );
    assert!(
        said.contains(
            "changed-checks: a is built here, not left to the net at main, since the change \
             moves tools/merge-net/left-to-the-net.txt"
        ),
        "the run didn't say why the listed check is built here: {said}"
    );
    assert_eq!(
        text(&ran.stdout),
        MOVED,
        "a check built is named as changed, and nothing is said left"
    );
}

#[test]
fn a_run_that_only_names_leaves_nothing_to_the_net_so_the_net_is_told_what_moved() {
    let stand_in = netting("nets-naming");

    let said = named(&stand_in);

    assert_eq!(
        said, MOVED,
        "the net builds what such a run names as changed, the listed check among it"
    );
    assert_eq!(
        asks(&stand_in, "net-asks"),
        0,
        "a run that builds nothing asks git nothing of the list"
    );
}

#[test]
fn a_change_of_the_crates_own_lines_leaves_the_listed_check_unbuilt_and_says_so() {
    let stand_in = listing_a("leaves", "mycelium/src/a.rs\n", "fn new() {}");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&stand_in),
        ["new"],
        "the listed check was built, or the other wasn't: {said}"
    );
    assert!(
        said.contains(
            "changed-checks: left to the writers' gate: a; this change moves only mycelium/, \
             and no manifest, lock, mycelium/nix/ or cfg line, so that gate's run at \
             fedcba987654 speaks for it before the merge, by the library's tests or, for a \
             head that moves nothing compiled, by leaving them to the merge, and it is built \
             on the merge after it"
        ),
        "the run didn't say what it left, and to which commit's gate: {said}"
    );
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nleft     a\nchanged  vm-x\nremoved  gone\n",
        "a check left is named as left, which no reader takes for one built"
    );
    let runs = stand_in.runs();
    assert_eq!(
        runs.last().map(|run| run["left"].clone()),
        Some(serde_json::json!(["a"])),
        "the run's line in the log names what it left: {runs:?}"
    );
    assert_eq!(
        gate_asks(&stand_in),
        2,
        "git is asked once what the change moves and once for its lines"
    );
}

#[test]
fn a_change_that_moves_more_than_the_crates_lines_has_the_listed_check_built() {
    for (label, moved, line, why) in [
        (
            "keeps-outside",
            "docs/notes.md\nmycelium/src/a.rs\n",
            "fn new() {}",
            "no record of what each check read stands at the base or at a head of main \
             shortly before it, to judge what the change moves outside mycelium/ by",
        ),
        (
            "keeps-manifest",
            "mycelium/Cargo.toml\nmycelium/src/a.rs\n",
            "fn new() {}",
            "the change moves mycelium/Cargo.toml",
        ),
        (
            "keeps-cfg",
            "mycelium/src/a.rs\n",
            "#[cfg(target_env = \"musl\")]",
            "the change moves a cfg line in mycelium/src/a.rs",
        ),
    ] {
        let stand_in = listing_a(label, moved, line);

        let (said, printed) = built_both(label, &stand_in);

        assert!(
            said.contains(&format!(
                "changed-checks: a is built here, not left to the writers' gate, since {why}"
            )),
            "{label}: the run didn't say why the listed check is built here: {said}"
        );
        assert!(
            printed.contains("changed  a\n"),
            "{label}: a check built is named as changed: {printed}"
        );
        let runs = stand_in.runs();
        assert_eq!(
            runs.last().map(|run| run["left"].clone()),
            Some(serde_json::json!([])),
            "{label}: the run's line names nothing left: {runs:?}"
        );
    }
}

#[test]
fn a_change_outside_the_crate_builds_the_listed_check_and_says_nothing_of_the_gate() {
    let stand_in = listing_a(
        "leaves-outside",
        "flake.lock\nmodules/x.nix\n",
        "fn new() {}",
    );

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&stand_in),
        ["new", "a"],
        "a change with no writers' gate has every check built: {said}"
    );
    assert!(
        !said.contains("writers' gate"),
        "a change that moves nothing under mycelium/ was told of a gate it doesn't have: {said}"
    );
}

#[test]
fn a_tree_no_commit_holds_or_a_base_with_no_list_leaves_nothing_to_the_gate() {
    let dirty = listing_a("leaves-dirty", "mycelium/src/a.rs\n", "fn new() {}");
    fs::remove_file(dirty.path("clean")).expect("the tree holds a change");
    let ran = dirty.run(&GATING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&dirty),
        ["new", "a"],
        "the gate runs at a commit, so a tree that is none has the check built: {said}"
    );
    assert!(
        said.contains("since the tree holds changes no commit does"),
        "the run didn't say the tree is no commit: {said}"
    );

    let unlisted = listing_a("leaves-unlisted", "mycelium/src/a.rs\n", "fn new() {}");
    fs::remove_file(unlisted.path("left-list")).expect("the base holds no list");
    let ran = unlisted.run(&GATING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&unlisted),
        ["new", "a"],
        "a base with no list names nothing to leave: {said}"
    );
    assert_eq!(
        gate_asks(&unlisted),
        0,
        "with nothing listed, git is asked nothing of the change for the gate"
    );
}

#[test]
fn a_run_for_a_system_the_gate_builds_nothing_for_leaves_nothing() {
    let stand_in = listing_a("leaves-mac", "mycelium/src/a.rs\n", "fn new() {}");

    let ran = stand_in.run(&["--system", "aarch64-darwin", "--build", "--no-vm"]);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert!(
        !said.contains("writers' gate"),
        "a run for a system the gate builds nothing for was told of the gate: {said}"
    );
    assert!(
        text(&ran.stdout).contains("changed  a\n"),
        "the listed check is named as changed, which is built: {}",
        text(&ran.stdout)
    );
    assert_eq!(
        gate_asks(&stand_in),
        0,
        "with no check left for that system, git is asked nothing of the change"
    );
}

#[test]
fn a_run_that_only_names_leaves_nothing_and_names_the_listed_check_as_changed() {
    let stand_in = listing_a("leaves-naming", "mycelium/src/a.rs\n", "fn new() {}");

    let said = named(&stand_in);

    assert_eq!(
        said, MOVED,
        "a run that builds nothing leaves nothing, so what moved is named as it moved"
    );
    assert_eq!(
        gate_asks(&stand_in),
        0,
        "a run that builds nothing asks git nothing of the change for the gate"
    );
}

#[test]
fn a_path_outside_the_crate_that_the_listed_check_never_read_leaves_it_to_the_gate() {
    // On 18 December 2026 a change that moved the crate and a list of
    // merge-net's had the crate's tests built three times over, though
    // no test reads the list.
    let stand_in = recorded_a("leaves-unread", "docs/notes.md\nmycelium/src/a.rs\n");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&stand_in),
        ["new"],
        "the listed check was built for a page its evaluation never read: {said}"
    );
    assert!(
        said.contains(
            "changed-checks: left to the writers' gate: a; this change moves no manifest, \
             lock, mycelium/nix/ or cfg line under mycelium/, and nothing outside it that it \
             read at 0123456789ab, so that gate's run at fedcba987654 speaks for it before \
             the merge, by the library's tests or, for a head that moves nothing compiled, \
             by leaving them to the merge, and it is built on the merge after it"
        ),
        "the run didn't say what it left, and by which record: {said}"
    );
    assert!(
        text(&ran.stdout).contains("left     a\n"),
        "a check left is named as left: {}",
        text(&ran.stdout)
    );
}

#[test]
fn a_path_outside_the_crate_that_the_listed_check_read_has_it_built() {
    // A crate beside mycelium's that its tests are built with is no
    // part of what the writers' gate speaks for.
    let stand_in = recorded_a("keeps-read", "mycelium/src/a.rs\nshared/lib.rs\n");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&stand_in),
        ["new", "a"],
        "a check whose evaluation read what the change moved outside the crate is built: {said}"
    );
    assert!(
        said.contains(
            "changed-checks: a is built here, not left to the writers' gate, since the change \
             moves shared/lib.rs, which a read at 0123456789ab"
        ),
        "the run didn't say which path keeps the listed check built here: {said}"
    );
    assert!(
        text(&ran.stdout).contains("changed  a\n"),
        "a check built is named as changed: {}",
        text(&ran.stdout)
    );
}

#[test]
fn a_check_the_gate_has_no_say_in_is_left_to_the_merge_with_its_twin_built() {
    for (label, stand_in) in [
        (
            "merges-read",
            recorded_a("merges-read", "mycelium/src/a.rs\nshared/lib.rs\n"),
        ),
        (
            "merges-unrecorded",
            listing_a(
                "merges-unrecorded",
                "docs/notes.md\nmycelium/src/a.rs\n",
                "fn new() {}",
            ),
        ),
        (
            "merges-outside",
            listing_a("merges-outside", "modules/x.nix\n", "fn new() {}"),
        ),
    ] {
        merging(&stand_in);

        let ran = stand_in.run(&GATING);

        let said = text(&ran.stderr);
        assert!(ran.status.success(), "{label}: the run failed: {said}");
        assert_eq!(
            asked_to_build(&stand_in),
            ["new"],
            "{label}: the check left was built, or its twin wasn't: {said}"
        );
        let printed = text(&ran.stdout);
        assert!(
            printed.starts_with(MERGED) && printed.contains("left     a\n"),
            "{label}: what is left is said where a record of the pass keeps it, and named \
             as left: {printed}"
        );
        let runs = stand_in.runs();
        assert_eq!(
            runs.last().map(|run| run["left"].clone()),
            Some(serde_json::json!(["a"])),
            "{label}: the run's line in the log names what it left: {runs:?}"
        );
    }
}

#[test]
fn a_change_that_says_how_the_crate_is_built_leaves_nothing_to_the_merge() {
    for (label, moved, line, why) in [
        (
            "merges-manifest",
            "mycelium/Cargo.toml\nmycelium/src/a.rs\n",
            "fn new() {}",
            "the change moves mycelium/Cargo.toml",
        ),
        (
            "merges-cfg",
            "mycelium/src/a.rs\n",
            "#[cfg(target_env = \"musl\")]",
            "the change moves a cfg line in mycelium/src/a.rs",
        ),
        (
            "merges-lock",
            "flake.lock\nmodules/x.nix\n",
            "fn new() {}",
            "the change moves flake.lock",
        ),
        (
            "merges-nix",
            "mycelium/nix/package.nix\n",
            "fn new() {}",
            "the change moves mycelium/nix/package.nix",
        ),
        (
            "merges-list",
            "modules/x.nix\ntools/merge-net/left-to-the-merge.txt\n",
            "fn new() {}",
            "the change moves tools/merge-net/left-to-the-merge.txt",
        ),
    ] {
        let stand_in = listing_a(label, moved, line);
        merging(&stand_in);

        let (said, printed) = built_both(label, &stand_in);

        assert!(
            said.contains(&format!(
                "changed-checks: a is built here, not left to the net at main, since {why}"
            )),
            "{label}: the run didn't say why the listed check is built here: {said}"
        );
        assert_eq!(
            printed, MOVED,
            "{label}: a check built is named as changed, and nothing is said left"
        );
    }
}

#[test]
fn a_check_whose_twin_the_gate_speaks_for_is_left_to_the_gate_with_it_or_built() {
    // The gate's list names the check: both it and its twin are the
    // gate's, and nothing is said of the merge's own tree.
    let both = listing_a("merges-spoken", "mycelium/src/a.rs\n", "fn new() {}");
    merging(&both);
    let ran = both.run(&GATING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&both),
        ["new"],
        "the gate speaks for the listed check, so it is left to the gate: {said}"
    );
    assert!(
        !text(&ran.stdout).contains("left to the net at main"),
        "a check left to the gate was said left to the merge's own tree too: {}",
        text(&ran.stdout)
    );

    // The gate's list names the twin alone: the twin is built by no
    // run before the merge, so the check it stands for is built here.
    let twin = listing_a("merges-twin-spoken", "mycelium/src/a.rs\n", "fn new() {}");
    merging(&twin);
    fs::write(twin.path("left-list"), "new\n").expect("written");
    let ran = twin.run(&GATING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert_eq!(
        asked_to_build(&twin),
        ["a"],
        "the check was left with its twin, so no run before the merge built either: {said}"
    );
    assert!(
        said.contains(
            "changed-checks: a is built here, not left to the net at main, since its twin \
             new is left to the writers' gate"
        ),
        "the run didn't say why the check is built here: {said}"
    );
}

#[test]
fn a_run_that_only_names_or_is_of_another_system_leaves_nothing_to_the_merge() {
    let naming = listing_a("merges-naming", "modules/x.nix\n", "fn new() {}");
    merging(&naming);
    assert_eq!(
        named(&naming),
        MOVED,
        "the net builds what such a run names as changed, the listed check among it"
    );
    assert_eq!(
        gate_asks(&naming),
        0,
        "a run that builds nothing asks git nothing of the change"
    );

    let mac = listing_a("merges-mac", "modules/x.nix\n", "fn new() {}");
    merging(&mac);
    let ran = mac.run(&["--system", "aarch64-darwin", "--build", "--no-vm"]);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "the run failed: {said}");
    assert!(
        text(&ran.stdout).contains("changed  a\n"),
        "the listed check is named as changed, which is built: {}",
        text(&ran.stdout)
    );
    assert_eq!(
        gate_asks(&mac),
        0,
        "with no check left for that system, git is asked nothing of the change"
    );
}
