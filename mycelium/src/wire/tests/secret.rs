//! A secret's value, said in no print of the request that holds it
//! and quoted by no refusal of one that doesn't read.

use crate::wire::Request;

/// A value no other test's words say, as it is said raw, in
/// base64 and in hex.
fn canary() -> [String; 3] {
    use base64::Engine;
    let raw = "kestrel-canary-7f3a91c2";
    [
        raw.to_owned(),
        base64::engine::general_purpose::STANDARD.encode(raw),
        raw.bytes()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
            .concat(),
    ]
}

/// A secret's value as a request says it, its value being
/// `value`.
fn secret_asked(value: &str) -> serde_json::Value {
    serde_json::json!({"Secret": {
        "session": "s-harbour", "want": "secret-ask-1", "given": "TOKEN",
        "argv": ["gh", "auth", "status"], "minutes": 5, "value": value,
    }})
}

// The person, 10 December 2026: «cloud machines and non cloud
// machines need to be treated the same». A room's session asked
// for a secret as one on his laptop does, and its command ran at
// home, where none of the room's work is. So the value crosses to
// the room's node, and is held there as a type that says nothing
// of itself: whatever prints a request that holds one, a log's
// line or a panic's, prints none of it.
#[test]
fn a_secret_s_value_is_said_in_no_print_of_the_request_that_holds_it() {
    let [raw, coded, hex] = canary();
    let asked = secret_asked(&coded);
    let request: Request = serde_json::from_value(asked.clone()).expect("a secret's value reads");
    let printed = format!("{request:?} {:#?}", request.clone());
    for said in [&raw, &coded, &hex] {
        assert!(
            !printed.contains(said.as_str()),
            "it prints nothing of the value: {printed}"
        );
    }
    assert!(
        printed.contains("hidden"),
        "and says that it hides one: {printed}"
    );
    assert_eq!(
        serde_json::to_value(&request).expect("it is written"),
        asked,
        "written again it is the line that was read, so it crosses whole"
    );
}

// What a parser says of a line it can't read may quote the line.
// A value that isn't base64 is refused in fixed words that say
// nothing of it.
#[test]
fn a_secret_s_value_that_does_not_read_is_refused_in_words_that_quote_none_of_it() {
    let [raw, ..] = canary();
    let refused = serde_json::from_value::<Request>(secret_asked(&format!("{raw}!")))
        .expect_err("no value")
        .to_string();
    assert_eq!(
        refused, "a hidden value that doesn't read",
        "in fixed words"
    );
}
