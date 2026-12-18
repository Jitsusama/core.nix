//! The carries a look of a node started again keeps no end of: one
//! this run of the node told, one whose line says no run, one whose
//! session wrote no done file, one whose start was answered where
//! it went, and one a command carries on. With them, what the cases
//! of a carry a stopped run left begin on.

use super::super::carry_failed::{QUEST, carried_on, told_kept};
use super::*;

/// Has skiff's record say of HARBOR's carry `also`, beside what its
/// line says, and that a run of the node before this one told it.
pub(super) fn told_by_a_run_before(skiff: &Shared<Memory>, also: &Value) {
    told_by_the_run(skiff, skiff.run.began - 1, also);
}

/// Has skiff's record say of HARBOR's carry `also`, beside what its
/// line says, and that the run of the node that began at `run` told
/// it.
fn told_by_the_run(skiff: &Shared<Memory>, run: i64, also: &Value) {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    let mut lines: Vec<Value> = (kept.lines())
        .map(|line| serde_json::from_str(line).expect("a line of its record"))
        .collect();
    lines[0]["run"] = json!(run);
    if let (Some(line), Some(also)) = (lines[0].as_object_mut(), also.as_object()) {
        line.extend(also.clone());
    }
    let written: Vec<String> = lines.iter().map(Value::to_string).collect();
    fs::write(&skiff.carries, written.join("\n") + "\n").expect("its record is written");
}

/// The handover skiff keeps of HARBOR's hypha.
pub(super) fn handover(skiff: &Shared<Memory>) -> PathBuf {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    through::handover(scratch, QUEST, &skiff.machine)
}

/// Lays beside the done file of HARBOR's session, in skiff's
/// handover, the mark whose name ends as `ends`, written since that
/// done file, as a carry that reached so far leaves it.
pub(super) fn marked(skiff: &Shared<Memory>, ends: &str) {
    let mark = handover(skiff).join(format!("s-harbour{ends}"));
    fs::write(mark, "s-harbour\ntern\n0a1b2c3d\n").expect("the mark is written");
}

/// The lines of its node's own that skiff's record keeps of a carry
/// that failed.
pub(super) fn failures(skiff: &Shared<Memory>) -> Vec<Value> {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line.get("failed").is_some() && line.get("session").is_none())
        .collect()
}

/// What a case does to skiff's record and handover before a look.
type Stand<'a> = &'a dyn Fn(&Shared<Memory>);

// What holds of a carry with no failure kept beside its line, and
// must hold whatever a node started again does of one a stopped run
// left: a look keeps no failure of a carry the node made that this
// run of it told, whose own task carries it on; nor of one whose
// line says no run; nor of one whose session wrote no done file
// since, which left for no carry; nor of one whose start is marked
// beside its done file, which the machine it went to answered; nor
// of one a cell or the person ordered, which a command carries on
// and which outlives the node: its session brought back here would
// run beside the one that command starts.
#[tokio::test]
async fn a_look_keeps_no_failure_of_a_carry_that_is_carried_on_or_never_left_or_was_started() {
    let before = |skiff: &Shared<Memory>| told_by_a_run_before(skiff, &json!({}));
    let this_runs = |skiff: &Shared<Memory>| told_by_the_run(skiff, skiff.run.began, &json!({}));
    let says_no_run = |_: &Shared<Memory>| {};
    let never_left = |skiff: &Shared<Memory>| {
        told_by_a_run_before(skiff, &json!({}));
        fs::remove_file(handover(skiff).join("s-harbour.done.json")).expect("no done file");
    };
    let started = |skiff: &Shared<Memory>| {
        told_by_a_run_before(skiff, &json!({}));
        marked(skiff, ".going");
        marked(skiff, ".started");
    };
    let stands: [(&str, &str, Stand<'_>); 6] = [
        ("one this run told", "node@skiff", &this_runs),
        ("one whose line says no run", "node@skiff", &says_no_run),
        ("one whose session left nothing", "node@skiff", &never_left),
        ("one whose start is marked", "node@skiff", &started),
        ("one a cell's command carries on", "OSPREY", &before),
        ("one the person's command carries on", "person", &before),
    ];
    for (which, by, stand) in stands {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _session, began) = carried_on(dir.path(), by);
        stand(&skiff);
        skiff.settle_carries();
        skiff.settle_carries();
        assert_eq!(
            failures(&skiff),
            Vec::<Value>::new(),
            "no failure is kept of {which}"
        );
        assert_eq!(
            told_kept(&skiff, began),
            0,
            "nothing is kept as told of {which}"
        );
        assert!(
            !dir.path().join("given").exists(),
            "no holder is given anything to start of {which}"
        );
    }
}
