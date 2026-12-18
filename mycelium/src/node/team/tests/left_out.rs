//! The one rule by which a rehearsal's want is left out of what a
//! node lists as needing its person, as each list reads it: a
//! team's count, a session's standing in a swarm, and its cell's,
//! which the count of cells that need their person is made of.

use std::collections::HashSet;

use serde_json::{Value, json};

use super::super::attention::Attention;
use crate::networks::Mycelium;
use crate::record::Session;
use crate::swarm::Standing;

/// The key a session's row and its want say the word under.
const WORD: &str = "rehearsal";

/// The record of a session `id` that waits idle on its person, its
/// row saying it is a rehearsal where `row` and its want that it is
/// a rehearsal's where `want`.
fn asking(id: &str, (row, want): (bool, bool)) -> Value {
    let mut record = json!({
        "id": id, "address": id.to_uppercase(), "machine": "skiff", "groups": [],
        "state": "idle", "at": "2026-11-12T22:00:00Z", "presence": {},
        "wants": {"kind": "question", "since": "2026-11-12T21:50:00Z",
                  "said": "Which tide?"},
    });
    if row {
        record[WORD] = json!(true);
    }
    if want {
        record["wants"][WORD] = json!(true);
    }
    record
}

// A want is left out only where both words stand: the row's, which
// the session's node says, and the want's, which its harness says.
// A fault of either alone shows the want, since a real ask hidden
// costs its person more than a rehearsal's shown. Each list is fed
// the row as a node writes it, so the three can't come apart, and
// neither word is lost between a record read and one written.
#[test]
fn a_want_is_left_out_alike_by_a_team_a_swarm_and_a_cell_only_where_row_and_want_both_say_so() {
    let skiff = [json!({"name": "skiff", "state": "ready"})];
    for (id, says, stands) in [
        ("both", (true, true), "quiet"),
        ("rows", (true, false), "needs-you"),
        ("wants", (false, true), "needs-you"),
        ("neither", (false, false), "needs-you"),
    ] {
        let read: Session = serde_json::from_value(asking(id, says)).expect("a session's record");
        let row = json!(read);
        let team = Attention::of(&read, &HashSet::new(), "skiff").map(Attention::word);
        let swarm = Standing::of(&row).map(Standing::counted);
        let mycelium = Mycelium::of("work", &[], std::slice::from_ref(&row), &skiff);
        let cell = mycelium.cell(&id.to_uppercase()).map(|cell| json!(cell));
        let cell = cell.map_or(Value::Null, |cell| cell["standing"].clone());
        assert_eq!(
            (team, swarm, cell),
            (Some(stands), Some(stands), json!(stands)),
            "a team, a swarm and a cell, of a session whose row says the word where {} \
             and whose want where {}: {row}",
            says.0,
            says.1
        );
    }
}
