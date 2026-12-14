//! The cases of a cell's AI Spend (`cell_page.rs`), in a file of their
//! own beside the page's other cases: what the row and the figures
//! under it say of a day spend-watch read, of one it didn't, and while
//! the screen is shared.

use serde_json::{Value, json};

use crate::contract;
use crate::inputs::Inputs;

/// What AI Spend's row says on `cell`'s page, then its figures Today,
/// This Week and Its Runs, each as the words at its right.
fn spend(inputs: &Inputs, cell: &str) -> Vec<Value> {
    let place = format!("cell/{cell}");
    let page = contract::made_of(inputs, &place, &[]);
    let said = |id: &str| {
        let side = &page[&format!("row:{place}:{id}")]["row"]["side"];
        let said = side.as_array().expect("a side").iter();
        json!(said.map(|item| item["said"].clone()).collect::<Vec<_>>())
    };
    ["spend", "spend:today", "spend:week", "spend:runs"]
        .map(said)
        .to_vec()
}

/// The same of the cell spend-watch has a figure for, and of one it
/// says nothing of.
fn both(inputs: &Inputs) -> (Vec<Value>, Vec<Value>) {
    (spend(inputs, "TIDE01"), spend(inputs, "SKIF01"))
}

// A cell's row said "…" over a Today that said none, and "…" on a
// shared screen where a network's and a machine's say nothing.
#[test]
fn a_cells_spend_is_none_of_a_day_read_unread_of_one_unread_and_unsaid_while_shared() {
    let every = |said: Value| vec![said.clone(), said.clone(), said.clone(), said];
    let (none, unread, unsaid) = (json!(["none"]), json!(["\u{2026}"]), json!([]));
    let read = [
        json!(["$7.88 today"]),
        json!(["$7.88"]),
        json!(["$212"]),
        json!(["councils $1.86"]),
    ];
    assert_eq!(
        both(&contract::inputs()),
        (read.to_vec(), every(none)),
        "of a day spend-watch read a cell says its amounts, and one it says nothing of \
         spent none, on its row as on the figures under it"
    );
    let mut shared = contract::inputs();
    shared.sharing = true;
    assert_eq!(
        both(&shared),
        (every(unsaid.clone()), every(unsaid)),
        "while the screen is shared no amount is said and none is: each row keeps its \
         place with nothing at its right"
    );
    let mut held = contract::inputs();
    held.spend = Some(
        json!({"v": 2, "findings": [{"key": "held"}], "sessions": {},
        "sessionsOver": {}}),
    );
    let mut absent = contract::inputs();
    absent.spend = None;
    assert_eq!(
        (both(&held), both(&absent)),
        (
            (every(unread.clone()), every(unread.clone())),
            (every(unread.clone()), every(unread.clone()))
        ),
        "a watch on hold read no day, and neither did one with no collection: unread, \
         its runs too, never none"
    );
    let mut bookless = contract::inputs();
    bookless.spend = Some(json!({"today": "$3 today"}));
    assert_eq!(
        spend(&bookless, "SKIF01")[..3],
        every(unread)[..3],
        "a collection with no book of its sessions says nothing of this one: unread, \
         the row as its Today"
    );
}
