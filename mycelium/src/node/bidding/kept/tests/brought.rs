//! The cases of a bidding a link brought: the machine that told it is kept
//! with it, and it is handed to no link. They use `../tests.rs`'s helpers.

use super::*;

/// `bid` as the file lays out one a link brought from `from`.
fn brought(bid: &Bidding, from: &str) -> Value {
    let mut laid = serde_json::to_value(bid).expect("it writes");
    laid["from"] = json!(from);
    laid
}

/// The machine `kept`'s record for `change` says told it, none where
/// it says none.
fn told_by(kept: &Biddings, change: &str, now: Timestamp) -> Option<Value> {
    let listed = kept.records(now).into_values();
    let fields = listed.map(|record| record.value());
    let mut of_change = fields.filter(|fields| fields["change"] == change);
    let fields = of_change.next().expect("the change has a record");
    fields.get("from").cloned()
}

// A session that reads a bidding is owed where the person bid it: one
// a link brought is another machine's word, and its `at` that
// machine's clock. The file has said so since 15 December; a reader
// of the node's records could not tell.
#[test]
fn a_record_names_the_machine_that_told_its_bidding_and_none_for_one_bid_here() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let kept = biddings(dir.path());
    let tide = bid(TIDE, Mode::Show, now);
    assert_eq!(kept.bid(tide.clone(), "tern", now), Ok(tide));
    kept.bid_here(bid(OARS, Mode::Post, now), now)
        .expect("one bid here");
    assert_eq!(
        told_by(&kept, TIDE, now),
        Some(json!("tern")),
        "one a link brought names no machine"
    );
    assert_eq!(told_by(&kept, OARS, now), None, "one bid here names one");
}

// One a link brought is another machine's word of what the person
// bid: it is kept and read here, with the machine that told it, and
// handed to no link, as it is kept and when the node starts again.
// So no node passes on what it was told.
#[test]
fn one_a_link_brought_is_kept_with_who_told_it_and_handed_to_no_link() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let tide = bid(TIDE, Mode::Post, at("2026-12-14T14:00:00Z"));
    let (kept, first) = handed(holding(dir.path(), std::slice::from_ref(&tide)), now);
    let oars = bid(OARS, Mode::Show, at("2026-12-14T14:30:00Z"));
    assert_eq!(
        kept.bid(oars.clone(), "tern", now),
        Ok(oars.clone()),
        "one a link brought is kept"
    );
    assert_eq!(of(&kept, OARS, now), Some(oars.clone()), "and read here");
    let as_laid = |bid: &Bidding| serde_json::to_value(bid).expect("it writes");
    assert_eq!(
        listed(dir.path()),
        [brought(&oars, "tern"), as_laid(&tide)],
        "the file says who told the one brought, and no machine of the one bid here"
    );
    assert_eq!(
        *first.lock().expect("no case panicked"),
        [vec![as_laid(&tide)]],
        "what stood as the node started is all that was handed on"
    );
    drop(kept);
    let (again, second) = handed(biddings(dir.path()), now);
    assert_eq!(
        *second.lock().expect("no case panicked"),
        [vec![as_laid(&tide)]],
        "nor is the one brought handed on as the node starts again"
    );
    assert_eq!(of(&again, OARS, now), Some(oars), "where it still stands");
}

// One bid here takes the place of one a link brought and is the
// person's word at this node, so it is handed on. One a link brought
// later than one bid here takes it out of what is handed, once: this
// node holds the person's own word on that change no more.
#[test]
fn what_is_handed_on_follows_which_biddings_were_bid_here() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let (kept, handed) = handed(biddings(dir.path()), now);
    let read = || handed.lock().expect("no case panicked").clone();
    let as_laid = |bid: &Bidding| serde_json::to_value(bid).expect("it writes");
    let told = bid(TIDE, Mode::Post, at("2026-12-14T14:00:00Z"));
    assert_eq!(kept.bid(told.clone(), "tern", now), Ok(told), "one brought");
    assert_eq!(read(), [Vec::<Value>::new()], "which is handed to no link");
    let here = kept
        .bid_here(bid(TIDE, Mode::Decline, now), now)
        .expect("it is kept");
    assert_eq!(
        read().last(),
        Some(&vec![as_laid(&here)]),
        "one bid here over it is handed on"
    );
    assert_eq!(
        listed(dir.path()),
        [as_laid(&here)],
        "and the file says no machine told it"
    );
    let later = bid(TIDE, Mode::Show, at("2026-12-14T15:01:00Z"));
    assert_eq!(
        kept.bid(later.clone(), "tern", now),
        Ok(later),
        "one brought, bid later than the one bid here"
    );
    assert_eq!(
        read().last(),
        Some(&Vec::new()),
        "takes the one bid here out of what is handed"
    );
    assert_eq!(read().len(), 3, "in one handing");
    let latest = bid(TIDE, Mode::Post, at("2026-12-14T15:02:00Z"));
    assert_eq!(
        kept.bid(latest.clone(), "skiff", now),
        Ok(latest),
        "one brought over one brought"
    );
    assert_eq!(read().len(), 3, "hands on nothing");
}

// An entry's `from` is a machine's name or isn't there: one that says
// anything else reads as no bidding, and is left out by itself.
#[test]
fn an_entry_whose_from_is_no_text_is_left_out_and_the_rest_held() {
    let dir = tempfile::tempdir().expect("a folder");
    let now = at("2026-12-14T15:00:00Z");
    let tide = bid(TIDE, Mode::Post, at("2026-12-14T14:00:00Z"));
    let oars = bid(OARS, Mode::Show, at("2026-12-14T14:30:00Z"));
    let mut odd = serde_json::to_value(&oars).expect("it writes");
    odd["from"] = json!(7);
    let said = json!([brought(&tide, "tern"), odd]);
    fs::write(dir.path().join("biddings.json"), said.to_string()).expect("a file");
    let kept = biddings(dir.path());
    assert_eq!(
        of(&kept, TIDE, now),
        Some(tide),
        "one a machine told is held"
    );
    assert_eq!(of(&kept, OARS, now), None, "one whose from is a number");
}
