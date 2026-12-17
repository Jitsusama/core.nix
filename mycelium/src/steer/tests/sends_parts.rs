//! What an ordered carry's steer says of the bulk road: that the
//! node which tells the session sends the parts of its scratch to
//! the machine it goes to. It is written only as `true` and only on
//! an ordered carry; said any other way it is passed over, as a
//! field no steer has is, and refuses nothing.

use super::*;

// A session packs its scratch in parts only where its node says it
// sends them, so the word is written for the harness as the node
// laid it, and nothing an asker put in its place ever reads as yes.
#[test]
fn only_an_ordered_carry_says_its_node_sends_a_scratchs_parts_and_only_as_true() {
    let ordered = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                         "by": "QUAY", "from": "QUAY", "bulk": true});
    let ordering = Steer::new("AB12", &ordered).expect("an ordered carry");
    assert_eq!(
        ordering.body.get("bulk"),
        Some(&json!(true)),
        "that its node sends the parts is written for the harness"
    );
    for odd in [
        json!(false),
        json!(1),
        json!("true"),
        json!(null),
        json!({}),
    ] {
        let said = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                          "bulk": odd});
        let ordering = Steer::new("AB12", &said).expect("an ordered carry all the same");
        assert_eq!(
            ordering.body.get("bulk"),
            None,
            "{odd} is no yes, so it is passed over"
        );
    }
    for said in [
        json!({"act": "carry", "to": "tern", "bulk": true}),
        json!({"act": "pause", "bulk": true}),
        json!({"text": "a word", "bulk": true}),
    ] {
        let steer = Steer::new("AB12", &said).expect("a steer all the same");
        assert_eq!(
            steer.body.get("bulk"),
            None,
            "{said} is no ordered carry, so the word is passed over"
        );
    }
}
