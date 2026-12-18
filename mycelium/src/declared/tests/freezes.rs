//! A machine declares that its holders freeze a parked program where
//! it stands, and its node reads that before it has one frozen.

use serde_json::{Value, json};

use super::super::Declared;
use super::super::freezes;

/// What a machine declares, read as a node reads its file, where it
/// says `word` of freezing beside the rest, and nothing of it where
/// `word` is none.
fn read_saying(word: Option<&Value>) -> Declared {
    let mut said = serde_json::Map::new();
    for (key, rest) in [
        ("reach", json!(["internet"])),
        ("outlives", json!([])),
        ("costs_money", json!(true)),
        ("taints", json!([])),
    ] {
        said.insert(key.to_owned(), rest);
    }
    if let Some(word) = word {
        said.insert("freezes".to_owned(), word.clone());
    }
    serde_json::from_value(Value::Object(said)).expect("what the machine declares reads")
}

// IYQJPY's measure of 18 December: a parked session's wake on a cloud
// machine took three seconds, most of it pi starting cold. A program
// frozen in place of quit wakes with none of that, at the price of
// the memory it keeps, which a machine a person works at never pays:
// only a machine whose built configuration says `freezes`, as
// `true`, has one frozen.
#[test]
fn a_machine_that_says_its_holders_freeze_is_read_so_and_says_it_again() {
    let read = read_saying(Some(&json!(true)));
    let said = serde_json::to_value(&read).expect("what was read says itself");
    assert_eq!(
        said.get("freezes"),
        Some(&json!(true)),
        "wanted the word said again as it was declared"
    );
    assert!(
        freezes(Some(&read)),
        "wanted a machine that declares the word read as freezing"
    );
}

// A laptop says nothing of it, and a later build may say it in a
// shape this one doesn't read. Read as freezing, either would keep a
// stopped program's memory on a machine that never said it may be
// kept, so each freezes none, as a machine nothing is known of does.
// The odd shape spoils nothing else the machine declares.
#[test]
fn a_machine_that_says_nothing_of_it_or_says_it_in_another_shape_freezes_none() {
    // What these are told from: the one shape that is read.
    assert!(
        freezes(Some(&read_saying(Some(&json!(true))))),
        "wanted a machine that says true read as freezing"
    );
    assert!(
        !freezes(None),
        "wanted a machine nothing is known of read as freezing none"
    );
    for (what, word) in [
        ("no word of it", None),
        ("a null", Some(Value::Null)),
        ("a false", Some(json!(false))),
        ("the word true as text", Some(json!("true"))),
        ("a one", Some(json!(1))),
        ("a list holding true", Some(json!([true]))),
    ] {
        let read = read_saying(word.as_ref());
        assert!(
            !freezes(Some(&read)),
            "wanted a machine that says {what} read as freezing none"
        );
        let said = serde_json::to_value(&read).expect("what was read says itself");
        assert_eq!(
            said.get("freezes"),
            None,
            "wanted nothing said on by {what}"
        );
        assert_eq!(
            said.get("reach"),
            Some(&json!(["internet"])),
            "wanted the rest to stand beside {what}"
        );
    }
}
