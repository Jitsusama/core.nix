//! What the placements log keeps of how each machine was judged for
//! work, and what it reads of a line kept before a key was.

use serde_json::{Value, json};

use super::{
    Judgement, Kits, Loads, Machine, Need, Weights, Work, cores, decide_at, first, machine,
    needing, now, placed, with_runs,
};

/// What the log keeps of how `realm` was judged for `work` as a
/// start, each machine carrying nothing beyond what it says, and
/// where the work went.
fn kept(work: &Work, realm: &[Machine]) -> (Value, Option<String>) {
    let unheard = (&[][..], &Kits::default());
    let starting = Weights::STARTING;
    let loads = Loads::new();
    let decided = decide_at(work, realm, &loads, unheard, now(), &mut first, &starting);
    let went = placed(&decided.placement).map(str::to_owned);
    let judged = serde_json::to_value(&decided.judged).expect("judgements are said as JSON");
    (judged, went)
}

// A judgement says only what was judged: for work that prefers
// nothing and needs no count there is no list of what a machine met,
// so its line holds no key for one.
#[test]
fn work_that_prefers_nothing_keeps_no_list_of_what_a_machine_met() {
    let realm = [machine("kestrel", "linux", 8, &[])];
    let (judged, went) = kept(&needing(Vec::new()), &realm);
    assert_eq!(went.as_deref(), Some("kestrel"), "the one machine takes it");
    assert_eq!(
        judged.pointer("/0/met"),
        None,
        "its judgement keeps no list of preferences met, there being none: {judged}"
    );
    assert_eq!(
        judged.pointer("/0/preferred"),
        Some(&json!(0)),
        "and says it met none: {judged}"
    );
}

// A line kept before a list of what was met was kept holds the count
// alone: it still reads, by that count, and says no more when it is
// kept again.
#[test]
fn a_judgement_kept_before_a_list_of_what_was_met_reads_by_its_count() {
    let realm = [machine("kestrel", "linux", 8, &["basin"])];
    let work = Work {
        prefers: vec![Need::Reach("basin".to_owned())],
        ..needing(Vec::new())
    };
    let (mut judged, _) = kept(&work, &realm);
    let line = judged.pointer_mut("/0").expect("the one machine is judged");
    // As a log from before kept it: with no list of what was met.
    line.as_object_mut()
        .expect("a judgement is kept as keys")
        .remove("met");
    let read: Judgement = match serde_json::from_value(line.take()) {
        Ok(read) => read,
        Err(why) => panic!("a line kept before reads as a judgement: {why}"),
    };
    assert_eq!(read.preferred, 1, "by the count it kept");
    let again = serde_json::to_value(&read).expect("a judgement is said as JSON");
    assert_eq!(
        (again.pointer("/met"), again.pointer("/preferred")),
        (None, Some(&json!(1))),
        "kept again it says the count and no list: {again}"
    );
}

/// Kestrel reaching `basin`, and osprey, with more memory free,
/// reaching `harbour` and `cove`, each with two cores said by its
/// runs.
fn realm() -> [Machine; 2] {
    let kestrel = machine("kestrel", "linux", 8, &["basin"]);
    let osprey = machine("osprey", "linux", 60, &["harbour", "cove"]);
    [
        with_runs(kestrel, 2, None, None),
        with_runs(osprey, 2, None, None),
    ]
}

// Placing ranks by which preferences a machine meets, earliest most,
// so the log keeps which each met beside how many: each count the
// work needs first, then each preference in the work's order.
#[test]
fn a_judgement_keeps_which_preferences_its_machine_met_in_the_order_they_weigh() {
    let reach = |name: &str| Need::Reach(name.to_owned());
    let work = Work {
        prefers: vec![reach("basin"), reach("harbour"), reach("cove")],
        ..needing(vec![cores(2)])
    };
    let (judged, went) = kept(&work, &realm());
    assert_eq!(
        went.as_deref(),
        Some("kestrel"),
        "it goes where the first preference is met, though osprey meets two and has more free"
    );
    assert_eq!(
        (judged.pointer("/0/met"), judged.pointer("/1/met")),
        (
            Some(&json!([true, true, false, false])),
            Some(&json!([true, false, true, true])),
        ),
        "each keeps which it met, the cores first, then each preference in order: {judged}"
    );
    assert_eq!(
        (
            judged.pointer("/0/preferred"),
            judged.pointer("/1/preferred"),
        ),
        (Some(&json!(2)), Some(&json!(3))),
        "and how many, as it did: {judged}"
    );
}
