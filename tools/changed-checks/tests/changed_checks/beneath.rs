//! A derivation that ended red and is the very one the base's checks
//! rest on, so the change under the gate moved nothing of it: it is
//! built once more, with the checks that waited on it, and no more
//! than once. One the base's checks don't rest on never is.

use std::fs;

use super::{StandIn, text};

/// What a run that builds, and no VM test, is given.
const BUILDING: [&str; 4] = ["--system", "x86_64-linux", "--build", "--no-vm"];

/// The derivation the stand-in's Nix says it couldn't build, where the
/// check `a` is among those a test has fail.
const RED: &str = "/nix/store/a.drv";

/// A stand-in whose changed check `a` ends red, the base's checks being
/// files the store holds, which rest on what `beneath` lists.
fn red_over(test: &str, beneath: &str) -> StandIn {
    let stand_in = StandIn::new(test);
    let (a, b) = (stand_in.path("a.drv"), stand_in.path("b.drv"));
    for file in [&a, &b] {
        fs::write(file, "").expect("a derivation");
    }
    let (a, b) = (a.display(), b.display());
    stand_in.checks("base", &format!(r#"{{"a": "{a}", "b": "{b}"}}"#));
    stand_in.checks("working", &format!(r#"{{"a": "a2.drv", "b": "{b}"}}"#));
    fs::write(stand_in.path("failing"), "a\n").expect("written");
    fs::write(stand_in.path("beneath"), beneath).expect("written");
    stand_in
}

/// How many builds the stand-in's Nix was asked for.
fn builds(stand_in: &StandIn) -> usize {
    stand_in.built().lines().count()
}

/// What the run kept of each build once more, a line of JSON each.
fn kept(stand_in: &StandIn) -> Vec<serde_json::Value> {
    fs::read_to_string(stand_in.path("state/changed-checks/once-more.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).expect("a build once more as JSON"))
        .collect()
}

/// The line a build says of what it builds once more.
fn once_more(red: &str) -> String {
    format!(
        "changed-checks: ended red as the very derivations the base's checks rest on, which \
         this change moved none of, so they are built once more, with the checks that waited \
         on them, and no more than once: {red}\n"
    )
}

// A derivation the base's checks rest on, letter for letter, has the
// base's inputs, so the change under the gate can't be why it ended red:
// a gate that fails on one costs its writer a run that tells nothing of
// the change. It is built once more before the run is red.
#[test]
fn a_red_the_bases_checks_rest_on_is_built_once_more_and_the_run_passes_where_it_does() {
    let stand_in = red_over("beneath-once", &format!("/nix/store/other.drv\n{RED}\n"));
    fs::write(stand_in.path("fails-once"), "").expect("written");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 2, "it wasn't built once more: {said}");
    assert!(said.contains(&once_more(RED)), "{said}");
    let green =
        format!("changed-checks: built once more, what ended red before ended green: {RED}\n");
    assert!(said.contains(&green), "{said}");
    let kept = kept(&stand_in);
    assert_eq!(kept.len(), 1, "one build once more wasn't kept as one line");
    assert_eq!(kept[0]["red"], serde_json::json!([RED]));
    assert_eq!(kept[0]["again"], "green");
    assert_eq!(stand_in.runs()[0]["built"]["passed"], true);
    // The store was asked of the base's derivations, each a file.
    let asked = fs::read_to_string(stand_in.path("requisites-asked")).expect("the store asked");
    for file in ["a.drv", "b.drv"] {
        let file = stand_in.path(file);
        assert!(asked.contains(&*file.to_string_lossy()), "{asked}");
    }
}

// A red that stays red is the tree's, whoever moved it: the run fails,
// and nothing is built a third time.
#[test]
fn a_red_the_bases_checks_rest_on_that_ends_red_twice_fails_the_run_and_is_built_no_more() {
    let stand_in = red_over("beneath-twice", &format!("{RED}\n"));
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 2, "{said}");
    assert!(said.contains(&once_more(RED)), "{said}");
    let red = format!(
        "changed-checks: built once more, that build ended red too, and nothing is built a \
         third time, so the run fails; red before: {RED}\n"
    );
    assert!(said.contains(&red), "{said}");
    let kept = kept(&stand_in);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["again"], "red");
    assert_eq!(stand_in.runs()[0]["built"]["passed"], false);
}

// A derivation the base's checks don't rest on differs from the base's,
// and the change may be why it is red: that is never built again.
#[test]
fn a_red_the_bases_checks_dont_rest_on_is_never_built_once_more() {
    let stand_in = red_over("beneath-moved", "/nix/store/other.drv\n");
    fs::write(stand_in.path("fails-once"), "").expect("written");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 1, "{said}");
    let own = format!(
        "changed-checks: ended red as derivations the base's checks don't rest on, which this \
         change may have moved, so nothing is built once more: {RED}\n"
    );
    assert!(said.contains(&own), "{said}");
    assert!(kept(&stand_in).is_empty(), "a build never made was kept");
}

// A store that can't say what the base's checks rest on has said of no
// red that the change didn't move it.
#[test]
fn a_store_that_cant_be_asked_has_nothing_built_once_more() {
    let stand_in = red_over("beneath-unasked", &format!("{RED}\n"));
    fs::write(stand_in.path("fails-once"), "").expect("written");
    fs::write(stand_in.path("store-down"), "").expect("written");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 1, "{said}");
    let unasked = "changed-checks: the store couldn't say what the base's checks rest on, so \
                   nothing that ended red is built once more: nix-store said: cannot connect";
    assert!(said.contains(unasked), "{said}");
}

// Nix's words are read to the letter. A build that said more than that
// builders failed has failed some other way too, which a build once
// more of what lies beneath the base can't mend.
#[test]
fn a_build_that_failed_otherwise_too_has_nothing_built_once_more() {
    let stand_in = red_over("beneath-beside", &format!("{RED}\n"));
    fs::write(stand_in.path("fails-once"), "").expect("written");
    let beside = "error: writing to file: No space left on device\n";
    fs::write(stand_in.path("failing.said"), beside).expect("written");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 1, "{said}");
    assert!(kept(&stand_in).is_empty(), "a build never made was kept");
}

// What a build built that the base's checks rest on too was built only
// because this store held no output of it: the count says how much of a
// gate's building a machine that shared its base's outputs would save.
#[test]
fn a_build_says_how_many_derivations_it_built_that_the_bases_checks_rest_on() {
    let stand_in = red_over("beneath-counted", "/nix/store/x.drv\n/nix/store/z.drv\n");
    fs::remove_file(stand_in.path("failing")).expect("removed");
    let log = "building '/nix/store/x.drv'...\nx> building '/nix/store/z.drv'...\n\
               building '/nix/store/y.drv' on 'ssh-ng://builder'...\n";
    fs::write(stand_in.path("passing.said"), log).expect("written");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let counted = "changed-checks: of the 2 derivations this build built, the base's checks \
                   rest on 1\n";
    assert!(said.contains(counted), "{said}");
}
