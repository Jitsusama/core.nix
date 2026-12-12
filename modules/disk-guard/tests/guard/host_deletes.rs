//! How the reclaimer spaces a pass's Nix deletes: what garbage it keeps
//! for a rest or a writer, whether keeping it ends a pass reaching for
//! room, and what it says its deletes took. Apart from the rest of
//! `host`'s scenarios so neither file passes 800 lines.

use disk_guard::band::{Band, DELETE_PAYS};
use disk_guard::host::{Reclaim, Scan};
use disk_guard::pass::{Outcome, Reclaimer};
use disk_guard::plan::{Candidate, Class};
use disk_guard::survey::{Action, Offer};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Batches of Nix's garbage in `dir`, each its paths under `dir/store`,
/// made there, and the size the listing gave it, deleted by `nix`.
fn batches(dir: &Path, nix: &Path, given: &[(&[&str], u64)]) -> Vec<Offer> {
    given
        .iter()
        .enumerate()
        .map(|(order, (names, size))| Offer {
            candidate: Candidate {
                path: dir.join(format!("store#garbage-{order}")),
                class: Class::Garbage {
                    kept: false,
                    order: u16::try_from(order).unwrap(),
                },
                idle: 0.0,
                size: *size,
                occupied: false,
                session_keeps: None,
                spent: false,
                checkout: None,
            },
            action: Action::Collect {
                root: dir.to_owned(),
                nix: nix.to_owned(),
                roots: dir.join("temproots"),
                database: dir.join("db"),
                paths: names
                    .iter()
                    .map(|name| store_path(dir, name).to_str().unwrap().to_owned())
                    .collect(),
                links: std::collections::BTreeSet::new(),
            },
            device: 0,
        })
        .collect()
}

/// The store path `name` in `dir`, made.
fn store_path(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join("store").join(name);
    fs::create_dir_all(&path).unwrap();
    path
}

/// A batch of Nix's garbage in `dir`, one path the listing sized at
/// `size`, with no Nix to run, judged by `judge` with a nearly full
/// reclaimer whose deletes are spaced, resting as `resting` says and only
/// for deletes that took too little as `little` says.
fn spaced_batch(
    dir: &Path,
    size: u64,
    resting: bool,
    little: bool,
    judge: impl FnOnce(&mut Reclaim<'_>, &Candidate),
) {
    let offers = batches(dir, &dir.join("no-nix"), &[(&["aaa-old"], size)]);
    let proc = tempfile::tempdir().unwrap();
    let mut scan = Scan::new(proc.path(), &proc.path().join("locks"), 42, Duration::ZERO);
    let mut reclaim = Reclaim::new(&offers, &mut scan)
        .during(Band::NearlyFull)
        .spacing_deletes(true, resting, little);
    judge(&mut reclaim, &offers[0].candidate);
}

const RESTS: &str = "Nix's deletes rest, each reading all its links";

#[test]
fn garbage_kept_for_a_rest_for_little_doesnt_end_a_pass_and_any_other_rest_does() {
    // Nearly full, a pass whose garbage took too little takes what else it
    // may, a batch of a GiB behind it included, an account's ask too; short
    // of nearly full, a pass waits with the garbage rather than take what
    // costs more to lose.
    for (little, waits) in [(true, false), (false, true)] {
        let dir = tempfile::tempdir().unwrap();
        spaced_batch(dir.path(), 4096, true, little, |reclaim, candidate| {
            assert_eq!(reclaim.reclaim(candidate), Outcome::Kept(RESTS.to_owned()));
            assert_eq!(
                reclaim.waiting(),
                waits,
                "garbage kept for a rest, for little: {little}"
            );
            let deletes = reclaim.deletes();
            assert!(deletes.rested && deletes.again(), "{little}: {deletes:?}");
            let taken = reclaim.take_collected().taken;
            assert!(taken.is_empty(), "a kept batch counted");
        });
    }
}

#[test]
fn a_batch_the_listing_sizes_at_a_gib_goes_to_nix_through_a_rest_for_little() {
    // A switch or an expired generation can leave tens of GiB of garbage
    // while a rest after a delete of kilobytes runs, and that isn't the
    // little the rest is for: kept, the guard's pass would take dearer
    // files, and an account's ask would wait with its own.
    let dir = tempfile::tempdir().unwrap();
    spaced_batch(dir.path(), DELETE_PAYS, true, true, |reclaim, candidate| {
        let outcome = reclaim.reclaim(candidate);
        assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
        let deletes = reclaim.deletes();
        assert!(deletes.last.is_some(), "Nix wasn't tried");
        assert!(!deletes.again(), "kept: {deletes:?}");
        // Nix couldn't run, so the delete took nothing to judge.
        let taken = reclaim.take_collected().taken;
        assert!(taken.is_empty(), "a failed delete counted");
    });
    let dir = tempfile::tempdir().unwrap();
    spaced_batch(
        dir.path(),
        DELETE_PAYS,
        true,
        false,
        |reclaim, candidate| {
            let kept = Outcome::Kept(RESTS.to_owned());
            assert_eq!(
                reclaim.reclaim(candidate),
                kept,
                "a whole rest let a GiB by"
            );
        },
    );
}

#[test]
fn garbage_kept_for_a_writer_ends_a_pass_however_little_the_deletes_took() {
    // The garbage waits for a lock, not for having taken too little, so a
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
        assert!(!reclaim.deletes().rested, "kept for the rest");
    });
}

#[test]
fn a_batch_temporary_roots_hold_whole_is_no_delete_to_judge() {
    // An evaluation can take up a batch's every path between the offer and
    // the delete: Nix never runs, and what the listing sized says nothing
    // of what the garbage frees.
    let dir = tempfile::tempdir().unwrap();
    let held = store_path(dir.path(), "aaa-old");
    fs::create_dir_all(dir.path().join("temproots")).unwrap();
    fs::write(
        dir.path().join("temproots/4242"),
        format!("{}\0", held.display()),
    )
    .unwrap();
    for size in [4096, DELETE_PAYS] {
        spaced_batch(dir.path(), size, false, false, |reclaim, candidate| {
            let outcome = reclaim.reclaim(candidate);
            assert_eq!(outcome, Outcome::Reclaimed, "{size}");
            assert_eq!(reclaim.deletes().last, None, "{size}: Nix ran");
            assert!(
                reclaim.take_collected().taken.is_empty(),
                "{size}: a delete Nix never ran counted"
            );
        });
    }
}

#[test]
fn a_pass_took_what_its_deletes_left_gone_however_each_ended() {
    // Nix refuses a call whole when a path in it is alive, and is run again
    // without it, so a batch whose every path is alive took nothing and can
    // neither begin nor end a rest for little. A path the system refuses
    // stops Nix there, and a delete failing part way stops it too, each
    // keeping what went before, which it took all the same. A path gone
    // before its delete began, as Nix's own collection may take one in a
    // pass's hours, is none of its taking.
    let dir = tempfile::tempdir().unwrap();
    let nix = crate::garbage_delete::deleting_nix(dir.path());
    let offers = batches(
        dir.path(),
        &nix,
        &[
            (&["aaa-first", "aab-gone"], 2 * 4096),
            (&["bbb-second", "ccc-alive"], 8192),
            (&["ddd-alive"], DELETE_PAYS),
            (&["eee-taken", "fff-refused", "ggg-after"], 3 * 4096),
            (&["hhh-taken", "iii-refused"], 2 * 4096),
        ],
    );
    let named = |name: &str| dir.path().join("store").join(name);
    fs::remove_dir(named("aab-gone")).unwrap();
    for marked in ["ccc-alive", "ddd-alive", "fff-refused", "iii-refused"] {
        let (_, mark) = marked.split_once('-').unwrap();
        fs::write(format!("{}.{mark}", named(marked).display()), "").unwrap();
    }
    let breaking = [(&["jjj-taken", "kkk-breaks"][..], 2 * 4096)];
    let breaking = batches(dir.path(), &nix, &breaking);
    fs::write(format!("{}.breaks", named("kkk-breaks").display()), "").unwrap();
    let proc = tempfile::tempdir().unwrap();
    let mut scan = Scan::new(proc.path(), &proc.path().join("locks"), 42, Duration::ZERO);
    let mut reclaim = Reclaim::new(&offers, &mut scan)
        .during(Band::NearlyFull)
        .spacing_deletes(false, false, false);
    for offer in &offers {
        let outcome = reclaim.reclaim(&offer.candidate);
        let path = offer.candidate.path.display();
        assert_eq!(outcome, Outcome::Reclaimed, "{path}");
    }
    let taken = [
        "aaa-first",
        "bbb-second",
        "eee-taken",
        "ggg-after",
        "hhh-taken",
    ];
    let kept = ["ccc-alive", "ddd-alive", "fff-refused", "iii-refused"];
    for name in taken {
        assert!(!named(name).exists(), "{name} is still there");
    }
    for name in kept {
        assert!(named(name).exists(), "{name} went");
    }
    let store = |name: &str| named(name).to_str().unwrap().to_owned();
    let collected = reclaim.take_collected();
    let went = taken.map(store);
    assert_eq!(collected.taken, went, "took other than what went");
    let revived = ["ccc-alive", "ddd-alive"].map(store);
    assert_eq!(collected.revived, revived, "what came alive");
    let refused = ["fff-refused", "iii-refused"].map(store);
    assert_eq!(collected.refused, refused, "what the system refused");
    assert!(reclaim.take_collected().taken.is_empty(), "taken twice");
    // A delete failing part way is a failure, and took what went before.
    let mut scan = Scan::new(proc.path(), &proc.path().join("locks"), 42, Duration::ZERO);
    let mut reclaim = Reclaim::new(&breaking, &mut scan)
        .during(Band::NearlyFull)
        .spacing_deletes(false, false, false);
    let outcome = reclaim.reclaim(&breaking[0].candidate);
    assert!(matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    assert!(named("kkk-breaks").exists(), "the breaking path went");
    assert_eq!(reclaim.take_collected().taken, [store("jjj-taken")]);
}

#[test]
fn the_rest_follows_the_last_delete_that_took_not_a_refusal_after_it() {
    // Nix refuses a batch come alive in moments, and a rest timed from that
    // let the small garbage go again seconds after a delete of minutes.
    let dir = tempfile::tempdir().unwrap();
    let nix = crate::garbage_delete::deleting_nix(dir.path());
    let given = [(&["aaa-slow"][..], 4096), (&["bbb-alive"][..], 4096)];
    let offers = batches(dir.path(), &nix, &given);
    let named = |name: &str| dir.path().join("store").join(name);
    for marked in ["aaa-slow", "bbb-alive"] {
        let (_, mark) = marked.split_once('-').unwrap();
        fs::write(format!("{}.{mark}", named(marked).display()), "").unwrap();
    }
    let proc = tempfile::tempdir().unwrap();
    let mut scan = Scan::new(proc.path(), &proc.path().join("locks"), 42, Duration::ZERO);
    let mut reclaim = Reclaim::new(&offers, &mut scan)
        .during(Band::NearlyFull)
        .spacing_deletes(false, false, false);
    for offer in &offers {
        let outcome = reclaim.reclaim(&offer.candidate);
        assert!(!matches!(outcome, Outcome::Failed(_)), "{outcome:?}");
    }
    assert!(!named("aaa-slow").exists(), "the slow path stayed");
    let last = reclaim.take_collected().deletes.last;
    let timed = last.is_some_and(|last| last >= 1.0);
    assert!(timed, "timed from the refusal: {last:?}");
}
