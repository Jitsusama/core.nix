//! What a change moves outside the crate's folder, judged against a
//! record a case writes, with git and the cache asked of nothing.

use std::collections::BTreeSet;

use super::*;

use Touched::{Changed, Input};

/// The check each case judges.
const CHECK: &str = "tests-in-dev";

/// The head each case's record is of, as a run says it.
const HEAD: &str = "0123456789ab";

/// An input of the lock's the check read, by its source's store path.
const READ_INPUT: &str = "/nix/store/aaaa-source";

/// What a change of the crate's lines and of `outside` moves.
fn own(outside: &[&str]) -> Vec<String> {
    let crates = ["mycelium/src/a.rs", "mycelium/tests/ties.rs"];
    let files = crates.iter().chain(outside);
    files.map(|file| (*file).to_owned()).collect()
}

/// `paths`, as a record keeps them.
fn kept(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

/// A change judged from a record in which the check read the flake, the
/// crate's source, a crate beside it that it builds with, and one input
/// of the lock's, where `moved` is what moved since that the gate's run
/// doesn't speak for.
fn judged(moved: &[(&str, Touched)]) -> Outside<'static> {
    let reads = Reads {
        read: kept(&["flake.nix", "mycelium/src/a.rs", "shared/src/lib.rs"]),
        inputs: Some(kept(&[READ_INPUT])),
        ..Reads::default()
    };
    Outside::judged(Ok(Judged {
        head: HEAD.to_owned(),
        each: BTreeMap::from([(CHECK.to_owned(), reads)]),
        moved: moved
            .iter()
            .map(|(file, how)| ((*file).to_owned(), *how))
            .collect(),
        listed: Listed::default(),
    }))
}

#[test]
fn a_change_of_the_crate_alone_is_judged_by_no_record() {
    let unasked = Outside::judged(Err("a record was asked for".to_owned()));
    assert_eq!(
        unasked.keeps(CHECK, &own(&[])),
        None,
        "a change that moves nothing outside mycelium/ needs no record to be left"
    );
    assert_eq!(unasked.head(), None, "and names no head it was judged from");
}

#[test]
fn a_path_outside_the_crate_that_the_check_never_read_keeps_nothing_built() {
    let outside = ["tools/merge-net/his-side.txt", "docs/net.md"];
    let judged = judged(&[(outside[0], Changed), (outside[1], Changed)]);
    assert_eq!(
        judged.keeps(CHECK, &own(&outside)),
        None,
        "a page and a list no evaluation of the check read can't move its derivation"
    );
    assert_eq!(
        judged.head(),
        Some(HEAD),
        "what is left so names the head it was judged from"
    );
}

#[test]
fn a_path_outside_the_crate_that_the_check_read_keeps_it_built() {
    for (file, how, own_file, why) in [
        (
            "shared/src/lib.rs",
            Changed,
            "shared/src/lib.rs",
            "the change moves shared/src/lib.rs, which tests-in-dev read at 0123456789ab",
        ),
        (
            "flake.nix",
            Changed,
            "flake.nix",
            "the change moves flake.nix, which tests-in-dev read at 0123456789ab",
        ),
        (
            READ_INPUT,
            Input,
            "flake.lock",
            "the change moves the input /nix/store/aaaa-source of the lock's, which \
             tests-in-dev read at 0123456789ab",
        ),
    ] {
        let judged = judged(&[("docs/net.md", Changed), (file, how)]);
        assert_eq!(
            judged
                .keeps(CHECK, &own(&["docs/net.md", own_file]))
                .as_deref(),
            Some(why),
            "{file} is one the check's evaluation read, so its derivation may have moved by it"
        );
    }
}

#[test]
fn an_input_of_the_locks_the_check_never_read_keeps_nothing_built() {
    let judged = judged(&[("/nix/store/bbbb-source", Input)]);
    assert_eq!(
        judged.keeps(CHECK, &own(&["flake.lock"])),
        None,
        "a lock that moved only an input the check never read can't move its derivation"
    );
}

#[test]
fn what_main_moved_since_the_record_keeps_the_check_built_where_it_can_move_what_it_reads() {
    for (file, why) in [
        (
            "shared/src/lib.rs",
            "main moved shared/src/lib.rs since 0123456789ab, where the nearest record of what \
             tests-in-dev read stands",
        ),
        (
            "mycelium/nix/package.nix",
            "main moved mycelium/nix/package.nix since 0123456789ab, where the nearest record \
             of what tests-in-dev read stands",
        ),
    ] {
        let judged = judged(&[("docs/net.md", Changed), (file, Changed)]);
        assert_eq!(
            judged.keeps(CHECK, &own(&["docs/net.md"])).as_deref(),
            Some(why),
            "{file} moved between the record and the base, so the base may read what the \
             record doesn't say"
        );
    }
}

#[test]
fn with_no_record_or_none_of_the_check_a_path_outside_the_crate_keeps_it_built() {
    let unrecorded = Outside::of("/none", "x86_64-linux", Some("fedc"), None);
    assert_eq!(
        unrecorded.keeps(CHECK, &own(&["docs/net.md"])).as_deref(),
        Some(
            "no record of what each check read stands at the base or at a head of main \
             shortly before it, to judge what the change moves outside mycelium/ by"
        ),
        "nothing can be said of a path where no record stands, so the check is built"
    );
    let judged = judged(&[("docs/net.md", Changed)]);
    assert_eq!(
        judged
            .keeps("tests-static", &own(&["docs/net.md"]))
            .as_deref(),
        Some(
            "the record at 0123456789ab holds nothing of what tests-static read, to judge \
             what the change moves outside mycelium/ by"
        ),
        "a check the record lacks is built, as a gate evaluates one it lacks"
    );
}
