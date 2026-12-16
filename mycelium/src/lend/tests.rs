//! How what a lender hands a machine it made is read off the wire:
//! its lend is the object its lender wrote, whatever name it is
//! keyed by.

use serde_json::json;

use super::Hands;

/// What is handed, as its lender writes it, the lend a map of `name`
/// to the text of a lend that names tern.
fn handed(name: &str) -> (String, serde_json::Value) {
    let lend = json!({ name: json!({"vms": ["tern"], "budgets": {}}).to_string() });
    (json!({"lend": lend, "key": "a key"}).to_string(), lend)
}

// The library's own reader of a word takes a map of the one name it
// keeps to itself as the text under that name, read again. A lend so
// handed is the map its lender wrote, as it is under any other name,
// and never the lend its text spells.
#[test]
fn a_lend_handed_as_text_under_the_librarys_own_name_is_the_map_it_is() {
    let (said, lend) = handed("any other name");
    let plain: Hands = serde_json::from_str(&said).expect("what is handed reads");
    assert_eq!(
        plain.lend, lend,
        "a map of any other name is read as that map, so the case judges"
    );

    let (said, lend) = handed("$serde_json::private::RawValue");
    let hidden: Hands = serde_json::from_str(&said).expect("what is handed reads");
    assert_eq!(
        hidden.lend, lend,
        "wanted the map as it was handed, and not the lend its text spells"
    );
}
