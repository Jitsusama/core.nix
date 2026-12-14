//! What the tray keeps of the sources a node reads of itself, cells and
//! machines: a line the node says of a cell or a machine some sense
//! here is of is kept and told under any table, a shut one too, since
//! it holds only what the node shows any process that asks.

use super::*;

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
