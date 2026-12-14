//! What a served row keeps of its line beyond what's drawn: the one thing
//! a cut's row is a row of, and both rows of a line listed twice.

use super::tests::{keys, words};
use super::{PLACE, rows};
use serde_json::{Value, json};

// A cut's row says the session, machine or repository it's a row of in
// what it holds, so the launcher opens the thing itself; a row of none
// holds none, and nothing else of a line is taken for one.
#[test]
fn a_cut_s_row_holds_the_one_thing_it_is_a_row_of() {
    let line = |key: &str, of: Value| {
        let mut line = json!({"key": key, "name": key, "side": "$4", "copy": "", "role": "text"});
        for (field, value) in of.as_object().into_iter().flatten() {
            line[field.as_str()] = value.clone();
        }
        line
    };
    let listed = [
        line("today/session/0", json!({"session": "02b2382a-cccc"})),
        line("today/machine/0", json!({"machine": "teal"})),
        line("today/repo/0", json!({"repository": "github.com/me/kelp"})),
        line("today/model/0", json!({"session": 7, "budget": "proxy"})),
    ];
    let listed: Vec<&Value> = listed.iter().collect();
    let made = rows(PLACE, &listed, &Value::Null, &words());
    let held: Vec<&Value> = made.iter().map(|row| &row["held"]).collect();
    assert_eq!(
        held,
        [
            &json!({"session": "02b2382a-cccc"}),
            &json!({"machine": "teal"}),
            &json!({"repository": "github.com/me/kelp"}),
            &json!({}),
        ],
        "a served row didn't hold what its line is a row of, or held what isn't one"
    );
}

// A line listed in two places of one list keeps both rows, the one
// behind another keyed by its path.
#[test]
fn a_line_standing_twice_keeps_both_rows() {
    let cap = json!({"key": "cap:day", "name": "Day", "side": "", "copy": "", "role": ""});
    let today = json!({"key": "today", "name": "Today", "side": "", "copy": "",
        "role": "", "rows": [cap.clone()]});
    let made = rows(PLACE, &[&cap, &today], &Value::Null, &words());
    assert_eq!(
        keys(&made),
        [
            "row:spend:cap:day",
            "row:spend:today",
            "row:spend:today/cap:day"
        ]
    );
    assert_eq!(made[2]["thing"], "spend:cap:day");
}
