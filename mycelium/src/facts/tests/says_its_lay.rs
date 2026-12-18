//! The tests of what a machine says of how its holds follow the
//! harness laid for its sessions: how such a word is read when
//! another node says it.

use serde_json::json;

use super::says_its_agents_slice::{kept_as_it_was_said, read_as_none_said};

/// The hold that went first, and when.
const HOLD: &str = "5e551011";
const AT: &str = "2026-12-18T09:00:00Z";

// What another node says of a machine's lay is kept and said again
// as it was heard, in each state a lay stands in. A word in no shape
// known here is read as none said, costs the record nothing else and
// is noted for the log: a state or a cause this build has no word
// for among them, a cause said as a sentence, which no node says,
// a cause beside a lay that didn't stop, and a hold or a time that
// is none, so no words a machine chose are said on as a hold's name.
#[test]
fn a_lay_heard_is_said_again_and_one_in_no_shape_known_is_noted_as_none_said() {
    let key = "lay";
    for whole in [
        json!({"state": "laid"}),
        json!({"state": "waiting", "hold": HOLD, "at": AT}),
        json!({"state": "followed", "hold": HOLD, "at": AT}),
        json!({"state": "stopped", "hold": HOLD, "at": AT, "why": "ended"}),
        json!({"state": "stopped", "hold": HOLD, "at": AT, "why": "absent"}),
        json!({"state": "stopped", "hold": HOLD, "at": AT, "why": "unstarted"}),
    ] {
        kept_as_it_was_said(key, &whole);
    }
    let unknown = [
        json!("stopped").to_string(),
        json!(["stopped", HOLD]).to_string(),
        json!({"hold": HOLD, "at": AT}).to_string(),
        json!({"state": "gone"}).to_string(),
        json!({"state": "stopped", "hold": 7}).to_string(),
        json!({"state": "stopped", "hold": HOLD, "why": "the hold ended, code 1"}).to_string(),
        json!({"state": "laid", "why": "ended"}).to_string(),
        json!({"state": "waiting", "hold": "a word it chose", "at": AT}).to_string(),
        json!({"state": "waiting", "hold": HOLD, "at": "soon"}).to_string(),
        json!({"state": "followed", "hold": HOLD, "at": AT, "why": "absent"}).to_string(),
        "1e999".to_owned(),
    ];
    read_as_none_said(key, &unknown);
}
