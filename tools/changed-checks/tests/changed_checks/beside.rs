//! A base got beside its tree's ordinary checks on a builder made for the
//! run, and before them elsewhere: which of the two a run does, what it
//! says of it, and the room each side takes.

use std::fs;
use std::process::{Child, Output};
use std::time::{Duration, Instant};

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

/// What a builder made for the run, with `cores` cores and `available`
/// GiB of memory free, is told as nix-offload tells it, each file it
/// names written in `stand_in`.
fn on_a_builder(stand_in: &StandIn, cores: usize, available: u64) -> Vec<(&'static str, String)> {
    let meminfo = stand_in.path("meminfo");
    let kib = available * 1024 * 1024;
    fs::write(&meminfo, format!("MemAvailable: {kib} kB\n")).expect("written");
    let meminfo = meminfo.to_str().expect("a path as text").to_owned();
    vec![
        ("CHANGED_CHECKS_HERE", "1".to_owned()),
        ("CHANGED_CHECKS_CORES", cores.to_string()),
        ("CHANGED_CHECKS_MEMINFO", meminfo),
    ]
}

/// What a run on a builder is `told`, as a run takes it.
fn as_told<'told>(told: &'told [(&'static str, String)]) -> Vec<(&'static str, &'told str)> {
    told.iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect()
}

/// This many ordinary checks, forty to a chunk, each derivation named
/// with `moved`.
fn many(checks: usize, moved: &str) -> String {
    let checks: serde_json::Map<String, serde_json::Value> = (0..checks)
        .map(|at| (format!("check-{at}"), format!("{at}{moved}.drv").into()))
        .collect();
    serde_json::to_string(&checks).expect("derivations")
}

/// What the run `started` came to, or none where it didn't end within a
/// minute, when it is killed: a run of two evaluations ends within a
/// second, so a minute allows for a machine under any load.
fn ended(mut started: Child) -> Option<Output> {
    let began = Instant::now();
    loop {
        let ended = started.try_wait().expect("the run says whether it ended");
        if ended.is_some() {
            return Some(started.wait_with_output().expect("the run's output"));
        }
        if began.elapsed() > Duration::from_secs(60) {
            let _ = started.kill();
            let _ = started.wait();
            return None;
        }
        // Asked again soon, so a run that ends is read at once.
        std::thread::sleep(Duration::from_millis(50));
    }
}

// A clean checkout of main is its own base: the tree's commit and the
// base are one, kept under one name behind one lock. Got beside each
// other, the tree's thread could take that lock and then wait for the
// base's thread, which waited on the lock: the run never ended, and held
// the lock every other run with that base waits on. A clean commit that
// only holds the base's tree evaluated that tree twice at once. So the
// base of either goes first, and the tree reads what it kept.
#[test]
fn a_clean_tree_that_holds_its_bases_tree_has_its_base_first_and_evaluates_once() {
    for (test, commit) in [
        ("base-is-tree", "0123456789abcdef0123"),
        ("base-holds-tree", "fedcba9876543210fedc"),
    ] {
        let stand_in = StandIn::new(test);
        stand_in.checks("base", ONE_CHUNK[0]);
        stand_in.checks("working", ONE_CHUNK[0]);
        let shared = [
            ("clean", ""),
            ("apart", ""),
            ("head", commit),
            ("tree.0123456789abcdef0123", "shared"),
            ("tree.fedcba9876543210fedc", "shared"),
        ];
        for (file, holds) in shared {
            fs::write(stand_in.path(file), holds).expect("written");
        }
        let told = on_a_builder(&stand_in, 16, 64);

        let ran = ended(stand_in.started(&["--system", "x86_64-linux"], &as_told(&told)));

        let Some(ran) = ran else {
            panic!("a run whose clean tree is {commit}, holding its base's tree, never ended");
        };
        let said = text(&ran.stderr);
        assert!(ran.status.success(), "{said}");
        assert!(
            !said.contains("beside the tree"),
            "a base was got beside a tree that holds what it holds: {said}"
        );
        let asked = fs::read_to_string(stand_in.path("evaluated")).expect("evaluated");
        assert_eq!(
            asked.lines().count(),
            2,
            "one tree was evaluated other than once, its names and its one chunk: {asked}"
        );
        assert!(
            stand_in.runs()[0]["beside"].is_null(),
            "a run whose base went first logged that it went side by side"
        );
    }
}

// Each side took half the builder's cores and memory and then, as any
// evaluation does, at least two chunks at once and at most eight: on 8
// cores two sides took two each where one evaluation takes two, and on
// 64 cores eight each where one takes eight. The two share what one
// evaluation takes, so a run holds no more with its base beside its tree
// than it held with the base first.
#[test]
fn two_sides_evaluated_side_by_side_share_the_chunks_one_evaluation_takes() {
    for (cores, available, one_takes) in [(8, 64, 2), (64, 384, 8)] {
        let stand_in = StandIn::new(&format!("base-shares-{cores}"));
        // Four hundred checks are ten chunks a side, more than either
        // side may have under way.
        stand_in.checks("base", &many(400, ""));
        stand_in.checks("working", &many(400, "-moved"));
        fs::write(stand_in.path("counted"), "").expect("written");
        let told = on_a_builder(&stand_in, cores, available);

        let asked = ["--system", "x86_64-linux", "--name-only"];
        let ran = stand_in.run_told(&asked, &as_told(&told));

        let said = text(&ran.stderr);
        assert!(ran.status.success(), "{said}");
        assert!(
            said.contains("evaluates the base beside the tree's other checks"),
            "the two sides didn't go side by side: {said}"
        );
        let under_way = fs::read_to_string(stand_in.path("under-way")).expect("counted");
        let counted: Vec<usize> = under_way
            .lines()
            .map(|line| line.trim().parse().expect("a count"))
            .collect();
        assert_eq!(counted.len(), 20, "ten chunks a side were evaluated");
        assert!(
            counted.iter().all(|at_once| *at_once <= one_takes),
            "on {cores} cores the two sides had more chunks under way than the \
             {one_takes} one evaluation takes there: {counted:?}"
        );
    }
}

// A base that failed beside its tree was caught only once the tree's
// ordinary checks were done and waited for it: their minutes were spent,
// and the run said nothing of it until then. It says the failure as it
// happens, and the tree begins no further chunk.
#[test]
fn a_base_that_fails_beside_its_tree_is_said_at_once_and_stops_the_trees_evaluation() {
    let stand_in = StandIn::new("base-fails-beside");
    // A hundred and fifty checks are four chunks, of which a builder of
    // 8 cores has two under way.
    stand_in.checks("working", &many(150, "-moved"));
    for file in ["clean", "base-fails"] {
        fs::write(stand_in.path(file), "").expect("written");
    }
    let told = on_a_builder(&stand_in, 8, 64);

    // As the gate before a merge asks.
    let asked = ["--build", "--no-vm", "--system", "x86_64-linux"];
    let ran = stand_in.run_told(&asked, &as_told(&told));

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run whose base failed passed: {said}"
    );
    assert!(
        said.contains("the base wasn't had, so the tree's evaluation stops"),
        "a base that failed beside its tree wasn't said as it failed: {said}"
    );
    assert!(
        said.contains("the base can't be evaluated") && !said.contains("panicked"),
        "the run failed with other than its base's own words: {said}"
    );
    let evaluated = fs::read_to_string(stand_in.path("evaluated")).expect("evaluated");
    let of_the_tree = evaluated
        .lines()
        .filter(|flake| flake.contains("?rev=fedcba9876543210fedc#"))
        .count();
    assert!(
        of_the_tree <= 3,
        "the tree went on past its names and the two chunks under way as its base \
         failed: {evaluated}"
    );
    assert!(
        stand_in.built().is_empty(),
        "a run whose base failed built {}",
        stand_in.built()
    );
    let kept = "cache/changed-checks/fedcba9876543210fedc-x86_64-linux.json";
    assert!(
        !stand_in.path(kept).exists(),
        "a tree given up partway was kept as evaluated whole"
    );
    let runs = stand_in.runs();
    assert!(
        runs[0]["beside"]["peak"].is_u64() && runs[0]["phases"] == serde_json::json!([]),
        "a run whose base failed beside its tree logged a phase for it, or not that it \
         went side by side: {}",
        runs[0]
    );
}

// The tree's evaluation was timed from its first check to its last, and
// with the base beside it that span holds the wait for the base. What a
// run's line says the tree's evaluation took is read as time evaluating
// the change's own tree, by the day's report and against the runs before
// this change, so the wait is left out of it and said by itself.
#[test]
fn what_a_tree_waited_for_a_base_beside_it_is_logged_apart_from_its_own_evaluation() {
    let stand_in = StandIn::new("base-outlasts");
    stand_in.checks("base", ONE_CHUNK[0]);
    stand_in.checks("working", ONE_CHUNK[1]);
    // The base's one chunk takes a second and a half longer than the
    // tree's.
    fs::write(stand_in.path("slow-base"), "").expect("written");
    let told = on_a_builder(&stand_in, 16, 64);

    let ran = stand_in.run_told(&["--system", "x86_64-linux"], &as_told(&told));

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let runs = stand_in.runs();
    let seconds = |of: &serde_json::Value| of["seconds"].as_f64().unwrap_or(f64::MAX);
    let waited = runs[0]["beside"]["waited"].as_f64().unwrap_or(0.0);
    // Half a second is what a loaded machine may take over the tree's
    // two evaluations, of the second and a half the base takes longer.
    assert!(
        waited >= 0.5,
        "the run's line doesn't say how long its tree waited for a base that took a \
         second and a half longer: {}",
        runs[0]
    );
    // Each figure is rounded to a tenth, so three of them may be 0.1 s out.
    assert!(
        seconds(&runs[0]["evaluated"][1]) + waited <= seconds(&runs[0]["phases"][1]) + 0.15,
        "the tree's evaluation is logged with its wait for the base in it: {}",
        runs[0]
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains("the tree waiting ") && said.contains(" s for it"),
        "the run didn't say how long its tree waited for its base: {said}"
    );
}

// While memory stalls an evaluation keeps one chunk going, its first
// worker's, and begins no other (`pressure.rs`). Each of two sides had a
// first worker of its own, so a run with its base beside its tree kept
// two going through a stall, on a machine with no memory to give. The
// two share that one chunk as they share the rest.
#[test]
fn two_sides_evaluated_side_by_side_keep_one_chunk_going_while_memory_stalls() {
    let stand_in = StandIn::new("base-shares-a-stall");
    // A hundred checks are three chunks a side.
    for (side, moved) in [("base", ""), ("working", "-moved")] {
        stand_in.checks(side, &many(100, moved));
    }
    let stalls = "some avg10=25.10 avg60=18.02 avg300=6.44 total=98123\n";
    for (file, holds) in [("counted", ""), ("pressure", stalls)] {
        fs::write(stand_in.path(file), holds).expect("written");
    }

    let told = on_a_builder(&stand_in, 64, 384);
    let ran = stand_in.run_told(
        &["--name-only", "--system", "x86_64-linux"],
        &as_told(&told),
    );

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let counted = fs::read_to_string(stand_in.path("under-way")).expect("counted");
    let most: Vec<&str> = counted.lines().map(str::trim).collect();
    assert_eq!(
        most, ["1"; 6],
        "through a stall the two sides didn't evaluate their six chunks one at a time"
    );
}
