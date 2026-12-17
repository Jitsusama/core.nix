//! A quest that ended on a machine, which stopped sharing it, and is
//! shared from there again, as it is taken up or by name: every file
//! of its record starts from the state kept of it as the sharing
//! stopped, as its README does. A file changed there since stands
//! and crosses, where begun at nothing another machine's older copy
//! was written over it; one changed on both machines since is kept
//! by both; one changed on the other machine alone comes; one taken
//! away there comes back. What an end keeps names every other file
//! of the record, and outlasts the end of a ledger that names its
//! README alone; of a quest with no other file it names none. A
//! deletion kept is entered as one, and a file the ledger names, or
//! forgot as deleted, is not started again from what was kept.

use super::reopened_here::{ended_at_skiff_after, linked_anew, readme, shares_another};
use super::*;

const MAP: &str = "attachments/map.md";
const CHART: &str = "attachments/chart.md";
const PLAN: &str = "attachments/plan.md";
const GONE: &str = "attachments/gone.md";

/// Skiff and kestrel linked, the quest ended at skiff alone and live
/// there again. Before the end both held a map each had changed, a
/// chart, a plan and a file skiff takes away. While skiff shared the
/// quest no longer kestrel changed the chart and the plan; skiff,
/// as it reopened the quest, drew the map again, changed the chart
/// and took the last file away. Nothing is said between the two from
/// the end until then, so kestrel has yet to be sent it.
fn reopened_with_files() -> (Machine, Machine, Exchange, Exchange) {
    let (skiff, kestrel, near, far) = ended_at_skiff_after(|skiff, kestrel, near, far| {
        skiff.write(CHART, "the chart\n");
        skiff.write(PLAN, "the plan\n");
        skiff.write(GONE, "to take away\n");
        talk(near, far);
        kestrel.write(MAP, "the map, kestrel's\n");
        for _ in 0..3 {
            talk(near, far);
        }
        skiff.write(MAP, "the map, skiff's second\n");
        for _ in 0..3 {
            talk(near, far);
        }
    });
    kestrel.write(CHART, "the chart, kestrel's since\n");
    kestrel.write(PLAN, "the plan, kestrel's since\n");
    let reopened = "changed on kestrel\nended at skiff\nreopened at skiff\n";
    skiff.write("README.md", &readme("active", reopened));
    skiff.write(MAP, "the map, drawn again at skiff\n");
    skiff.write(CHART, "the chart, skiff's since\n");
    fs::remove_file(skiff.places.record(QUEST).join(GONE)).expect("taken away");
    (skiff, kestrel, near, far)
}

/// Holds the map skiff drew again to standing at skiff and to having
/// crossed to kestrel, with no copy of either machine's beside it.
fn the_map_crossed(skiff: &Machine, kestrel: &Machine) {
    let drawn = Some("the map, drawn again at skiff\n".to_owned());
    assert_eq!(
        skiff.read(MAP),
        drawn,
        "the map skiff drew again stands at skiff"
    );
    assert_eq!(kestrel.read(MAP), drawn, "and kestrel takes it");
    assert_eq!(
        skiff.read(&theirs_beside(MAP, "kestrel")),
        None,
        "no copy of kestrel's is beside skiff's"
    );
    assert_eq!(
        kestrel.read(&theirs_beside(MAP, "skiff")),
        None,
        "nor one of skiff's beside kestrel's"
    );
}

/// Holds every file to what a link made anew leaves of it: the map
/// crossed, the plan kestrel changed come, both charts kept, the
/// file skiff took away back, and nothing of skiff's moved aside.
fn all_settled(skiff: &Machine, kestrel: &Machine) {
    the_map_crossed(skiff, kestrel);
    let since = Some("the plan, kestrel's since\n".to_owned());
    assert_eq!(
        skiff.read(PLAN),
        since,
        "a file kestrel alone changed since comes to skiff"
    );
    assert_eq!(kestrel.read(PLAN), since, "and stands at kestrel");
    let kept = [
        skiff.read(CHART),
        kestrel.read(CHART),
        skiff.read(&theirs_beside(CHART, "kestrel")),
        kestrel.read(&theirs_beside(CHART, "skiff")),
    ];
    for chart in ["the chart, skiff's since\n", "the chart, kestrel's since\n"] {
        assert!(
            kept.iter().any(|text| text.as_deref() == Some(chart)),
            "a chart both changed since is kept, {chart:?} among them: {kept:?}"
        );
    }
    assert_eq!(
        skiff.read(GONE).as_deref(),
        Some("to take away\n"),
        "a file taken away at skiff while it shared the quest no longer comes back"
    );
    assert!(
        !skiff.places.state.join("before-share").exists(),
        "nothing of skiff's record moved aside"
    );
}

/// What skiff keeps of the quest as its sharing stops, as written.
fn kept_whole(skiff: &Machine) -> serde_json::Value {
    let kept = skiff.places.state.join("shared");
    let kept = fs::read(kept.join(format!("{QUEST}.stopped")));
    let kept = kept.expect("something is kept of the quest as its sharing stops");
    serde_json::from_slice(&kept).expect("and it reads as JSON")
}

/// Holds the map to having crossed on the link that stands, `near`
/// to `far`, and every file to what a link made anew then leaves.
fn crosses_and_settles(skiff: &Machine, kestrel: &Machine, mut near: Exchange, mut far: Exchange) {
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    the_map_crossed(skiff, kestrel);
    drop((near, far));
    let _linked = linked_anew(skiff, kestrel);
    all_settled(skiff, kestrel);
}

#[test]
fn a_file_changed_where_a_quest_was_reopened_crosses_as_the_quest_is_taken_up() {
    let (skiff, kestrel, near, far) = reopened_with_files();
    shares_another(&kestrel);
    crosses_and_settles(&skiff, &kestrel, near, far);
}

#[test]
fn a_file_changed_where_a_quest_was_reopened_crosses_as_the_quest_is_shared_by_name() {
    let (skiff, kestrel, near, far) = reopened_with_files();
    let shared = skiff.places.offer(QUEST, &[]);
    shared.expect("skiff shares the quest by name");
    crosses_and_settles(&skiff, &kestrel, near, far);
}

#[test]
fn a_reopened_quest_shared_by_name_keeps_its_files_over_a_link_made_anew_at_once() {
    let (skiff, kestrel, near, far) = reopened_with_files();
    drop((near, far));
    let shared = skiff.places.offer(QUEST, &[]);
    shared.expect("skiff shares the quest by name");
    let _linked = linked_anew(&skiff, &kestrel);
    all_settled(&skiff, &kestrel);
}

#[test]
fn what_an_end_keeps_names_every_other_file_of_the_record_at_its_state() {
    let (skiff, _kestrel, near, far) = reopened_with_files();
    drop((near, far));
    let kept = kept_whole(&skiff);
    let files = kept["files"].as_object();
    let names: Vec<&str> = files
        .map(|files| files.keys().map(String::as_str).collect())
        .unwrap_or_default();
    let all = ["chart.md", "gone.md", "map.md", "plan.md"];
    assert_eq!(
        names,
        all.map(|name| format!("record/attachments/{name}")),
        "every file of the record but the README is named: {kept}"
    );
    assert_eq!(
        kept["files"]["record/attachments/map.md"]["version"],
        serde_json::json!({"kestrel": 1, "skiff": 2}),
        "each at the version it stood at"
    );
    assert!(
        kept["hash"].is_string(),
        "and the README's state stands where it was kept: {kept}"
    );
}

#[test]
fn what_an_end_keeps_of_a_file_outlasts_the_end_of_a_ledger_that_names_its_readme_alone() {
    let (skiff, _kestrel, near, far) = reopened_with_files();
    drop((near, far));
    let before = kept_whole(&skiff)["files"].clone();
    let ledgers = skiff.places.ledgers();
    let mut held = ledgers.hold(QUEST).expect("held");
    ledgers.start_from_stopped(QUEST, &mut held.ledger, true);
    held.keep().expect("shared again, its README alone named");
    drop(held);
    ledgers.end(QUEST).expect("and stopped again");
    let after = kept_whole(&skiff)["files"].clone();
    assert!(
        after.get("record/attachments/map.md").is_some(),
        "the map's state is kept still: {after}"
    );
    assert_eq!(
        after, before,
        "what was kept of the other files stands as it was"
    );
}

#[test]
fn what_an_end_keeps_of_a_quest_with_no_other_file_names_none() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    skiff.write("README.md", &readme("active", ""));
    share(&skiff, QUEST);
    let mut near = skiff.exchange(&kestrel);
    near.watch.hear_anything();
    near.look().expect("skiff looks");
    let ended = skiff.places.ledgers().end(QUEST);
    ended.expect("skiff stops sharing it");
    let kept = kept_whole(&skiff);
    assert!(
        kept["hash"].is_string(),
        "the README's state is kept: {kept}"
    );
    assert_eq!(
        kept.get("files"),
        None,
        "and no `files` is written where the record holds no other file: {kept}"
    );
}

#[test]
fn a_deletion_kept_as_a_share_stopped_is_entered_as_one_as_the_quest_is_shared_again() {
    let (skiff, _kestrel, near, far) = ended_at_skiff_after(|skiff, _kestrel, near, far| {
        skiff.write(CHART, "the chart\n");
        talk(near, far);
        fs::remove_file(skiff.places.record(QUEST).join(CHART)).expect("taken away");
    });
    drop((near, far));
    let chart = format!("record/{CHART}");
    let kept = kept_whole(&skiff);
    let deleted = kept["files"].get(&chart);
    let deleted = deleted.map(|chart| chart["hash"].is_null());
    assert_eq!(
        deleted,
        Some(true),
        "the chart's deletion is kept as skiff's sharing stops: {kept}"
    );
    let reopened = "changed on kestrel\nended at skiff\nreopened at skiff\n";
    skiff.write("README.md", &readme("active", reopened));
    let shared = skiff.places.offer(QUEST, &[]);
    shared.expect("skiff shares the quest by name");
    let ledger = skiff.places.ledgers().read(QUEST);
    let ledger = ledger.expect("skiff shares the quest");
    assert_eq!(
        ledger.files.get(&chart).map(|chart| chart.hash.is_some()),
        Some(false),
        "the chart is entered in skiff's ledger as deleted"
    );
}

/// Skiff sharing the quest with its map, having looked at it once,
/// so its ledger names each file as it was seen.
fn shared_and_looked_at() -> Machine {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared_with_a_map(&skiff);
    let mut near = skiff.exchange(&kestrel);
    near.watch.hear_anything();
    near.look().expect("skiff looks");
    skiff
}

#[test]
fn a_file_the_ledger_names_is_not_started_again_from_what_was_kept() {
    const KEY: &str = "record/attachments/map.md";
    let skiff = shared_and_looked_at();
    let ledgers = skiff.places.ledgers();
    let ended = ledgers.end(QUEST);
    ended.expect("skiff stops sharing it, its map's state kept");
    let mut held = ledgers.hold(QUEST).expect("held");
    ledgers.start_others_from_stopped(QUEST, &mut held.ledger, |_| true);
    let kept = held.ledger.files.get(KEY).cloned();
    let mut later = kept.expect("the map starts from what was kept of it");
    later.hash = Some("a later state".to_owned());
    held.ledger.files.insert(KEY.to_owned(), later.clone());
    ledgers.start_others_from_stopped(QUEST, &mut held.ledger, |_| true);
    assert_eq!(
        held.ledger.files.get(KEY),
        Some(&later),
        "what the ledger names of the map stands over what was kept of it"
    );
}

#[test]
fn a_file_the_ledger_forgot_as_deleted_is_not_started_again_from_what_was_kept() {
    const KEY: &str = "record/attachments/map.md";
    let skiff = shared_and_looked_at();
    let ledgers = skiff.places.ledgers();
    let ended = ledgers.end(QUEST);
    ended.expect("skiff stops sharing it, its map's state kept");
    let shared = skiff.places.offer(QUEST, &[]);
    shared.expect("skiff shares it again by name");
    let mut held = ledgers.hold(QUEST).expect("held");
    let forgot = held.ledger.files.remove(KEY);
    let forgot = forgot.expect("the map starts from what was kept");
    held.ledger.forgotten.insert(KEY.to_owned(), forgot.version);
    held.keep().expect("kept, its map forgotten");
    drop(held);
    let stopped = ledgers.stop(QUEST);
    stopped.expect("a person stops skiff's share of it");
    let shared = skiff.places.offer(QUEST, &[]);
    shared.expect("and skiff shares it by name once more");
    let ledger = ledgers.read(QUEST).expect("skiff shares the quest");
    assert_eq!(
        (
            ledger.files.contains_key(KEY),
            ledger.forgotten.contains_key(KEY)
        ),
        (false, true),
        "a map the stopped ledger forgot starts from nothing an earlier end kept of it"
    );
}
