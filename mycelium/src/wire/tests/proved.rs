//! What says a link proved an ask its end passes to its node: a
//! steer, a carry's takes and a relay, each saying it only where
//! one did, so an older node reads them.

use crate::wire::{Request, Taking, Tell};

// KP0L6A's 45a01eb2, 6 December 2026: a carry the machine that
// made a room asks of it for the person was refused by the room's
// node, where no person works, before any session was told, since
// nothing said what the link's end had proved of who asked. This
// holds the word's shape alone: the refusal stands until an end
// says the word and a node reads it.
#[test]
fn a_steer_and_a_carrys_takes_say_a_link_proved_them_only_where_one_did() {
    let steer = |proven| {
        Request::Steer(
            Tell::to(
                "@20KSI7",
                serde_json::json!({"act": "carry", "from": "person"}),
            )
            .proven(proven),
        )
    };
    let takes = |proven| {
        Request::Takes(Taking {
            proven,
            ..Taking::of(Vec::new())
        })
    };
    for (kind, said) in [
        ("Steer", &steer as &dyn Fn(bool) -> Request),
        ("Takes", &takes),
    ] {
        let unproven = serde_json::to_value(said(false)).expect("it writes");
        assert_eq!(
            unproven[kind].get("proven"),
            None,
            "{kind}: one no link proved leaves it out, as nodes before it wrote one"
        );
        assert_eq!(
            serde_json::from_value::<Request>(unproven).expect("it reads back"),
            said(false),
            "{kind}: and one that leaves it out reads as proven by no link"
        );
        let proven = serde_json::to_value(said(true)).expect("it writes");
        assert_eq!(
            proven[kind]["proven"],
            serde_json::json!(true),
            "{kind}: one a link's end proved says so"
        );
        assert_eq!(
            serde_json::from_value::<Request>(proven).expect("it reads back"),
            said(true),
            "{kind}: and reads back as said"
        );
    }
}

#[test]
fn a_relay_no_key_proved_says_nothing_of_it_so_an_older_node_reads_it() {
    let start = |proven| {
        Request::Relayed(crate::wire::RelayedStart {
            from: "tern".to_owned(),
            start: serde_json::from_str(r#"{"work":{},"command":["pi"]}"#).expect("a start"),
            proven,
            made: false,
        })
    };
    let unproven = serde_json::to_value(start(false)).expect("a relay writes");
    assert_eq!(
        unproven["Relayed"].get("proven"),
        None,
        "a relay no key proved leaves it out: {unproven}"
    );
    assert_eq!(
        serde_json::from_value::<Request>(unproven).expect("it reads back"),
        start(false),
        "and one that leaves it out reads as unproven"
    );
    let proven = serde_json::to_value(start(true)).expect("a relay writes");
    assert_eq!(
        proven["Relayed"]["proven"],
        serde_json::Value::Bool(true),
        "one a key proved says so"
    );
}
