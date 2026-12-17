//! What a run that builds leaves to the writers' gate (`src/left.rs`)
//! and to the net at main (`src/left/net.rs`), through the whole
//! program: which checks it builds and which it doesn't, what it says
//! and names of those left, and what it asks git.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::{BASE, GATING, StandIn, WORKING, text};

/// git as such a run asks it, before the stand-in every case shares:
/// the list at the base is `left-list`, where a case wrote one, and no
/// other file is read from a commit; the paths the change moves are
/// `moved` and its lines `lines`, each ask for either kept as a line of
/// `gate-asks`. The net's list at the base is `net-list`, and whether
/// the change moves that list is `net-moved`, each ask kept as a line
/// of `net-asks`.
const GIT: &str = r#"#!/bin/sh
if [ "$1" = -C ] && [ "$3" = cat-file ]; then
  case "$5" in
    *:tools/merge-net/left-to-the-gate.txt) list=left-list ;;
    *:tools/merge-net/left-to-the-net.txt) list=net-list ;;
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
    stand_in.checks("working", WORKING);
    let git = stand_in.path("bin/git");
    fs::rename(&git, stand_in.path("bin/git-standing")).expect("the stand-in every case shares");
    fs::write(&git, GIT).expect("a stand-in before it");
    fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).expect("it runs");
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("left-list"), "# why\na\n").expect("written");
    fs::write(stand_in.path("moved"), moved).expect("written");
    fs::write(stand_in.path("lines"), lines_adding(line)).expect("written");
    stand_in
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
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
        "a check built is named as changed, and nothing is said left"
    );
}

#[test]
fn a_run_that_only_names_leaves_nothing_to_the_net_so_the_net_is_told_what_moved() {
    let stand_in = netting("nets-naming");

    let ran = stand_in.run(&["--system", "x86_64-linux", "--name-only"]);

    assert!(
        ran.status.success(),
        "the run failed: {}",
        text(&ran.stderr)
    );
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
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
             and no manifest, lock, mycelium/nix/ or cfg line, so that gate's run of the \
             library at fedcba987654 speaks for it before the merge, and it is built on the \
             merge after it"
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
            "flake.lock\nmycelium/src/a.rs\n",
            "fn new() {}",
            "the change moves flake.lock",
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

        let ran = stand_in.run(&GATING);

        let said = text(&ran.stderr);
        assert!(ran.status.success(), "{label}: the run failed: {said}");
        assert_eq!(
            asked_to_build(&stand_in),
            ["new", "a"],
            "{label}: each check the change moved is built: {said}"
        );
        assert!(
            said.contains(&format!(
                "changed-checks: a is built here, not left to the writers' gate, since {why}"
            )),
            "{label}: the run didn't say why the listed check is built here: {said}"
        );
        assert!(
            text(&ran.stdout).contains("changed  a\n"),
            "{label}: a check built is named as changed: {}",
            text(&ran.stdout)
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

    let ran = stand_in.run(&["--system", "x86_64-linux", "--name-only"]);

    assert!(
        ran.status.success(),
        "the run failed: {}",
        text(&ran.stderr)
    );
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
        "a run that builds nothing leaves nothing, so what moved is named as it moved"
    );
    assert_eq!(
        gate_asks(&stand_in),
        0,
        "a run that builds nothing asks git nothing of the change for the gate"
    );
}
