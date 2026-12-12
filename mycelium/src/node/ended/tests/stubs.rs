//! Which session a telling of lost sessions takes for a stub.

use super::*;

// Our council on the listing that empties a presence naming its
// reader (000260, 10 December 2026): nothing held which a stub is.
#[test]
fn a_stub_is_one_a_home_relayed_or_one_whose_presence_says_nothing() {
    let of = |presence: Value| lost::stub(&session("s1", "tern", State::Idle, presence));
    let relayed = json!({"session": "s1", "relayedFrom": "kestrel"});
    assert!(
        of(relayed) && of(json!({})) && of(Value::Null) && of(json!({"addresses": ["QUAY01"]})),
        "each is a stub"
    );
    assert!(
        !of(json!({"session": "s1"})),
        "a machine's own word is none"
    );
}
