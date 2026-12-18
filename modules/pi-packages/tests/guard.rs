//! A guarded package's updates, run against a package in a local
//! repository: what its guard holds a swap on, what each command is
//! told, and what its reading after does to a swap already made.

mod common;

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use common::Fixture;
use pi_packages::config::Config;
use pi_packages::guard::Guard;
use pi_packages::moves::{self, What};
use pi_packages::run::{self, Done, Outcome, Pace};
use serde_json::{Value, json};

/// A command of a guard: a line of shell, given a word after it as `$1`.
fn sh(script: &str) -> Value {
    json!(["sh", "-c", script, "sh"])
}

/// A file of the fixture's own, outside the package and its place.
fn beside(fixture: &Fixture, name: &str) -> String {
    fixture
        .upstream
        .with_file_name(name)
        .to_string_lossy()
        .into_owned()
}

/// The fixture's package alone, guarded by `guard`.
fn guarded(fixture: &Fixture, guard: &Value) -> Config {
    let mut config = fixture.config.clone();
    config.packages.truncate(1);
    config.packages[0].guard = Some(Guard::from_json(guard).expect("a guard"));
    config
}

fn update(config: &Config) -> Outcome {
    run::update_one(config, &config.packages[0], SystemTime::now(), None).expect("an update")
}

/// An update that names `commit` by hand, whatever the pace.
fn named(config: &Config, commit: &str) -> Outcome {
    let key = &config.packages[0].key;
    let (_, named) =
        run::update_at(config, SystemTime::now(), Pace::Now, key, commit).expect("the package");
    named.expect("an update")
}

/// The commit `current` names.
fn current(fixture: &Fixture) -> String {
    fixture.place().current_commit().expect("a version")
}

/// The package installed and its branch moved on by one commit: the
/// commit installed and the one an update would take.
fn moved_on(fixture: &Fixture, config: &Config) -> (String, String) {
    let first = update(config);
    assert!(
        matches!(first.done, Done::Moved { from: None, .. }),
        "{first:?}"
    );
    let installed = current(fixture);
    fixture.change("second");
    let next = common::git(&fixture.upstream, &["rev-parse", "HEAD"]);
    (installed, next)
}

#[test]
fn a_move_no_guard_was_asked_of_is_kept_too() {
    let fixture = Fixture::new();
    fixture.update();
    let installed = current(&fixture);

    fixture.advance("second");

    let last = moves::last(&fixture.place())
        .expect("the lines")
        .expect("a line");
    assert_eq!(
        (last.what, last.from, last.to, last.restarts),
        (What::Moved, Some(installed), current(&fixture), None),
        "an unguarded move wasn't the newest line kept"
    );
    assert_eq!(
        moves::last(&fixture.neighbour()),
        Ok(None),
        "a package that never moved has a line"
    );
}

#[test]
fn a_first_install_asks_no_guard() {
    // pi can't load a package at all until it has a version, so nothing
    // a guard waits on keeps the first from being made.
    let fixture = Fixture::new();
    let config = guarded(
        &fixture,
        &json!({
            "restarts": sh("exit 0"),
            "waitsWhile": [{ "command": sh("exit 0"), "why": "it always waits" }],
        }),
    );

    let first = update(&config);

    assert!(
        matches!(first.done, Done::Moved { from: None, .. }),
        "{first:?}"
    );
}

#[test]
fn a_swap_its_guard_holds_keeps_the_version_built_and_current_where_it_was() {
    let fixture = Fixture::new();
    let config = guarded(
        &fixture,
        &json!({
            "waitsWhile": [{
                "command": sh("echo a key 12 s ago >&2; exit 0"),
                "why": "someone is at the machine",
            }],
        }),
    );
    let (installed, next) = moved_on(&fixture, &config);

    let held = update(&config);
    let again = update(&config);

    let waits = Done::Waits {
        commit: next.clone(),
        why: "someone is at the machine: a key 12 s ago".to_owned(),
        restarts: false,
    };
    assert_eq!(held.done, waits, "the guard's wait wasn't the update's");
    assert_eq!(again.done, waits, "the second run found something else");
    assert_eq!(current(&fixture), installed, "current moved under a wait");
    assert!(
        fixture.versions().contains(&next),
        "the version that waits wasn't kept built: {:?}",
        fixture.versions()
    );
    let kept = moves::kept(&fixture.place()).expect("the lines");
    let waited: Vec<_> = kept
        .iter()
        .filter(|line| line.what == What::Waits)
        .collect();
    assert_eq!(
        waited.len(),
        1,
        "a wait that stood was kept at each run: {kept:?}"
    );
    assert_eq!(waited[0].to, next);
    assert_eq!(waited[0].from.as_deref(), Some(installed.as_str()));
}

#[test]
fn a_swap_goes_once_nothing_waits_and_its_move_is_kept() {
    let fixture = Fixture::new();
    let flag = beside(&fixture, "someone-here");
    let config = guarded(
        &fixture,
        &json!({
            "waitsWhile": [{
                "command": sh(&format!("test -e {flag}")),
                "why": "someone is at the machine",
            }],
        }),
    );
    let (installed, next) = moved_on(&fixture, &config);
    fs::write(&flag, "").expect("a mark");
    let held = update(&config);
    assert!(matches!(held.done, Done::Waits { .. }), "{held:?}");

    fs::remove_file(&flag).expect("the mark gone");
    let went = update(&config);

    assert_eq!(
        went.done,
        Done::Moved {
            from: Some(installed.clone()),
            to: next.clone(),
        }
    );
    assert_eq!(current(&fixture), next);
    let last = moves::last(&fixture.place())
        .expect("the lines")
        .expect("a line");
    assert_eq!(
        (last.what, last.from, last.to, last.restarts),
        (What::Moved, Some(installed), next, Some(false)),
        "the move wasn't the newest line kept"
    );
}

#[test]
fn a_check_that_cant_be_told_waits() {
    let fixture = Fixture::new();
    for (command, said) in [
        (
            sh("echo its file is gone >&2; exit 2"),
            "a hold stands, which couldn't be told (it ended 2): its file is gone",
        ),
        (
            json!(["/no/such/program"]),
            "a hold stands, which couldn't be told: /no/such/program couldn't be started",
        ),
    ] {
        let config = guarded(
            &fixture,
            &json!({ "waitsWhile": [{ "command": command, "why": "a hold stands" }] }),
        );
        if fixture.place().current_commit().is_none() {
            moved_on(&fixture, &config);
        }

        let held = update(&config);

        let Done::Waits { why, .. } = &held.done else {
            panic!("a check that couldn't be told let the swap go: {held:?}");
        };
        assert!(why.starts_with(said), "it waits for: {why}");
    }
}

#[test]
fn a_check_for_a_swap_that_restarts_is_asked_only_of_one() {
    let fixture = Fixture::new();
    let restarts = beside(&fixture, "restarts");
    fs::write(&restarts, "3\n").expect("an answer");
    let config = guarded(
        &fixture,
        &json!({
            "restarts": sh(&format!("exit \"$(cat {restarts})\"")),
            "waitsWhile": [{
                "command": sh("exit 0"),
                "why": "someone is at the machine",
                "restarting": true,
            }],
        }),
    );
    let (_, next) = moved_on(&fixture, &config);

    // What can't be told restarts, as a plain yes does.
    for answer in ["3\n", "0\n"] {
        fs::write(&restarts, answer).expect("an answer");
        let held = update(&config);
        assert_eq!(
            held.done,
            Done::Waits {
                commit: next.clone(),
                why: "someone is at the machine".to_owned(),
                restarts: true,
            },
            "a swap that restarts, answered {answer:?}, wasn't held"
        );
    }
    fs::write(&restarts, "1\n").expect("an answer");
    let went = update(&config);

    assert!(
        matches!(went.done, Done::Moved { .. }),
        "a swap that restarts nothing was asked a check for one that does: {went:?}"
    );
}

#[test]
fn each_command_is_told_the_swap() {
    let fixture = Fixture::new();
    let told = beside(&fixture, "told");
    let config = guarded(
        &fixture,
        &json!({
            "restarts": sh("exit 1"),
            "waitsWhile": [{
                "command": sh(&format!("env | grep ^PI_PACKAGES_ | sort > {told}; exit 1")),
                "why": "it never waits",
            }],
        }),
    );
    let (installed, next) = moved_on(&fixture, &config);
    let place = fixture.place();
    let from = fs::canonicalize(place.current()).expect("current resolves");

    let went = update(&config);

    assert!(matches!(went.done, Done::Moved { .. }), "{went:?}");
    let said = fs::read_to_string(&told).expect("what it was told");
    let wanted = [
        "PI_PACKAGES_FETCHED=yes".to_owned(),
        format!("PI_PACKAGES_FROM={}", from.display()),
        format!("PI_PACKAGES_FROM_COMMIT={installed}"),
        format!("PI_PACKAGES_KEY={}", config.packages[0].key.display()),
        format!("PI_PACKAGES_MIRROR={}", place.mirror().display()),
        "PI_PACKAGES_RESTARTS=no".to_owned(),
        format!("PI_PACKAGES_TO={}", place.versions().join(&next).display()),
        format!("PI_PACKAGES_TO_COMMIT={next}"),
    ];
    assert_eq!(
        said.lines().collect::<Vec<_>>(),
        wanted,
        "a check was told the swap otherwise"
    );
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
fn a_swap_is_asked_again_as_the_last_thing_before_it_is_made() {
    // What a swap waited on may come back while the version is warmed,
    // so the first answer alone lets nothing go.
    let fixture = Fixture::new();
    let asked = beside(&fixture, "asked");
    let config = guarded(
        &fixture,
        &json!({
            "waitsWhile": [{
                "command": sh(&format!(
                    "n=$(cat {asked} 2>/dev/null || echo 0); echo $((n + 1)) > {asked}; \
                     test \"$n\" -ge 1"
                )),
                "why": "someone came back",
            }],
        }),
    );
    let (installed, _) = moved_on(&fixture, &config);

    let held = update(&config);

    assert!(
        matches!(held.done, Done::Waits { .. }),
        "a swap went on its first asking alone: {held:?}"
    );
    assert_eq!(
        fs::read_to_string(&asked).expect("the count").trim(),
        "2",
        "the guard wasn't asked twice"
    );
    assert_eq!(current(&fixture), installed);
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
fn a_guarded_swap_that_ends_well_leaves_no_note_of_a_reading_owed() {
    let fixture = Fixture::new();
    let ends = beside(&fixture, "ends");
    fs::write(&ends, "0\n").expect("an ending");
    let config = guarded(&fixture, &json!({ "after": reading(&ends) }));
    moved_on(&fixture, &config);

    let went = update(&config);

    assert!(matches!(went.done, Done::Moved { .. }), "{went:?}");
    assert!(
        !fixture.place().dir.join("reading-owed").exists(),
        "a swap read whole left a note that its reading is owed"
    );
}

#[test]
fn a_wait_for_a_swap_that_restarts_is_asked_of_every_swap_where_nothing_tells_them_apart() {
    let fixture = Fixture::new();
    let config = guarded(
        &fixture,
        &json!({
            "waitsWhile": [{
                "command": sh("exit 0"),
                "why": "someone is at the machine",
                "restarting": true,
            }],
        }),
    );
    moved_on(&fixture, &config);

    let held = update(&config);

    assert!(
        matches!(held.done, Done::Waits { restarts: true, .. }),
        "a guard with no way to tell let a swap go unasked: {held:?}"
    );
}

#[test]
fn the_lines_kept_are_cut_to_the_newest_once_past_twice_as_many() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fs::create_dir_all(&place.dir).expect("the package's place");
    let line =
        |number: usize| moves::Move::of(SystemTime::now(), What::Moved, None, &number.to_string());
    for number in 0..moves::KEPT * 2 {
        moves::keep(&place, &line(number)).expect("a line kept");
    }
    assert_eq!(
        moves::kept(&place).expect("the lines").len(),
        moves::KEPT * 2
    );

    moves::keep(&place, &line(moves::KEPT * 2)).expect("a line kept");

    let kept = moves::kept(&place).expect("the lines");
    assert_eq!(kept.len(), moves::KEPT + 1);
    assert_eq!(kept[0].to, moves::KEPT.to_string());
    assert_eq!(kept[moves::KEPT].to, (moves::KEPT * 2).to_string());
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
