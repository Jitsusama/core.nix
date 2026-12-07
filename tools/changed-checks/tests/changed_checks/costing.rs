//! What a run keeps of each check's cost to evaluate, and how the next
//! run's chunks are cut by what is kept.

use std::fs;

use super::{BASE, StandIn, WORKING, text};

/// Where a run keeps the costs, under the stand-in's folder.
const COSTS: &str = "cache/changed-checks/costs-x86_64-linux.json";

fn kept(stand_in: &StandIn) -> serde_json::Value {
    let kept = fs::read_to_string(stand_in.path(COSTS)).expect("the costs a run keeps");
    serde_json::from_str(&kept).expect("costs as JSON")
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
    assert_eq!(kept["vm-x"][0], 0, "a stand-in's check cost time: {kept}");
}

#[test]
fn a_run_cuts_its_chunks_by_the_costs_kept() {
    let stand_in = StandIn::new("costs-cut");
    let many: serde_json::Map<String, serde_json::Value> = (0..90)
        .map(|at| (format!("check-{at}"), format!("{at}.drv").into()))
        .collect();
    // Each check is kept as costing 30 s, said by a chunk of one: 2700 s
    // in all, so a chunk holds a thirty-second part of it, 84 s, which
    // is two checks where weight alone would put forty.
    let costs: serde_json::Map<String, serde_json::Value> = many
        .keys()
        .map(|name| (name.clone(), serde_json::json!([30_000, 1])))
        .collect();
    fs::create_dir_all(stand_in.path("cache/changed-checks")).expect("the cache's folder");
    let costs = serde_json::to_string(&costs).expect("costs");
    fs::write(stand_in.path(COSTS), costs).expect("written");
    let many = serde_json::to_string(&many).expect("derivations");
    stand_in.checks("base", &many);
    stand_in.checks("working", &many);

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let runs = stand_in.runs();
    let sides = runs[0]["evaluated"]
        .as_array()
        .expect("the sides evaluated");
    assert_eq!(sides.len(), 2, "the base and the tree: {}", runs[0]);
    for side in sides {
        let chunks: Vec<u64> = side["chunks"]
            .as_array()
            .expect("a side's chunks")
            .iter()
            .filter_map(|chunk| chunk["checks"].as_u64())
            .collect();
        assert_eq!(
            chunks, [2; 45],
            "a side's chunks weren't cut by what its checks are kept as costing: {side}"
        );
    }
    assert_eq!(
        kept(&stand_in)["check-0"],
        serde_json::json!([30_000, 1]),
        "what a chunk of two took was believed over what a chunk of one had said"
    );
}
