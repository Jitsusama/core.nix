//! A crossing is kept on file beside the package's versions, where
//! status reads the last: the update that made it says so once, to a
//! stream a Mac's agent keeps nowhere, and not at all when what
//! follows the swap fails.

use std::fs;

use pi_packages::crossing::{self, Crossing};

use super::common::Fixture;
use super::crossed::dropped;
use super::{JUDGED, following, head, point, update};

/// What each crossing kept says but its time.
fn kept(fixture: &Fixture) -> Vec<(String, String, String)> {
    crossing::kept(&fixture.place())
        .expect("the crossings read")
        .into_iter()
        .map(|made| (made.from, made.to, made.branch))
        .collect()
}

#[test]
fn a_crossing_is_kept_with_what_it_left_what_it_took_and_the_branch() {
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    fixture.change("another second");
    let remade = head(&fixture);
    point(&fixture, JUDGED, &remade);
    let before = kept(&fixture);

    update(&config).expect("an update");

    assert_eq!(before, [], "a first install was kept as a crossing");
    assert_eq!(
        kept(&fixture),
        [(dropped, remade, "main".to_owned())],
        "the crossing wasn't kept by what it left, what it took and the branch"
    );
}

#[test]
fn a_move_along_the_branch_keeps_no_crossing() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    point(&fixture, JUDGED, &head(&fixture));
    update(&config).expect("an update");
    fixture.change("second");
    point(&fixture, JUDGED, &head(&fixture));

    update(&config).expect("an update");

    assert_eq!(
        kept(&fixture),
        [],
        "a move along the branch was kept as a crossing"
    );
}

#[test]
fn a_crossing_that_landed_is_kept_though_its_update_ends_in_an_error() {
    // The link moves first and what it left is retired after, so an
    // update can fail with `current` already across: here by a file
    // where the folder of what was retired would be made.
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    fixture.change("another second");
    let remade = head(&fixture);
    point(&fixture, JUDGED, &remade);
    fs::write(fixture.place().retired(), "in the way\n").expect("a file in the way");

    let failed = update(&config);

    assert!(failed.is_err(), "the update didn't fail: {failed:?}");
    assert_eq!(
        fixture.place().current_commit(),
        Some(remade.clone()),
        "the link didn't move before the update failed"
    );
    assert_eq!(
        kept(&fixture),
        [(dropped, remade, "main".to_owned())],
        "a crossing that landed wasn't kept when its update ended in an error"
    );
}

#[test]
fn a_package_that_follows_no_ref_keeps_its_crossing_too() {
    let fixture = Fixture::new();
    fixture.update();
    let first = head(&fixture);
    fixture.advance("second");
    let left = head(&fixture);
    super::common::git(&fixture.upstream, &["reset", "--quiet", "--hard", &first]);
    fixture.change("another second");

    fixture.update();

    assert_eq!(
        kept(&fixture),
        [(left, head(&fixture), "main".to_owned())],
        "a package that follows no ref didn't keep its crossing"
    );
}

#[test]
fn each_crossing_is_kept_after_the_last_and_a_line_that_doesnt_read_takes_none_with_it() {
    // A line torn with no end, as a write cut short leaves one, would
    // run into the crossing written after it and take that one too.
    let fixture = Fixture::new();
    fixture.update();
    let place = fixture.place();
    let made = |at: u64, from: &str| Crossing {
        at,
        from: from.to_owned(),
        to: "taken".to_owned(),
        branch: "main".to_owned(),
    };
    crossing::keep(&place, &made(1, "first")).expect("a crossing kept");
    let torn = fs::read_to_string(crossing::file(&place)).expect("the file")
        + "not a crossing\n{\"at\": 2";
    fs::write(crossing::file(&place), torn).expect("a torn line after it");

    crossing::keep(&place, &made(3, "third")).expect("another kept");

    assert_eq!(
        crossing::kept(&place),
        Ok(vec![made(1, "first"), made(3, "third")]),
        "the crossings kept aren't each one made, oldest first, less the lines that don't read"
    );
}
