//! When a store says the refusal it keeps of a machine's link was
//! kept: a time beside the why, in whole seconds since the epoch,
//! for as long as the why stands and no longer. One body of asserts
//! runs over the folders and over the fake, so the fake can't drift
//! from what the folders do; the folders alone date it by the
//! writing of the file that keeps the why, and date no file that no
//! why is read from.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::removed::folders;
use crate::store::{Store, memory};

/// When `store` says the refusal it keeps of `machine`'s link was
/// kept. A stand-in that says none, for a store that answers no
/// such time.
fn refused_at(_store: &impl Store, _machine: &str) -> Option<i64> {
    None
}

/// Now, in whole seconds since the epoch.
fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// Whether `at` is a time a refusal kept from `before` to `after`
/// is dated: a file is dated by a clock that may read a moment
/// behind the one asked here, so the second before `before` counts.
fn dated_within(at: Option<i64>, before: i64, after: i64) -> bool {
    at.is_some_and(|at| (before - 1..=after).contains(&at))
}

/// Dates the file at `path` as written `millis` after the epoch.
fn written_at(path: &Path, millis: u64) {
    written(path, UNIX_EPOCH + Duration::from_millis(millis));
}

/// Dates the file at `path` as written at `at`.
fn written(path: &Path, at: SystemTime) {
    (fs::File::options().write(true).open(path))
        .and_then(|file| file.set_modified(at))
        .expect("the file is dated");
}

/// `at`, a file's time, in whole seconds since the epoch, as the
/// folders say one. A stand-in that says none, for folders that
/// say no such count.
fn whole_seconds(_at: SystemTime) -> Option<i64> {
    None
}

/// Dates the refusal the fake keeps of `machine`'s link as kept at
/// `at`. A stand-in that dates nothing, for a fake that keeps no
/// such time.
fn fake_dated(_store: &memory::Memory, _machine: &str, _at: i64) {}

/// Says aloud that the leg `of` a case judged nothing, where this
/// system's clock builds no time so far off: past what a test's run
/// holds back of a case that passes, so every log of a run on such
/// a system shows it.
fn judged_nothing(of: &str) {
    let said = format!("refused_at.rs: {of}: judged nothing, this clock builds no such time\n");
    io::stderr().write_all(said.as_bytes()).expect("said aloud");
}

/// A time well before any a case runs at, in whole seconds since
/// the epoch.
const LONG_AGO: i64 = 1_700_000_000;

/// What any store answers of when a refusal was kept: none before
/// one is, the time of the keeping while its why stands, each
/// machine's its own, the last kept over any before it, and none
/// once a link is admitted. `earlier` dates the refusal kept of a
/// machine as one kept at a time, as each store can.
fn a_refusal_is_dated_while_it_stands<S: Store>(store: &S, earlier: impl Fn(&S, &str, i64)) {
    assert_eq!(refused_at(store, "tern"), None, "never refused");
    let before = now();
    store
        .refuse_link("tern", "tern speaks link version 3")
        .expect("the refusal is kept");
    let after = now();
    let at = refused_at(store, "tern");
    assert!(
        dated_within(at, before, after),
        "a refusal kept from {before} to {after} is dated then: {at:?}"
    );
    assert_eq!(
        refused_at(store, "kestrel"),
        None,
        "another machine's is its own"
    );
    assert_eq!(
        store.link_refused("tern").as_deref(),
        Some("tern speaks link version 3"),
        "and its why stands as it was kept"
    );

    earlier(store, "tern", LONG_AGO);
    assert_eq!(refused_at(store, "tern"), Some(LONG_AGO), "kept long ago");
    let before = now();
    store
        .refuse_link("tern", "tern speaks link version 3")
        .expect("the same refusal is kept over it");
    let at = refused_at(store, "tern");
    assert!(
        dated_within(at, before, now()),
        "one kept again from {before} is dated anew, over the one before: {at:?}"
    );
    store
        .link_admitted("tern")
        .expect("the refusal is forgotten");
    assert_eq!(refused_at(store, "tern"), None, "a link admitted ends it");
}

#[test]
fn the_folders_date_a_refusal_while_it_stands() {
    let (_dir, store, claims) = folders();
    a_refusal_is_dated_while_it_stands(&store, |_, machine, at| {
        let millis = u64::try_from(at).expect("a time after the epoch") * 1000;
        written_at(&claims.join(format!("{machine}.refused")), millis);
    });
}

#[test]
fn the_fake_dates_a_refusal_while_it_stands() {
    a_refusal_is_dated_while_it_stands(&memory::Memory::default(), fake_dated);
}

// The folders keep no time of their own: the file that keeps the
// why is written anew at each refusal, and its writing is the time,
// the part of a second dropped. So a refusal kept by a build that
// answers no time is dated too.
#[test]
fn the_folders_date_a_refusal_by_the_writing_of_its_file() {
    let (_dir, store, claims) = folders();
    store
        .refuse_link("tern", "tern speaks link version 3")
        .expect("the refusal is kept");
    written_at(&claims.join("tern.refused"), 1_700_000_000_900);
    assert_eq!(
        refused_at(&store, "tern"),
        Some(LONG_AGO),
        "the writing of its file, in whole seconds"
    );
}

// A file's time is said in whole seconds, the part of a second
// dropped downward on either side of the epoch: a file dated before
// it is a refusal all the same, and a time a part of a second
// before the epoch is no time at it or after. Held by the count
// alone, since a file system may keep no time before the epoch. The
// count's furthest second is said whole and with a part of a second
// to drop, and a time past it is none: each of the three where the
// clock builds a time so far off, and said aloud where it builds
// none.
#[test]
fn a_files_time_is_said_in_whole_seconds_dropped_downward() {
    let after = |millis: u64| whole_seconds(UNIX_EPOCH + Duration::from_millis(millis));
    let before = |millis: u64| whole_seconds(UNIX_EPOCH - Duration::from_millis(millis));
    assert_eq!(after(1_700_000_000_900), Some(LONG_AGO), "after the epoch");
    assert_eq!(after(0), Some(0), "the epoch itself");
    assert_eq!(before(90_000), Some(-90), "whole seconds before it");
    assert_eq!(
        before(90_500),
        Some(-91),
        "a part of a second more, downward"
    );
    assert_eq!(
        before(400),
        Some(-1),
        "under a second before it is no epoch"
    );

    let far = |secs: u64, nanos: u32| UNIX_EPOCH.checked_sub(Duration::new(secs, nanos));
    let least = Some(i64::MIN);
    for (secs, nanos, said, of) in [
        (1 << 63, 0, least, "the furthest the count holds"),
        ((1 << 63) - 1, 500_000_000, least, "half a second less far"),
        (1 << 63, 1, None, "further than the count holds"),
    ] {
        match far(secs, nanos) {
            Some(at) => assert_eq!(whole_seconds(at), said, "{of}"),
            None => judged_nothing(of),
        }
    }
}

// Only a file a why is read from is dated. A folder in a refusal's
// place, a file cut short as a machine lost power, or one that
// holds no why says no refusal to a read of the why, so it says no
// time either: a record that said a refusal `mycelium health`
// reads none of would be two words of one machine. One that holds
// a why beside them is dated, so no time is none for want of one.
#[test]
fn the_folders_date_no_file_that_no_why_is_read_from() {
    let (_dir, store, claims) = folders();
    store
        .refuse_link("kestrel", "kestrel speaks link version 3")
        .expect("the refusal is kept");
    assert!(
        refused_at(&store, "kestrel").is_some(),
        "a file that holds a why is dated"
    );

    fs::create_dir(claims.join("tern.refused")).expect("a folder in its place");
    fs::write(claims.join("wren.refused"), "").expect("a file cut short");
    fs::write(claims.join("gull.refused"), "{\"why\": 3}").expect("a file of another kind");
    for machine in ["tern", "wren", "gull"] {
        assert_eq!(store.link_refused(machine), None, "{machine}: no why");
        assert_eq!(refused_at(&store, machine), None, "{machine}: so no time");
    }
}

// The time and the why are one file's: a read of the why follows a
// link in the file's place, so the time is that of the file the link
// leads to, and a link that leads to none is no refusal by either.
#[test]
fn the_folders_date_a_link_in_a_refusals_place_as_what_it_leads_to() {
    let (dir, store, claims) = folders();
    let elsewhere = dir.path().join("elsewhere");
    fs::write(&elsewhere, "\"tern speaks link version 3\"").expect("a file elsewhere");
    written_at(&elsewhere, 1_700_000_000_000);
    symlink(&elsewhere, claims.join("tern.refused")).expect("a link in its place");
    assert_eq!(
        refused_at(&store, "tern"),
        Some(LONG_AGO),
        "the time of the file its why is read from"
    );
    assert_eq!(
        store.link_refused("tern").as_deref(),
        Some("tern speaks link version 3"),
        "which is the file the link leads to"
    );

    symlink(dir.path().join("nowhere"), claims.join("wren.refused")).expect("a link to no file");
    assert_eq!(
        store.link_refused("wren"),
        None,
        "no why is read through it"
    );
    assert_eq!(refused_at(&store, "wren"), None, "so no time is said of it");
}
