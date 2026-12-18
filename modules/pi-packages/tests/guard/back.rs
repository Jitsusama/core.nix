//! A package turned back by hand or by a program, later than any
//! reading of its swap: `current` put back on a version still kept,
//! what it left kept from every update, and the line of it.

use std::fs::{self, File};
use std::time::{Duration, SystemTime};

use pi_packages::back::{self, Turned};
use pi_packages::moves::{self, What};
use pi_packages::run::Done;

use super::common::Fixture;
use super::current;

/// How long a test's turn back waits for the package's lock.
const SOON: Duration = Duration::from_millis(300);

const WHY: &str = "a host fell starting on it";

/// Turn the fixture's package back to `version`, for [`WHY`].
fn turn_back(fixture: &Fixture, version: &str) -> Result<Turned, String> {
    let package = &fixture.config.packages[0];
    back::turn_back(
        &fixture.config,
        package,
        version,
        WHY,
        SystemTime::now(),
        SOON,
    )
}

/// The package installed and moved on once: the commit it left, which
/// is kept as the version before `current`, and the one it is at.
fn moved_on(fixture: &Fixture) -> (String, String) {
    fixture.update();
    let installed = current(fixture);
    fixture.advance("second");
    (installed, current(fixture))
}

#[test]
fn a_package_is_turned_back_to_a_version_it_keeps_and_no_update_takes_what_it_left() {
    let fixture = Fixture::new();
    let (installed, next) = moved_on(&fixture);
    let place = fixture.place();

    let turned = turn_back(&fixture, &installed);

    assert_eq!(
        turned,
        Ok(Turned {
            left: next.clone(),
            to: installed.clone(),
        })
    );
    assert_eq!(current(&fixture), installed, "current wasn't turned back");
    assert_eq!(
        moves::turned_back(&place, &next).as_deref(),
        Some(WHY),
        "the commit it left wasn't kept as turned back"
    );
    let last = moves::last(&place).expect("the lines").expect("a line");
    assert_eq!(
        (last.what, last.from, last.to, last.why),
        (
            What::TurnedBack,
            Some(installed.clone()),
            next.clone(),
            Some(WHY.to_owned())
        ),
        "the turn back wasn't the newest line kept"
    );

    let stays = fixture.update();

    assert_eq!(
        stays.done,
        Done::KeptFrom {
            commit: installed,
            turned: next,
            why: format!("it was turned back: {WHY}"),
        },
        "an update took the commit turned back"
    );
}

#[test]
fn a_version_that_isnt_kept_turns_nothing_back() {
    let fixture = Fixture::new();
    let (_, next) = moved_on(&fixture);
    let place = fixture.place();
    let gone = "0123456789abcdef0123456789abcdef01234567";

    let refused = turn_back(&fixture, gone).expect_err("a refusal");

    assert!(
        refused.contains("keeps no version"),
        "it was refused as: {refused}"
    );
    assert_eq!(current(&fixture), next, "current moved all the same");
    assert_eq!(
        moves::turned_back(&place, &next),
        None,
        "the commit it stays at was marked"
    );
}

#[test]
fn a_name_that_is_no_versions_reaches_no_other_folder() {
    let fixture = Fixture::new();
    let (_, next) = moved_on(&fixture);

    for name in ["", ".", "..", "../mirror.git", ".hidden", "a/b"] {
        let refused = turn_back(&fixture, name).expect_err("a refusal");

        assert!(
            refused.contains("is no version's name"),
            "{name:?} was refused as: {refused}"
        );
    }
    assert_eq!(current(&fixture), next, "current moved all the same");
}

#[test]
fn the_version_current_names_is_nothing_to_turn_back_to() {
    let fixture = Fixture::new();
    let (_, next) = moved_on(&fixture);
    let place = fixture.place();

    let refused = turn_back(&fixture, &next).expect_err("a refusal");

    assert!(
        refused.contains("current already names"),
        "it was refused as: {refused}"
    );
    assert_eq!(
        moves::turned_back(&place, &next),
        None,
        "the commit it stays at was marked"
    );
}

#[test]
fn a_package_with_no_version_has_nothing_to_turn_back() {
    let fixture = Fixture::new();

    let refused =
        turn_back(&fixture, "0123456789abcdef0123456789abcdef01234567").expect_err("a refusal");

    assert!(
        refused.contains("nothing is installed"),
        "it was refused as: {refused}"
    );
}

#[test]
fn a_turn_back_waits_for_an_update_under_way_and_says_when_it_gave_up() {
    let fixture = Fixture::new();
    let (installed, next) = moved_on(&fixture);
    let place = fixture.place();
    let held = File::create(place.dir.join(".lock")).expect("the lock");
    held.lock().expect("held");

    let gave_up = turn_back(&fixture, &installed).expect_err("a refusal");

    assert!(
        gave_up.contains("another update or sweep held it"),
        "it gave up as: {gave_up}"
    );
    assert_eq!(
        current(&fixture),
        next,
        "current moved under another's lock"
    );

    // Given up in time, the same turn back goes.
    let waiting = std::thread::spawn(move || {
        std::thread::sleep(SOON / 3);
        held.unlock().expect("given up");
    });
    let turned = turn_back(&fixture, &installed);
    waiting.join().expect("the holder ended");

    assert!(turned.is_ok(), "{turned:?}");
    assert_eq!(current(&fixture), installed);
}

#[test]
fn a_turn_back_that_cant_move_the_link_marks_nothing_and_keeps_that_it_wasnt_made() {
    // Left marked on the commit it stays at, the package would be kept
    // from every later commit, its cure among them.
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let (installed, next) = moved_on(&fixture);
    let place = fixture.place();
    fs::create_dir_all(moves::turned_back_dir(&place)).expect("the folder of marks");
    fs::set_permissions(&place.dir, fs::Permissions::from_mode(0o555)).expect("read only");

    let failed = turn_back(&fixture, &installed);

    fs::set_permissions(&place.dir, fs::Permissions::from_mode(0o755)).expect("writable again");
    let failed = failed.expect_err("a failure");
    assert!(
        failed.starts_with(&format!("it was to be turned back ({WHY}), and wasn't:")),
        "it failed as: {failed}"
    );
    assert_eq!(current(&fixture), next, "current moved all the same");
    assert_eq!(
        moves::turned_back(&place, &next),
        None,
        "the commit it stays at was left marked"
    );
    let last = moves::last(&place).expect("the lines").expect("a line");
    assert_eq!(
        (last.what, last.from.as_deref(), last.to.as_str()),
        (What::Unread, Some(installed.as_str()), next.as_str()),
        "that it wasn't made isn't the newest line kept: {last:?}"
    );
    assert_eq!(last.why.as_deref(), Some(failed.as_str()));
}
