//! A base's record shared between machines: a keep lays what it keeps in
//! the folder it is told, for whatever carries records between machines to
//! take, and a gate whose base another machine is keeping waits for that
//! record rather than evaluating the base itself.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use super::beside::came_to_pass;
use super::{BASE, GATING, KEEPING, StandIn, WORKING, evaluated, text, traced_alone};

/// The record folder's name for the base, less what each file adds.
const NAMED: &str = "cache/changed-checks/0123456789abcdef0123-x86_64-linux";

/// What a run on a builder made for it is told, as nix-offload tells it.
const ON_A_BUILDER: (&str, &str) = ("CHANGED_CHECKS_HERE", "1");

/// A stand-in whose base has no record here, and whose record folder says
/// one is coming, its keep begun `ago` seconds ago on another machine.
fn coming(test: &str, ago: u64) -> StandIn {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::create_dir_all(stand_in.path("cache/changed-checks")).expect("made");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a time since 1970")
        .as_secs();
    fs::write(
        stand_in.path(&format!("{NAMED}.coming")),
        format!("{}\n", now - ago),
    )
    .expect("written");
    stand_in
}

/// Lay the base's derivations in the record folder as whatever carries
/// records lays them: whole, under a name of its own, then renamed.
fn carried_in(stand_in: &StandIn) {
    let beside = stand_in.path(&format!("{NAMED}.json.carried"));
    fs::write(&beside, BASE).expect("written");
    fs::rename(beside, stand_in.path(&format!("{NAMED}.json"))).expect("laid");
}

// On 16 December 37 of 48 gates on the run machines evaluated their base,
// 381 s of one gate's 851 s, though one machine had evaluated it or was
// evaluating it: of 171 gates in two days 38 began within three minutes of
// their base landing on main, before any keep of it could have ended.
#[test]
fn a_gate_whose_bases_record_is_coming_waits_for_it_and_evaluates_none_of_the_base() {
    let stand_in = coming("coming", 30);

    let gate = stand_in.started(&GATING, &[ON_A_BUILDER]);
    assert!(
        came_to_pass(|| stand_in.path(&format!("{NAMED}.awaited")).exists()),
        "the gate didn't say it waits for its base's record"
    );
    carried_in(&stand_in);
    let ran = gate.wait_with_output().expect("changed-checks runs");

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(
        evaluated(&run),
        ["tree"],
        "a gate evaluated a base whose record was coming: {run}"
    );
    assert_eq!(
        run["awaited"]["came"], true,
        "the run's line doesn't say the record came: {run}"
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains("another machine keeps 0123456789ab, this run's base"),
        "the gate didn't say what it waited for: {said}"
    );
    assert!(
        said.contains("the base's record came from another machine after"),
        "the run's line doesn't say the record came: {said}"
    );
}

#[test]
fn a_gate_whose_base_no_machine_keeps_evaluates_it_as_before_and_says_so() {
    let stand_in = StandIn::new("none-coming");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);

    let ran = stand_in.run_told(&GATING, &[ON_A_BUILDER]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert!(
        run["awaited"].is_null(),
        "a run that waited for none: {run}"
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains("the base's record isn't kept here and none is coming, so 0123456789ab"),
        "a gate that evaluated its base didn't say why: {said}"
    );
}

#[test]
fn a_gate_waits_for_no_record_whose_keep_began_longer_ago_than_one_takes() {
    // A keep that died leaves its mark standing on every machine.
    let stand_in = coming("came-never", 3600);

    let ran = stand_in.run_told(&GATING, &[ON_A_BUILDER]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    let said = text(&ran.stderr);
    assert!(
        said.contains("began 3600 s ago, longer than a keep takes"),
        "a gate that waited for no stale mark didn't say so: {said}"
    );
}

#[test]
fn a_gate_evaluates_its_base_once_the_record_coming_is_overdue() {
    let stand_in = coming("overdue", 30);

    let ran = stand_in.run_told(
        &GATING,
        &[ON_A_BUILDER, ("CHANGED_CHECKS_COMING_WITHIN", "31")],
    );

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert_eq!(run["awaited"]["came"], false, "{run}");
    let said = text(&ran.stderr);
    assert!(
        said.contains("didn't come, so it's evaluated here"),
        "a gate that gave up its wait didn't say so: {said}"
    );
}

#[test]
fn a_keep_told_where_lays_its_mark_and_then_each_record_whole() {
    let stand_in = traced_alone("shares");
    let share = stand_in.path("share");
    let told = share.to_str().expect("a path as text");

    let ran = stand_in.run_told(&KEEPING, &[("CHANGED_CHECKS_SHARE_TO", told)]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let named = "0123456789abcdef0123-x86_64-linux";
    let began: u64 = fs::read_to_string(share.join(format!("{named}.coming")))
        .expect("the keep's mark")
        .trim()
        .parse()
        .expect("when the keep began");
    assert!(began > 0, "the mark doesn't say when the keep began");
    for record in ["json", "reads.json", "alone.reads.json"] {
        let shared = fs::read_to_string(share.join(format!("{named}.{record}")))
            .unwrap_or_else(|error| panic!("{record} wasn't shared: {error}"));
        let kept = fs::read_to_string(stand_in.path(&format!("{NAMED}.{record}"))).expect("kept");
        assert_eq!(shared, kept, "{record} isn't shared as it's kept");
    }
    let left: Vec<String> = fs::read_dir(&share)
        .expect("the folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with(named))
        .collect();
    assert!(
        left.is_empty(),
        "the keep left {left:?} beside what it shared"
    );
}

#[test]
fn a_keep_lays_its_mark_before_it_evaluates() {
    let stand_in = traced_alone("marks-first");
    let share = stand_in.path("share");
    let told = share.to_str().expect("a path as text");
    // The base's lock, held as a gate that evaluates the base holds it, so
    // the keep has evaluated nothing while it waits.
    let cache = stand_in.path("cache/changed-checks");
    fs::create_dir_all(&cache).expect("made");
    let lock = fs::File::create(cache.join("0123456789abcdef0123-x86_64-linux.lock"))
        .expect("the base's lock");
    lock.lock().expect("held as a gate holds it");

    let keep = stand_in.started(&KEEPING, &[("CHANGED_CHECKS_SHARE_TO", told)]);
    let marked = came_to_pass(|| {
        share
            .join("0123456789abcdef0123-x86_64-linux.coming")
            .exists()
    });
    let evaluated_by_then = stand_in.path("evaluated").exists();
    drop(lock);
    let ran = keep.wait_with_output().expect("changed-checks runs");

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(marked, "the keep laid no mark while it waited to evaluate");
    assert!(
        !evaluated_by_then,
        "the keep had evaluated before its mark stood"
    );
}

#[test]
fn a_keep_told_nowhere_shares_nothing() {
    let stand_in = traced_alone("shares-nowhere");

    let ran = stand_in.run(&KEEPING);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        !stand_in.path(&format!("{NAMED}.coming")).exists(),
        "a keep marked its own record folder, where a gate would wait for it"
    );
}
