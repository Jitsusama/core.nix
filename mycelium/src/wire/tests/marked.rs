//! The person's marks as the socket reads an ask of one and writes it
//! back, an ask of the wrong shape still read as an ask, and an
//! answer written with every word said, `null` where it holds none.

use serde_json::{Value, json};

use crate::wire::{Request, Response};

/// A sum as these words write one: 64 of `digit`.
fn sum(digit: char) -> String {
    String::from(digit).repeat(64)
}

/// `said` as the socket's reader of an ask reads it and writes it
/// back, or the reader's own words where it reads as no ask.
fn read_and_written(said: &Value) -> Result<Value, String> {
    let read =
        serde_json::from_value::<Request>(said.clone()).map_err(|error| error.to_string())?;
    Ok(serde_json::to_value(read).expect("an ask that read is written"))
}

/// `said`, an answer, as the socket's reader reads it and writes it
/// back.
fn answer_read_and_written(said: &Value) -> Result<Value, String> {
    let read =
        serde_json::from_value::<Response>(said.clone()).map_err(|error| error.to_string())?;
    Ok(serde_json::to_value(read).expect("an answer that read is written"))
}

#[test]
fn a_line_said_typed_is_read_as_its_pi_says_it_and_written_back_the_same() {
    let at = 1_797_000_000_000_i64;
    let said = json!({"Typed": {"session": "s-harbour", "sha": sum('a'), "at": at}});
    assert_eq!(read_and_written(&said), Ok(said), "the ask as it was said");
}

#[test]
fn a_line_said_typed_with_a_key_this_build_knows_none_of_is_read_without_it() {
    let said = json!({"Typed": {"session": "s-harbour", "sha": sum('a'), "at": 7, "later": [1]}});
    let kept = json!({"Typed": {"session": "s-harbour", "sha": sum('a'), "at": 7}});
    assert_eq!(read_and_written(&said), Ok(kept), "the key is passed over");
}

// An older node refuses these words as no request, and that is how a
// reader tells one: so this build's reader refuses none of them for
// its shape, and the node says why in words of its own.
#[test]
fn an_ask_of_a_mark_in_another_shape_is_still_read_as_that_ask() {
    for said in [
        json!({"Typed": {"session": "s-harbour", "sha": sum('a')}}),
        json!({"Typed": {"session": 7, "sha": sum('a'), "at": 7}}),
        json!({"Typed": {"session": "s-harbour", "sha": sum('A'), "at": 7}}),
        json!({"Typed": {"session": "s-harbour", "sha": sum('a'), "at": -1}}),
        json!({"Typed": {"session": "s-harbour", "sha": sum('a'), "at": 7.5}}),
        json!({"Typed": "s-harbour"}),
        json!({"Typed": null}),
        json!({"WasTyped": {}}),
        json!({"WasTyped": {"sha": sum('a'), "session": "s-harbour", "machine": "skiff"}}),
        json!({"WasTyped": {"sha": "abc"}}),
        json!({"WasTyped": [sum('a')]}),
        json!({"WasSteered": {"address": "HARBOR", "name": "1-a.json"}}),
        json!({"WasSteered": {"address": "har bor", "name": "1-a.json", "sha": sum('a')}}),
        json!({"WasSteered": {"address": "HARBOR", "name": "in/1-a.json", "sha": sum('a')}}),
        json!({"SteerCrossed": {"from": "kestrel", "address": "HARBOR", "name": "1-a.json",
                                "sha": sum('a')}}),
        json!({"SteerCrossed": {"from": "../kestrel", "address": "HARBOR", "name": "1-a.json",
                                "sha": sum('a'), "typed": true}}),
        json!({"SteerCrossed": {"from": "kestrel", "address": "HARBOR", "name": "1-a.json",
                                "sha": sum('a'), "typed": "yes"}}),
    ] {
        let word = said
            .as_object()
            .and_then(|said| said.keys().next())
            .cloned();
        let word = word.expect("each names its word");
        assert_eq!(
            read_and_written(&said),
            Ok(json!({word: null})),
            "read as its ask, and written as one that had no shape: {said}"
        );
    }
}

#[test]
fn an_ask_whether_a_line_was_typed_names_a_session_or_none() {
    let bare = json!({"WasTyped": {"sha": sum('b')}});
    assert_eq!(read_and_written(&bare), Ok(bare.clone()), "the sum alone");
    let named = json!({"WasTyped": {"sha": sum('b'), "session": "s-harbour"}});
    assert_eq!(read_and_written(&named), Ok(named), "a session beside it");
    let null = json!({"WasTyped": {"sha": sum('b'), "session": null}});
    assert_eq!(
        read_and_written(&null),
        Ok(bare),
        "a session said as null is none"
    );
}

// An inbox is named in capitals whatever case its address was said
// in, so the ask is read as the inbox is named.
#[test]
fn an_ask_of_a_steer_is_read_with_its_address_as_its_inbox_is_named() {
    let said = json!({"WasSteered": {"address": "harbor", "name": "1-a.json", "sha": sum('c')}});
    let read = json!({"WasSteered": {"address": "HARBOR", "name": "1-a.json", "sha": sum('c')}});
    assert_eq!(read_and_written(&said), Ok(read), "its address in capitals");
}

#[test]
fn a_steer_that_crossed_is_read_as_a_links_end_says_it_and_written_back_the_same() {
    let said = json!({"SteerCrossed": {"from": "kestrel", "address": "HARBOR",
                                       "name": "1-a.json", "sha": sum('d'), "typed": true}});
    assert_eq!(read_and_written(&said), Ok(said), "the ask as it was said");
}

// A word one byte past its bound is refused whole: none is cut to fit.
#[test]
fn a_word_one_byte_past_its_bound_is_an_ask_of_no_shape() {
    let (session, name) = ("s".repeat(257), "n".repeat(129));
    let typed = json!({"Typed": {"session": session, "sha": sum('a'), "at": 7}});
    assert_eq!(
        read_and_written(&typed),
        Ok(json!({"Typed": null})),
        "a session of 257 bytes"
    );
    let steered = json!({"WasSteered": {"address": "HARBOR", "name": name, "sha": sum('a')}});
    assert_eq!(
        read_and_written(&steered),
        Ok(json!({"WasSteered": null})),
        "a name of 129 bytes"
    );
    let (session, name) = ("s".repeat(256), "n".repeat(128));
    let typed = json!({"Typed": {"session": session, "sha": sum('a'), "at": 7}});
    assert_eq!(
        read_and_written(&typed),
        Ok(typed),
        "a session of 256 bytes"
    );
    let steered = json!({"WasSteered": {"address": "HARBOR", "name": name, "sha": sum('a')}});
    assert_eq!(
        read_and_written(&steered),
        Ok(steered),
        "a name of 128 bytes"
    );
}

#[test]
fn what_a_node_answers_of_a_mark_says_every_word_and_null_where_it_holds_none() {
    for said in [
        json!("Typed"),
        json!("SteerCrossed"),
        json!({"WasTyped": null}),
        json!({"WasSteered": null}),
        json!({"WasTyped": {"at": 7, "session": "s-harbour", "machine": "skiff",
                            "joined": null, "fenced": false}}),
        json!({"WasTyped": {"at": 7, "session": "s-harbour", "machine": "skiff",
                            "joined": true, "fenced": true}}),
        json!({"WasSteered": {"surface": null, "at": 7, "typed": false}}),
        json!({"WasSteered": {"surface": "launcher", "at": 7, "typed": true}}),
    ] {
        assert_eq!(
            answer_read_and_written(&said),
            Ok(said),
            "the answer as it was said"
        );
    }
}

// A reader takes a `joined` or a `surface` left out as null, as a
// node of a later build might leave one.
#[test]
fn an_answer_that_leaves_out_what_may_be_null_is_read_as_saying_null() {
    let left_out = json!({"WasTyped": {"at": 7, "session": "s-harbour", "machine": "skiff",
                                      "fenced": false}});
    let said = json!({"WasTyped": {"at": 7, "session": "s-harbour", "machine": "skiff",
                                  "joined": null, "fenced": false}});
    assert_eq!(
        answer_read_and_written(&left_out),
        Ok(said),
        "joined read as null"
    );
    let left_out = json!({"WasSteered": {"at": 7, "typed": false}});
    let said = json!({"WasSteered": {"surface": null, "at": 7, "typed": false}});
    assert_eq!(
        answer_read_and_written(&left_out),
        Ok(said),
        "surface read as null"
    );
}
