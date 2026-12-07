//! What a run keeps of each check's cost to evaluate, and how the next
//! run's chunks are cut and begun by what is kept.

use std::fs;

use super::beside::came_to_pass;
use super::{BASE, StandIn, WORKING, text};

/// The folder a run keeps its records in, under the stand-in's.
const CACHE: &str = "cache/changed-checks";

/// Where a run keeps the costs, under the stand-in's folder.
const COSTS: &str = "cache/changed-checks/costs-x86_64-linux.json";

fn kept(stand_in: &StandIn) -> serde_json::Value {
    let kept = fs::read_to_string(stand_in.path(COSTS)).expect("the costs a run keeps");
    serde_json::from_str(&kept).expect("costs as JSON")
}

/// Ninety checks and their derivations.
fn ninety() -> serde_json::Map<String, serde_json::Value> {
    (0..90)
        .map(|at| (format!("check-{at}"), format!("{at}.drv").into()))
        .collect()
}

/// Ninety checks on both sides of `stand_in`, kept as costing what
/// `costs` says of each by its name, and the run over them.
fn ran_over_ninety(
    stand_in: &StandIn,
    costs: impl Fn(&str) -> Option<serde_json::Value>,
) -> std::process::Output {
    let many = ninety();
    let costs: serde_json::Map<String, serde_json::Value> = many
        .keys()
        .filter_map(|name| Some((name.clone(), costs(name)?)))
        .collect();
    fs::create_dir_all(stand_in.path(CACHE)).expect("the cache's folder");
    let costs = serde_json::to_string(&costs).expect("costs");
    fs::write(stand_in.path(COSTS), costs).expect("written");
    let many = serde_json::to_string(&many).expect("derivations");
    stand_in.checks("base", &many);
    stand_in.checks("working", &many);
    stand_in.run(&["--system", "x86_64-linux"])
}

#[test]
fn a_run_keeps_what_each_check_it_evaluated_cost() {
    let stand_in = StandIn::new("costs");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let kept = kept(&stand_in);
    let named: Vec<&String> = kept.as_object().expect("costs by name").keys().collect();
    assert_eq!(
        named,
        ["a", "b", "gone", "new", "vm-x"],
        "each side's checks aren't the ones kept: {kept}"
    );
    assert!(
        kept["vm-x"][0].is_u64() && kept["vm-x"][1].as_u64() >= Some(1),
        "a check isn't kept as a cost and how many shared its chunk: {kept}"
    );
}

#[test]
fn a_run_cuts_its_chunks_by_the_costs_kept() {
    let stand_in = StandIn::new("costs-cut");
    // Each check is kept as costing 30 s, said by a chunk of one: 2700 s
    // in all, so a chunk holds a thirty-second part of it, 84 s, which
    // is two checks where weight alone would put forty.
    let ran = ran_over_ninety(&stand_in, |_| Some(serde_json::json!([30_000, 1])));

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let runs = stand_in.runs();
    let sides = runs[0]["evaluated"]
        .as_array()
        .expect("the sides evaluated");
    assert_eq!(sides.len(), 2, "the base and the tree: {}", runs[0]);
    let chunks = |of: &str| -> Vec<u64> {
        sides
            .iter()
            .filter(|side| side["of"] == of)
            .filter_map(|side| side["chunks"].as_array())
            .flatten()
            .filter_map(|chunk| chunk["checks"].as_u64())
            .collect()
    };
    assert_eq!(
        chunks("base"),
        [2; 45],
        "the base's chunks weren't cut by what its checks are kept as costing: {sides:?}"
    );
    // The stand-in answers at once, a minute short of what each pair
    // was kept as costing, so the base's evaluation says each afresh,
    // and the tree after it finds nothing costly to cut small.
    assert_eq!(
        chunks("tree"),
        [40, 40, 10],
        "the tree's chunks weren't cut by what the base's evaluation had just kept: {sides:?}"
    );
    assert_eq!(
        kept(&stand_in)["check-0"],
        serde_json::json!([0, 2]),
        "what the run's chunks took wasn't kept over figures they belied"
    );
}

#[test]
fn a_run_begins_with_the_chunks_kept_as_costliest() {
    let stand_in = StandIn::new("costs-first");
    // Nine of the last chunk's ten checks are kept as costing 2 s, each
    // said by a chunk of one: too little to cut the chunk smaller or for
    // an answer at once to belie, and enough that it is the costliest.
    // By weight alone it begins after the two forties before it. Memory
    // stalls throughout, so each side's chunks go one at a time and the
    // first asked is the first begun.
    let stalls = "some avg10=25.10 avg60=18.02 avg300=6.44 total=98123\n";
    fs::write(stand_in.path("pressure"), stalls).expect("written");
    let ran = ran_over_ninety(&stand_in, |name| {
        (81..90)
            .any(|at| name == format!("check-{at}"))
            .then(|| serde_json::json!([2_000, 1]))
    });

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let asked = fs::read_to_string(stand_in.path("chunks-asked")).expect("the chunks asked");
    for side in ["base ", "working "] {
        let first = asked
            .lines()
            .find_map(|line| line.strip_prefix(side))
            .expect("a chunk of each side");
        assert!(
            first.contains("\"check-89\""),
            "the {side}side didn't begin with the chunk kept as costliest: {first}"
        );
    }
}

// The costs were kept once a whole side had evaluated, so a run stopped
// or failed part-way kept nothing of the chunks that had ended.
#[test]
fn a_run_whose_chunk_fails_keeps_what_the_chunks_before_it_cost() {
    let stand_in = StandIn::new("costs-failed");
    stand_in.checks("base", BASE);
    let many = serde_json::to_string(&ninety()).expect("derivations");
    stand_in.checks("working", &many);
    // Memory stalls, so the tree's three chunks go one at a time in
    // their order, and the last, which names check-89, reads a built
    // path and fails.
    let stalls = "some avg10=25.10 avg60=18.02 avg300=6.44 total=98123\n";
    fs::write(stand_in.path("pressure"), stalls).expect("written");
    fs::write(stand_in.path("reads-built"), "\"check-89\"").expect("written");

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run whose chunk failed passed: {said}"
    );
    let kept = kept(&stand_in);
    assert!(
        kept.get("check-0").is_some() && kept.get("check-5").is_some(),
        "the two chunks that ended before one failed aren't kept: {kept}"
    );
    assert!(
        kept.get("check-89").is_none(),
        "a chunk that failed is kept as costing something: {kept}"
    );
}

// The stopped run that keeping as chunks end is for: on 7 December a
// room's start ended every gate that would have been first to learn.
#[test]
fn a_run_killed_part_way_has_kept_what_the_chunks_that_ended_cost() {
    let stand_in = StandIn::new("costs-killed");
    stand_in.checks("base", BASE);
    let many = serde_json::to_string(&ninety()).expect("derivations");
    stand_in.checks("working", &many);
    // Memory stalls, so the tree's three chunks go one at a time in
    // their order, and the last, which names check-89, is held.
    let stalls = "some avg10=25.10 avg60=18.02 avg300=6.44 total=98123\n";
    fs::write(stand_in.path("pressure"), stalls).expect("written");
    fs::write(stand_in.path("holds"), "\"check-89\"").expect("written");

    let mut started = stand_in.started(&["--system", "x86_64-linux"], &[]);
    let two_ended = came_to_pass(|| {
        // Not there yet is not kept yet.
        fs::read_to_string(stand_in.path(COSTS)).is_ok_and(|kept| kept.contains("\"check-5\""))
    });
    started.kill().expect("the run killed");
    let _ = started.wait();
    fs::write(stand_in.path("let-go"), "").expect("written");

    assert!(
        two_ended,
        "the chunks that ended weren't kept while the run went on"
    );
    let kept = kept(&stand_in);
    assert!(
        kept.get("check-0").is_some() && kept.get("check-89").is_none(),
        "a killed run left other than the chunks that ended: {kept}"
    );
}

#[test]
fn costs_that_cant_be_kept_are_said_and_the_run_goes_on() {
    let stand_in = StandIn::new("costs-unkept");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    // A folder where the file goes: nothing reads from it, and nothing
    // can be renamed onto it.
    fs::create_dir_all(stand_in.path(COSTS)).expect("a folder in the costs' place");

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "a run failed for its costs: {said}");
    assert_eq!(
        said.matches("couldn't be kept").count(),
        1,
        "the costs that weren't kept aren't said once, for both sides' chunks: {said}"
    );
    let left: Vec<String> = fs::read_dir(stand_in.path(CACHE))
        .expect("the cache's folder")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".writing"))
        .collect();
    assert_eq!(
        left,
        Vec::<String>::new(),
        "a keep that failed left what it was writing"
    );
}
