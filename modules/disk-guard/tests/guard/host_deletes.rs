//! How the reclaimer spaces a pass's Nix deletes: what garbage it keeps
//! for a rest or a writer, whether keeping it ends a pass reaching for
//! room, and what it says its deletes took. Apart from the rest of
//! `host`'s scenarios so neither file passes 800 lines.

use disk_guard::band::{Band, DELETE_PAYS};
use disk_guard::host::{ForLittle, Reclaim, Scan};
use disk_guard::pass::{Outcome, Reclaimer};
use disk_guard::plan::{Candidate, Class};
use disk_guard::survey::{Action, Offer};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// A batch of Nix's garbage in `dir`, one path the listing sized at
/// `size`, with no Nix to run, judged by `judge` with a nearly full
/// reclaimer whose deletes are spaced, resting as `resting` says and
/// meeting a rest for little as `little` does.
fn spaced_batch(
    dir: &Path,
    size: u64,
    resting: bool,
    little: ForLittle,
    judge: impl FnOnce(&mut Reclaim<'_>, &Candidate),
) {
    let old = dir.join("store/aaa-old");
    fs::create_dir_all(&old).unwrap();
    let offers = [Offer {
        candidate: Candidate {
            path: dir.join("store#garbage-0"),
            class: Class::Garbage {
                kept: false,
                order: 0,
            },
            idle: 0.0,
            size,
            occupied: false,
            spent: false,
            checkout: None,
        },
        action: Action::Collect {
            root: dir.to_owned(),
            nix: dir.join("no-nix"),
            roots: dir.join("temproots"),
            database: dir.join("db"),
            paths: vec![old.to_str().unwrap().to_owned()],
            links: std::collections::BTreeSet::new(),
        },
        device: 0,
    }];
    let proc = tempfile::tempdir().unwrap();
    let mut scan = Scan::new(proc.path(), &proc.path().join("locks"), 42, Duration::ZERO);
    let mut reclaim = Reclaim::new(&offers, &mut scan)
        .during(Band::NearlyFull)
        .spacing_deletes(true, resting, little);
    judge(&mut reclaim, &offers[0].candidate);
}

const RESTS: &str = "Nix's deletes rest, each reading all its links";

#[test]
fn garbage_kept_for_a_rest_for_little_ends_only_an_ask_and_any_other_rest_ends_a_pass() {
    // Nearly full, the guard's own pass whose garbage took too little takes
    // what else it may; an account's ask waits with it, as it reads any
    // other answer as its garbage taken; short of nearly full, a pass waits
    // with the garbage rather than take what costs more to lose.
    for (little, waits) in [
        (ForLittle::GoesOn, false),
        (ForLittle::Waits, true),
        (ForLittle::No, true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        spaced_batch(dir.path(), 4096, true, little, |reclaim, candidate| {
            assert_eq!(reclaim.reclaim(candidate), Outcome::Kept(RESTS.to_owned()));
            assert_eq!(
                reclaim.waiting(),
                waits,
                "garbage kept for a rest, {little:?}"
            );
            assert_eq!(
                reclaim.deletes().listed,
                None,
                "a kept batch counted as taken"
            );
        });
    }
}

#[test]
fn a_batch_the_listing_sizes_at_a_gib_goes_to_nix_through_a_rest_for_little_whoever_asked() {
    // A switch or an expired generation can leave tens of GiB of garbage
    // while a rest after a delete of kilobytes runs, and that isn't the
    // little the rest is for: kept, the guard's pass would take dearer
    // files, and an account's ask would wait with its own.
    for little in [ForLittle::GoesOn, ForLittle::Waits] {
        let dir = tempfile::tempdir().unwrap();
        spaced_batch(
            dir.path(),
            DELETE_PAYS,
            true,
            little,
            |reclaim, candidate| {
                let outcome = reclaim.reclaim(candidate);
                assert!(
                    matches!(outcome, Outcome::Failed(_)),
                    "{little:?}: {outcome:?}"
                );
                let deletes = reclaim.deletes();
                assert!(deletes.last.is_some(), "{little:?}: Nix wasn't tried");
                assert!(!deletes.again, "{little:?}: kept for another look");
                // Nix couldn't run, so the delete took nothing to judge.
                assert_eq!(deletes.listed, None, "{little:?}: a failed delete counted");
            },
        );
    }
    let dir = tempfile::tempdir().unwrap();
    spaced_batch(
        dir.path(),
        DELETE_PAYS,
        true,
        ForLittle::No,
        |reclaim, candidate| {
            let outcome = reclaim.reclaim(candidate);
            assert_eq!(
                outcome,
                Outcome::Kept(RESTS.to_owned()),
                "a whole rest let a GiB by"
            );
        },
    );
}

#[test]
fn garbage_kept_for_a_writer_ends_a_pass_however_little_the_last_delete_took() {
    // The garbage waits for a lock, not for having taken too little, so a
    // process holding Nix's database can't steer the pass onto dearer files.
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("db")).unwrap();
    let shared = dir.path().join("db/db.sqlite-shm");
    fs::write(&shared, vec![0; 4096]).unwrap();
    let _writing = crate::nix_database::locked(&shared, libc::F_WRLCK, 120, 1);
    spaced_batch(
        dir.path(),
        4096,
        false,
        ForLittle::GoesOn,
        |reclaim, candidate| {
            assert_eq!(
                reclaim.reclaim(candidate),
                Outcome::Kept("another process is writing Nix's database".to_owned())
            );
            assert!(reclaim.waiting(), "went on past garbage a writer holds");
        },
    );
}

#[test]
fn a_batch_temporary_roots_hold_whole_is_no_delete_to_judge() {
    // An evaluation can take up a batch's every path between the offer and
    // the delete: Nix never runs, and what the listing sized says nothing
    // of what the garbage frees.
    let dir = tempfile::tempdir().unwrap();
    let held = dir.path().join("store/aaa-old");
    fs::create_dir_all(dir.path().join("temproots")).unwrap();
    fs::write(
        dir.path().join("temproots/4242"),
        format!("{}\0", held.display()),
    )
    .unwrap();
    for size in [4096, DELETE_PAYS] {
        spaced_batch(
            dir.path(),
            size,
            false,
            ForLittle::No,
            |reclaim, candidate| {
                let outcome = reclaim.reclaim(candidate);
                assert_eq!(outcome, Outcome::Reclaimed, "{size}");
                let deletes = reclaim.deletes();
                assert_eq!(deletes.last, None, "{size}: Nix ran");
                assert_eq!(
                    deletes.listed, None,
                    "{size}: a delete Nix never ran counted"
                );
            },
        );
    }
}
