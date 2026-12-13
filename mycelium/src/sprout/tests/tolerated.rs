//! A sprout that says what it tolerates: the taints of the machine it
//! starts on that its work doesn't mind, laid on the start it hands
//! on, and said on the wire only where it says one.

use super::*;

// A machine that takes only work tolerating a key refuses the sprout
// that names it and ends on the flag that says the key, and a sprout
// had no such word: the start it handed on tolerated nothing. It says
// its keys now, and the start's work tolerates each, so placement
// weighs the machine as it does for any work that says so. One that
// says none holds no such key on the wire, so a node from before the
// word reads it as it did.
#[test]
fn a_sprout_that_tolerates_a_taint_starts_work_that_tolerates_it_and_says_so_only_then() {
    let home = Path::new("/home/kestrel");
    let keys = serde_json::json!(["stepping", "on-battery"]);
    let asked = serde_json::json!({
        "words": ["tidy", "the", "rows"],
        "folder": "src/rows",
        "on": "tern",
        "tolerates": keys,
    });
    let asked: Sprout = serde_json::from_value(asked).expect("a sprout may say what it tolerates");

    let start = starting(&asked, home, home, "osprey", &Held::of(&[], &[]))
        .expect("it starts")
        .start;

    assert_eq!(
        start.work.tolerates,
        ["stepping", "on-battery"],
        "the start it hands on tolerates each key it said"
    );
    assert_eq!(
        start.work.needs,
        [Need::Machine("tern".to_owned())],
        "and needs the machine it named and nothing more"
    );
    let said = serde_json::to_value(&asked).expect("a sprout is JSON");
    assert_eq!(said["tolerates"], keys, "it says its keys on the wire");
    let plain = sprouting("tidy the rows", Some("src/rows"), Some("tern"));
    let plain = serde_json::to_value(&plain).expect("a sprout is JSON");
    assert_eq!(
        plain.get("tolerates"),
        None,
        "one that tolerates nothing says no word of it: {plain}"
    );
}
