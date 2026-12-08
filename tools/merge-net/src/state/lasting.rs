//! How long a check is read to take, case by case: which of its
//! passes say, and what the passes kept before a pass said what its
//! run built are read as.

use super::tests::state;
use super::*;

#[test]
fn a_check_of_two_passes_lasts_as_long_as_the_longer() {
    let state = state("lasted");
    let log = state.log("aaaa", "vm-a", 1);
    let runs = [
        ("aaaa", "vm-a", Ran::Passed, Some(0), 600),
        ("aaaa", "vm-a", Ran::Failed, Some(1), 30),
        ("bbbb", "vm-a", Ran::Passed, Some(0), 500),
        ("bbbb", "vm-b", Ran::Stalled, None, 3000),
    ];
    for (commit, check, ran, code, seconds) in runs {
        state
            .record(commit, check, ran, code, &log, seconds)
            .unwrap();
    }
    let lasted = state.lasted();
    assert_eq!(
        lasted.get("vm-a"),
        Some(&600),
        "the longer of vm-a's two passes took 600 seconds: {lasted:?}"
    );
    assert_eq!(
        lasted.get("vm-b"),
        None,
        "a stalled run says nothing of how long vm-b takes"
    );
}

/// Keep that `check` passed once for each of `passes`, in their order,
/// taking as many seconds.
fn passed(state: &State, check: &str, passes: &[u64]) {
    let log = state.log("aaaa", check, 1);
    for seconds in passes {
        state
            .record("aaaa", check, Ran::Passed, Some(0), &log, *seconds)
            .unwrap();
    }
}

// 8 December: vm-desktop-keeps-pace passed in 1450 s at one head, and
// in 5 s at the next, where nothing was built. Read as 5 s long, it
// began last in the round after and ended it 22 minutes behind every
// other test. A search writes two such passes for each merge it tries.
#[test]
fn a_pass_that_built_nothing_says_nothing_of_how_long_a_check_takes() {
    let state = state("lasted-held");
    let log = state.log("aaaa", "vm-a", 1);
    passed(&state, "vm-a", &[1450]);
    for _ in 0..24 {
        state.record_unbuilt("aaaa", "vm-a", &log, 5).unwrap();
    }
    state.record_unbuilt("aaaa", "vm-b", &log, 5).unwrap();
    let kept = std::fs::read_to_string(state.root.join("results.jsonl")).unwrap();
    let last: Value = serde_json::from_str(kept.lines().last().unwrap()).unwrap();
    let lasted = state.lasted();
    assert_eq!(
        (lasted.get("vm-a"), lasted.get("vm-b")),
        (Some(&1450), None),
        "passes that built nothing made a check of 1450 s short, or said how long one \
         takes that never built"
    );
    assert_eq!(
        (
            &last["passed"],
            &last["code"],
            &last["built"],
            &last["seconds"]
        ),
        (&json!(true), &json!(0), &json!(false), &json!(5)),
        "a pass that built nothing isn't kept as a pass, or not as one that built nothing"
    );
}

// The same round ran under a load of 168: fourteen tests that take ten
// minutes passed in fifteen or more, and read by their longest pass
// each would have run behind its round until five passes on, taking
// the places there from tests that are long.
#[test]
fn a_check_lasts_as_long_as_the_middle_of_its_newest_five_passes() {
    let state = state("lasted-middle");
    // The slow passes are the newest, as after that round and one more.
    passed(&state, "vm-loaded", &[600, 600, 600, 1700, 1700]);
    // Four of these would read 900, and six too: the middle of
    // 400, 900, 900, 400, 400 is 400.
    passed(&state, "vm-five", &[900, 400, 900, 900, 400, 400]);
    // 8 December's journal: eighteen passes of 505 to 570 s and one of
    // 1750 are a test of nine minutes, whatever its longest.
    passed(&state, "vm-boot", &[515, 550, 1750, 535, 525]);
    let lasted = state.lasted();
    assert_eq!(
        (
            lasted.get("vm-loaded"),
            lasted.get("vm-five"),
            lasted.get("vm-boot")
        ),
        (Some(&600), Some(&400), Some(&535)),
        "two slow passes made a check long, the passes read aren't the newest {NEWEST}, \
         or a check read as long as its one slow pass"
    );
}

/// Keep that `check` passed once for each of `passes`, in their order,
/// as lines were kept before a pass said what its run built.
fn unmarked(state: &State, check: &str, passes: &[u64]) {
    use std::io::Write;
    let mut kept = fs::File::options()
        .create(true)
        .append(true)
        .open(state.root.join("results.jsonl"))
        .expect("the journal");
    for seconds in passes {
        let line = json!({
            "at": 1, "commit": "aaaa", "check": check, "passed": true, "excused": false,
            "stalled": false, "code": 0, "log": "", "seconds": seconds,
        });
        writeln!(kept, "{line}").expect("a line kept");
    }
}

// The journal as the net is restarted onto this: a search's passes
// that built nothing, which don't say so, and one test's slow pass.
#[test]
fn passes_kept_before_they_said_what_they_built_are_read_by_length_until_three_have() {
    let state = state("lasted-unmarked");
    unmarked(&state, "vm-searched", &[1450]);
    unmarked(&state, "vm-searched", &[90; 49]);
    unmarked(&state, "slow-once", &[1325]);
    unmarked(&state, "slow-once", &[100; 20]);
    passed(&state, "slow-once", &[110, 120]);
    let two = state.lasted();
    passed(&state, "slow-once", &[130]);
    let three = state.lasted();
    assert_eq!(
        (
            two.get("vm-searched"),
            two.get("slow-once"),
            three.get("slow-once")
        ),
        (Some(&1450), Some(&1325), Some(&120)),
        "a test whose kept passes built nothing read short, a check with two passes \
         known to have built was read by them alone, or one with three wasn't"
    );
}
