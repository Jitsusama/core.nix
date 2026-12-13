//! The tests of how long a line of the node's log may be that says
//! a sprout is refused before any start of it is asked.

use crate::sprout::{RefusedAt, keys_refused};

// A pipe keeps one write whole up to a limit of its own, 512 bytes
// on some systems, and a line past it may land in two parts with
// another's words between. The longest line said of a sprout refused
// before any start is asked is of one that names more taints than it
// may: its refusal ends on the call, and so on the realm's name. It
// is held under 500 bytes at either socket for a realm named in 200
// bytes and a count said in twenty digits, eighteen more than here.
// The refusal of words too long, said at a worker socket alone and
// reached by no call from here, is the shorter by its own text.
#[test]
fn the_longest_line_of_a_sprout_refused_early_is_under_500_bytes_in_a_realm_of_200() {
    let realm = "r".repeat(200);
    let keys: Vec<String> = (0..33).map(|n| format!("key-{n}")).collect();
    let many = keys_refused(&keys, &realm).expect("33 taints are more than a sprout names");
    let long = keys_refused(&["e".repeat(65)], &realm).expect("65 characters are too many");
    assert!(
        many.len() > long.len(),
        "wanted the refusal for the count the longer of the two, so it is the one measured: \
         {} and {}",
        many.len(),
        long.len()
    );
    for at in [RefusedAt::Worker, RefusedAt::Node] {
        let line = at.said(&many);
        assert!(
            line.len() + 18 < 500,
            "wanted the line of {at:?} under 500 bytes with a count of twenty digits, and it \
             takes {}",
            line.len() + 18
        );
    }
}
