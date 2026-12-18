//! A guarded package's updates, run against a package in a local
//! repository: what its guard holds a swap on and what each command is
//! told. What its reading after does to a swap already made, and what a
//! turn back keeps, is in guard/read.rs; what a swap says before it is
//! made is in guard/first.rs, and a turn back asked later than any
//! reading in guard/back.rs.

#[path = "guard/back.rs"]
mod back;
mod common;
#[path = "guard/first.rs"]
mod first;
#[path = "guard/read.rs"]
mod read;

use std::fs;
use std::time::SystemTime;

use common::Fixture;
use pi_packages::config::Config;
use pi_packages::guard::Guard;
use pi_packages::moves::{self, What};
use pi_packages::run::{self, Done, Outcome};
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
fn a_guard_is_told_where_the_update_couldnt_fetch() {
    let fixture = Fixture::new();
    let told = beside(&fixture, "told");
    let config = guarded(
        &fixture,
        &json!({
            "waitsWhile": [{
                "command": sh(&format!("echo \"$PI_PACKAGES_FETCHED\" > {told}; exit 0")),
                "why": "it always waits",
            }],
        }),
    );
    moved_on(&fixture, &config);
    let said = || fs::read_to_string(&told).expect("what it was told");
    update(&config);
    assert_eq!(said().trim(), "yes", "a fetch that went was told otherwise");

    fs::rename(&fixture.upstream, fixture.upstream.with_file_name("gone")).expect("moved away");
    let unfetched = update(&config);

    assert!(unfetched.unfetched.is_some(), "{unfetched:?}");
    assert_eq!(said().trim(), "no", "a fetch that failed wasn't told");
}

#[test]
fn a_line_cut_short_takes_no_other_with_it() {
    let fixture = Fixture::new();
    let place = fixture.place();
    fs::create_dir_all(&place.dir).expect("the package's place");
    fs::write(moves::file(&place), b"{\"at\":1,\"what\":\"mov\xff").expect("a torn line");

    let line = moves::Move::of(SystemTime::now(), What::Moved, None, "4567");
    moves::keep(&place, &line).expect("a line kept");

    assert_eq!(moves::kept(&place), Ok(vec![line]));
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
