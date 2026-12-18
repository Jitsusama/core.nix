//! Which passes stand at a head behind main though main moved what
//! their tests are built from: that of a test named by its subtests,
//! as the pace test's does, and of none a revert comes too late for.

use std::fs;

use super::super::late::{held, late, mains_moves};
use super::super::*;
use super::{PARTED, dated, named, stand_in};
use crate::ready::merged::lands_as;
use crate::ready::merged::tests::apart;
use crate::rules::lock::tests::lock;
use crate::tests::{git_in, scratch};

// On 8 December a change to the shell's own pages had 31 desktop
// tests named by their subtests, and each move of main's sent all of
// them to run again, as tests a revert comes too late for.
#[test]
fn a_test_named_by_its_subtests_stands_on_its_pass_as_the_pace_test_does() {
    let (repo, main, head) = dated("stood-subtests");
    let top = repo.display().to_string();
    // A nix that gives two tests one derivation each at the head, and
    // anywhere else another for both, or for the second alone.
    let apart_by = |elsewhere: &str| {
        format!(
            "case \"$3\" in *rev={head}#*) echo '[\"/nix/store/a.drv\",\"/nix/store/c.drv\"]';; \
             *) echo '[\"/nix/store/{elsewhere}.drv\",\"/nix/store/d.drv\"]';; esac"
        )
    };
    let (both_moved, second_moved) = (apart_by("b"), apart_by("a"));
    let weighed = |script: &str, whole: &[&str], subtests: &[&str], kept: &str, now: u64| {
        let (nix, named) = (stand_in(script), named(whole, subtests));
        let root = repo.join(".git").join(kept);
        at_the_merge_by(&nix, (&repo, &top), (&head, &main), &named, (&root, now))
    };
    let half = PARTED + 30 * 60;
    let both = weighed(&both_moved, &[], &["vm-a", "vm-b"], "both", half);
    let pace = ["vm-desktop-keeps-pace"];
    let beside = weighed(&both_moved, &pace, &["vm-a"], "beside", half);
    // Main's moves reach the test named by its subtests, and not the
    // one named whole.
    let unreached = weighed(&second_moved, &["vm-a"], &["vm-b"], "unreached", half);
    let whole = weighed(&both_moved, &["vm-b"], &["vm-a"], "whole", half);
    let long = weighed(
        &both_moved,
        &[],
        &["vm-a", "vm-b"],
        "long",
        PARTED + 93 * 60,
    );
    std::fs::remove_dir_all(&repo).unwrap();
    for (stood, how) in [
        (both, "two tests named by their subtests"),
        (beside, "one named by its subtests beside the pace test"),
        (
            unreached,
            "one named by its subtests beside a whole one main left alone",
        ),
    ] {
        assert!(
            matches!(&stood, Ok(Some(said)) if said.contains("is 30 minutes behind origin's main")
                && said.ends_with("so each one's pass there stands, and the net runs them \
                                   after the merge")),
            "the passes of {how}, at a head half an hour behind main, didn't stand: \
             {stood:?}"
        );
    }
    assert!(
        whole.as_ref().is_err_and(|said| !said.again
            && said
                .why
                .contains("a revert comes too late for vm-b, so each passes only")),
        "a test named whole stood on its pass behind main beside one named by its \
         subtests, or the wrong one was said: {whole:?}"
    );
    assert!(
        long.as_ref().is_err_and(|said| !said.again
            && said.why.contains("is 93 minutes behind")
            && said
                .why
                .ends_with("so each passes only at a head that holds main")),
        "a test named by its subtests stood past the ninety minutes a pass stands for: \
         {long:?}"
    );
}

// The list as it is built in: a lock that moved runs every VM test.
#[test]
fn a_test_of_an_area_main_moved_holds_its_head_to_main_though_named_by_subtests() {
    let (repo, main, head) = apart("stood-area", ("flake.lock", "{}\n"), ("h", "the head's\n"));
    let top = repo.display().to_string();
    let moved = format!(
        "case \"$3\" in *rev={head}#*) echo '[\"/nix/store/a.drv\"]';; \
         *) echo '[\"/nix/store/b.drv\"]';; esac"
    );
    let nix = stand_in(&moved);
    let root = repo.join(".git").join("kept");
    let (at, named) = ((repo.as_path(), top.as_str()), named(&[], &["vm-a"]));
    let turned = at_the_merge_by(&nix, at, (&head, &main), &named, (&root, 0));
    std::fs::remove_dir_all(&repo).unwrap();
    assert!(
        turned.as_ref().is_err_and(|said| !said.again
            && said.why.ends_with(
                "built from: vm-a; a revert comes too late for vm-a, a test of the area \
                 \"flake.lock\", which main moved (flake.lock), so each passes only at a \
                 head that holds main"
            )),
        "a test of an area main moved stood on a pass made without main's move: {turned:?}"
    );
}

#[test]
fn a_revert_comes_too_late_for_a_test_named_whole_or_of_an_area_main_moved() {
    let areas = crate::rules::parse(
        "lock: shell/Lock.qml locks/* => vm-lock-*\n\
         initrd: check:initrd-* => vm-boot-*\n\
         pace: shell/* => vm-desktop-keeps-pace\n\
         window: lock:mycelium => vm-window\n\
         runner: runner/* => vm-* there\n\
         rows: rows/src/* => vm-rows subtests\n\
         every: every/* => vm-*\n",
    )
    .unwrap();
    let files = |files: &[&str]| {
        files
            .iter()
            .map(|&file| file.to_owned())
            .collect::<Vec<_>>()
    };
    let by_subtests =
        |moved: &[&str], mains: &[&str]| late(&areas, &named(&[], moved), moved, &files(mains));
    let lock = ["vm-lock-asks"];
    assert_eq!(
        by_subtests(&lock, &["shell/Fuzzy.js", "locks"]),
        None,
        "a test named by its subtests was held to main by a move to no area of its own"
    );
    assert_eq!(
        by_subtests(&["vm-other", "vm-lock-asks"], &["a", "shell/Lock.qml"]),
        Some(
            "a revert comes too late for vm-lock-asks, a test of the area \"lock\", which \
             main moved (shell/Lock.qml)"
                .to_owned()
        ),
        "a test of an area main moved wasn't held to main, or by the wrong words"
    );
    assert_eq!(
        by_subtests(&["vm-boot-asks"], &[]),
        Some(
            "a revert comes too late for vm-boot-asks, a test of the area \"initrd\", \
             which main may have moved, as whether check:initrd-* moved isn't read here"
                .to_owned()
        ),
        "a test of an area a check names stood, though which checks main moved isn't read"
    );
    assert_eq!(
        by_subtests(&["vm-window"], &["lock:mycelium"]),
        Some(
            "a revert comes too late for vm-window, a test of the area \"window\", which \
             main moved (lock:mycelium)"
                .to_owned()
        ),
        "an input's lock main moved alone held none of the tests its area runs first"
    );
    assert_eq!(
        by_subtests(&["vm-window"], &["flake.lock", "runner/x"]),
        None,
        "a test was held by an area that names every test for what runs them, or by a \
         lock that is no input's alone"
    );
    // #13451: a module's source names the tests that pin it by their
    // subtests, and a revert mends what they find.
    assert_eq!(
        by_subtests(&["vm-rows"], &["rows/src/place.rs"]),
        None,
        "a test of a module's source, owed by its subtests, was held to main by main's \
         move of that source"
    );
    // It is the area that holds none, not its test: main moving an
    // area that guards the test beside the source still holds the head.
    assert_eq!(
        by_subtests(&["vm-rows"], &["rows/src/place.rs", "every/one"]),
        Some(
            "a revert comes too late for vm-rows, a test of the area \"every\", which \
             main moved (every/one)"
                .to_owned()
        ),
        "a test a module's source names was let stand though main moved an area that guards it"
    );
    // The first area that names the test is one main left alone, and
    // the second path of an area is the one main moved.
    assert_eq!(
        by_subtests(&lock, &["every/one"]),
        Some(
            "a revert comes too late for vm-lock-asks, a test of the area \"every\", \
             which main moved (every/one)"
                .to_owned()
        ),
        "a test of two areas wasn't held by the later one, which main moved"
    );
    assert_eq!(
        by_subtests(&lock, &["locks/a\nb"]),
        Some(
            "a revert comes too late for vm-lock-asks, a test of the area \"lock\", which \
             main moved (locks/a b)"
                .to_owned()
        ),
        "a later path of an area wasn't read, or a file's name was said as it came"
    );
    let pace = ["vm-desktop-keeps-pace"];
    assert_eq!(
        late(
            &areas,
            &named(&pace, &[]),
            &pace,
            &files(&["every/one", "shell/a"])
        ),
        None,
        "the pace test, which a revert mends, was held to main"
    );
    assert_eq!(
        by_subtests(&["vm-other"], &["every/one"]),
        Some(
            "a revert comes too late for vm-other, a test of the area \"every\", which \
             main moved (every/one)"
                .to_owned()
        ),
        "a test of an area that runs every test wasn't held to main by its move"
    );
    // Named both ways is owed whole, and one main's moves don't reach
    // holds no head however it was named.
    assert_eq!(
        late(&areas, &named(&["vm-a"], &["vm-a"]), &["vm-a"], &[]),
        Some("a revert comes too late for vm-a".to_owned()),
        "a test named whole and by its subtests stood as one named by its subtests"
    );
    assert_eq!(
        late(&areas, &named(&["vm-a"], &["vm-b"]), &["vm-b"], &[]),
        None,
        "a test named whole that main's moves don't reach held its head to main"
    );
}

// All that keeps an area a check names from holding every head: none
// of the desktop's tests is in one, in the list as it is built in.
#[test]
fn no_area_a_check_names_runs_a_test_of_the_desktops() {
    for area in crate::rules::areas() {
        let by_check = area.paths.iter().any(|path| path.starts_with("check:"));
        let desktops = area
            .tests
            .iter()
            .find(|test| crate::rules::matches(test, "vm-desktop-keeps-pace"));
        assert!(
            !by_check || desktops.is_none(),
            "the area {:?}, which a check names, runs {desktops:?}: main's every move \
             would hold each head that names a desktop test",
            area.name
        );
    }
}

/// A repository whose main holds a lock of two inputs and a list that
/// lets mycelium's move alone, and a head cut from it that adds a
/// file and lets nixpkgs through in its own list: the repository and
/// the head's commit.
fn locked(name: &str) -> (std::path::PathBuf, String) {
    let repo = scratch(name);
    let list = repo.join(crate::rules::lock::LOCK_AFTER);
    fs::create_dir_all(list.parent().unwrap()).unwrap();
    fs::write(&list, "mycelium\n").unwrap();
    let both = lock(&[("mycelium", "a"), ("nixpkgs", "n")]);
    fs::write(repo.join("flake.lock"), both).unwrap();
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-qm", "base"]);
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    fs::write(repo.join("h"), "the head's\n").unwrap();
    fs::write(&list, "mycelium\nnixpkgs\n").unwrap();
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-qm", "topic"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    git_in(&repo, &["checkout", "-q", "main"]);
    (repo, head)
}

// A mycelium bump merges with its VM tests left for the net, but for
// the one its area runs first, so on main it holds that one alone.
#[test]
fn a_lock_main_moved_by_an_input_let_through_holds_only_that_inputs_tests() {
    let (repo, head) = locked("stood-lock");
    let moves = |mycelium: &str, nixpkgs: &str| {
        let moved = lock(&[("mycelium", mycelium), ("nixpkgs", nixpkgs)]);
        fs::write(repo.join("flake.lock"), moved).unwrap();
        git_in(&repo, &["commit", "-qam", "main moves the lock"]);
        let main = git_in(&repo, &["rev-parse", "HEAD"]);
        let lands = lands_as(&repo, &main, &head).unwrap();
        (mains_moves(&repo, (&head, &main, &lands)), main, lands)
    };
    let (let_through, ..) = moves("b", "n");
    // The head's own list lets nixpkgs through, and main's doesn't.
    let (others, main, lands) = moves("b", "m");
    // The window test itself stands now where its subtests name it, so
    // a name of this case's own stands for the one an input ran first.
    let window = "vm-an-input-runs-first";
    let named = named(&[], &["vm-a", window]);
    let of = (head.as_str(), main.as_str(), lands.as_str());
    let unread = held(&repo, ("no-such", of.1, of.2), &named, (&["vm-a"], "said"));
    let whole = held(&repo, of, &named, (&["vm-a"], "said"));
    fs::remove_dir_all(&repo).unwrap();
    // No input is let through now, so the list is the one built in with
    // the line mycelium's lock had while it was one.
    let areas = crate::rules::parse(&format!(
        "{}\nmycelium's lock: lock:mycelium => {window}\n",
        crate::rules::built_in()
    ))
    .expect("the list built in reads with one line more");
    let inputs = let_through.clone().unwrap_or_default();
    assert_eq!(
        let_through,
        Ok(vec!["lock:mycelium".to_owned()]),
        "a lock main moved by mycelium alone wasn't read as that input's"
    );
    assert_eq!(
        (
            late(&areas, &named, &["vm-a"], &inputs),
            late(&areas, &named, &["vm-a", window], &inputs),
        ),
        (
            None,
            Some(format!(
                "a revert comes too late for {window}, a test of the area \"mycelium's \
                 lock\", which main moved (lock:mycelium)"
            ))
        ),
        "a mycelium bump on main held a test its area doesn't run first, or not the one \
         it does"
    );
    assert_eq!(
        others,
        Ok(vec!["flake.lock".to_owned()]),
        "a lock main moved by an input its own list doesn't let through wasn't the \
         lock's, as where the head's list was the one read"
    );
    assert!(
        whole.as_ref().is_err_and(|said| !said.again
            && said.why.ends_with(
                "said; a revert comes too late for vm-a, a test of the area \
                 \"flake.lock\", which main moved (flake.lock), so each passes only at \
                 a head that holds main"
            )),
        "a lock main moved whole didn't hold every test main's moves reach: {whole:?}"
    );
    assert!(
        unread.as_ref().is_err_and(|said| said.again
            && said
                .why
                .starts_with("said; which files main moved couldn't be read (")
            && said.why.ends_with("ask merge-net ready again")),
        "a git that named no file main moved sent the head to take main in, or let \
         its passes stand: {unread:?}"
    );
}

// On 18 December #14822 had the window test named by its subtests, for
// a file that test owns, and was held to main by it for three hours:
// main had moved mycelium's folder in 55 merges since the head parted.
#[test]
fn the_window_test_named_by_its_subtests_stands_though_main_moved_mycelium() {
    let areas = crate::rules::areas();
    let window = "vm-desktop-moves-keep-their-window";
    let own = areas.iter().find(|area| area.name == "mycelium");
    assert_eq!(
        own.map(|area| area.tests.as_slice()),
        Some(&[window.to_owned()][..]),
        "mycelium's area in the list built in doesn't run the window test alone, so \
         what stands past its move is no longer what late.rs names"
    );
    let (moved, mains) = ([window], ["mycelium/src/main.rs".to_owned()]);
    assert_eq!(
        late(&areas, &named(&[], &moved), &moved, &mains),
        None,
        "the window test, named by its subtests, was held to main by main's move of \
         mycelium's source, which a revert mends"
    );
    assert_eq!(
        late(&areas, &named(&moved, &[]), &moved, &mains),
        Some(format!("a revert comes too late for {window}")),
        "a head of mycelium's own, which names the window test whole, wasn't held to \
         main by it"
    );
    // Only its own area stands aside: the lock, moved whole, holds it.
    assert_eq!(
        late(
            &areas,
            &named(&[], &moved),
            &moved,
            &["flake.lock".to_owned()]
        ),
        Some(format!(
            "a revert comes too late for {window}, a test of the area \"flake.lock\", \
             which main moved (flake.lock)"
        )),
        "the window test stood past a move of the lock, whose area names every test"
    );
    let greeter = ["vm-greeter-signs-in"];
    assert_eq!(
        late(
            &areas,
            &named(&[], &greeter),
            &greeter,
            &["modules/greetd/default.nix".to_owned()]
        ),
        Some(
            "a revert comes too late for vm-greeter-signs-in, a test of the area \
             \"greeter and lock\", which main moved (modules/greetd/default.nix)"
                .to_owned()
        ),
        "a test of the greeter's area, named by its subtests, stood past main's move \
         of that area"
    );
}

// The line named one file where main had moved 397 of the area's,
// the first by its letters, and that page was read as the cause.
#[test]
fn a_head_held_by_an_area_main_moved_is_told_how_many_of_its_files_moved() {
    let areas = crate::rules::parse("lock: shell/Lock.qml locks/* => vm-lock-*\n").unwrap();
    let moved = ["vm-lock-asks"];
    let mains = ["a", "locks/a", "shell/Lock.qml", "locks/b"].map(str::to_owned);
    assert_eq!(
        late(&areas, &named(&[], &moved), &moved, &mains),
        Some(
            "a revert comes too late for vm-lock-asks, a test of the area \"lock\", which \
             main moved (shell/Lock.qml and 2 more of its files)"
                .to_owned()
        ),
        "a head held by an area main moved three files of was told of one, as if that \
         file were the cause"
    );
}

// A file main renamed out of an area moved it, and a name git would
// quote is read as the tree has it.
#[test]
fn what_main_moved_is_each_file_by_its_own_name_and_the_one_it_left() {
    let repo = scratch("stood-moves");
    fs::create_dir_all(repo.join("locks")).unwrap();
    fs::write(repo.join("locks/a"), "a lock's file\n").unwrap();
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-qm", "base"]);
    git_in(&repo, &["checkout", "-q", "-b", "topic"]);
    fs::write(repo.join("h"), "the head's\n").unwrap();
    git_in(&repo, &["add", "-A"]);
    git_in(&repo, &["commit", "-qm", "topic"]);
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    git_in(&repo, &["checkout", "-q", "main"]);
    git_in(&repo, &["mv", "locks/a", "a \"b\""]);
    git_in(&repo, &["commit", "-qm", "main renames it"]);
    let main = git_in(&repo, &["rev-parse", "HEAD"]);
    let lands = lands_as(&repo, &main, &head).unwrap();
    let moved = mains_moves(&repo, (&head, &main, &lands));
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        moved,
        Ok(vec!["a \"b\"".to_owned(), "locks/a".to_owned()]),
        "what main moved wasn't the file it renamed, by both its names as the tree has \
         them"
    );
}
