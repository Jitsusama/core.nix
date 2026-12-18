//! The ties a find makes: a receptor tied to each cell a record of
//! whose its find moved, once a find and at most once a minute a
//! cell, saying who, when and how many and nothing of what was found;
//! a feeding leaving its hour and its day as a message does; a
//! receptor that holds all the cells it may tying a new one only in
//! the place of one an hour unfed; a clock set back; and what a
//! receptor found, by the person's reader or an agents' machine's lanes,
//! showing among the node's ties under the name each cell's ties go by and
//! in no network woven of them.

use super::*;
use crate::node::sensed::tied::Tied;

/// When these cases stand: 5 December 2026, 20:00 UTC.
const NOW: i64 = 1_796_500_800_000;

/// A minute, an hour and a day, in milliseconds.
const MINUTE: i64 = 60 * 1000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// What `tied` says its receptors on harbour fed, as `now` stands,
/// each record parsed to read its fields.
fn said(tied: &Tied, now: i64) -> BTreeMap<String, Value> {
    let records = tied.records("harbour", now).into_iter();
    records.map(|(key, record)| (key, record.value())).collect()
}

#[test]
fn a_find_names_each_cell_a_record_of_whose_it_moved_once() {
    let tray = tray();
    let (twelve, thirteen) = (format!("{TERN}/12"), format!("{TERN}/13"));
    let other = format!("{TERN}/14");
    let sensing = cells(&[
        ("aaaaaa", cell("AAAAAA", &[&twelve, &thirteen])),
        ("bbbbbb", cell("BBBBBB", &[&other])),
    ]);
    tray.stand(&sensing, 1_000);
    let lines = [
        line(12, json!({"draft": "no"})),
        line(13, json!({"draft": "no"})),
        line(15, json!({"draft": "no"})),
    ];
    let first = found(&tray, &lines, 2);
    assert_eq!(
        (first.moved, first.unwanted),
        (2, 1),
        "two changes a cell senses moved, and one no cell senses"
    );
    assert_eq!(
        first.fed,
        BTreeSet::from(["AAAAAA".to_owned()]),
        "the cell whose two records moved is named once, and no cell told nothing"
    );
    let again = found(&tray, &lines, 62);
    assert_eq!(
        (again.same, again.fed),
        (2, BTreeSet::new()),
        "a find that moves no record names no cell"
    );
}

#[test]
fn a_tie_from_a_receptor_says_who_when_and_how_many_and_nothing_more() {
    let tied = Tied::default();
    assert!(
        tied.fed("slack", ["AAAAAA"], NOW),
        "a cell's first feeding counts"
    );
    let (tie, own) = (
        "tie:AAAAAA~receptor:slack@harbour",
        "tie:receptor:slack@harbour",
    );
    let whole = BTreeMap::from([
        (
            tie.to_owned(),
            json!({
                "key": tie, "kind": "tie", "heard": NOW, "hour": [0, 1], "today": [0, 1],
                "intents": ["sense"], "groups": [], "strength": 1.0,
            }),
        ),
        (
            own.to_owned(),
            json!({"key": own, "kind": "tie", "heard": NOW, "hour": 1, "today": 1, "ties": 1}),
        ),
    ]);
    assert_eq!(
        said(&tied, NOW),
        whole,
        "a tie keyed by the cell and the receptor's end, its feedings on the receptor's side, \
         and the receptor's own count of what it fed; no unit, field or word of what was found"
    );
}

#[test]
fn a_receptor_that_finds_often_adds_one_a_minute_to_a_cells_tie() {
    let tied = Tied::default();
    assert!(tied.fed("slack", ["AAAAAA"], NOW), "the first counts");
    assert!(
        !tied.fed("slack", ["AAAAAA"], NOW + 1000),
        "one a second later doesn't"
    );
    assert!(
        !tied.fed("slack", ["AAAAAA"], NOW + MINUTE - 1),
        "nor one a millisecond short of a minute later"
    );
    assert!(
        tied.fed("slack", ["AAAAAA", "BBBBBB"], NOW + MINUTE),
        "one a minute later does"
    );
    let records = said(&tied, NOW + MINUTE);
    let tie = &records["tie:AAAAAA~receptor:slack@harbour"];
    assert_eq!(
        (&tie["today"], &tie["heard"]),
        (&json!([0, 2]), &json!(NOW + MINUTE)),
        "four finds in a minute and a bit count two, heard at the last counted"
    );
    let strength = tie["strength"].as_f64().expect("a strength");
    assert!(
        (strength - 1.994).abs() < 1e-9,
        "the first faded a minute of its two-hour half-life, and one more: {strength}"
    );
    assert_eq!(
        records["tie:BBBBBB~receptor:slack@harbour"]["today"],
        json!([0, 1]),
        "a cell fed for the first time in the same find counts by its own minute"
    );
    let own = &records["tie:receptor:slack@harbour"];
    assert_eq!(
        (&own["today"], &own["ties"]),
        (&json!(3), &json!(2)),
        "the receptor's own record counts what it fed every cell, and its ties"
    );
    let later = said(&tied, NOW + HOUR);
    let own = &later["tie:receptor:slack@harbour"];
    assert_eq!(
        (&own["hour"], &own["today"], &own["heard"]),
        (&json!(2), &json!(3), &json!(NOW + MINUTE)),
        "its hour holds each cell's feedings of the hour, and it is heard at the last of any"
    );
    assert!(
        tied.fed("vault", ["AAAAAA"], NOW + MINUTE),
        "another source's receptor counts by its own minute too"
    );
    let records = said(&tied, NOW + MINUTE);
    assert_eq!(
        records["tie:AAAAAA~receptor:vault@harbour"]["today"],
        json!([0, 1]),
        "and is tied to the cell apart: {records:?}"
    );
}

#[test]
fn a_feeding_leaves_its_hour_then_its_day_and_a_tie_fed_by_nothing_in_a_day_is_gone() {
    let tied = Tied::default();
    assert!(tied.fed("slack", ["AAAAAA"], NOW), "fed once");
    assert!(
        tied.fed("slack", ["AAAAAA"], NOW + 30 * MINUTE),
        "and again half an hour on"
    );
    let tie = "tie:AAAAAA~receptor:slack@harbour";
    let counts = |now: i64| {
        let records = said(&tied, now);
        let one = records.get(tie)?;
        Some((
            one["hour"].clone(),
            one["today"].clone(),
            one["heard"].clone(),
        ))
    };
    let last = json!(NOW + 30 * MINUTE);
    assert_eq!(
        counts(NOW + HOUR - 1),
        Some((json!([0, 2]), json!([0, 2]), last.clone())),
        "both are of the hour until the first is an hour old"
    );
    assert_eq!(
        counts(NOW + HOUR),
        Some((json!([0, 1]), json!([0, 2]), last.clone())),
        "then the first is of the day alone, the tie heard when it was last fed"
    );
    assert_eq!(
        counts(NOW + DAY),
        Some((json!([0, 0]), json!([0, 1]), last)),
        "a day on the first is gone"
    );
    assert_eq!(
        said(&tied, NOW + DAY + 30 * MINUTE),
        BTreeMap::new(),
        "and once the last is a day old the tie and the receptor's own record are gone"
    );
    assert!(
        tied.fed("slack", ["AAAAAA"], NOW + 2 * DAY),
        "a cell fed again after is tied afresh"
    );
    assert_eq!(
        said(&tied, NOW + 2 * DAY)[tie]["strength"],
        json!(1.0),
        "as strongly as by one feeding"
    );
}

#[test]
fn a_receptor_is_tied_to_no_more_cells_than_a_cell_brings_ties() {
    let most = crate::carry::cell::TIES_MOST;
    let tied = Tied::default();
    let names: Vec<String> = (0..most + 2).map(|one| format!("CELL{one:03}")).collect();
    let all = || names.iter().map(String::as_str);
    assert!(tied.fed("slack", all(), NOW), "a find feeds them all");
    assert!(
        !tied.fed("slack", all(), NOW + 1000),
        "a second later the cells held are within their minute, and the two that found no \
         place count nothing either"
    );
    assert!(
        tied.fed("slack", all(), NOW + MINUTE),
        "a minute on the cells held count again"
    );
    let records = said(&tied, NOW + MINUTE);
    let pairs: Vec<&String> = records.keys().filter(|key| key.contains('~')).collect();
    assert_eq!(
        pairs.len(),
        most,
        "the most a receptor is tied to: {pairs:?}"
    );
    let tie = |cell: usize| format!("tie:CELL{cell:03}~receptor:slack@harbour");
    assert_eq!(
        (
            &records[&tie(0)]["today"],
            &records[&tie(most - 1)]["today"]
        ),
        (&json!([0, 2]), &json!([0, 2])),
        "each cell held keeps its count, the first by name as the last"
    );
    assert!(
        !records.contains_key(&tie(most)) && !records.contains_key(&tie(most + 1)),
        "the two a full receptor had no place for are tied to nothing"
    );
    let own = &records["tie:receptor:slack@harbour"];
    assert_eq!(
        (&own["ties"], &own["today"]),
        (&json!(most), &json!(2 * most)),
        "and the receptor's own record counts the cells it is tied to"
    );
}

#[test]
fn a_cell_newly_fed_takes_the_place_of_the_one_fed_longest_ago_once_that_is_an_hour_unfed() {
    let most = crate::carry::cell::TIES_MOST;
    let tied = Tied::default();
    let names: Vec<String> = (0..most).map(|one| format!("CELL{one:03}")).collect();
    assert!(
        tied.fed("slack", names.iter().map(String::as_str), NOW),
        "as many cells as a receptor holds are fed"
    );
    assert!(
        tied.fed("slack", ["CELL000"], NOW + 30 * MINUTE),
        "and the first by name again, half an hour on"
    );
    assert!(
        !tied.fed("slack", ["FRESH1"], NOW + HOUR - 1),
        "while every cell held was fed within the hour, a new one has no place"
    );
    assert!(
        tied.fed("slack", ["FRESH1", "FRESH2"], NOW + HOUR),
        "once some went an hour unfed, new ones take their places"
    );
    let records = said(&tied, NOW + HOUR);
    let tie = |cell: &str| format!("tie:{cell}~receptor:slack@harbour");
    let held = |cell: &str| records.contains_key(&tie(cell));
    assert_eq!(
        (
            held("CELL000"),
            held("CELL001"),
            held("CELL002"),
            held("CELL003")
        ),
        (true, false, false, true),
        "the places taken are of those fed longest ago, the first by name of them, and never \
         of one fed since: {:?}",
        records.keys()
    );
    assert_eq!(
        (
            &records[&tie("CELL000")]["today"],
            &records[&tie("FRESH2")]["today"]
        ),
        (&json!([0, 2]), &json!([0, 1])),
        "a cell that kept its place keeps its count, and a new one starts its own"
    );
    let own = &records["tie:receptor:slack@harbour"];
    assert_eq!(
        (&own["ties"], &own["hour"], &own["today"], &own["heard"]),
        (
            &json!(most),
            &json!(3),
            &json!(most + 1),
            &json!(NOW + HOUR)
        ),
        "the receptor's own record is of the cells it is tied to now"
    );
    assert!(
        tied.fed("slack", ["CELL001"], NOW + HOUR + 1000),
        "a cell let go and fed again takes a place as a new one does"
    );
    let records = said(&tied, NOW + HOUR + 1000);
    assert_eq!(
        (
            &records[&tie("CELL001")]["today"],
            records.contains_key(&tie("CELL003"))
        ),
        (&json!([0, 1]), false),
        "afresh, in the place of the next an hour unfed"
    );
}

#[test]
fn a_feeding_counted_by_a_clock_since_set_back_is_taken_as_of_now() {
    let tied = Tied::default();
    assert!(tied.fed("slack", ["AAAAAA"], NOW), "fed once");
    assert!(
        tied.fed("slack", ["AAAAAA"], NOW + 2 * HOUR),
        "and again by a clock two hours ahead"
    );
    let back = NOW + 10 * MINUTE;
    assert!(
        !tied.fed("slack", ["AAAAAA"], back),
        "set back, the clock finds the cell fed just now"
    );
    let tie = "tie:AAAAAA~receptor:slack@harbour";
    let records = said(&tied, back);
    assert_eq!(
        (
            &records[tie]["hour"],
            &records[tie]["today"],
            &records[tie]["heard"]
        ),
        (&json!([0, 2]), &json!([0, 2]), &json!(back)),
        "both feedings stand, and the tie is never heard ahead of now"
    );
    assert!(
        tied.fed("slack", ["AAAAAA"], back + MINUTE),
        "a minute on it counts again, not two hours on"
    );
    assert_eq!(
        said(&tied, back + DAY)[tie]["today"],
        json!([0, 1]),
        "and what was counted ahead leaves its day as from when the clock was set back"
    );
}

#[test]
fn a_name_no_tie_could_hold_at_an_end_is_tied_to_nothing() {
    let tied = Tied::default();
    let long = "L".repeat(33);
    let unnamed = [
        "AAAAAA~BBBBBB",
        "",
        "aaaaaa",
        "{BRACE",
        "N\u{c9}E",
        long.as_str(),
    ];
    assert!(
        tied.fed("slack", unnamed.into_iter().chain(["CCCCCC"]), NOW),
        "the find still counts for the cell a tie can name"
    );
    let records = said(&tied, NOW);
    let keys: Vec<&str> = records.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        [
            "tie:CCCCCC~receptor:slack@harbour",
            "tie:receptor:slack@harbour"
        ],
        "a name holding what joins a tie's ends, none, one not in capitals, one that would \
         sort after the receptor's end and one past a name's length are passed over"
    );
    assert!(
        !tied.fed("slack", unnamed, NOW + MINUTE),
        "and a find that names no other counts nothing"
    );
    assert_eq!(
        tied.records("har~bour", NOW).len(),
        0,
        "nor has a machine whose name holds what joins the ends a receptor's end"
    );
}

#[tokio::test]
async fn what_a_receptor_found_shows_among_the_nodes_ties_and_in_no_network() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut shared = node(dir.path());
    shared.client = i32::try_from(std::process::id()).ok();
    let sensing = cells(&[
        ("aaaaaa", cell("AAAAAA", &[TERN])),
        ("bbbbbb", cell("BBBBBB", &[TERN])),
    ]);
    shared.sensing.tray.stand(&sensing, 1_000);
    runs_as(dir.path(), "reader");
    let mut watching = shared.said.ties.subscribe();
    watching.borrow_and_update();
    let lines = vec![line(12, json!({"draft": "no"}))];
    let taken = shared.found("changes".to_owned(), lines.clone()).await;
    assert!(
        matches!(taken, Ok(Response::Found { moved: 1, .. })),
        "the reader's find is taken: {taken:?}"
    );
    let tie = "tie:AAAAAA~receptor:changes@skiff";
    let ties = shared.tie_records();
    let fed = ties.get(tie).map(crate::daemon::Record::value);
    assert_eq!(
        fed.map(|fed| (
            fed["today"].clone(),
            fed["intents"].clone(),
            fed["by"].clone()
        )),
        Some((json!([0, 1]), json!(["sense"]), Value::Null)),
        "the node's ties say this machine's receptor of changes fed the cell, as the \
         person's own reader's word: {:?}",
        ties.keys()
    );
    assert_eq!(
        ties.get("tie:receptor:changes@skiff")
            .map(|own| own.value()["ties"].clone()),
        Some(json!(2)),
        "and the receptor's own count of the two cells it fed"
    );
    assert!(
        !ties.contains_key("tie:AAAAAA") && !ties.contains_key("tie:BBBBBB"),
        "a cell's own record of its talk counts none of it: {:?}",
        ties.keys()
    );
    assert_eq!(
        shared.woven_records().len(),
        0,
        "and two cells one source feeds are woven into no network by it"
    );
    assert!(
        watching.has_changed().unwrap_or(false),
        "who watches the ties is told as the feeding counts"
    );
    let now = jiff::Timestamp::now().as_millisecond();
    let woven = &shared.ties_named(&shared.who(), now).ties;
    assert!(
        !woven.keys().any(|key| key.contains("receptor:")),
        "what networks are woven of holds no feeding: {:?}",
        woven.keys()
    );
    watching.borrow_and_update();
    let again = shared.found("changes".to_owned(), lines).await;
    assert!(
        matches!(again, Ok(Response::Found { same: 1, .. })),
        "said again, the change holds what it held: {again:?}"
    );
    assert!(
        !watching.has_changed().unwrap_or(true),
        "so nothing is fed and no watcher is told"
    );
}

#[tokio::test]
async fn what_a_machines_lanes_say_was_found_ties_too_and_says_whose_word_it_is() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    shared.sensing.tray.stand(&one(&[TERN]), 1_000);
    let lines = vec![line(12, json!({"draft": "no"}))];
    let taken = shared.lanes_found("changes".to_owned(), lines).await;
    assert!(
        matches!(taken, Ok(Response::Found { moved: 1, .. })),
        "the lanes' find is taken: {taken:?}"
    );
    let ties = shared.tie_records();
    let said = |key: &str| ties.get(key).map(crate::daemon::Record::value);
    let tie = said("tie:AAAAAA~receptor:changes@skiff");
    assert_eq!(
        tie.map(|tie| (tie["today"].clone(), tie["by"].clone())),
        Some((json!([0, 1]), json!("worker"))),
        "the receptor is tied to the cell, by the lanes' account's word: {:?}",
        ties.keys()
    );
    let own = said("tie:receptor:changes@skiff");
    assert_eq!(
        own.map(|own| (own["ties"].clone(), own["by"].clone())),
        Some((json!(1), json!("worker"))),
        "and so is the receptor's own record"
    );
}

#[tokio::test]
async fn a_cell_fed_is_named_as_its_ties_name_it_whichever_address_it_senses_by() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut shared = node(dir.path());
    shared.client = i32::try_from(std::process::id()).ok();
    let session: crate::record::Session = serde_json::from_value(json!({
        "id": "019a0000-0000-7000-8000-00004c3144b7",
        "address": "HNP07B",
        "machine": "skiff",
        "groups": [],
        "state": "busy",
        "at": "2026-12-05T20:00:00Z",
        "presence": {"addresses": ["HNP07B", "4c3144b7"]},
    }))
    .expect("a session");
    shared.lock().state.set_sessions(vec![session]);
    // One cell under two of its addresses, and one no session is of,
    // each saying its address as it likes.
    let sensing = cells(&[
        ("one", cell("4c3144b7", &[TERN])),
        ("two", cell("hnp07b", &[TERN])),
        ("three", cell("bbbbbb", &[TERN])),
    ]);
    shared.sensing.tray.stand(&sensing, 1_000);
    runs_as(dir.path(), "reader");
    let lines = vec![line(12, json!({"draft": "no"}))];
    let taken = shared.found("changes".to_owned(), lines).await;
    assert!(
        matches!(taken, Ok(Response::Found { moved: 1, .. })),
        "the reader's find is taken: {taken:?}"
    );
    let ties = shared.tie_records();
    let said: BTreeMap<&str, Value> = ties
        .iter()
        .filter(|(key, _)| key.contains("receptor:"))
        .map(|(key, record)| {
            let record = record.value();
            let counted = if key.contains('~') {
                record["today"].clone()
            } else {
                json!([record["today"], record["ties"]])
            };
            (key.as_str(), counted)
        })
        .collect();
    assert_eq!(
        said,
        BTreeMap::from([
            ("tie:BBBBBB~receptor:changes@skiff", json!([0, 1])),
            ("tie:HNP07B~receptor:changes@skiff", json!([0, 2])),
            ("tie:receptor:changes@skiff", json!([3, 2])),
        ]),
        "a cell is named in capitals, a session's by its own address whichever it senses \
         by, its feedings under each together"
    );
}
