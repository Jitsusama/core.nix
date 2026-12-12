//! A build that never began: what answers to `nix` ended 75 having run
//! nothing, as a program that places builds does where it finds no room.
//! The run ends 69, never the 75 its sender reads as a run nowhere took.

use std::fs;

use super::obtaining::lost_a;
use super::{BASE, StandIn, WORKING, text};

const ASKED: [&str; 2] = ["--system", "x86_64-linux"];
const BUILDING: [&str; 4] = ["--system", "x86_64-linux", "--build", "--no-vm"];

/// What a run ends with where a build of it never began.
const NEVER_BEGAN: Option<i32> = Some(69);

/// Main quarantining one subtest of `new`, so `new` is built alone and a
/// failure of it elsewhere blocks.
const IN_PART: &str = r#"[{"test": "new", "reason": "r", "owner_pr": 7, "subtests": ["test_q"]}]"#;

/// Main quarantining the whole of `new`: whatever it comes to blocks
/// nothing.
const WHOLE: &str = r#"[{"test": "new", "reason": "failed then passed at abc", "owner_pr": 7}]"#;

// On 12 December a gate's one build waited an hour and was turned away.
// The run ended 1 saying a check the change touched had failed, and its
// line in the log said `"passed": false` of 85 checks none of which ran.
#[test]
fn a_build_turned_away_ends_the_run_to_be_asked_again_and_fails_no_check() {
    let stand_in = StandIn::new("a-build-turned-away");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("turned-away"), "new\n").expect("written");

    let ran = stand_in.run(&ASKED);

    let said = text(&ran.stderr);
    assert_eq!(ran.status.code(), NEVER_BEGAN, "{said}");
    assert!(
        said.contains("the build of 2 checks never began in ")
            && said.contains(" s, so no check of it passed or failed"),
        "{said}"
    );
    assert!(said.contains("new began nowhere"), "its own word: {said}");
    assert!(
        !said.contains("a check the change touched failed"),
        "{said}"
    );
    assert_eq!(stand_in.built(), "", "something was built");
    let runs = stand_in.runs();
    assert_eq!(runs.len(), 1, "one run logged: {runs:?}");
    assert_eq!(runs[0]["unbegun"]["checks"], 2, "{}", runs[0]);
    assert!(
        runs[0]["built"].is_null(),
        "a build's end logged: {}",
        runs[0]
    );
}

// A check main quarantines is built alone, after the rest. Its build
// turned away, the rest having failed, leaves the run failed: asked
// again, the same check would fail again.
#[test]
fn a_build_turned_away_after_one_that_failed_leaves_the_run_failed() {
    let stand_in = StandIn::new("turned-away-after-a-failure");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("quarantine.json"), IN_PART).expect("written");
    fs::write(stand_in.path("failing"), "a\n").expect("written");
    fs::write(stand_in.path("turned-away"), "new\n").expect("written");

    let ran = stand_in.run(&ASKED);

    let said = text(&ran.stderr);
    assert_eq!(ran.status.code(), Some(1), "{said}");
    assert!(said.contains("a check the change touched failed"), "{said}");
    let runs = stand_in.runs();
    assert_eq!(runs[0]["built"]["passed"], false, "{}", runs[0]);
    assert!(runs[0]["unbegun"].is_null(), "{}", runs[0]);
}

// The rest having passed, nothing is known to have failed, and the check
// built alone never began: the run is asked again.
#[test]
fn a_build_turned_away_after_one_that_passed_ends_the_run_to_be_asked_again() {
    let stand_in = StandIn::new("turned-away-after-a-pass");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("quarantine.json"), IN_PART).expect("written");
    fs::write(stand_in.path("turned-away"), "new\n").expect("written");

    let ran = stand_in.run(&ASKED);

    let said = text(&ran.stderr);
    assert_eq!(ran.status.code(), NEVER_BEGAN, "{said}");
    assert!(
        said.contains("the build of the one check never began"),
        "{said}"
    );
    let runs = stand_in.runs();
    assert_eq!(runs[0]["unbegun"]["checks"], 1, "{}", runs[0]);
    assert!(runs[0]["built"].is_null(), "{}", runs[0]);
}

// Main excuses whatever a check it quarantines whole comes to, so the
// run needn't know: it passes as it would had the check failed.
#[test]
fn a_build_turned_away_of_a_check_main_quarantines_whole_blocks_nothing() {
    let stand_in = StandIn::new("turned-away-quarantined-whole");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("quarantine.json"), WHOLE).expect("written");
    fs::write(stand_in.path("turned-away"), "new\n").expect("written");

    let ran = stand_in.run(&ASKED);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert!(
        said.contains(
            "new's build never began, but main quarantines it (failed then passed at abc; #7 \
             owns it), so it blocks nothing"
        ),
        "{said}"
    );
    let runs = stand_in.runs();
    assert_eq!(runs[0]["built"]["passed"], true, "{}", runs[0]);
    assert!(runs[0]["unbegun"].is_null(), "{}", runs[0]);
}

// A build once more is made where Nix couldn't obtain a derivation from
// its file. Where a check failed beside that in the first build the run
// has failed, and a build once more that is turned away leaves it so:
// asked again, the same check would fail again.
#[test]
fn a_build_once_more_turned_away_leaves_a_run_that_failed_failed() {
    let stand_in = lost_a("turned-away-once-more-beside-a-failure");
    // new is built by its name too, and the stand-in fails it.
    let new = stand_in.path("n.drv").display().to_string();
    fs::write(stand_in.path("invalid"), new + "\n").expect("written");
    fs::write(stand_in.path("failing"), "new\n").expect("written");
    // a alone is built once more, by its name, and turned away.
    fs::write(stand_in.path("turned-away"), "a\n").expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert_eq!(ran.status.code(), Some(1), "{said}");
    assert!(
        said.contains("a began nowhere"),
        "the build once more wasn't turned away: {said}"
    );
    assert!(
        said.contains(
            "changed-checks: what was to be built once more never began, and the run stays \
             failed, as Nix also said: error: Cannot build '/nix/store/new.drv'."
        ),
        "{said}"
    );
    assert!(said.contains("a check the change touched failed"), "{said}");
    let runs = stand_in.runs();
    assert_eq!(runs[0]["built"]["passed"], false, "{}", runs[0]);
    assert!(runs[0]["unbegun"].is_null(), "{}", runs[0]);
}

// Where the first build only lost a file, no check failed, so a build
// once more that is turned away leaves nothing known of any: the run is
// asked again.
#[test]
fn a_build_once_more_turned_away_where_nothing_failed_ends_the_run_to_be_asked_again() {
    let stand_in = lost_a("turned-away-once-more-alone");
    fs::write(stand_in.path("turned-away"), "a\n").expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert_eq!(ran.status.code(), NEVER_BEGAN, "{said}");
    assert!(said.contains("a began nowhere"), "{said}");
    assert!(
        said.contains(" never began in ") && !said.contains("a check the change touched failed"),
        "{said}"
    );
    let runs = stand_in.runs();
    assert!(runs[0]["built"].is_null(), "{}", runs[0]);
    assert!(!runs[0]["unbegun"].is_null(), "{}", runs[0]);
}
