//! What a guarded swap says before `current` moves: that it goes, and
//! how it comes back, kept as a line of its own so a swap that ends a
//! session has said first whether anything turns it back; and what is
//! kept of one said to go that was never made.

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use pi_packages::config::Config;
use pi_packages::hold;
use pi_packages::moves::{self, Move, What};
use pi_packages::run::{self, Done};
use serde_json::{Value, json};

use super::common::Fixture;
use super::{beside, current, guarded, moved_on, sh, update};

/// An update of the guarded package that may fail, and why it did.
fn tried(config: &Config) -> Result<Done, String> {
    run::update_one(config, &config.packages[0], SystemTime::now(), None)
        .map(|outcome| outcome.done)
}

/// Keep the link from being moved: the name a new link is made under
/// before it takes `current`'s place is held by a folder that isn't
/// empty.
fn keep_current_from_moving(fixture: &Fixture) {
    let staged = fixture.place().dir.join(".current.new");
    fs::create_dir_all(staged.join("held")).expect("a folder in the link's way");
}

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
fn a_swap_whose_link_cant_be_moved_said_first_that_it_goes_and_is_kept_as_not_made() {
    // Nothing reads this swap after, so only the order of its lines
    // says the first was kept before the link was tried: kept after the
    // move, a move that fails would leave no line that it goes.
    let fixture = Fixture::new();
    let config = guarded(&fixture, &json!({ "restarts": sh("exit 1") }));
    let (installed, next) = moved_on(&fixture, &config);
    keep_current_from_moving(&fixture);

    let failed = tried(&config);

    assert!(failed.is_err(), "a link that can't move moved: {failed:?}");
    assert_eq!(current(&fixture), installed);
    let place = fixture.place();
    let kept = moves::kept(&place).expect("the lines");
    let [.., said, came] = kept.as_slice() else {
        panic!("two lines of the swap weren't kept: {kept:?}");
    };
    assert_eq!(
        (said.what, said.to.as_str(), said.restarts),
        (What::Goes, next.as_str(), Some(false)),
        "that the swap goes wasn't kept before its link was tried"
    );
    assert_eq!((came.what, came.to.as_str()), (What::Waits, next.as_str()));
    let why = came.why.as_deref().unwrap_or_default();
    assert!(
        why.starts_with("it was to go, and current couldn't be moved: "),
        "{why}"
    );
    assert!(
        !place.dir.join("reading-owed").exists(),
        "a swap never made is still noted as one to read"
    );
}

#[test]
fn a_guarded_swaps_lines_are_timed_as_they_are_written_and_not_as_its_update_began() {
    // A build and a warm lie between an update's beginning and its
    // swap: a line timed by the first said a swap went before it did.
    let fixture = Fixture::new();
    let config = guarded(&fixture, &json!({ "restarts": sh("exit 1") }));
    moved_on(&fixture, &config);
    let began = UNIX_EPOCH + Duration::from_hours(24);

    let went = run::update_one(&config, &config.packages[0], began, None).expect("an update");

    assert!(matches!(went.done, Done::Moved { .. }), "{went:?}");
    let kept = moves::kept(&fixture.place()).expect("the lines");
    let [.., said, came] = kept.as_slice() else {
        panic!("two lines of the swap weren't kept: {kept:?}");
    };
    assert_eq!((said.what, came.what), (What::Goes, What::Moved));
    let year = 365 * 86_400;
    assert!(
        said.at > year && came.at > year,
        "a line was timed by when the update began: {said:?}, {came:?}"
    );
}

#[test]
fn a_swap_whose_line_cant_be_kept_isnt_made() {
    let fixture = Fixture::new();
    let config = guarded(&fixture, &json!({ "restarts": sh("exit 0") }));
    let (installed, _) = moved_on(&fixture, &config);
    let place = fixture.place();
    let lines = moves::file(&place);
    fs::remove_file(&lines).expect("the lines gone");
    fs::create_dir(&lines).expect("a folder where the lines are kept");

    let failed = tried(&config);

    let why = failed.expect_err("a swap that couldn't say it goes was made");
    assert!(
        why.starts_with("that it goes couldn't be kept first, so nothing moved: "),
        "{why}"
    );
    assert_eq!(current(&fixture), installed);
    assert!(
        !place.dir.join("reading-owed").exists(),
        "a swap never made is still noted as one to read"
    );
}

#[test]
fn a_run_stopped_after_it_said_a_swap_goes_is_kept_as_not_made_by_the_next() {
    let fixture = Fixture::new();
    let config = guarded(&fixture, &json!({ "restarts": sh("exit 1") }));
    let (installed, next) = moved_on(&fixture, &config);
    let place = fixture.place();
    // As a run stopped between the line and the link leaves them.
    let going = Move::of(SystemTime::now(), What::Goes, Some(&installed), &next)
        .restarting(Some(false))
        .because("nothing reads it after, so nothing turns it back by itself");
    moves::keep(&place, &going).expect("the line that it goes");
    let note = json!({
        "at": 1, "what": "unread", "from": installed, "to": next, "restarts": false,
        "why": "the update ended before its reading after was made",
    });
    fs::write(place.dir.join("reading-owed"), format!("{note}\n")).expect("a note");

    let went = update(&config);

    assert!(matches!(went.done, Done::Moved { .. }), "{went:?}");
    let kept = moves::kept(&place).expect("the lines");
    let said: Vec<(What, Option<&str>)> = kept
        .iter()
        .rev()
        .take(4)
        .rev()
        .map(|line| (line.what, line.why.as_deref()))
        .collect();
    let goes = Some("nothing reads it after, so nothing turns it back by itself");
    assert_eq!(
        said,
        [
            (What::Goes, goes),
            (
                What::Waits,
                Some("it was to go, and the update ended before current moved")
            ),
            (What::Goes, goes),
            (What::Moved, None),
        ]
    );
}

#[test]
fn a_swap_a_hold_stops_at_the_last_moment_says_nothing_of_going() {
    // The hold is read after the guard was asked the last time, right
    // beside where the line is kept: one put as the guard is asked
    // stands, and what can't be read as a hold holds.
    let fixture = Fixture::new();
    let held = hold::file(&fixture.config);
    let config = guarded(
        &fixture,
        &json!({
            "waitsWhile": [{
                "command": sh(&format!("echo held > {}; exit 1", held.display())),
                "why": "it never waits",
            }],
        }),
    );
    let (installed, _) = moved_on(&fixture, &config);

    let stopped = update(&config);

    assert!(matches!(stopped.done, Done::OnHold { .. }), "{stopped:?}");
    assert_eq!(current(&fixture), installed);
    let kept = moves::kept(&fixture.place()).expect("the lines");
    assert!(
        kept.iter().all(|line| line.what != What::Goes),
        "a swap a hold stopped was said to go: {kept:?}"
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
