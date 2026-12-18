//! The cases of a search asked whether a main after its head mends
//! its test: what is read with no build, what is built at main's
//! newest head and when, and what is kept of a span so mended.

use super::*;
use crate::watch::tip::Tip;

/// The exits of a check no builder takes for one ask of main's newest
/// head, each of its runs sent as often as a run is: then `after`.
fn untaken_then(after: &[i32]) -> Vec<i32> {
    let sends = FAILURES * usize::try_from(SENDS).unwrap_or(0);
    let mut exits = vec![UNSENT; sends];
    exits.extend_from_slice(after);
    exits
}

/// A world whose newest head is `n`, after `merges`, where vm-a is
/// what moved.
fn under_n(merges: Vec<String>) -> Stand {
    Stand {
        head: "n".into(),
        merges,
        changed: changed("vm-a"),
        ..Stand::default()
    }
}

/// Thirteen merges, the last the head a round failed vm-a at, under a
/// newest head `n` whose runs end as `newest` says in turn: enough
/// merges for a search of two steps.
fn two_steps_under(newest: &[i32]) -> Stand {
    let merges: Vec<String> = (1..=13).map(|nth| format!("m{nth}")).collect();
    let world = under_n(merges).exits("m13", "vm-a", &[1, 1]);
    world.exits("n", "vm-a", newest)
}

/// A state as the net's stood on 17 December: the round at `c`
/// failed vm-a, and the round at `h`, under way, keeps a pass of it;
/// and a world whose newest head, `n`, no builder takes a run at.
fn a_pass_kept_at_h(name: &str) -> (Scratch, Stand) {
    let state = state(name);
    state.set_heads("s", "c").unwrap();
    state.begin("h").unwrap();
    let (log, passed) = (state.log("h", "vm-a", 1), Ran::Passed);
    state.record("h", "vm-a", passed, Some(0), &log, 5).unwrap();
    let world = under_n(names("a b c h")).exits("c", "vm-a", &[1, 1]);
    (state, world.exits("n", "vm-a", &[UNSENT]))
}

/// The one finding of `kind` the net wrote, or null.
fn the_one(state: &State, kind: &str) -> Value {
    let mut found = told(state, kind);
    if found.len() == 1 {
        found.remove(0)
    } else {
        Value::Null
    }
}

#[test]
fn a_pass_kept_at_a_later_main_drops_the_search_at_no_build() {
    // 17 December: failed twice at 275f9c1ffebf, passed at 0ba4c52a30ae
    // in the round under way, and searched all the same.
    let (state, world) = a_pass_kept_at_h("tip-kept-pass");
    let found = search(&world, &state, "s", "c", "vm-a", &|| SPLITS);
    assert!(
        matches!(found, Ok(None)),
        "a test with a pass kept at h, after c, was searched for or the search failed: {}",
        said(&state)
    );
    assert_eq!(
        world.built(),
        Vec::<(String, String)>::new(),
        "a pass kept at a later main was asked for again by a build"
    );
    let kept = the_one(&state, "fixed-forward");
    assert_eq!(
        [
            &kept["commit"],
            &kept["since"],
            &kept["fixed_at"],
            &kept["breaker"]
        ],
        [&json!("c"), &json!("s"), &json!("h"), &json!("unsought")],
        "the span wasn't kept with both its ends and its breaker unsought: {kept}"
    );
    let said = said(&state);
    assert!(
        said.contains(
            "no merge is searched for and nothing is held for vm-a: it fails at c and passes \
             at h, a main after it, so it was broken and mended between s and h, and what \
             broke it is left unsought; a branch cut from h or after has the mend"
        ),
        "the net didn't say the span and the way on: {said}"
    );
}

#[test]
fn a_search_under_way_asks_main_again_before_each_step() {
    // The first ask is taken by no builder, as on a full machine, and
    // until 18 December that stood as «not mended» for every step.
    let state = state("tip-each-step");
    let world = two_steps_under(&untaken_then(&[0]));
    let found = search(&world, &state, "s", "m13", "vm-a", &|| SPLITS);
    assert!(
        matches!(found, Ok(None)),
        "a search went on to blame a merge for a test main's newest head passes: {}",
        said(&state)
    );
    let built = world.built();
    let later = |at: &str| built.iter().any(|(commit, _)| commit == at);
    assert!(
        later("m4") && !later("m11") && !later("m12"),
        "the first step didn't run, or a second ran past a mend: {built:?}"
    );
    let kept = the_one(&state, "fixed-forward");
    assert_eq!(
        [&kept["commit"], &kept["since"], &kept["fixed_at"]],
        [&json!("m13"), &json!("s"), &json!("n")],
        "the span mended while its search went wasn't kept with both ends: {kept}"
    );
    assert_eq!(blamed(&state), Vec::<String>::new(), "a merge was told");
    let said = said(&state);
    assert!(
        said.contains("vm-a passed each of the 2 runs at once at n") && !said.contains("failed 0"),
        "two runs that both passed weren't said as a pass, or were said as no failures: {said}"
    );
}

#[test]
fn a_test_that_fails_then_passes_at_main_mid_search_is_a_flake_and_ends_it() {
    let state = state("tip-flake-mid-search");
    let world = two_steps_under(&untaken_then(&[1, 0]));
    let found = search(&world, &state, "s", "m13", "vm-a", &|| SPLITS);
    assert!(
        matches!(found, Ok(None)),
        "a search went on for a test that fails one run of two at main's newest head: {}",
        said(&state)
    );
    let flaky = the_one(&state, "flaky");
    assert_eq!(
        [&flaky["test"], &flaky["commit"]],
        [&json!("vm-a"), &json!("n")],
        "the flake wasn't kept with the test's name and where it showed: {flaky}"
    );
    assert_eq!(
        (blamed(&state), state.hold()),
        (Vec::new(), None),
        "a merge was told or a hold made for a flake"
    );
    let said = said(&state);
    assert!(
        said.contains("vm-a failed 1 of the 2 runs at once at n"),
        "a run that failed beside one that passed wasn't counted as it was: {said}"
    );
}

#[test]
fn a_main_that_builds_the_test_as_it_last_failed_isnt_built_again() {
    let state = state("tip-unmoved");
    let mut world = under_n(names("h n p q")).exits("n", "vm-a", &[1, 1]);
    world.same = names("p");
    let world = world.exits("p", "vm-a", &[1, 1]);
    let tip = Tip::new(&world, &state, ("s", "h"), "vm-a");
    assert_eq!(tip.mended(), Ok(false), "a test failing at n was mended");
    *world.moved.lock().unwrap() = Some("p".into());
    assert_eq!(tip.mended(), Ok(false), "p builds the test as n does");
    let built_at = |at: &str| world.built().iter().filter(|(to, _)| to == at).count();
    assert_eq!(
        (built_at("n"), built_at("p")),
        (2, 0),
        "a head that builds the test as it last failed was built, or n wasn't twice"
    );
    // A main that builds it otherwise is asked anew, and mends it.
    *world.moved.lock().unwrap() = Some("q".into());
    assert_eq!(tip.mended(), Ok(true), "q, which passes, didn't mend it");
    assert_eq!(tip.last(), Ok(true), "the last answer wasn't kept");
    assert_eq!(
        the_one(&state, "fixed-forward")["fixed_at"],
        "q",
        "the mend wasn't kept at the main it passed at"
    );
}

#[test]
fn a_search_an_older_build_kept_is_taken_up_and_let_go_at_a_kept_pass() {
    // The job as the build of 16 December wrote it, and its state.
    let (state, world) = a_pass_kept_at_h("tip-older-build");
    let job = "{\n  \"base\": \"s\",\n  \"head\": \"c\",\n  \"kind\": \"search\",\n  \"test\": \
               \"vm-a\"\n}\n";
    fs::write(state.root.join("settling/vm-a.json"), job).unwrap();
    let settler = Settler::new(&world, &state);
    std::thread::scope(|scope| {
        settler.take_up();
        settler.start(scope);
        settler.close();
    });
    assert_eq!(settler.error(), None, "taking the kept search up failed");
    assert_eq!(
        (state.settling(), world.built()),
        (Vec::new(), Vec::new()),
        "the kept search wasn't let go, or something was built for it: {}",
        said(&state)
    );
    assert_eq!(
        the_one(&state, "fixed-forward")["fixed_at"],
        "h",
        "the kept search's span wasn't kept as mended at h"
    );
}
