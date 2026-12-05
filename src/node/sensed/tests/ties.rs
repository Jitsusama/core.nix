//! The ties a find makes: a receptor tied to each cell a record of
//! whose its find moved, once a find and at most once a minute a
//! cell, saying who, when and how many and nothing of what was found;
//! a feeding leaving its hour and its day as a message does; and what
//! a receptor found showing among the node's ties and in no network
//! woven of them.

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
    for (at, name) in names.iter().enumerate() {
        let now = NOW + i64::try_from(at).expect("a few cells");
        assert!(tied.fed("slack", [name.as_str()], now), "{name} is fed");
    }
    let records = said(&tied, NOW + MINUTE);
    let pairs: Vec<&String> = records.keys().filter(|key| key.contains('~')).collect();
    assert_eq!(
        pairs.len(),
        most,
        "the most a receptor is tied to: {pairs:?}"
    );
    assert!(
        !records.contains_key("tie:CELL000~receptor:slack@harbour")
            && !records.contains_key("tie:CELL001~receptor:slack@harbour"),
        "the two fed longest ago are let go"
    );
    assert_eq!(
        records["tie:receptor:slack@harbour"]["ties"],
        json!(most),
        "and the receptor's own record counts those it keeps"
    );
}

#[test]
fn a_name_no_tie_could_hold_at_an_end_is_tied_to_nothing() {
    let tied = Tied::default();
    assert!(
        tied.fed("slack", ["AAAAAA~BBBBBB", "", "CCCCCC"], NOW),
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
        "a name holding what joins a tie's ends, or none, is passed over"
    );
    assert!(
        !tied.fed("slack", ["AAAAAA~BBBBBB", ""], NOW + MINUTE),
        "and a find that names no other counts nothing"
    );
}

#[tokio::test]
async fn what_a_receptor_found_shows_among_the_nodes_ties_and_in_no_network() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut shared = node(dir.path());
    shared.client = i32::try_from(std::process::id()).ok();
    shared.sensing.tray.stand(&one(&[TERN]), 1_000);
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
        fed.map(|fed| (fed["today"].clone(), fed["intents"].clone())),
        Some((json!([0, 1]), json!(["sense"]))),
        "the node's ties say this machine's receptor of changes fed the cell: {:?}",
        ties.keys()
    );
    assert_eq!(
        ties.get("tie:receptor:changes@skiff")
            .map(|own| own.value()["ties"].clone()),
        Some(json!(1)),
        "and the receptor's own count of it"
    );
    assert!(
        watching.has_changed().unwrap_or(false),
        "who watches the ties is told as the feeding counts"
    );
    let now = jiff::Timestamp::now().as_millisecond();
    let woven = shared.ties_named(&shared.who(), now);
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
