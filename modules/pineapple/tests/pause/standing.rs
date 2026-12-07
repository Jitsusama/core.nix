//! What holds a stop on everything while it stands: agents' starts its
//! node refused to hold, or that were let go since, asked again each
//! minute, and each kept with what the stop paused before it is asked.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Plan, Runs, Tended};
use serde_json::Value;

use super::reach::joining;
use super::{FORKS, Machine, asked_with, json, machine, plan, resumed, scratch};

/// Tends `realms`' stop at `at`, as `pineapple serve` does each look.
fn tended(realms: &Plan, state: &Path, at: u64, here: &mut Machine) -> Tended {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    here.asked.clear();
    pause::tend(realms, state, "here", at, here).expect("tends")
}

#[test]
fn a_hold_on_starts_refused_at_the_stop_is_asked_again_each_minute_while_it_stands() {
    let state = scratch("starts-asked-again");
    let mut here = machine();
    let realms = joining(&["work", "late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!(["work"]),
        "the stop couldn't refuse the realm's starts: {paused}"
    );
    let soon = tended(&realms, &state, 60_000, &mut here);
    assert!(
        asked_with(&here, "mycelium starts").is_empty()
            && soon.unrefused.is_empty()
            && !soon.asked_starts,
        "within the minute nothing is asked of the starts again, and the tend says so: {:?}",
        here.asked
    );
    let refused = tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        asked_with(&here, "mycelium starts"),
        [
            "mycelium starts list --realm work",
            "mycelium starts list --realm late",
            "mycelium starts stop --realm late",
            "mycelium starts list --realm late",
        ],
        "a minute after the stop each realm's starts are looked at, and those open asked \
         refused again"
    );
    assert_eq!(
        (refused.refused.len(), refused.unrefused),
        (
            0,
            vec![
                "couldn't refuse agents' starts in late: the starts' stop couldn't be \
                 changed: read-only"
                    .to_owned()
            ]
        ),
        "a node that still refuses is told"
    );
    assert!(
        refused.asked_starts,
        "and the tend says it asked, so a later one with none failing reads as refused"
    );
    assert_eq!(
        json(&state.join("paused/stop-all-1.json"))["starts"],
        serde_json::json!(["work"]),
        "and its realm forgotten again, as at the stop, so its resume has nothing to ask"
    );
    here.late_takes = true;
    let waits = tended(&realms, &state, 120_000, &mut here);
    assert!(
        waits.refused.is_empty() && asked_with(&here, "mycelium starts").is_empty(),
        "the next ask waits its minute from the last: {:?}",
        here.asked
    );
    let took = tended(&realms, &state, 120_001, &mut here);
    assert_eq!(
        (took.refused, took.unrefused.len()),
        (vec!["late".to_owned()], 0),
        "once its node takes the hold the realm is refused, and said to be"
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!(["work", "late"]),
        "and kept with what the stop paused: {paused}"
    );
    resumed(&state, 200_000);
    here.asked.clear();
    pause::settle(&realms, &state, "here", 200_000, &mut here).expect("settles");
    assert!(
        asked_with(&here, "mycelium starts resume --realm late").len() == 1
            && here.held.is_empty()
            && pause::left(&state).is_empty(),
        "so its resume lets it go with the rest: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_let_go_while_a_stop_stands_are_refused_again_and_let_go_by_its_resume() {
    let state = scratch("starts-reopened");
    let mut here = Machine {
        starts_stopped: true,
        ..machine()
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let kept = tended(&plan(), &state, 60_001, &mut here);
    assert!(
        kept.refused.is_empty() && asked_with(&here, "starts stop").is_empty(),
        "starts Joel refused before the stop are left as they stand: {:?}",
        here.asked
    );
    // Joel lets them go by hand, though his stop on everything stands.
    here.starts_stopped = false;
    let again = tended(&plan(), &state, 120_001, &mut here);
    assert_eq!(
        (again.refused, asked_with(&here, "starts stop").len()),
        (vec![String::new()], 1),
        "starts open while the stop stands are refused, whoever let them go"
    );
    let paused = json(&state.join("paused/stop-all-1.json"));
    assert_eq!(
        paused["starts"],
        serde_json::json!([""]),
        "and are now the stop's to let go: {paused}"
    );
    resumed(&state, 200_000);
    pause::settle(&plan(), &state, "here", 200_000, &mut here).expect("settles");
    assert!(
        here.held.is_empty(),
        "as its resume does, since Joel last let them go"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_kept_before_stops_noted_when_starts_were_asked_is_asked_at_once() {
    let state = scratch("starts-asked-older");
    let mut here = machine();
    let realms = joining(&["late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1_000_000, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    let ahead = tended(&realms, &state, 5, &mut here);
    assert_eq!(
        ahead.unrefused.len(),
        1,
        "a stop that noted its ask ahead of a clock since stepped back is asked now, not \
         once the clock catches up"
    );
    let mut paused = json(&path);
    assert_eq!(paused["starts_asked"], 5, "and notes when: {paused}");
    paused
        .as_object_mut()
        .expect("what the stop paused")
        .remove("starts_asked");
    fs::write(&path, paused.to_string()).expect("rewritten");
    let older = tended(&realms, &state, 6, &mut here);
    assert_eq!(
        older.unrefused.len(),
        1,
        "and one kept before stops noted it is asked at once too"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_a_tend_couldnt_be_told_of_are_kept_to_let_go_and_not_said_refused() {
    let state = scratch("starts-untold-again");
    let mut here = machine();
    let refusal = r#"{"Err":"the starts' stop couldn't be changed: read-only"}"#;
    here.says
        .insert("stop", vec![refusal.to_owned(), String::new()]);
    let realms = joining(&["reads"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    assert_eq!(
        json(&path)["starts"],
        serde_json::json!([]),
        "the stop kept nothing of a realm whose node refused"
    );
    let untold = tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        (untold.refused, untold.unrefused.len()),
        (Vec::<String>::new(), 1),
        "a hold mycelium answers nothing to is told as one that couldn't be placed, never as \
         starts refused"
    );
    assert_eq!(
        json(&path)["starts"],
        serde_json::json!(["reads"]),
        "and the tend keeps its realm, since the hold may have landed"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_found_refused_each_minute_are_noted_as_asked_and_left() {
    let state = scratch("starts-steady");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    let steady = tended(&plan(), &state, 60_001, &mut here);
    assert_eq!(
        asked_with(&here, "mycelium starts"),
        ["mycelium starts list"],
        "starts the stop refused are only listed a minute on"
    );
    assert!(
        steady.asked_starts && steady.refused.is_empty() && steady.unrefused.is_empty(),
        "and the tend says it asked and found none open, so a failure told before reads \
         as over: {steady:?}"
    );
    assert_eq!(
        steady.stood,
        ["stop-all-1"],
        "it names the stop standing, so another's failures are told for themselves"
    );
    let nth = |what: &str| here.asked.iter().position(|asked| asked.contains(what));
    assert!(
        nth("systemctl --user freeze") < nth("mycelium starts list"),
        "agents' work is frozen again before anything is asked of mycelium: {:?}",
        here.asked
    );
    let paused = json(&path);
    assert_eq!(
        (&paused["starts_asked"], &paused["starts"]),
        (&serde_json::json!(60_001), &serde_json::json!([""])),
        "when is noted, and what the stop refused left as it was: {paused}"
    );
    let soon = tended(&plan(), &state, 120_000, &mut here);
    assert!(
        asked_with(&here, "mycelium starts").is_empty() && !soon.asked_starts,
        "so the next list waits a minute from this one: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn starts_whose_list_doesnt_say_while_a_stop_stands_are_told_and_left_as_they_are() {
    let state = scratch("starts-unsaid-again");
    let mut here = Machine {
        starts_stopped: true,
        ..machine()
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some("starts list");
    let unsaid = tended(&plan(), &state, 60_001, &mut here);
    assert_eq!(
        (
            unsaid.refused,
            unsaid.unrefused,
            asked_with(&here, "mycelium starts stop").len()
        ),
        (
            Vec::<String>::new(),
            vec![
                "couldn't list agents' starts: mycelium didn't say how they stand, so they \
                 aren't asked refused"
                    .to_owned()
            ],
            0
        ),
        "a list that fails once while the stop stands is told, and its starts aren't asked \
         refused"
    );
    here.refusing = None;
    resumed(&state, 200_000);
    pause::settle(&plan(), &state, "here", 200_000, &mut here).expect("settles");
    assert!(
        asked_with(&here, "mycelium starts resume").is_empty(),
        "so starts Joel refused before the stop aren't made the stop's to let go: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_that_cant_be_written_still_has_agents_work_frozen_and_asks_nothing_of_starts() {
    let state = scratch("starts-unwritable");
    let mut here = machine();
    let realms = joining(&["late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    fs::create_dir_all(state.join("paused/stop-all-1.new")).expect("a folder in the way");
    for at in [60_001, 60_003] {
        let unwritten = tended(&realms, &state, at, &mut here);
        assert!(
            !asked_with(&here, "systemctl --user freeze").is_empty(),
            "agents' work is frozen again whatever becomes of the starts: {:?}",
            here.asked
        );
        assert!(
            asked_with(&here, "mycelium starts").is_empty()
                && unwritten.unrefused.len() == 1
                && unwritten.unrefused[0].starts_with(
                    "couldn't note that agents' starts are asked refused again, so they \
                     aren't asked: "
                ),
            "and starts that couldn't be kept aren't asked, at {at} as at each look, but \
             told: {:?} {:?}",
            here.asked,
            unwritten.unrefused
        );
    }
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_hold_that_lands_behind_a_refusal_while_a_stop_stands_is_said_refused_again() {
    let state = scratch("starts-landed-again");
    let mut here = machine();
    let realms = joining(&["lands"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // Joel lets them go by hand, though his stop on everything stands.
    here.held.clear();
    let landed = tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        (landed.refused, landed.unrefused),
        (vec!["lands".to_owned()], Vec::<String>::new()),
        "starts the list says stand refused after a refusal are refused again, and said so"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The fake machine, with a folder put in the way of the stop's record
/// as mycelium is asked `at`, so nothing written after that ask lands.
struct Blocked {
    machine: Machine,
    way: PathBuf,
    at: &'static str,
}

impl Runs for Blocked {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if args.join(" ").starts_with(self.at) {
            fs::create_dir_all(&self.way).expect("a folder in the record's way");
        }
        self.machine.run(program, args)
    }
}

#[test]
fn starts_are_asked_refused_only_once_they_are_kept_and_a_keeping_lost_after_is_told() {
    let state = scratch("starts-unkept");
    let realms = joining(&["late"]);
    let mut here = Blocked {
        machine: machine(),
        way: state.join("paused/stop-all-1.new"),
        at: "starts list",
    };
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here.machine).expect("stops");
    here.machine.late_takes = true;
    here.machine.asked.clear();
    let tend = |here: &mut Blocked, at: u64| {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pause::tend(&realms, &state, "here", at, here).expect("tends")
    };
    let unkept = tend(&mut here, 60_001);
    assert!(
        asked_with(&here.machine, "mycelium starts stop").is_empty()
            && unkept.refused.is_empty()
            && unkept.unrefused.len() == 1
            && unkept.unrefused[0]
                .starts_with("couldn't note that agents' starts are asked refused again"),
        "a realm found open that can't be written down first isn't asked refused, or a \
         hold that lands would be one no resume lets go: {:?} {:?}",
        here.machine.asked,
        unkept.unrefused
    );
    fs::remove_dir(&here.way).expect("the way cleared");
    here.at = "starts stop";
    let kept = tend(&mut here, 120_002);
    assert!(
        kept.refused == ["late"]
            && kept.unrefused.len() == 1
            && kept.unrefused[0].starts_with(
                "couldn't note which agents' starts the stop refused, so its resume lets go \
                 each it asked: "
            ),
        "a record that can't be written once the hold is placed is told: {:?}",
        kept.unrefused
    );
    fs::remove_dir(&here.way).expect("the way cleared again");
    assert_eq!(
        json(&state.join("paused/stop-all-1.json"))["starts"],
        serde_json::json!(["late"]),
        "and the realm, written down before it was asked, is the stop's to let go"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_realm_a_tend_cut_off_had_kept_is_forgotten_once_its_node_says_it_refused_nothing() {
    let state = scratch("starts-cut-off");
    let mut here = machine();
    let realms = joining(&["work", "late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    // As a stop or a tend leaves it when cut off between writing a realm
    // down and hearing its node refuse.
    let mut paused = json(&path);
    paused["starts"] = serde_json::json!(["work", "late"]);
    fs::write(&path, paused.to_string()).expect("rewritten");
    tended(&realms, &state, 60_001, &mut here);
    assert_eq!(
        here.batches.last(),
        Some(&2),
        "each realm's starts are listed together, so a node that doesn't answer holds up \
         no other's: {:?}",
        here.batches
    );
    assert_eq!(
        json(&path)["starts"],
        serde_json::json!(["work"]),
        "the next ask finds the realm open and its node refusing, and takes it out, so a \
         resume isn't left asking that node without end"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The fake machine, noting what the stop has kept of agents' starts as
/// each realm's are asked refused.
struct Noting {
    machine: Machine,
    paused: PathBuf,
    kept: Vec<Value>,
}

impl Runs for Noting {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if args.starts_with(&["starts".to_owned(), "stop".to_owned()]) {
            self.kept.push(json(&self.paused)["starts"].clone());
        }
        self.machine.run(program, args)
    }
}

#[test]
fn each_realm_is_kept_as_refused_before_its_starts_are() {
    let state = scratch("starts-kept-first");
    let mut here = Noting {
        machine: machine(),
        paused: state.join("paused/stop-all-1.json"),
        kept: Vec::new(),
    };
    let realms = joining(&["work", "late"]);
    pause::stop(&realms, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        here.kept,
        vec![serde_json::json!(["work", "late"]); 2],
        "a stop cut off as it refuses a realm's starts still has them to let go"
    );
    assert_eq!(
        json(&here.paused)["starts"],
        serde_json::json!(["work"]),
        "and forgets after those whose node said it refused nothing"
    );
    here.machine.late_takes = true;
    here.kept.clear();
    {
        let _held = FORKS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        pause::tend(&realms, &state, "here", 60_001, &mut here).expect("tends");
    }
    assert_eq!(
        here.kept,
        [serde_json::json!(["work", "late"])],
        "as a tend cut off has those it finds open a minute on"
    );
    let _ = fs::remove_dir_all(&state);
}
