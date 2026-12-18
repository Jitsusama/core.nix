//! What a guard's reading does to a swap already made: kept, turned
//! back or left unread, what a turn back keeps from later updates, and
//! the note that a reading is owed.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use pi_packages::config::Config;
use pi_packages::moves::{self, What};
use pi_packages::run::{self, Done, Outcome, Pace};
use serde_json::{Value, json};

use super::common::{self, Fixture};
use super::{beside, current, guarded, moved_on, sh, update};

/// An update that names `commit` by hand, whatever the pace.
fn named(config: &Config, commit: &str) -> Outcome {
    let key = &config.packages[0].key;
    let (_, named) =
        run::update_at(config, SystemTime::now(), Pace::Now, key, commit).expect("the package");
    named.expect("an update")
}

/// A reading after that says `hosts 2` before, and after ends as the
/// file `ends` says, having said why.
fn reading(ends: &str) -> Value {
    json!({
        "command": sh(&format!(
            "case $1 in before) echo hosts 2 ;; \
             after) echo a host is gone >&2; exit \"$(cat {ends})\" ;; esac"
        )),
        "seconds": 30,
    })
}

#[test]
fn a_swap_its_reading_after_fails_is_turned_back_and_taken_by_no_update_until_one_names_it() {
    let fixture = Fixture::new();
    let ends = beside(&fixture, "ends");
    fs::write(&ends, "1\n").expect("an ending");
    let config = guarded(&fixture, &json!({ "after": reading(&ends) }));
    let (installed, next) = moved_on(&fixture, &config);
    let place = fixture.place();

    let turned = update(&config);

    assert_eq!(
        turned.done,
        Done::TurnedBack {
            commit: next.clone(),
            to: installed.clone(),
            why: "a host is gone".to_owned(),
        }
    );
    assert_eq!(current(&fixture), installed, "current wasn't turned back");
    assert_eq!(
        moves::turned_back(&place, &next).as_deref(),
        Some("a host is gone"),
        "the commit wasn't kept as turned back"
    );
    let last = moves::last(&place).expect("the lines").expect("a line");
    assert_eq!(last.what, What::TurnedBack, "{last:?}");

    // The reading would pass now, and the commit still isn't taken.
    fs::write(&ends, "0\n").expect("an ending");
    let stays = update(&config);
    assert_eq!(
        stays.done,
        Done::KeptFrom {
            commit: installed.clone(),
            turned: next.clone(),
            why: "it was turned back: a host is gone".to_owned(),
        }
    );
    assert_eq!(current(&fixture), installed);

    // Named by hand, it is somebody's word that it may go again.
    let named = named(&config, &next);
    assert_eq!(
        named.done,
        Done::Moved {
            from: Some(installed),
            to: next.clone(),
        }
    );
    assert_eq!(moves::turned_back(&place, &next), None);
}

#[test]
fn a_commit_that_holds_one_turned_back_waits_until_an_update_names_it() {
    // Nothing tells a cure from a commit that merely landed on top of
    // the fault, and one taken unasked would fell the same thing again.
    let fixture = Fixture::new();
    let ends = beside(&fixture, "ends");
    fs::write(&ends, "1\n").expect("an ending");
    let config = guarded(&fixture, &json!({ "after": reading(&ends) }));
    let (installed, bad) = moved_on(&fixture, &config);
    let place = fixture.place();
    let turned = update(&config);
    assert!(matches!(turned.done, Done::TurnedBack { .. }), "{turned:?}");

    fs::write(&ends, "0\n").expect("an ending");
    fixture.change("third");
    let later = common::git(&fixture.upstream, &["rev-parse", "HEAD"]);
    let stays = update(&config);

    let Done::KeptFrom { turned, why, .. } = &stays.done else {
        panic!("a commit that holds one turned back was taken: {stays:?}");
    };
    assert_eq!(turned, &later);
    assert_eq!(
        why,
        &format!(
            "it holds {}, which was turned back: a host is gone",
            &bad[..12]
        )
    );
    assert_eq!(current(&fixture), installed);

    assert_eq!(
        named(&config, &later).done,
        Done::Moved {
            from: Some(installed),
            to: later,
        }
    );
    assert_eq!(
        moves::turned_back(&place, &bad),
        None,
        "the commit it holds stayed turned back once it was named"
    );
}

#[test]
fn what_a_reading_says_as_it_keeps_a_swap_is_kept_beside_the_move() {
    let fixture = Fixture::new();
    let config = guarded(
        &fixture,
        &json!({
            "after": {
                "command": sh("case $1 in after) echo 1 of 2 hosts have not restarted yet >&2 ;; esac"),
                "seconds": 30,
            },
        }),
    );
    moved_on(&fixture, &config);

    let went = update(&config);

    assert!(matches!(went.done, Done::Moved { .. }), "{went:?}");
    let said = Some("1 of 2 hosts have not restarted yet".to_owned());
    assert_eq!(went.noted, said, "the update didn't say it");
    let last = moves::last(&fixture.place())
        .expect("the lines")
        .expect("a line");
    assert_eq!((last.what, last.why), (What::Moved, said));
}

#[test]
fn a_swap_turned_back_leaves_current_as_the_link_it_was() {
    // A version from before versions were called so is still read from
    // `releases`, and a turn back to one leads there again.
    let fixture = Fixture::new();
    let ends = beside(&fixture, "ends");
    fs::write(&ends, "1\n").expect("an ending");
    let config = guarded(&fixture, &json!({ "after": reading(&ends) }));
    let (installed, _) = moved_on(&fixture, &config);
    let place = fixture.place();
    let former = Path::new("releases").join(&installed);
    fs::create_dir_all(place.former_versions()).expect("the former folder");
    fs::rename(place.versions().join(&installed), place.dir.join(&former)).expect("a move");
    fs::remove_file(place.current()).expect("the link gone");
    std::os::unix::fs::symlink(&former, place.current()).expect("a link");

    let turned = update(&config);

    assert!(matches!(turned.done, Done::TurnedBack { .. }), "{turned:?}");
    assert_eq!(fs::read_link(place.current()).expect("a link"), former);
    assert!(
        fs::canonicalize(place.current()).is_ok(),
        "current leads nowhere once turned back"
    );
}

#[test]
fn a_swap_made_and_never_read_is_kept_as_unread_by_the_next_run() {
    // A run stopped once the link had moved leaves its note, and no
    // line: the next run says what the last one couldn't.
    let fixture = Fixture::new();
    let config = guarded(&fixture, &json!({ "waitsWhile": [] }));
    let (installed, _) = moved_on(&fixture, &config);
    let place = fixture.place();
    let note = |to: &str| {
        let line = json!({
            "at": 1, "what": "unread", "from": "0123", "to": to, "restarts": true,
            "why": "the update ended before its reading after was made",
        });
        fs::write(place.dir.join("reading-owed"), format!("{line}\n")).expect("a note");
    };
    // A note for a swap that never landed says nothing.
    note("4567");
    let went = update(&config);
    assert!(matches!(went.done, Done::Moved { .. }), "{went:?}");
    let kept = moves::kept(&place).expect("the lines");
    assert!(
        kept.iter().all(|line| line.what != What::Unread),
        "a swap never made was kept as unread: {kept:?}"
    );
    assert_ne!(current(&fixture), installed);

    note(&current(&fixture));
    update(&config);

    let last = moves::last(&place).expect("the lines").expect("a line");
    assert_eq!(
        (last.what, last.to, last.why.as_deref()),
        (
            What::Unread,
            current(&fixture),
            Some("the update ended before its reading after was made")
        )
    );
    assert!(
        !place.dir.join("reading-owed").exists(),
        "the note outlived its line"
    );
}

#[test]
fn a_reading_owed_is_noted_from_before_the_swap_until_it_is_read() {
    let fixture = Fixture::new();
    let note = fixture.place().dir.join("reading-owed");
    // The reading itself looks for the note: a run stopped while it
    // reads must already have left one.
    let config = guarded(
        &fixture,
        &json!({
            "after": {
                "command": sh(&format!(
                    "case $1 in after) test -e {} || exit 2 ;; esac",
                    note.display()
                )),
                "seconds": 30,
            },
        }),
    );
    moved_on(&fixture, &config);

    let went = update(&config);

    assert!(
        matches!(went.done, Done::Moved { .. }),
        "the reading found no note that it was owed: {went:?}"
    );
    assert!(
        !fixture.place().dir.join("reading-owed").exists(),
        "a swap read whole left a note that its reading is owed"
    );
}

#[test]
fn a_commit_named_while_its_guard_waits_stays_turned_back() {
    // Named and then held by its guard, it has not been taken: a run
    // that names nothing must still leave it.
    let fixture = Fixture::new();
    let ends = beside(&fixture, "ends");
    let here = beside(&fixture, "someone-here");
    fs::write(&ends, "1\n").expect("an ending");
    let config = guarded(
        &fixture,
        &json!({
            "waitsWhile": [{
                "command": sh(&format!("test -e {here}")),
                "why": "someone is at the machine",
            }],
            "after": reading(&ends),
        }),
    );
    let (_, bad) = moved_on(&fixture, &config);
    let turned = update(&config);
    assert!(matches!(turned.done, Done::TurnedBack { .. }), "{turned:?}");

    fs::write(&here, "").expect("a mark");
    let waits = named(&config, &bad);

    assert!(matches!(waits.done, Done::Waits { .. }), "{waits:?}");
    assert!(
        moves::turned_back(&fixture.place(), &bad).is_some(),
        "a commit named and not taken left those turned back"
    );
    fs::remove_file(&here).expect("the mark gone");
    let stays = update(&config);
    assert!(matches!(stays.done, Done::KeptFrom { .. }), "{stays:?}");
}

#[test]
fn a_turn_back_that_cant_move_the_link_says_unread_and_marks_nothing() {
    // Left marked on the commit it stays at, the package would be kept
    // from every later commit, its cure among them.
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let place = fixture.place();
    let config = guarded(
        &fixture,
        &json!({
            "after": {
                "command": sh(&format!(
                    "case $1 in after) chmod a-w {}; echo a host is gone >&2; exit 1 ;; esac",
                    place.dir.display()
                )),
                "seconds": 30,
            },
        }),
    );
    let (_, next) = moved_on(&fixture, &config);
    fs::create_dir_all(moves::turned_back_dir(&place)).expect("the folder of marks");

    let unread = update(&config);

    fs::set_permissions(&place.dir, fs::Permissions::from_mode(0o755)).expect("writable again");
    let Done::Unread { why, .. } = &unread.done else {
        panic!("a turn back that couldn't be made wasn't said unread: {unread:?}");
    };
    assert!(
        why.starts_with("it was to be turned back (a host is gone), and wasn't:"),
        "it went unread for: {why}"
    );
    assert_eq!(current(&fixture), next, "current moved all the same");
    assert_eq!(
        moves::turned_back(&place, &next),
        None,
        "the commit it stays at was left marked"
    );
}

#[test]
fn a_swap_from_a_version_that_is_gone_is_guarded_and_never_turned_back() {
    let fixture = Fixture::new();
    let ends = beside(&fixture, "ends");
    fs::write(&ends, "1\n").expect("an ending");
    let config = guarded(&fixture, &json!({ "after": reading(&ends) }));
    let (installed, next) = moved_on(&fixture, &config);
    let place = fixture.place();
    fs::remove_dir_all(place.versions().join(&installed)).expect("the version gone");

    let unread = update(&config);

    let Done::Unread { why, .. } = &unread.done else {
        panic!("a swap with nothing to turn back to wasn't said unread: {unread:?}");
    };
    assert_eq!(
        why,
        "it was to be turned back, and what it left is gone: a host is gone"
    );
    assert_eq!(current(&fixture), next);
    assert_eq!(moves::turned_back(&place, &next), None);
}

#[test]
fn the_reading_after_is_given_what_it_said_before() {
    let fixture = Fixture::new();
    let config = guarded(
        &fixture,
        &json!({
            "after": {
                "command": sh(
                    "case $1 in before) echo hosts 2 ;; \
                     after) test \"$(cat \"$PI_PACKAGES_BEFORE\")\" = 'hosts 2' ;; esac"
                ),
                "seconds": 30,
            },
        }),
    );
    moved_on(&fixture, &config);

    let went = update(&config);

    assert!(
        matches!(went.done, Done::Moved { .. }),
        "the reading after didn't find what it said before: {went:?}"
    );
}

#[test]
fn a_reading_after_that_cant_tell_leaves_the_swap_made_and_says_it_unread() {
    let fixture = Fixture::new();
    let ends = beside(&fixture, "ends");
    fs::write(&ends, "2\n").expect("an ending");
    let config = guarded(&fixture, &json!({ "after": reading(&ends) }));
    let (installed, next) = moved_on(&fixture, &config);

    let unread = update(&config);

    assert_eq!(
        unread.done,
        Done::Unread {
            from: installed,
            to: next.clone(),
            why: "its reading after ended 2: a host is gone".to_owned(),
        }
    );
    assert_eq!(current(&fixture), next, "an unread swap was turned back");
    assert_eq!(moves::turned_back(&fixture.place(), &next), None);
}

#[test]
fn a_reading_before_that_fails_holds_the_swap() {
    let fixture = Fixture::new();
    let config = guarded(
        &fixture,
        &json!({
            "after": {
                "command": sh("echo no host answers >&2; exit 1"),
                "seconds": 30,
            },
        }),
    );
    let (installed, _) = moved_on(&fixture, &config);

    let held = update(&config);

    let Done::Waits { why, .. } = &held.done else {
        panic!("a swap went with no reading before it: {held:?}");
    };
    assert_eq!(
        why,
        "its reading before the swap couldn't be made: it ended 1: no host answers"
    );
    assert_eq!(current(&fixture), installed);
}
