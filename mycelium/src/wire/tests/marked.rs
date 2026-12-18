//! The person's marks as the socket reads an ask of one and writes it
//! back, an ask of the wrong shape still read as an ask, and an
//! answer written with every word said, `null` where it holds none.
//! And a pick passed on, which the same reader reads: the ask a
//! link's end makes of its node, the pick kept as it was said, what
//! is left out read as it is refused by, and each word held to its
//! bound.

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

// The portal says where the person's keys went by the cell's address
// and its machine, and nothing of the keys. The address is read as an
// inbox is named; one of another shape is still that ask, so the node
// refuses it in its own words; and the answer says the seconds to
// leave before the next.
#[test]
fn keys_said_handed_to_a_cell_are_read_by_its_address_and_machine_and_answered_the_seconds() {
    let said = json!({"Keyed": {"address": "harbor", "machine": "skiff"}});
    let read = json!({"Keyed": {"address": "HARBOR", "machine": "skiff"}});
    assert_eq!(read_and_written(&said), Ok(read), "its address in capitals");
    for said in [
        json!({"Keyed": {"address": "HARBOR"}}),
        json!({"Keyed": {"address": "har bor", "machine": "skiff"}}),
        json!({"Keyed": {"address": "HARBOR", "machine": "../skiff"}}),
        json!({"Keyed": {"address": "HARBOR", "machine": "s".repeat(256)}}),
        json!({"Keyed": "HARBOR"}),
    ] {
        assert_eq!(
            read_and_written(&said),
            Ok(json!({"Keyed": null})),
            "read as its ask, and written as one that had no shape: {said}"
        );
    }
    let answer = json!({"Keyed": {"again_s": 5}});
    assert_eq!(
        answer_read_and_written(&answer),
        Ok(answer),
        "the answer as it was said"
    );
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

/// A pick of the choice `value`, as a desk says one.
fn pick(value: &Value) -> Value {
    json!({"act": "answer", "want": "question@2026-12-17T09:30:00.000Z", "raised": 3,
           "value": value, "from": "person", "id": "p-1", "at": 7})
}

/// A passed pick of `steer` for `HERON1` on the machine `on`, made
/// on `wren`, checked and dialled.
fn passed(steer: &Value, on: &str) -> Value {
    json!({"SteerPassed": {"from": "wren", "address": "HERON1", "steer": steer, "on": on,
                           "checked": true, "dialled": true}})
}

/// `depth` lists, one inside another.
fn nested(depth: usize) -> Value {
    (0..depth).fold(json!("deep"), |held, _| json!([held]))
}

#[test]
fn a_pick_passed_on_is_read_as_a_links_end_says_it_and_written_back_the_same() {
    let said = passed(&pick(&json!("the blue one")), "heron");
    assert_eq!(read_and_written(&said), Ok(said.clone()), "as it was said");
    let mut surfaced = said;
    surfaced["SteerPassed"]["surface"] = json!("launcher");
    assert_eq!(
        read_and_written(&surfaced),
        Ok(surfaced),
        "the surface its node proved beside it"
    );
}

// The pick is the node's to read, so the socket keeps each word of
// it, one this build knows none of among them, and gives it no
// shape of its own.
#[test]
fn a_pick_passed_on_keeps_every_word_of_the_pick_as_it_was_said() {
    let mut steer = pick(&json!({"label": "the blue one", "n": [1, 2.5, null]}));
    steer["later"] = json!({"a word": ["no build", "knows"]});
    let said = passed(&steer, "heron");
    assert_eq!(read_and_written(&said), Ok(said), "the pick whole");
}

// The node refuses a pick that isn't said checked and dialled, in
// its own words: so one that leaves either out, or says it as
// anything but `true`, is read, and read as saying it false.
#[test]
fn a_pick_passed_on_that_does_not_say_it_was_checked_or_dialled_is_read_as_saying_neither() {
    let steer = pick(&json!("the blue one"));
    let read = json!({"SteerPassed": {"from": "wren", "address": "HERON1", "steer": steer,
                                      "on": "heron", "checked": false, "dialled": false}});
    let bare = json!({"SteerPassed": {"from": "wren", "address": "heron1", "steer": steer,
                                      "on": "heron"}});
    assert_eq!(read_and_written(&bare), Ok(read.clone()), "both left out");
    let mut worded = bare;
    worded["SteerPassed"]["checked"] = json!("yes");
    worded["SteerPassed"]["dialled"] = json!(1);
    assert_eq!(read_and_written(&worded), Ok(read), "neither said `true`");
}

// An older node refuses the word as no request, and that is how an
// end tells one: so this build's reader refuses none of these for
// its shape, and the node says why in words of its own.
#[test]
fn a_pick_passed_on_in_another_shape_is_still_read_as_that_ask() {
    let steer = pick(&json!("the blue one"));
    let without = |word: &str| {
        let mut said = passed(&steer, "heron");
        let _ = said["SteerPassed"]
            .as_object_mut()
            .and_then(|said| said.remove(word));
        said
    };
    let with = |word: &str, value: Value| {
        let mut said = passed(&steer, "heron");
        said["SteerPassed"][word] = value;
        said
    };
    for said in [
        without("from"),
        without("address"),
        without("steer"),
        without("on"),
        with("from", json!("../wren")),
        with("from", json!(7)),
        with("address", json!("her on")),
        with("steer", json!("the blue one")),
        with("steer", json!([steer])),
        with("steer", json!(null)),
        with("on", json!("heron/..")),
        with("on", json!(null)),
        with("surface", json!("Launcher")),
        with("surface", json!(7)),
        json!({"SteerPassed": "HERON1"}),
        json!({"SteerPassed": null}),
    ] {
        assert_eq!(
            read_and_written(&said),
            Ok(json!({"SteerPassed": null})),
            "read as its ask, and written as one that had no shape: {said}"
        );
    }
}

// A word one byte past its bound is refused whole: none is cut to
// fit. A pick is written in 16384 bytes at the most, and nests no
// deeper than a record says again.
#[test]
fn a_pick_passed_on_with_a_word_past_its_bound_is_an_ask_of_no_shape() {
    let none = Ok(json!({"SteerPassed": null}));
    let steer = pick(&json!("the blue one"));
    let fits = passed(&steer, &"m".repeat(255));
    assert_eq!(read_and_written(&fits), Ok(fits.clone()), "255 bytes");
    let past = passed(&steer, &"m".repeat(256));
    assert_eq!(read_and_written(&past), none, "a machine of 256 bytes");
    // `{"value":"` and `"}` are twelve bytes about the choice.
    let fits = passed(&json!({"value": "c".repeat(16_372)}), "heron");
    assert_eq!(read_and_written(&fits), Ok(fits.clone()), "16384 bytes");
    let past = passed(&json!({"value": "c".repeat(16_373)}), "heron");
    assert_eq!(read_and_written(&past), none, "a pick of 16385 bytes");
    let fits = passed(&json!({"value": nested(63)}), "heron");
    assert_eq!(read_and_written(&fits), Ok(fits.clone()), "64 deep");
    let past = passed(&json!({"value": nested(64)}), "heron");
    assert_eq!(read_and_written(&past), none, "a pick 65 deep");
}
