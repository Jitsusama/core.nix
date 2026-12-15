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

/// The words the stand-in's Nix was handed for its build `number`.
fn handed(stand_in: &StandIn, number: usize) -> String {
    let built = stand_in.built();
    built.lines().nth(number).unwrap_or_default().to_owned()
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
    assert_eq!(handed(&stand_in, 0), handed(&stand_in, 1), "{said}");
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
    assert_eq!(handed(&stand_in, 0), handed(&stand_in, 1), "{said}");
    assert!(said.contains(&once_more(RED)), "{said}");
    let red = format!(
        "changed-checks: built once more, that build failed too, and nothing is built a \
         third time; red before: {RED}\n"
    );
    assert!(said.contains(&red), "{said}");
    // Which builders ended red the second time is said of that build,
    // since a red of the change's own may be all that is left by then.
    let then = format!("changed-checks: in the build once more these ended red: {RED}\n");
    assert!(said.contains(&then), "{said}");
    let kept = kept(&stand_in);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["again"], "red");
    assert_eq!(kept[0]["red_again"], serde_json::json!([RED]));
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
    // A Nix that words its errors otherwise turns this off: said, it
    // shows the first time it happens.
    let why = "changed-checks: nothing that ended red is built once more, as the build also \
               said: error: writing to file: No space left on device\n";
    assert!(said.contains(why), "{said}");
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

/// What Nix says of a derivation of the change's own whose builder
/// ended red.
const OWN_RED: &str = "error: Cannot build '/nix/store/own.drv'.\n       Reason: builder failed \
                       with exit code 1.\n";

// Every builder that ended red must be one the base's checks rest on.
// A red of the change's own beside one beneath the base is still the
// change's, and a build once more would give it a second go.
#[test]
fn a_red_of_the_changes_own_beside_one_beneath_the_base_has_nothing_built_once_more() {
    let stand_in = red_over("beneath-mixed", &format!("{RED}\n"));
    fs::write(stand_in.path("fails-once"), "").expect("written");
    fs::write(stand_in.path("failing.said"), OWN_RED).expect("written");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 1, "{said}");
    let own = "changed-checks: ended red as derivations the base's checks don't rest on, which \
               this change may have moved, so nothing is built once more: /nix/store/own.drv\n";
    assert!(said.contains(own), "{said}");
    assert!(kept(&stand_in).is_empty(), "a build never made was kept");
}

// A build once more that passes is held to what the run compared, as
// the first build is: one that passed as another derivation, in a tree
// saved between the two, says nothing of the tree compared, and is not
// kept as a red that ended green.
#[test]
fn a_build_once_more_that_passes_as_another_derivation_passes_no_run() {
    let stand_in = red_over("beneath-unheld", &format!("{RED}\n"));
    fs::write(stand_in.path("fails-once"), "").expect("written");
    fs::write(stand_in.path("moved"), "a\n").expect("written");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 2, "{said}");
    let unheld = format!(
        "changed-checks: built once more, that build passed, though not as the derivations \
         the run compared by what Nix named of it, so the run doesn't pass by it; red before: \
         {RED}\n"
    );
    assert!(said.contains(&unheld), "{said}");
    let kept = kept(&stand_in);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["again"], "unheld");
    assert_eq!(stand_in.runs()[0]["built"]["passed"], false);
}

// No more than once is of a run, not of each build in it: a check main
// quarantines is built alone after the rest, and a red beneath the base
// there is not a second build once more.
#[test]
fn a_run_makes_one_build_once_more_however_many_of_its_builds_end_red() {
    let stand_in = StandIn::new("beneath-one-a-run");
    let files = ["a.drv", "b.drv", "q.drv"].map(|file| stand_in.path(file));
    for file in &files {
        fs::write(file, "").expect("a derivation");
    }
    let [a, b, q] = files.map(|file| file.display().to_string());
    let base = format!(r#"{{"a": "{a}", "b": "{b}", "q": "{q}"}}"#);
    stand_in.checks("base", &base);
    let working = format!(r#"{{"a": "a2.drv", "b": "{b}", "q": "q2.drv"}}"#);
    stand_in.checks("working", &working);
    let quarantine = r#"[{"test": "q", "reason": "r", "owner_pr": 7}]"#;
    fs::write(stand_in.path("quarantine.json"), quarantine).expect("written");
    fs::write(stand_in.path("failing"), "a\nq\n").expect("written");
    fs::write(
        stand_in.path("beneath"),
        "/nix/store/a.drv\n/nix/store/q.drv\n",
    )
    .expect("written");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 3, "{said}");
    let spent = "changed-checks: this run's one build once more was asked for already, so \
                 nothing more that ended red is built again: /nix/store/q.drv\n";
    assert!(said.contains(spent), "{said}");
    assert_eq!(kept(&stand_in).len(), 1, "{said}");
}

// The store is asked only of base derivations that are files, since it
// fails its whole ask for one it doesn't hold. Where none is left it
// was asked nothing, and has said of no red that the change moved it.
#[test]
fn a_base_whose_derivations_are_all_gone_is_a_store_that_couldnt_say() {
    let stand_in = red_over("beneath-gone", &format!("{RED}\n"));
    fs::write(stand_in.path("fails-once"), "").expect("written");
    for file in ["a.drv", "b.drv"] {
        fs::remove_file(stand_in.path(file)).expect("removed");
    }
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 1, "{said}");
    let gone = "changed-checks: the store couldn't say what the base's checks rest on, so \
                nothing that ended red is built once more: none of the base's 2 derivations \
                is a file this store holds\n";
    assert!(said.contains(gone), "{said}");
    assert!(!stand_in.path("requisites-asked").exists(), "{said}");
}

// Where some are gone the store is asked of the rest, and the run says
// how many it wasn't asked of: what rests on those alone reads as the
// change's own, which fails closed and is not what the store said.
#[test]
fn a_base_with_a_derivation_gone_says_how_many_the_store_wasnt_asked_of() {
    let stand_in = red_over("beneath-some-gone", &format!("{RED}\n"));
    fs::write(stand_in.path("fails-once"), "").expect("written");
    fs::remove_file(stand_in.path("b.drv")).expect("removed");
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(builds(&stand_in), 2, "{said}");
    let unasked = "changed-checks: 1 of the base's 2 derivations is no file in this store and \
                   wasn't asked of, so what rests on it alone reads as the change's own\n";
    assert_eq!(said.matches(unasked).count(), 1, "{said}");
    let asked = fs::read_to_string(stand_in.path("requisites-asked")).expect("the store asked");
    assert!(!asked.contains("b.drv"), "{asked}");
}
