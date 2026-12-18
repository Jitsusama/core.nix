//! A base's record shared between machines: a keep lays what it keeps in
//! the folder it is told, for whatever carries records between machines to
//! take, and a gate whose base another machine is keeping waits for that
//! record rather than evaluating the base itself.

use std::fs;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::beside::came_to_pass;
use super::{BASE, GATING, KEEPING, StandIn, WORKING, evaluated, text, traced_alone};

/// The base's name in a record folder, less what each file adds.
const BASED: &str = "0123456789abcdef0123-x86_64-linux";

/// The record folder's name for the base, less what each file adds.
const NAMED: &str = "cache/changed-checks/0123456789abcdef0123-x86_64-linux";

/// What a run on a builder made for it is told, as nix-offload tells it.
const ON_A_BUILDER: (&str, &str) = ("CHANGED_CHECKS_HERE", "1");

/// The seconds since 1970 now.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a time since 1970")
        .as_secs()
}

/// A stand-in whose base has no record here, and whose record folder says
/// one is coming, its keep begun at `began` on another machine.
fn marked(test: &str, began: u64) -> StandIn {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::create_dir_all(stand_in.path("cache/changed-checks")).expect("made");
    fs::write(
        stand_in.path(&format!("{NAMED}.coming")),
        format!("{began}\n"),
    )
    .expect("written");
    stand_in
}

/// [`marked`], the keep begun `ago` seconds ago.
fn coming(test: &str, ago: u64) -> StandIn {
    marked(test, now() - ago)
}

/// Date the mark's own file `at`, as one laid here then.
fn laid_at(stand_in: &StandIn, at: u64) {
    fs::File::options()
        .write(true)
        .open(stand_in.path(&format!("{NAMED}.coming")))
        .expect("the mark")
        .set_modified(UNIX_EPOCH + Duration::from_secs(at))
        .expect("dated");
}

/// Lay the base's derivations in the record folder as whatever carries
/// records lays them: whole, under a name of its own, then renamed.
fn carried_in(stand_in: &StandIn) {
    let beside = stand_in.path(&format!("{NAMED}.json.carried"));
    fs::write(&beside, BASE).expect("written");
    fs::rename(beside, stand_in.path(&format!("{NAMED}.json"))).expect("laid");
}

/// Every file under `folder` that is a keep's mark or one being laid.
fn marks_under(folder: &std::path::Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(marks_under(&path));
        } else if path
            .extension()
            .is_some_and(|kind| kind == "coming" || kind == "sharing")
        {
            found.push(path.display().to_string());
        }
    }
    found
}

// On 16 December 37 of 48 gates on the run machines evaluated their base,
// 381 s of one gate's 851 s, though one machine had evaluated it or was
// evaluating it: of 171 gates in two days 38 began within three minutes of
// their base landing on main, before any keep of it could have ended.
#[test]
fn a_gate_whose_bases_record_is_coming_waits_for_it_and_evaluates_none_of_the_base() {
    let stand_in = coming("coming", 30);

    // A minute's wait at most, so a record never noticed fails in that.
    let mut gate = stand_in.started(
        &GATING,
        &[ON_A_BUILDER, ("CHANGED_CHECKS_COMING_WITHIN", "90")],
    );
    let waited = came_to_pass(|| stand_in.path(&format!("{NAMED}.awaited")).exists());
    // The tree is evaluated while the record is waited for, not after:
    // its names, which take no place, and then a chunk, which does.
    let beside = waited
        && came_to_pass(|| {
            fs::read_to_string(stand_in.path("chunks"))
                .is_ok_and(|begun| begun.lines().any(|side| side == "working"))
        });
    if !beside {
        let _ = gate.kill();
    }
    assert!(waited, "the gate didn't say it waits for its base's record");
    assert!(beside, "the tree wasn't evaluated while the record came");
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
    // The rung the base ended on, on a line of its own and in the log.
    assert!(
        said.contains("changed-checks: the base 0123456789ab's record was waited for ")
            && said.contains(
                " s and came from another machine, so none of its checks was evaluated\n"
            ),
        "a base whose record came didn't say so on a line of its own: {said}"
    );
    assert_eq!(
        (&run["rung"]["of"], &run["rung"]["waited"]),
        (&serde_json::json!("came"), &run["awaited"]["seconds"]),
        "a base whose record came wasn't logged as one that came, with its wait: {run}"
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
        said.contains("no machine has said here that it keeps 0123456789ab, this run's base"),
        "a gate that evaluated its base didn't say why: {said}"
    );
    assert!(
        said.contains("changed-checks: the base 0123456789ab was evaluated whole, in "),
        "a base evaluated whole didn't say so on a line of its own: {said}"
    );
    assert_eq!(
        (&run["rung"]["of"], &run["rung"]["waited"]),
        (&serde_json::json!("whole"), &serde_json::Value::Null),
        "a base evaluated whole with no wait wasn't logged so: {run}"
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
    assert!(
        run["awaited"].is_null(),
        "it waited for a stale mark: {run}"
    );
    let said = text(&ran.stderr);
    // Whatever second the gate read its clock in, an hour or a little more.
    assert!(
        said.contains("on another machine began 36") && said.contains("longer than a keep takes"),
        "a gate that waited for no stale mark didn't say so: {said}"
    );
}

#[test]
fn a_gate_evaluates_its_base_once_the_record_coming_is_overdue() {
    let stand_in = coming("overdue", 0);

    // Ten seconds for the gate to begin in, on however loaded a machine,
    // and what is left of them when it does is its wait.
    let ran = stand_in.run_told(
        &GATING,
        &[ON_A_BUILDER, ("CHANGED_CHECKS_COMING_WITHIN", "10")],
    );

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert_eq!(run["awaited"]["came"], false, "{run}");
    let waited = run["awaited"]["seconds"].as_f64().expect("how long");
    assert!(
        waited > 0.0 && waited <= 10.5,
        "it waited {waited} s, not what was left of the keep's 10: {run}"
    );
    let said = text(&ran.stderr);
    assert!(
        said.contains("s and didn't come\n"),
        "a gate that gave up its wait didn't say so: {said}"
    );
    assert!(
        said.contains("changed-checks: the base 0123456789ab's record was waited for ")
            && said.contains(" s and did not come; it was evaluated whole, in "),
        "a base evaluated after its wait didn't say the wait and the rung on one line: {said}"
    );
    assert_eq!(
        (&run["rung"]["of"], &run["rung"]["waited"]),
        (&serde_json::json!("whole"), &run["awaited"]["seconds"]),
        "a base evaluated after its wait wasn't logged as whole, with the wait: {run}"
    );
    // The wait and the rung's seconds add to what the base cost: the
    // rung's hold none of the wait.
    let cost = run["phases"]
        .as_array()
        .and_then(|phases| phases.iter().find(|phase| phase["of"] == "base"))
        .and_then(|phase| phase["seconds"].as_f64())
        .expect("what the base took");
    let own = run["rung"]["seconds"].as_f64().expect("the rung's seconds");
    assert!(
        own + waited <= cost + 0.2,
        "the rung's {own} s hold some of the {waited} s wait, in a base of {cost} s: {run}"
    );
}

#[test]
fn a_gate_takes_no_record_cut_short_for_one_that_came() {
    // What carries a record without renaming it into place shows a gate
    // that waits the start of one.
    let stand_in = coming("cut-short", 0);

    // Ten seconds for the gate to begin in and to look at what is laid.
    let mut gate = stand_in.started(
        &GATING,
        &[ON_A_BUILDER, ("CHANGED_CHECKS_COMING_WITHIN", "10")],
    );
    let waited = came_to_pass(|| stand_in.path(&format!("{NAMED}.awaited")).exists());
    if !waited {
        let _ = gate.kill();
    }
    assert!(waited, "the gate didn't wait for its base's record");
    fs::write(
        stand_in.path(&format!("{NAMED}.json")),
        &BASE[..BASE.len() / 2],
    )
    .expect("written");
    let ran = gate.wait_with_output().expect("changed-checks runs");

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert_eq!(
        run["awaited"]["came"], false,
        "a record cut short is logged as one that came: {run}"
    );
}

#[test]
fn a_gate_waits_on_past_a_record_cut_short_for_the_whole_one() {
    let stand_in = coming("cut-then-whole", 30);
    let record = stand_in.path(&format!("{NAMED}.json"));

    let mut gate = stand_in.started(
        &GATING,
        &[ON_A_BUILDER, ("CHANGED_CHECKS_COMING_WITHIN", "90")],
    );
    let waited = came_to_pass(|| stand_in.path(&format!("{NAMED}.awaited")).exists());
    if !waited {
        let _ = gate.kill();
    }
    assert!(waited, "the gate didn't wait for its base's record");
    fs::write(&record, &BASE[..BASE.len() / 2]).expect("written");
    // Longer than the gate goes between two looks for the record.
    std::thread::sleep(Duration::from_secs(1));
    let left = fs::read_to_string(&record).unwrap_or_default();
    carried_in(&stand_in);
    let ran = gate.wait_with_output().expect("changed-checks runs");

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        left,
        &BASE[..BASE.len() / 2],
        "the gate took away a record still being laid"
    );
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["tree"], "{run}");
    assert_eq!(run["awaited"]["came"], true, "{run}");
}

#[test]
fn a_gate_stops_waiting_the_moment_the_keeps_mark_is_taken_away() {
    // A keep that fails takes its mark away, and whatever carries marks
    // takes it from each machine: the record isn't coming.
    let stand_in = coming("withdrawn", 30);

    // A wait of minutes, so a gate that didn't look at its mark again
    // is seen to wait them out.
    let mut gate = stand_in.started(
        &GATING,
        &[ON_A_BUILDER, ("CHANGED_CHECKS_COMING_WITHIN", "300")],
    );
    let waited = came_to_pass(|| stand_in.path(&format!("{NAMED}.awaited")).exists());
    if !waited {
        let _ = gate.kill();
    }
    assert!(waited, "the gate didn't wait for its base's record");
    fs::remove_file(stand_in.path(&format!("{NAMED}.coming"))).expect("taken away");
    let ran = gate.wait_with_output().expect("changed-checks runs");

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert_eq!(run["awaited"]["came"], false, "{run}");
    let said = text(&ran.stderr);
    assert!(
        said.contains("took its mark away after this waited"),
        "a gate whose mark was taken away didn't say so: {said}"
    );
}

#[test]
fn a_gate_whose_tree_fails_waits_for_its_bases_record_no_longer() {
    // Else a tree that fails in seconds holds its run, and the machine's
    // gates behind it, for what is left of a keep's time.
    let stand_in = coming("tree-failed", 30);
    fs::write(stand_in.path("tree-chunk-fails"), "").expect("written");

    let ran = stand_in.run_told(
        &GATING,
        &[ON_A_BUILDER, ("CHANGED_CHECKS_COMING_WITHIN", "300")],
    );

    assert!(!ran.status.success(), "a gate whose tree fails passed");
    let said = text(&ran.stderr);
    assert!(
        said.contains("the tree's evaluation failed after this waited"),
        "a gate whose tree failed waited its base's record out: {said}"
    );
}

#[test]
fn a_gate_told_to_wait_no_time_waits_for_no_record() {
    // The one way to turn the wait off where marks are carried.
    let stand_in = coming("no-wait", 30);

    let ran = stand_in.run_told(
        &GATING,
        &[ON_A_BUILDER, ("CHANGED_CHECKS_COMING_WITHIN", "0")],
    );

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert!(run["awaited"].is_null(), "it waited all the same: {run}");
}

#[test]
fn a_run_off_a_builder_reads_no_mark_and_waits_for_nothing() {
    // There the base is got in the machine's one evaluating turn.
    let stand_in = coming("off-a-builder", 30);

    let ran = stand_in.run(&GATING);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert!(run["awaited"].is_null(), "it waited in its turn: {run}");
    let said = text(&ran.stderr);
    assert!(
        !said.contains("another machine") && !said.contains("no machine has said"),
        "a run off a builder spoke of a record coming: {said}"
    );
}

#[test]
fn a_gate_whose_base_is_kept_here_waits_for_nothing_though_its_mark_stands() {
    // Every machine, once the record is carried to it and until the mark
    // is swept.
    let stand_in = coming("kept-and-marked", 30);
    carried_in(&stand_in);

    let ran = stand_in.run_told(&GATING, &[ON_A_BUILDER]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["tree"], "{run}");
    assert!(run["awaited"].is_null(), "it waited for a kept base: {run}");
    assert!(
        text(&ran.stderr).contains(
            "changed-checks: the base 0123456789ab was kept, so none of its checks was \
             evaluated\n"
        ),
        "a base kept here didn't say so on a line of its own: {}",
        text(&ran.stderr)
    );
    assert_eq!(
        (&run["rung"]["of"], &run["rung"]["waited"]),
        (&serde_json::json!("kept"), &serde_json::Value::Null),
        "a base kept here wasn't logged as kept: {run}"
    );
}

#[test]
fn a_mark_dated_ahead_is_no_fresher_than_the_day_it_was_laid_here() {
    // A keeper's clock an hour ahead, its mark laid here an hour ago: by
    // what it says alone the keep would be fresh for the hour to come.
    let stand_in = marked("ahead-laid-long-ago", now() + 3600);
    laid_at(&stand_in, now() - 3600);

    let ran = stand_in.run_told(&GATING, &[ON_A_BUILDER]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert!(run["awaited"].is_null(), "it waited for it: {run}");
    let said = text(&ran.stderr);
    assert!(
        said.contains("longer than a keep takes"),
        "a gate didn't say the mark was stale: {said}"
    );
}

#[test]
fn a_gate_waits_for_no_keep_dated_further_ahead_than_clocks_differ() {
    let stand_in = marked("ahead", now() + 3600);
    laid_at(&stand_in, now() + 3600);

    let ran = stand_in.run_told(&GATING, &[ON_A_BUILDER]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the gate's run");
    assert_eq!(evaluated(&run), ["base", "tree"], "{run}");
    assert!(run["awaited"].is_null(), "it waited for it: {run}");
    let said = text(&ran.stderr);
    assert!(
        said.contains("s from now, by this machine's clock"),
        "a gate didn't say the mark was dated ahead: {said}"
    );
}

#[test]
fn a_keep_told_where_lays_its_mark_and_then_each_record_whole() {
    let stand_in = traced_alone("shares");
    let share = stand_in.path("share");
    let told = share.to_str().expect("a path as text");
    // Another keep's leavings under the record's name, which read otherwise.
    fs::create_dir_all(&share).expect("made");
    fs::write(share.join(format!("{BASED}.json")), "{}").expect("written");

    let before = now();
    let ran = stand_in.run_told(&KEEPING, &[("CHANGED_CHECKS_SHARE_TO", told)]);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let began: u64 = fs::read_to_string(share.join(format!("{BASED}.coming")))
        .expect("the keep's mark")
        .trim()
        .parse()
        .expect("when the keep began");
    assert!(
        (before..=now()).contains(&began),
        "the mark says the keep began at {began}, which it didn't"
    );
    for record in ["json", "reads.json", "alone.reads.json"] {
        let shared = fs::read_to_string(share.join(format!("{BASED}.{record}")))
            .unwrap_or_else(|error| panic!("{record} wasn't shared: {error}"));
        let kept = fs::read_to_string(stand_in.path(&format!("{NAMED}.{record}"))).expect("kept");
        assert_eq!(shared, kept, "{record} isn't shared as it's kept");
    }
    let mut held: Vec<String> = fs::read_dir(&share)
        .expect("the folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    held.sort();
    assert_eq!(
        held,
        ["alone.reads.json", "coming", "json", "reads.json"].map(|kind| format!("{BASED}.{kind}")),
        "the keep left more or less than its mark and three records"
    );
}

#[test]
fn a_keep_shares_its_derivations_before_it_traces_what_each_check_read() {
    // They are what a gate elsewhere waits for, and the traces take
    // minutes more.
    let stand_in = traced_alone("shares-first");
    let share = stand_in.path("share");
    let told = share.to_str().expect("a path as text");
    let holds = stand_in.path("holds.a");
    let made = Command::new("mkfifo")
        .arg(&holds)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "no pipe to hold a's trace on");

    let keep = stand_in.started(&KEEPING, &[("CHANGED_CHECKS_SHARE_TO", told)]);
    let shared = came_to_pass(|| share.join(format!("{BASED}.json")).exists());
    let traced = share.join(format!("{BASED}.alone.reads.json")).exists();
    // Open once a's trace waits on it, and let it go on.
    drop(
        fs::File::options()
            .write(true)
            .open(&holds)
            .expect("opened"),
    );
    let ran = keep.wait_with_output().expect("changed-checks runs");

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert!(
        shared,
        "the derivations weren't shared while a check's trace was held"
    );
    assert!(!traced, "the traces were shared before they were made");
    assert!(
        share.join(format!("{BASED}.alone.reads.json")).exists(),
        "the traces weren't shared once made"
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
    let lock = fs::File::create(cache.join(format!("{BASED}.lock"))).expect("the base's lock");
    lock.lock().expect("held as a gate holds it");

    let keep = stand_in.started(&KEEPING, &[("CHANGED_CHECKS_SHARE_TO", told)]);
    let marked = came_to_pass(|| share.join(format!("{BASED}.coming")).exists());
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
fn a_keep_that_fails_takes_its_mark_away() {
    // Else every gate on that base waits a keep's time for no record.
    let stand_in = traced_alone("fails");
    fs::write(stand_in.path("base-fails"), "").expect("written");
    let share = stand_in.path("share");
    let told = share.to_str().expect("a path as text");

    let ran = stand_in.run_told(&KEEPING, &[("CHANGED_CHECKS_SHARE_TO", told)]);

    assert!(!ran.status.success(), "a keep whose base fails passed");
    assert!(share.is_dir(), "the keep never laid its mark");
    assert_eq!(
        marks_under(&share),
        [""; 0],
        "a keep that failed left its mark"
    );
}

#[test]
fn a_keep_told_nowhere_shares_nothing() {
    for (test, told) in [
        ("shares-nowhere", None),
        (
            "shares-nowhere-named",
            Some(("CHANGED_CHECKS_SHARE_TO", "")),
        ),
    ] {
        let stand_in = traced_alone(test);
        // Where a keep that took no name for a folder would lay its mark.
        let here = stand_in.path("here");
        fs::create_dir_all(&here).expect("made");

        let ran = stand_in
            .started_from(Some(&here), &KEEPING, told.as_slice())
            .wait_with_output()
            .expect("changed-checks runs");

        assert!(ran.status.success(), "{}", text(&ran.stderr));
        assert_eq!(
            marks_under(&stand_in.path("")),
            [""; 0],
            "a keep told no folder laid a mark, where a gate would wait for it"
        );
    }
}
