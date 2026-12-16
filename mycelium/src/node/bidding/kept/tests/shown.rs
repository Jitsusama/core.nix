//! The cases of a bidding that names the showing it was pressed on: the
//! word is kept whole wherever the bidding is, in its record, its file
//! and what the node's links are handed. They use `../tests.rs`'s
//! helpers.

use super::*;

/// A showing as a harness names one: the sum of what a row showed, in
/// 64 lowercase hex letters.
const SHOWN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The person's bidding to post on `change`, bid at `at` on [`SHOWN`].
fn on_a_showing(change: &str, at: Timestamp) -> Bidding {
    let mut said = serde_json::to_value(bid(change, Mode::Post, at)).expect("it writes");
    said["showing"] = json!(SHOWN);
    serde_json::from_value(said).expect("a bidding that names its showing reads")
}

/// The showing `kept`'s record for `change` says it was pressed on,
/// none where it says none.
fn shown_for(kept: &Biddings, change: &str, now: Timestamp) -> Option<Value> {
    let listed = kept.records(now).into_values();
    let fields = listed.map(|record| record.value());
    let mut of_change = fields.filter(|fields| fields["change"] == change);
    let fields = of_change.next().expect("the change has a record");
    fields.get("showing").cloned()
}

// A review reads the bidding wherever it runs, and posts only the
// draft the press was made on: so the showing goes with the bidding
// into the record a session reads, the file a start reads and what
// each link tells, for one bid here and for one a link brought.
#[test]
fn the_showing_a_bidding_names_is_in_its_record_its_file_and_what_links_are_handed() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let (kept, told) = handed(biddings(dir.path()), now);
    let tide = kept.bid_here(on_a_showing(TIDE, now), now);
    let tide = serde_json::to_value(tide.expect("it is kept")).expect("it writes");
    assert_eq!(tide["showing"], json!(SHOWN), "as it is answered: {tide}");
    assert_eq!(
        told.lock().expect("no case panicked").last(),
        Some(&vec![tide.clone()]),
        "what the node's links are handed says it"
    );
    let oars = on_a_showing(OARS, at("2026-12-14T14:30:00Z"));
    assert_eq!(
        kept.bid(oars.clone(), "tern", now),
        Ok(oars.clone()),
        "one a link brought is kept as told"
    );
    let mut oars = serde_json::to_value(oars).expect("it writes");
    oars["from"] = json!("tern");
    assert_eq!(
        listed(dir.path()),
        [oars, tide],
        "the file lays each out with its showing"
    );
    drop(kept);
    let again = biddings(dir.path());
    for change in [TIDE, OARS] {
        assert_eq!(
            shown_for(&again, change, now),
            Some(json!(SHOWN)),
            "the record of {change} once the node starts again"
        );
    }
}
