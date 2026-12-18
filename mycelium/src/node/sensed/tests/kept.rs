//! What the tray keeps of the sources a node reads of itself, cells and
//! machines: a line the node says of a cell or a machine some sense
//! here is of is kept and told under any table, a shut one too, since
//! it holds only what the node shows any process that asks.

use super::*;

mod machine_fields;

const CELL: &str = "cells/tern/skiff/BBBBBB";

/// What `tray` takes of `lines` the node says of `source` at second
/// `at`.
fn said(tray: &Tray, source: &str, lines: &[Value], at: i64) -> Found {
    tray.found(source, lines, at * 1000)
        .expect("the node's own lines of what it keeps")
}

// A cell that watches the network is told as another cell moves, even
// where the person's table opens nothing, and is told only what moved;
// a machine no sense is of is kept by nobody.
#[test]
fn a_sense_of_cells_is_told_what_the_node_says_of_a_cell_under_a_shut_table() {
    let tray = tray();
    tray.opened(&Open::shut());
    tray.stand(&one(&["cells/tern"]), 1_000);
    let busy = json!({"unit": CELL, "fields": {"state": "busy", "machine": "skiff"}});
    let found = said(&tray, "cells", &[busy], 61);
    assert_eq!(
        (found.moved, found.unwanted, found.refused),
        (1, 0, 0),
        "a cell beneath the sense is kept"
    );
    assert_eq!(
        read(&tray, 1)[0]["told"],
        json!([{
            "unit": CELL, "seq": 2, "at": "1970-01-01T00:01:01Z",
            "changed": ["machine", "state"],
            "fields": {"machine": "skiff", "state": "busy"},
        }]),
        "a cell first said is told whole"
    );
    let idle = json!({"unit": CELL, "fields": {"state": "idle", "machine": "skiff"}});
    assert_eq!(
        said(&tray, "cells", &[idle], 121).moved,
        1,
        "a cell gone idle moved"
    );
    assert_eq!(
        read(&tray, 2)[0]["told"][0]["changed"],
        json!(["state"]),
        "told with what moved alone"
    );
    let machine = json!({"unit": "machines/tern/skiff", "fields": {"reach": "ready"}});
    assert_eq!(
        said(&tray, "machines", &[machine], 181).unwanted,
        1,
        "a machine no sense is of is dropped"
    );
}

/// What the node at `shared` takes of a line of its own machine, skiff,
/// running `sessions` sessions, now: a line moved where the node had
/// last said skiff runs some other count.
fn skiff_moves(shared: &Shared<Memory>, sessions: u32) -> usize {
    let skiff = json!({"unit": "machines/skiff/skiff", "fields": {
        "reach": "ready", "sessions": sessions,
    }});
    let now = jiff::Timestamp::now().as_millisecond();
    let found = shared.sensing.tray.found("machines", &[skiff], now);
    found.expect("the node's own line of its machine").moved
}

// One place that hangs up and asks again in a loop has the node's
// lists said once a second at the most: asking inside the second, it
// reads what was said for it before, and once that saying is a second
// old it has them said again.
#[tokio::test]
async fn a_place_asking_inside_the_second_has_no_saying_of_its_own() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let mark = jiff::Timestamp::now().as_millisecond();
    shared.sensing.tray.stand(&one(&["machines/skiff"]), mark);
    shared.say_kept_asking_by(|| mark).await;
    assert_eq!(
        skiff_moves(&shared, 7),
        1,
        "the first ask had the lists said: skiff runs none"
    );
    shared.say_kept_asking_by(|| mark + 999).await;
    assert_eq!(
        skiff_moves(&shared, 7),
        0,
        "the next, inside the second, had nothing said"
    );
    shared.say_kept_asking_by(|| mark + 1_000).await;
    assert_eq!(
        skiff_moves(&shared, 7),
        1,
        "once that saying is a second old, the next has them said again"
    );
}
