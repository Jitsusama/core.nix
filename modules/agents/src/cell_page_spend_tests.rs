//! The cases of a cell's AI Spend (`cell_page.rs`), in a file of their
//! own beside the page's other cases: what the row and the figures
//! under it say of a day spend-watch read, of one it didn't, and while
//! the screen is shared.

use serde_json::{Value, json};

use crate::contract;
use crate::inputs::Inputs;

/// The figures read under AI Spend's row: Today, This Week, This Month
/// and Its Runs.
const FIGURES: [&str; 4] = ["spend:today", "spend:week", "spend:month", "spend:runs"];

/// The rows of `cell`'s page by the id of each.
fn page(inputs: &Inputs, cell: &str) -> impl Fn(&str) -> Value {
    let place = format!("cell/{cell}");
    let page = contract::made_of(inputs, &place, &[]);
    move |id: &str| page[&format!("row:{place}:{id}")]["row"].clone()
}

/// What AI Spend's row says on `cell`'s page, then each of `FIGURES`,
/// each as the words at its right.
fn spend(inputs: &Inputs, cell: &str) -> Vec<Value> {
    let row = page(inputs, cell);
    let said = |id: &str| {
        let side = row(id)["side"].clone();
        let said = side.as_array().expect("a side").iter();
        json!(said.map(|item| item["said"].clone()).collect::<Vec<_>>())
    };
    let rows = ["spend"].into_iter().chain(FIGURES);
    rows.map(said).collect()
}

/// The same of the cell spend-watch has figures for, and of one it
/// says nothing of.
fn both(inputs: &Inputs) -> (Vec<Value>, Vec<Value>) {
    (spend(inputs, "TIDE01"), spend(inputs, "SKIF01"))
}

/// What `cell`'s row ends with where money leads it, what its drawer's
/// Spent Today opens with and what its page's Today says, each the
/// amount it says or nothing.
fn amounts(inputs: &Inputs, cell: &str) -> [Option<String>; 3] {
    let money = |said: &&str| said.starts_with('$');
    let lens = contract::made_of(inputs, "lens/costliest", &[]);
    let side = lens[&format!("row:lens/costliest:cell:{cell}")]["row"]["side"].clone();
    let items = side.as_array().cloned().unwrap_or_default();
    let mut row = items.iter().filter_map(|item| item["said"].as_str());
    let key = format!("drawer:cell:{cell}");
    let drawn = contract::made_of(inputs, "cells", &[&key]);
    let facts = drawn[&key]["drawer"]["facts"].clone();
    let facts = facts.as_array().cloned().unwrap_or_default();
    let spent = facts.iter().find(|fact| fact["name"] == "Spent Today");
    let drawer = spent.and_then(|fact| fact["said"].as_str());
    let drawer = drawer.and_then(|said| said.split(" \u{b7} ").next());
    let today = page(inputs, cell)("spend:today")["side"][0]["said"].clone();
    [
        row.rfind(money).map(str::to_owned),
        drawer.filter(money).map(str::to_owned),
        today.as_str().filter(money).map(str::to_owned),
    ]
}

/// `said` of the row and every figure.
fn every(said: &Value) -> Vec<Value> {
    vec![said.clone(); 1 + FIGURES.len()]
}

// A cell's row said "…" over a Today that said none, and "…" on a
// shared screen where a network's and a machine's say nothing.
#[test]
fn a_cells_spend_says_its_amounts_of_a_day_read_and_none_only_of_a_span_under_a_cent() {
    let (none, unread) = (json!(["none"]), json!(["\u{2026}"]));
    let read = ["$7.88 today", "$7.88", "$212", "$1,040", "councils $1.86"];
    assert_eq!(
        both(&contract::inputs()),
        (read.map(|said| json!([said])).to_vec(), every(&unread)),
        "of a day spend-watch read a cell says its amounts, and one it says nothing of \
         is unread, its month and its runs too: its spans name only those that spent \
         in the last seven days"
    );
    let under = contract::inputs_but(|realm| {
        let spans = json!({"today": {"said": ""}, "week": {"said": ""}, "month": {"said": "$40"}});
        realm["spend"]["sessionsOver"]["s-skif01"] = spans;
    });
    assert_eq!(
        spend(&under, "SKIF01"),
        [&none, &none, &none, &json!(["$40"]), &none].map(Clone::clone),
        "a span it says in no words is none, on the row as on its Today, and beside a \
         Today that was read its runs are none"
    );
    let older = contract::inputs_but(|realm| {
        realm["spend"]["sessionsOver"] = json!({});
        realm["spend"]["helpers"] = Value::Null;
    });
    let days = ["$7.88 today", "$7.88", "\u{2026}", "\u{2026}", "\u{2026}"];
    assert_eq!(
        both(&older),
        (days.map(|said| json!([said])).to_vec(), every(&unread)),
        "a session only the day's book names says its day, read in its spans' stead, \
         and nothing of a week or a month, nor of runs the watch keeps no book of"
    );
}

#[test]
fn a_cells_spend_is_unsaid_while_shared_and_unread_of_a_day_nothing_read() {
    let (unread, unsaid) = (json!(["\u{2026}"]), json!([]));
    let mut shared = contract::inputs();
    shared.sharing = true;
    assert_eq!(
        both(&shared),
        (every(&unsaid), every(&unsaid)),
        "while the screen is shared no amount is said and none is: each row keeps its \
         place with nothing at its right"
    );
    let plain = contract::inputs();
    let (there, hidden) = (page(&plain, "TIDE01"), page(&shared, "TIDE01"));
    assert_eq!(
        (
            there("spend").get("graph").is_some(),
            hidden("spend").get("graph"),
            FIGURES.map(|id| hidden(id)["acts"].clone()),
        ),
        (true, None, FIGURES.map(|_| json!([]))),
        "nor does Return copy an amount while shared, or the row draw its hours"
    );
    // A hold writes its books empty; one that kept a day would still
    // have read none.
    let mut held = contract::inputs();
    let kept = json!({"s-tide01": "$9.00"});
    held.spend = Some(json!({"v": 2, "findings": [{"key": "held"}], "sessions": kept}));
    let mut absent = contract::inputs();
    absent.spend = None;
    // A file with no cut by session is no day read, whatever else it
    // holds, as a network's and a machine's page take it.
    let mut bookless = contract::inputs();
    bookless.spend = Some(json!({"today": "$3 today", "sessions": {"s-tide01": "$9.00"}}));
    for (state, inputs) in [
        ("on hold", &held),
        ("absent", &absent),
        ("no book", &bookless),
    ] {
        assert_eq!(
            both(inputs),
            (every(&unread), every(&unread)),
            "a collection {state} read no day of these cells: unread, their runs too, \
             never none"
        );
    }
}

// The drawer said its Spent Today out of the day's book by a rule of
// its own: an amount beside a row that said none, and in the realm's
// own two books another amount than its row's.
#[test]
fn a_cells_row_its_drawer_and_its_pages_today_say_one_amount_or_none_of_them_does() {
    let all = |said: &str| [(); 3].map(|()| Some(said.to_owned()));
    let inputs = contract::inputs();
    assert_eq!(
        ["TIDE01", "REEF02", "KELP01", "SKIF01"].map(|cell| amounts(&inputs, cell)),
        [all("$7.88"), all("$12"), all("$3.00"), [None, None, None]],
        "each says the span's word, whatever the day's book says beside it, and none \
         says an amount of a cell the watch names nowhere"
    );
    let spanless = contract::inputs_but(|realm| realm["spend"]["sessionsOver"] = Value::Null);
    let held = contract::inputs_but(|realm| {
        realm["spend"]["findings"] = json!([{"key": "held"}]);
    });
    let mut shared = contract::inputs();
    shared.sharing = true;
    for (state, inputs) in [
        ("no cut by session", &spanless),
        ("on hold", &held),
        ("shared", &shared),
    ] {
        assert_eq!(
            amounts(inputs, "TIDE01"),
            [None, None, None],
            "of a collection {state} no amount is said on the row, in the drawer, where \
             its runs would stand alone, or on the page"
        );
    }
}
