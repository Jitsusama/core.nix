//! How the reclaimer spaces a pass's Nix deletes: what garbage it keeps
//! for a rest or a writer, and whether keeping it ends a pass reaching for
//! room. Apart from the rest of `host`'s scenarios so neither file passes
//! 800 lines.

use disk_guard::band::{Band, DELETE_PAYS};
use disk_guard::host::{Reclaim, Scan};
use disk_guard::pass::{Outcome, Reclaimer};
use disk_guard::plan::{Candidate, Class};
use disk_guard::survey::{Action, Offer};
use std::fs;
use std::path::Path;
use std::time::Duration;

/// A batch of Nix's garbage in `dir` that the listing sized at `size`, with
/// no Nix to run, judged by `judge` with a nearly full reclaimer whose
/// deletes are spaced, resting as `resting` says and only for little as
/// `for_little` does.
fn spaced_batch(
    dir: &Path,
    size: u64,
    resting: bool,
    for_little: bool,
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
        .spacing_deletes(true, resting, for_little);
    judge(&mut reclaim, &offers[0].candidate);
}

const RESTS: &str = "Nix's deletes rest, each reading all its links";

#[test]
fn garbage_kept_for_a_rest_for_little_doesnt_end_a_pass_but_one_for_any_other_rest_does() {
    // Nearly full, a pass whose garbage freed too little takes what else it
    // may; short of nearly full, it waits with the garbage rather than take
    // what costs more to lose.
    for for_little in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        spaced_batch(dir.path(), 4096, true, for_little, |reclaim, candidate| {
            assert_eq!(reclaim.reclaim(candidate), Outcome::Kept(RESTS.to_owned()));
            assert_eq!(
                reclaim.waiting(),
                !for_little,
                "garbage kept for a rest, only for little {for_little}"
            );
        });
    }
}

#[test]
fn a_batch_the_listing_sizes_at_a_gib_isnt_kept_for_a_rest_for_little() {
    // A switch or an expired generation can leave tens of GiB of garbage
    // while a rest after a delete of kilobytes runs, and that isn't the
    // little the rest is for: kept, the pass would take dearer files.
    let dir = tempfile::tempdir().unwrap();
    spaced_batch(dir.path(), DELETE_PAYS, true, true, |reclaim, candidate| {
        let outcome = reclaim.reclaim(candidate);
        assert_ne!(
            outcome,
            Outcome::Kept(RESTS.to_owned()),
            "kept a GiB for little"
        );
        assert!(!reclaim.waiting(), "{outcome:?}");
    });
    let dir = tempfile::tempdir().unwrap();
    spaced_batch(
        dir.path(),
        DELETE_PAYS,
        true,
        false,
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
fn garbage_kept_for_a_writer_ends_a_pass_however_little_the_last_delete_freed() {
    // The garbage waits for a lock, not for having freed too little, so a
    // process holding Nix's database can't steer the pass onto dearer files.
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("db")).unwrap();
    let shared = dir.path().join("db/db.sqlite-shm");
    fs::write(&shared, vec![0; 4096]).unwrap();
    let _writing = crate::nix_database::locked(&shared, libc::F_WRLCK, 120, 1);
    spaced_batch(dir.path(), 4096, false, true, |reclaim, candidate| {
        assert_eq!(
            reclaim.reclaim(candidate),
            Outcome::Kept("another process is writing Nix's database".to_owned())
        );
        assert!(reclaim.waiting(), "went on past garbage a writer holds");
    });
}
