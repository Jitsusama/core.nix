//! What a guarded swap says before `current` moves: that it goes, and
//! how it comes back, kept as a line of its own so a swap that ends a
//! session has said first whether anything turns it back.

use std::fs;

use pi_packages::moves::{self, Move, What};
use pi_packages::run::Done;
use serde_json::{Value, json};

use super::common::Fixture;
use super::{beside, current, guarded, moved_on, sh, update};

/// A reading after that keeps the swap, having copied the lines kept
/// to `earlier` as it read before and to `seen` as it read after.
fn watching(fixture: &Fixture, seen: &str, earlier: &str) -> Value {
    let lines = moves::file(&fixture.place());
    json!({
        "command": sh(&format!(
            "case $1 in \
             before) cp {lines} {earlier}; echo hosts 2 ;; \
             after) cp {lines} {seen} ;; esac",
            lines = lines.display(),
        )),
        "seconds": 30,
    })
}

/// The lines of `file` that read as lines kept, oldest first.
fn lines_of(file: &str) -> Vec<Move> {
    let text = fs::read_to_string(file).expect("the lines a reading saw");
    text.lines().filter_map(moves::read).collect()
}

#[test]
fn a_swap_read_after_says_first_that_it_goes_and_that_it_turns_back_by_itself() {
    let fixture = Fixture::new();
    let seen = beside(&fixture, "seen");
    let earlier = beside(&fixture, "earlier");
    let config = guarded(
        &fixture,
        &json!({
            "restarts": sh("exit 0"),
            "after": watching(&fixture, &seen, &earlier),
        }),
    );
    let (installed, next) = moved_on(&fixture, &config);

    let went = update(&config);

    assert!(matches!(went.done, Done::Moved { .. }), "{went:?}");
    let before = lines_of(&earlier);
    assert!(
        before.iter().all(|line| line.what != What::Goes),
        "the swap was said to go before its guard was asked the last time: {before:?}"
    );
    let kept = lines_of(&seen);
    let said = kept.last().expect("a line kept before the reading after");
    assert_eq!(
        (
            said.what,
            said.from.as_deref(),
            said.to.as_str(),
            said.restarts
        ),
        (
            What::Goes,
            Some(installed.as_str()),
            next.as_str(),
            Some(true)
        ),
        "the newest line as the reading after ran wasn't that the swap goes"
    );
    assert_eq!(
        said.why.as_deref(),
        Some(
            "it comes back by itself: where its reading after says to, current is turned \
             back to what it left"
        )
    );
    let last = moves::last(&fixture.place())
        .expect("the lines")
        .expect("a line");
    assert_eq!(
        last.what,
        What::Moved,
        "what became of the swap wasn't kept after that it goes"
    );
}

#[test]
fn a_swap_nothing_reads_after_says_first_that_nothing_turns_it_back() {
    let fixture = Fixture::new();
    let config = guarded(&fixture, &json!({ "restarts": sh("exit 1") }));
    let (installed, next) = moved_on(&fixture, &config);

    let went = update(&config);

    assert!(matches!(went.done, Done::Moved { .. }), "{went:?}");
    let kept = moves::kept(&fixture.place()).expect("the lines");
    let said = kept
        .iter()
        .rev()
        .find(|line| line.what == What::Goes)
        .expect("a line that the swap goes");
    assert_eq!(
        (said.from.as_deref(), said.to.as_str(), said.restarts),
        (Some(installed.as_str()), next.as_str(), Some(false))
    );
    assert_eq!(
        said.why.as_deref(),
        Some("nothing reads it after, so nothing turns it back by itself")
    );
}

#[test]
fn a_swap_from_a_version_that_is_gone_says_first_that_nothing_can_turn_it_back() {
    let fixture = Fixture::new();
    let seen = beside(&fixture, "seen");
    let earlier = beside(&fixture, "earlier");
    let config = guarded(
        &fixture,
        &json!({ "after": watching(&fixture, &seen, &earlier) }),
    );
    let (installed, next) = moved_on(&fixture, &config);
    let place = fixture.place();
    fs::remove_dir_all(place.versions().join(&installed)).expect("the version gone");

    update(&config);

    assert_eq!(current(&fixture), next);
    let kept = lines_of(&seen);
    let said = kept.last().expect("a line kept before the reading after");
    assert_eq!(said.what, What::Goes, "{said:?}");
    assert_eq!(
        said.why.as_deref(),
        Some("what current led to is gone, so nothing can turn it back")
    );
}

#[test]
fn a_swap_that_waits_says_nothing_of_going() {
    let fixture = Fixture::new();
    let config = guarded(
        &fixture,
        &json!({
            "waitsWhile": [{ "command": sh("exit 0"), "why": "it always waits" }],
        }),
    );
    moved_on(&fixture, &config);

    let held = update(&config);

    assert!(matches!(held.done, Done::Waits { .. }), "{held:?}");
    let kept = moves::kept(&fixture.place()).expect("the lines");
    assert!(
        kept.iter().all(|line| line.what != What::Goes),
        "a swap that waited was said to go: {kept:?}"
    );
}

#[test]
fn status_says_a_swap_still_being_read_as_going_with_how_it_comes_back() {
    let line = Move::of(std::time::UNIX_EPOCH, What::Goes, Some("1234"), "5678")
        .restarting(Some(true))
        .because("it comes back by itself");

    let told = line.told("harness", "noon", |commit| commit);

    assert_eq!(
        told,
        "harness: going since noon, from 1234 to 5678, and not read yet: it comes back by itself"
    );
}
