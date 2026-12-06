//! A base got beside its tree's ordinary checks on a builder made for the
//! run, and before them elsewhere: which of the two a run does, what it
//! says of it, and the room each side takes.

use std::fs;

use super::{StandIn, evaluated, text};

/// One chunk a side, so an evaluation meets only the other side's.
const ONE_CHUNK: [&str; 2] = [
    r#"{"a": "a.drv", "b": "b.drv"}"#,
    r#"{"a": "a2.drv", "b": "b.drv"}"#,
];

/// A stand-in of one chunk a side on a machine with `available` GiB of
/// memory free, and what a comparison there came to, run as nix-offload
/// runs it on a builder made for the run where `builder` says so.
fn one_chunk_a_side(test: &str, available: u64, builder: bool) -> (StandIn, std::process::Output) {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", ONE_CHUNK[0]);
    stand_in.checks("working", ONE_CHUNK[1]);
    // Where the two go side by side each must meet the other, and where
    // they go in turn neither may.
    let told = if builder && available >= 24 {
        "meet"
    } else {
        "apart"
    };
    fs::write(stand_in.path(told), "").expect("written");
    let meminfo = stand_in.path("meminfo");
    let kib = available * 1024 * 1024;
    fs::write(&meminfo, format!("MemAvailable: {kib} kB\n")).expect("written");
    let meminfo = meminfo.to_str().expect("a path as text").to_owned();
    let mut told = vec![("CHANGED_CHECKS_MEMINFO", meminfo.as_str())];
    if builder {
        told.push(("CHANGED_CHECKS_HERE", "1"));
    }
    let ran = stand_in.run_told(&["--system", "x86_64-linux"], &told);
    (stand_in, ran)
}

// On 6 December the train's run 10 evaluated its base for 135.5 s before
// its tree's evaluation began, on a room with 300 GiB of memory free, and
// runs 5 to 9 waited 464.7, 532.6, 489.9 and 178.8 s so, each after a
// merge beside the run before gave main a tree no run had evaluated.
#[test]
fn on_a_builder_a_base_is_evaluated_beside_its_trees_other_checks() {
    // The least memory two go side by side with is enough for it.
    let (stand_in, ran) = one_chunk_a_side("base-beside", 24, true);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(text(&ran.stdout).lines().last(), Some("changed  a"));
    let said = text(&ran.stderr);
    assert!(
        said.contains("evaluates the base beside the tree's other checks"),
        "a run that went side by side didn't say so: {said}"
    );
    let runs = stand_in.runs();
    assert_eq!(
        evaluated(&runs[0]),
        ["base", "tree"],
        "the base's evaluation is noted first, as where it goes first: {}",
        runs[0]
    );
    let phases: Vec<&str> = runs[0]["phases"]
        .as_array()
        .expect("its phases")
        .iter()
        .map(|phase| phase["of"].as_str().expect("a side"))
        .collect();
    assert_eq!(phases, ["base", "tree"], "each phase is timed as before");
    assert!(
        runs[0]["beside"]["peak"].is_u64(),
        "the run's line doesn't say what the two held together: {}",
        runs[0]
    );
    assert!(
        said.contains("GiB at their most"),
        "the run didn't say what the two held together: {said}"
    );
}

#[test]
fn a_base_goes_before_its_tree_where_two_evaluations_have_no_room_or_no_builder() {
    // Each side takes two chunks at once whatever is free, and a chunk is
    // given 6 GiB, so under 24 GiB the two would hold more than is there.
    let (stand_in, ran) = one_chunk_a_side("base-before", 23, true);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(
        said.contains(
            "evaluates the base before the tree, not beside it: 23.0 GiB of memory is \
             available, under the 24 GiB two evaluations side by side are given room for"
        ),
        "a run short of memory didn't say why its base went first: {said}"
    );
    let runs = stand_in.runs();
    assert!(
        runs[0]["beside"].is_null(),
        "a run that went in turn logged that it went side by side"
    );
    assert_eq!(
        (&runs[0]["phases"][0]["of"], &runs[0]["phases"][1]["of"]),
        (&"base".into(), &"tree".into()),
        "a base got first wasn't timed as a phase of its own: {}",
        runs[0]
    );
    // Each figure is rounded to a tenth, so three of them may be 0.1 s out.
    let took = |phase: usize| {
        runs[0]["phases"][phase]["seconds"]
            .as_f64()
            .unwrap_or(f64::MAX)
    };
    assert!(
        took(0) + took(1) <= runs[0]["seconds"].as_f64().unwrap_or(0.0) + 0.15,
        "the tree's phase holds the time its base took before it: {}",
        runs[0]
    );

    // A person's machine shares its cores with their work, however much
    // memory is free: a run there goes in turn, and has nothing to say.
    let (stand_in, ran) = one_chunk_a_side("base-before-elsewhere", 64, false);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(
        !said.contains("beside") && !said.contains("GiB"),
        "a run on a person's machine spoke of going side by side: {said}"
    );
    assert!(
        stand_in.runs()[0]["beside"].is_null(),
        "a run on a person's machine logged that it went side by side"
    );
}

#[test]
fn a_base_that_cant_be_had_first_leaves_its_tree_unevaluated() {
    // The tree has nothing to be compared with, and a run that failed at
    // its base says no phase, as it never did.
    let stand_in = StandIn::new("base-fails");
    stand_in.checks("working", ONE_CHUNK[1]);

    let ran = stand_in.run(&["--system", "x86_64-linux"]);

    assert!(
        !ran.status.success(),
        "a run with no base to evaluate passed"
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains("changed-checks: the run took ") && !said.contains("the base "),
        "a base that wasn't had was timed as a phase: {said}"
    );
    let asked = fs::read_to_string(stand_in.path("evaluated")).expect("the base was asked for");
    assert!(
        asked
            .lines()
            .all(|flake| flake.contains("?rev=0123456789abcdef0123#")),
        "the tree was evaluated though its base wasn't had: {asked}"
    );
}

#[test]
fn a_base_kept_already_leaves_its_tree_the_whole_builder() {
    // Getting a kept base evaluates nothing, so a tree that took half the
    // builder's room beside it would give the other half to no one.
    let stand_in = StandIn::new("base-kept");
    stand_in.checks("base", ONE_CHUNK[0]);
    stand_in.checks("working", ONE_CHUNK[1]);
    // The base holds the tree an older commit of main holds too.
    for commit in ["0123456789abcdef0123", "1a96207100000000000a"] {
        fs::write(stand_in.path(&format!("tree.{commit}")), "landed").expect("written");
    }
    let meminfo = stand_in.path("meminfo");
    fs::write(&meminfo, "MemAvailable: 67108864 kB\n").expect("written");
    let meminfo = meminfo.to_str().expect("a path as text").to_owned();
    let told = [
        ("CHANGED_CHECKS_HERE", "1"),
        ("CHANGED_CHECKS_MEMINFO", meminfo.as_str()),
    ];
    let first = stand_in.run_told(&["--system", "x86_64-linux"], &told);
    assert!(first.status.success(), "{}", text(&first.stderr));
    assert!(
        text(&first.stderr).contains("evaluates the base beside the tree's other checks"),
        "a base nothing had kept didn't go beside its tree: {}",
        text(&first.stderr)
    );
    // The tree changes, so it is evaluated again; the base is kept now.
    stand_in.checks("working", r#"{"a": "a3.drv", "b": "b.drv"}"#);
    fs::write(stand_in.path("apart"), "").expect("written");

    let ran = stand_in.run_told(&["--system", "x86_64-linux"], &told);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(
        !said.contains("beside") && !said.contains("GiB"),
        "a run whose base was kept spoke of going side by side: {said}"
    );
    let runs = stand_in.runs();
    assert!(
        runs[1]["beside"].is_null(),
        "a run whose base was kept logged that it went side by side: {}",
        runs[1]
    );
    assert_eq!(evaluated(&runs[1]), ["tree"], "a kept base was evaluated");

    // A base kept by its tree alone, as main's head is once the train
    // lands its candidate, is as kept: its tree seeds it.
    stand_in.checks("working", r#"{"a": "a4.drv", "b": "b.drv"}"#);

    let ran = stand_in.run_told(&["--base", "older", "--system", "x86_64-linux"], &told);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let said = text(&ran.stderr);
    assert!(
        said.contains("1a9620710000 holds the tree landed"),
        "a base holding a kept tree didn't take that tree's derivations: {said}"
    );
    assert!(
        !said.contains("beside") && !said.contains("GiB"),
        "a run whose base's tree was kept spoke of going side by side: {said}"
    );
    let runs = stand_in.runs();
    assert_eq!(
        evaluated(&runs[2]),
        ["tree"],
        "a base kept by its tree was evaluated"
    );
}

#[test]
fn two_sides_evaluated_side_by_side_take_half_the_builders_room_each() {
    // With 24 GiB free a builder has room for four chunks of 6 GiB at
    // once: one evaluation alone takes all four where it has the cores,
    // and each of two side by side takes two, so no more than four are
    // ever under way, where a side that kept the whole room made it six.
    let stand_in = StandIn::new("half-each");
    let many = |moved: &str| -> String {
        let checks: serde_json::Map<String, serde_json::Value> = (0..150)
            .map(|at| (format!("check-{at}"), format!("{at}{moved}.drv").into()))
            .collect();
        serde_json::to_string(&checks).expect("derivations")
    };
    // A hundred and fifty ordinary checks are four chunks a side.
    stand_in.checks("base", &many(""));
    stand_in.checks("working", &many("-moved"));
    fs::write(stand_in.path("counted"), "").expect("written");
    let meminfo = stand_in.path("meminfo");
    fs::write(&meminfo, "MemAvailable: 25165824 kB\n").expect("written");
    let meminfo = meminfo.to_str().expect("a path as text").to_owned();

    let ran = stand_in.run_told(
        &["--system", "x86_64-linux", "--name-only"],
        &[
            ("CHANGED_CHECKS_HERE", "1"),
            ("CHANGED_CHECKS_MEMINFO", meminfo.as_str()),
        ],
    );

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        text(&ran.stderr).contains("each with half this builder's room"),
        "the two sides didn't go side by side: {}",
        text(&ran.stderr)
    );
    let under_way = fs::read_to_string(stand_in.path("under-way")).expect("counted");
    let counted: Vec<usize> = under_way
        .lines()
        .map(|line| line.trim().parse().expect("a count"))
        .collect();
    assert_eq!(counted.len(), 8, "four chunks a side were evaluated");
    assert!(
        counted.iter().all(|at_once| *at_once <= 4),
        "more chunks were under way at once than two halves of the builder's room take: \
         {counted:?}"
    );
}
