//! What a record keeps of what its session says of its want: read as a
//! socket's client reads a record, from its text, and as a node reads a
//! presence a link carried from another machine.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::record::Session;
use crate::store::Presence;

/// When each want here began, as the harness writes a time.
const SINCE: &str = "2026-12-14T07:00:00.000Z";

/// The text of the record of a session at REEF01 whose want is `wants`,
/// as a node writes one that says nothing more.
fn record(wants: &str) -> String {
    format!(
        "{{\"id\":\"019a0000-0000-7000-8000-000000000000\",\"address\":\"REEF01\",\
         \"machine\":\"kestrel\",\"groups\":[],\"state\":\"busy\",\"wants\":{wants},\
         \"at\":\"2026-12-14T07:01:00Z\"}}"
    )
}

/// The record whose want is `wants`, read from its text and written
/// again.
fn written(wants: &str) -> String {
    let read: Session = serde_json::from_str(&record(wants))
        .unwrap_or_else(|why| panic!("a record whose want is {wants} reads: {why}"));
    serde_json::to_string(&read).expect("a record is written")
}

/// What a record says of its want once its text is read, where its
/// session said `wants`.
fn kept(wants: &Value) -> Value {
    let written: Value = serde_json::from_str(&written(&wants.to_string())).expect("a record");
    written["wants"].clone()
}

/// A question begun at [`SINCE`] that says `more` after its line, as
/// the harness orders a want's words.
fn question(more: &str) -> String {
    format!(
        "{{\"id\":\"question@{SINCE}\",\"kind\":\"question\",\"since\":\"{SINCE}\",\
         \"said\":\"Which tide?\"{more}}}"
    )
}

/// A question begun at [`SINCE`] whose ask is `ask`.
fn asking(ask: &Value) -> Value {
    json!({"kind": "question", "since": SINCE, "said": "Which tide?", "ask": ask})
}

/// `many` choices, each valued and labelled by its place.
fn choices(many: usize) -> Vec<Value> {
    (0..many)
        .map(|n| json!({"value": format!("tide-{n}"), "label": format!("Tide {n}")}))
        .collect()
}

// A session says its want's id, the answers its ask offers and two
// marks in its presence, and what reads a node learns what a session
// is answered by from its record alone, so a record keeps each as it
// was said.
#[test]
fn a_record_keeps_its_wants_id_its_ask_and_its_marks_as_its_session_says_them() {
    let offers = "\"choices\":[{\"value\":\"ebb\",\"label\":\"The ebb\",\
                  \"description\":\"It runs at six.\"},{\"value\":\"flood\",\
                  \"label\":\"The flood\"}],\"recommended\":\"flood\",\"allowOther\":true,";
    let asked = "\"asked\":\"The ebb runs at six.\\nWhich tide?\"";
    let whole = question(&format!(
        ",{asked},\"ask\":{{{offers}\"raised\":1765695600001}}"
    ));
    assert_eq!(
        written(&whole),
        record(&whole),
        "a question is written as its session said it, each word in its place"
    );
    let look = "\"look\":{\"kind\":\"page\",\"target\":\"https://example.com/tides\",\
                \"title\":\"The tides\"},";
    let shown = question(&format!(
        ",{asked},\"ask\":{{{offers}{look}\"raised\":1765695600001}}"
    ));
    assert_eq!(
        written(&shown),
        record(&whole),
        "and the look its ask stands for is no word of its record"
    );
    for mark in ["held", "answer"] {
        let marked = question(&format!(",\"{mark}\":true"));
        assert_eq!(
            written(&marked),
            record(&marked),
            "a want marked `{mark}` is written with its mark"
        );
        for other in [json!(false), json!("yes"), json!(1), Value::Null] {
            let mut said = json!({"kind": "question", "since": SINCE, "said": "Which tide?"});
            said[mark] = other.clone();
            assert_eq!(
                kept(&said).get(mark),
                None,
                "a `{mark}` said as {other} is no mark, as the harness reads only true"
            );
        }
    }
}

// A presence is a stranger's words. What a want says past its bounds
// must cost a record that part and no more: never the want, and never
// the session, which a want that fails to read takes with it.
#[test]
fn a_want_past_a_bound_keeps_what_fits_and_never_costs_its_record() {
    let offered = |ask: &Value| kept(&asking(ask)).get("ask").cloned();
    let sixteen = json!({"choices": choices(16)});
    assert_eq!(
        offered(&sixteen),
        Some(sixteen.clone()),
        "sixteen choices are kept"
    );
    assert_eq!(
        offered(&json!({"choices": choices(17)})),
        None,
        "an ask of seventeen is kept whole or not at all, so no reader offers a part of it"
    );
    let valued = |long: usize| json!({"choices": [{"value": "é".repeat(long), "label": "Ebb"}]});
    assert_eq!(
        offered(&valued(200)),
        Some(valued(200)),
        "a value of 200 characters is kept"
    );
    assert_eq!(
        offered(&valued(201)),
        None,
        "a value past it answers nothing once cut, so its ask is not kept"
    );
    let worded = |long: usize| {
        json!({"choices": [{"value": "ebb", "label": "é".repeat(long),
                            "description": "ö".repeat(long)}]})
    };
    assert_eq!(
        offered(&worded(201)),
        Some(worded(200)),
        "a label and a description are each cut to 200 characters"
    );
    let recommending =
        |long: usize| json!({"choices": choices(1), "recommended": "é".repeat(long)});
    assert_eq!(
        offered(&recommending(201)),
        Some(json!({"choices": choices(1)})),
        "a recommended value no choice could hold is left out"
    );
    assert_eq!(
        offered(&recommending(200)),
        Some(recommending(200)),
        "and one a choice could hold is kept"
    );
    for (raised, counts) in [
        (json!(1), true),
        (json!(9_007_199_254_740_991_u64), true),
        (json!(0), false),
        (json!(-1), false),
        (json!(1.5), false),
        (json!(9_007_199_254_740_992_u64), false),
        (json!("3"), false),
    ] {
        let said = json!({"choices": choices(1), "raised": raised});
        let read = offered(&said).expect("its ask is kept");
        assert_eq!(
            read.get("raised"),
            counts.then_some(&raised),
            "a raising said as {raised} is a count from one that JavaScript holds, or none"
        );
    }
    let read = offered(&json!({"choices": choices(1), "allowOther": "yes"}));
    assert_eq!(
        read,
        Some(json!({"choices": choices(1)})),
        "whether words are taken is true or false, or not said"
    );
    for unread in [
        json!("ebb"),
        json!(7),
        json!([]),
        json!({"recommended": "ebb"}),
        json!({"choices": "ebb"}),
        json!({"choices": [7]}),
        json!({"choices": [{"label": "No value"}]}),
        json!({"choices": [{"value": 7, "label": "Seven"}]}),
    ] {
        let mut said = asking(&unread);
        said["id"] = json!(format!("question@{SINCE}"));
        assert_eq!(
            kept(&said),
            json!({"id": format!("question@{SINCE}"), "kind": "question", "since": SINCE,
                   "said": "Which tide?"}),
            "an ask said as {unread} costs its want the ask alone"
        );
    }
    for unread in [
        json!("é".repeat(201)),
        json!(7),
        json!({"kind": "question"}),
    ] {
        let mut said = asking(&json!({"choices": choices(1)}));
        said["id"] = unread.clone();
        assert_eq!(
            kept(&said),
            asking(&json!({"choices": choices(1)})),
            "an id said as {unread} costs its want the id alone"
        );
    }
}

// A link carries a session's presence whole, its want with it, and the
// node it lands on reads the presence into a record: the want must come
// out of that reading as it went in, and out of the record's text again.
#[test]
fn a_want_a_link_carried_from_another_machine_is_read_into_its_record_and_back_the_same() {
    let ask = json!({
        "choices": [{"value": "ebb", "label": "The ebb", "description": "It runs at six."},
                    {"value": "flood", "label": "The flood"}],
        "recommended": "flood", "allowOther": true, "raised": 3,
    });
    let mut wants = asking(&ask);
    wants["id"] = json!(format!("question@{SINCE}"));
    wants["asked"] = json!("The ebb runs at six.\nWhich tide?");
    let presence = Presence {
        session: "019a0000-0000-7000-8000-000000000000".to_owned(),
        body: Arc::new(json!({
            "session": "019a0000-0000-7000-8000-000000000000",
            "addresses": ["REEF01"], "groups": [], "at": "2026-12-14T07:01:00Z",
            "wants": wants,
        })),
        elsewhere: Some("tern".to_owned()),
        lives: true,
        unreachable_since: None,
    };
    let far = crate::mesh::session(&presence, "skiff").expect("the presence is a session's");
    let said = serde_json::to_value(&far).expect("a record is said");
    assert_eq!(
        (&said["machine"], &said["wants"]),
        (&json!("tern"), &wants),
        "tern's session says its want whole in the record skiff's node makes of it"
    );
    let text = serde_json::to_string(&far).expect("a record is written");
    let back: Session = serde_json::from_str(&text).expect("the record's text reads");
    assert_eq!(
        back.wants, far.wants,
        "and a reader of that record's text holds the very want"
    );
}

// A harness from before a want said its id, its ask or its marks says
// none of them, and a node relays its record to readers that compare
// what they are sent: a word written for a want that said none, or a
// word moved, would tell each of them of a change that never was.
#[test]
fn a_want_that_says_none_of_them_is_written_byte_for_byte_as_it_was() {
    let plain = format!("{{\"kind\":\"question\",\"since\":\"{SINCE}\",\"said\":\"Which tide?\"}}");
    let whole = format!(
        "{{\"kind\":\"blocked\",\"since\":\"{SINCE}\",\"said\":\"No tide table\",\
         \"asked\":\"No tide table.\\nSend one.\"}}"
    );
    for wants in [&plain, &whole] {
        assert_eq!(
            written(wants),
            record(wants),
            "a want that says none of them is written as it was read"
        );
    }
    let unsaid = plain.replace(
        '}',
        ",\"id\":null,\"ask\":null,\"held\":false,\"answer\":false}",
    );
    assert_eq!(
        written(&unsaid),
        record(&plain),
        "and one that says each as nothing is written with none of them"
    );
}

// A look laid on one machine is answered at another: the person picks
// a choice in the launcher of the machine they sit at, and what that
// pick bids of a post in their name is bid at that machine's node. So
// the choice carries it there, through the record and across a link,
// whole or not at all: one read in part would bid what nobody offered.
#[test]
fn a_choice_keeps_what_picking_it_bids_whole_or_not_at_all() {
    let change = "https://example.com/harbour/skiff/pull/7";
    let offered = |bid: &Value| {
        let mut choice = json!({"value": "post", "label": "Post It"});
        choice["bid"] = bid.clone();
        asking(&json!({"choices": [choice]}))
    };
    for mode in ["post", "show", "decline"] {
        let wants = offered(&json!({"change": change, "mode": mode}));
        assert_eq!(
            kept(&wants)["ask"]["choices"][0]["bid"],
            json!({"change": change, "mode": mode}),
            "a choice that bids `{mode}` of a change says so in its record"
        );
    }
    let long = "c".repeat(301);
    for (bid, why) in [
        (json!("post"), "one that is no object"),
        (json!({"change": change}), "one that says no mode"),
        (json!({"mode": "post"}), "one that names no change"),
        (
            json!({"change": "", "mode": "post"}),
            "one on a change of no letters",
        ),
        (
            json!({"change": long, "mode": "post"}),
            "one on a change past a bidding's bound",
        ),
        (
            json!({"change": change, "mode": "sink"}),
            "one in a mode no bidding has",
        ),
        (
            json!({"change": change, "mode": "post", "person": "person"}),
            "one that says more",
        ),
    ] {
        let said = kept(&offered(&bid));
        assert_eq!(
            said["ask"]["choices"],
            json!([{"value": "post", "label": "Post It"}]),
            "{why} is dropped, and its choice stands without it: {said}"
        );
    }
    let mut wants = offered(&json!({"change": change, "mode": "show"}));
    wants["id"] = json!(format!("question@{SINCE}"));
    let presence = Presence {
        session: "019a0000-0000-7000-8000-000000000000".to_owned(),
        body: Arc::new(json!({
            "session": "019a0000-0000-7000-8000-000000000000",
            "addresses": ["REEF01"], "groups": [], "at": "2026-12-14T07:01:00Z",
            "wants": wants,
        })),
        elsewhere: Some("tern".to_owned()),
        lives: true,
        unreachable_since: None,
    };
    let far = crate::mesh::session(&presence, "skiff").expect("the presence is a session's");
    let said = serde_json::to_value(&far).expect("a record is said");
    assert_eq!(
        said["wants"]["ask"]["choices"][0]["bid"],
        json!({"change": change, "mode": "show"}),
        "what a choice of tern's session bids is in the record skiff's node makes of it"
    );
}
