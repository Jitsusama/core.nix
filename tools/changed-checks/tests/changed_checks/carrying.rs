//! Carrying a base past a record: a keep that evaluates only what main
//! reached since, counts the carry, and evaluates whole once its bound is
//! met, naming what a carry would have got wrong.

use std::fs;

use super::keeping::chunks_of;
use super::{
    ALONE, BASE, KEEPING, READS, RECORDED, StandIn, alone_record, kept_behind, text, traced_alone,
};

/// Where the base's derivations are kept.
const KEPT: &str = "cache/changed-checks/0123456789abcdef0123-x86_64-linux.json";

/// A stand-in whose base came after a recorded head, main having changed
/// only a.nix between them, the head's keep having carried from a record
/// `carried` keeps in a row, and its record made `age` ago.
fn past_a_carry(test: &str, carried: u64, age: std::time::Duration) -> StandIn {
    let stand_in = kept_behind(test, RECORDED, "M\ta.nix\n", "");
    let head = format!("cache/changed-checks/{RECORDED}-x86_64-linux.alone.reads.json");
    let mut record = alone_record(&stand_in, &head);
    record["carried"] = serde_json::json!(carried);
    fs::write(stand_in.path(&head), record.to_string()).expect("written");
    fs::File::options()
        .write(true)
        .open(stand_in.path(&head))
        .expect("opened")
        .set_modified(std::time::SystemTime::now() - age)
        .expect("dated");
    stand_in
}

/// Keep the stand-in's base, giving the keep's run and what it said.
fn kept_now(stand_in: &StandIn) -> (serde_json::Value, String) {
    kept_told(stand_in, &[])
}

/// What tells a keep to be a short one.
const SHORT: [(&str, &str); 1] = [("CHANGED_CHECKS_SHORT_KEEP", "1")];

/// [`kept_now`], the keep `told` so.
fn kept_told(stand_in: &StandIn, told: &[(&str, &str)]) -> (serde_json::Value, String) {
    let ran = stand_in.run_told(&KEEPING, told);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the keep's run");
    (run, text(&ran.stderr))
}

/// What the keep kept as the base's derivations.
fn kept_derivations(stand_in: &StandIn) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(stand_in.path(KEPT)).expect("kept")).expect("JSON")
}

#[test]
fn a_keep_past_a_record_evaluates_only_the_checks_main_reached_and_carries_the_rest() {
    // On 13 November each keep evaluated its head whole, about 800
    // checks in 88 to 198 s and the VM tests in 149 to 495 s more, so
    // records trailed main by 50 to 160 files.
    let stand_in = past_a_carry("carry", 0, std::time::Duration::ZERO);

    let (run, said) = kept_now(&stand_in);

    assert_eq!(
        chunks_of(&run, "base").map(|chunks| chunks.iter().sum::<u64>()),
        Some(1),
        "a keep evaluated checks main reached nothing of since the record: {run}"
    );
    assert_eq!(
        chunks_of(&run, "reads"),
        None,
        "a keep traced the VM tests though main reached nothing they read: {run}"
    );
    assert_eq!(
        kept_derivations(&stand_in),
        serde_json::from_str::<serde_json::Value>(BASE).expect("JSON"),
        "what was carried isn't what evaluating whole gives"
    );
    assert!(
        stand_in.path(READS).exists(),
        "what the VM tests read wasn't carried, though main reached none of it"
    );
    assert_eq!(
        alone_record(&stand_in, ALONE)["carried"],
        1,
        "the record didn't count the carry"
    );
    assert!(
        said.contains("carries from 9876543210fe, the first keep in a row to"),
        "the keep didn't say it carried: {said}"
    );
    assert!(
        !stand_in.path(BASE_TREE).exists(),
        "a keep that carried kept its derivations by their tree as a correction"
    );
}

#[test]
fn a_carried_record_keeping_no_inputs_is_counted_as_keeping_none() {
    // A record copied forward from one that kept no inputs keeps none
    // either, so a lock moving any reaches it; counting only the checks a
    // keep traced said too few, or nothing, of a keep that mostly copies.
    // Every check the head recorded keeps its inputs but b, which main
    // reached nothing of since, so b alone is carried keeping none; a,
    // which main reached, is traced with no lock to place its inputs.
    let stand_in = past_a_carry("carry-inputs", 0, std::time::Duration::ZERO);
    let head = format!("cache/changed-checks/{RECORDED}-x86_64-linux.alone.reads.json");
    let mut record = alone_record(&stand_in, &head);
    for (name, read) in record["checks"]
        .as_object_mut()
        .expect("each check's reads")
    {
        let read = read.as_object_mut().expect("a check's reads");
        if name == "b" {
            read.remove("inputs");
        } else {
            read.insert("inputs".to_owned(), serde_json::json!([]));
        }
    }
    fs::write(stand_in.path(&head), record.to_string()).expect("written");

    let (_, said) = kept_now(&stand_in);

    let alone: Vec<&str> = said
        .lines()
        .filter(|line| line.contains(" records kept for each check alone, "))
        .collect();
    let [line] = alone[..] else {
        panic!("the keep didn't say once how many records alone keep no inputs: {said}");
    };
    assert!(
        line.contains(", 2 keep no inputs, ")
            && line.ends_with(
                ": 1 since it was carried from an earlier keep, which kept none; \
                 1 since the lock's inputs couldn't be placed"
            ),
        "a keep miscounted the records it carried or traced that keep no inputs: {line}"
    );
}

/// Where the stand-in's base keeps its derivations by its tree, which git
/// gives as `tree-of-<commit>`.
const BASE_TREE: &str = concat!(
    "cache/changed-checks/trees/",
    "tree-of-0123456789abcdef0123-x86_64-linux.json"
);

/// What a gate's carry kept: b at another derivation than the base's.
const GATE_KEPT: &str = r#"{"a": "a.drv", "b": "b7.drv", "gone": "g.drv", "vm-x": "v.drv"}"#;

#[test]
fn a_keep_that_finds_its_base_kept_by_its_tree_counts_a_carry_and_leaves_the_tree() {
    // What a tree kept may have been carried, by a gate's run past its
    // record, so a keep taking it evaluated nothing and corrects nothing.
    let stand_in = traced_alone("keep-seeded");
    fs::create_dir_all(stand_in.path("cache/changed-checks/trees")).expect("made");
    fs::write(stand_in.path(BASE_TREE), GATE_KEPT).expect("kept as a gate's tree would");

    let (run, _) = kept_now(&stand_in);

    assert_eq!(
        chunks_of(&run, "base"),
        None,
        "a keep evaluated a base its tree kept: {run}"
    );
    assert_eq!(
        alone_record(&stand_in, ALONE)["carried"],
        1,
        "a keep counted what its tree kept as evaluated whole"
    );
    assert_eq!(
        fs::read_to_string(stand_in.path(BASE_TREE)).expect("kept"),
        GATE_KEPT,
        "a keep that evaluated nothing rewrote what its tree kept"
    );
}

/// Assert a keep past `stand_in`'s record evaluated the base whole and
/// started the count of carries again, saying `why`.
fn assert_kept_whole(stand_in: &StandIn, why: &str) {
    let (run, said) = kept_now(stand_in);

    assert_eq!(
        chunks_of(&run, "base").map(|chunks| chunks.iter().sum::<u64>()),
        Some(3),
        "a keep past its bound carried derivations: {run}"
    );
    assert!(
        chunks_of(&run, "reads").is_some(),
        "a keep past its bound didn't trace the VM tests: {run}"
    );
    assert_eq!(
        alone_record(stand_in, ALONE)["carried"],
        0,
        "a whole keep's record counted a carry"
    );
    assert!(
        said.contains(why),
        "the keep didn't say why it went whole: {said}"
    );
}

#[test]
fn a_keep_evaluates_whole_once_six_keeps_in_a_row_carried() {
    // Each carry passes on a derivation never evaluated again, so a
    // wrong one would stand until a keep evaluates whole.
    let stand_in = past_a_carry("carry-six", 6, std::time::Duration::ZERO);

    assert_kept_whole(
        &stand_in,
        "evaluates whole, since 6 keeps in a row carried up to 9876543210fe",
    );
}

#[test]
fn a_keep_evaluates_whole_once_six_keeps_in_a_row_carried_though_a_gate_kept_its_base() {
    // On 14 November keeps at 06:02 and 06:18 said they evaluated whole,
    // but a gate had kept each base first, so they evaluated nothing and
    // counted a seventh and an eighth carry.
    let stand_in = past_a_carry("carry-six-gated", 6, std::time::Duration::ZERO);
    fs::create_dir_all(stand_in.path("cache/changed-checks/trees")).expect("made");
    fs::write(stand_in.path(KEPT), GATE_KEPT).expect("kept as a gate would");
    fs::write(stand_in.path(BASE_TREE), GATE_KEPT).expect("kept by its tree as a gate would");

    assert_kept_whole(
        &stand_in,
        "evaluated whole at 0123456789ab, x86_64-linux's b came to other derivations than \
         were kept before",
    );
    let base = serde_json::from_str::<serde_json::Value>(BASE).expect("JSON");
    assert_eq!(
        kept_derivations(&stand_in),
        base,
        "a whole keep left what a gate kept in place of what it evaluated"
    );
    let by_tree: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(stand_in.path(BASE_TREE)).expect("kept"))
            .expect("JSON");
    assert_eq!(
        by_tree, base,
        "a whole keep left what a gate kept by the tree in place of what it evaluated"
    );
}

#[test]
fn a_keep_past_its_bound_whose_base_a_gate_kept_as_it_began_counts_one_more_carry() {
    // A keep past its bound sets aside what a gate kept, then waits on the
    // base's lock; a gate holding it may keep the base again first, so
    // the keep evaluates nothing and mustn't end the bound.
    let stand_in = past_a_carry("carry-six-raced", 6, std::time::Duration::ZERO);
    fs::write(stand_in.path(KEPT), GATE_KEPT).expect("kept as a gate would");
    let lock =
        fs::File::create(stand_in.path(&KEPT.replace(".json", ".lock"))).expect("the base's lock");
    lock.lock().expect("held as a gate holds it");
    let aside = stand_in.path(&KEPT.replace(".json", ".gated"));

    let keep = stand_in.started(&KEEPING, &[]);
    let began = (0..200).any(|_| {
        // The keep, a process of its own, sets the gate's file aside
        // meanwhile: the file has no event to wait on, so it's looked for
        // every 50 ms, for 10 s at most.
        std::thread::sleep(std::time::Duration::from_millis(50));
        aside.exists() && !stand_in.path(KEPT).exists()
    });
    fs::write(stand_in.path(KEPT), GATE_KEPT).expect("kept again as the gate would");
    drop(lock);
    let ran = keep.wait_with_output().expect("changed-checks runs");

    assert!(began, "the keep didn't set aside what the gate kept");
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let run = stand_in.runs().pop().expect("the keep's run");
    assert_eq!(
        chunks_of(&run, "base"),
        None,
        "a keep evaluated a base the gate kept: {run}"
    );
    assert_eq!(
        alone_record(&stand_in, ALONE)["carried"],
        7,
        "a keep that took the gate's derivations ended the bound on carries"
    );
    assert!(
        text(&ran.stderr).contains("a gate kept 0123456789ab while this keep began"),
        "the keep didn't say a gate kept its base: {}",
        text(&ran.stderr)
    );
    assert!(!aside.exists(), "what was set aside stayed");
}

#[test]
fn a_keep_evaluates_whole_once_the_record_it_would_carry_from_is_two_hours_old() {
    let stand_in = past_a_carry("carry-old", 1, std::time::Duration::from_hours(3));

    assert_kept_whole(
        &stand_in,
        "evaluates whole, since the record at 9876543210fe is over 2 hours old",
    );
}

/// How many checks the keep's `run` evaluated at the base.
fn evaluated_at_base(run: &serde_json::Value) -> Option<u64> {
    chunks_of(run, "base").map(|chunks| chunks.iter().sum())
}

#[test]
fn a_short_keep_keeps_its_bases_derivations_and_traces_no_check_alone() {
    // On 16 December the first keeps that carried took 646 and 686 s:
    // 252 and 197 s the derivations, which are all a gate reads, and 390
    // and 485 s what each check read alone, which only a later keep
    // does. Main landed a head each 100 s.
    let stand_in = past_a_carry("short", 0, std::time::Duration::ZERO);

    let (_, said) = kept_told(&stand_in, &SHORT);

    assert_eq!(
        kept_derivations(&stand_in),
        serde_json::from_str::<serde_json::Value>(BASE).expect("JSON"),
        "a short keep's derivations aren't what evaluating whole gives"
    );
    assert!(
        !stand_in.path(ALONE).exists(),
        "a short keep traced what each check read alone"
    );
    assert!(
        said.contains("kept x86_64-linux's derivations at 0123456789ab and none of what each"),
        "a short keep didn't say what it left unkept: {said}"
    );
}

#[test]
fn a_short_keep_carries_from_a_record_six_keeps_in_a_row_carried_to() {
    // While the keep that ends a row evaluates whole, a quarter of an
    // hour and more, the nearest record is the one at the bound, and a
    // short keep of each head landed meanwhile would evaluate whole too.
    // Nothing carries from a short keep, which records no reads, so it
    // lengthens no row.
    let stand_in = past_a_carry("short-six", 6, std::time::Duration::ZERO);

    let (run, said) = kept_told(&stand_in, &SHORT);

    assert_eq!(
        evaluated_at_base(&run),
        Some(1),
        "a short keep past a row's bound evaluated more than main reached: {run}"
    );
    assert!(
        said.contains("carries from 9876543210fe, the 7th keep in a row to carry"),
        "a short keep didn't say how far its derivations were carried: {said}"
    );
}

#[test]
fn a_short_keep_evaluates_whole_past_a_record_two_hours_old_and_still_traces_none_alone() {
    let stand_in = past_a_carry("short-old", 1, std::time::Duration::from_hours(3));

    let (run, _) = kept_told(&stand_in, &SHORT);

    assert_eq!(
        evaluated_at_base(&run),
        Some(3),
        "a short keep carried from a record over two hours old: {run}"
    );
    assert!(
        !stand_in.path(ALONE).exists(),
        "a short keep that evaluated whole traced what each check read alone"
    );
}

#[test]
fn a_whole_keep_names_each_check_a_carry_would_have_given_another_derivation() {
    // A carry that went wrong shows only when a whole keep differs.
    let stand_in = past_a_carry("carry-drift", 6, std::time::Duration::ZERO);
    stand_in.checks(
        "base",
        r#"{"a": "a.drv", "b": "b9.drv", "gone": "g.drv", "vm-x": "v.drv"}"#,
    );

    let (_, said) = kept_now(&stand_in);

    assert!(
        said.contains(
            "evaluated whole at 0123456789ab, x86_64-linux's b came to other derivations \
             than carrying from 9876543210fe gave"
        ),
        "the keep didn't name the check a carry got wrong: {said}"
    );
}
