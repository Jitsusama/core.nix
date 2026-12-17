//! What a stub says of what its session asks of the person and of
//! the looks it laid for them, and to whom.
//!
//! A session a worker runs asks the person by the `wants` of its
//! presence and lays looks on their list by its `looks`, and the
//! machine that made the worker reads both of the presence itself.
//! A machine linked beyond that one hears of the session by its
//! stub alone, so an ask laid on a worker rose at one machine of
//! the person's and at no other. These cases hold a stub to saying
//! both as the presence says them, whole or not at all, to a
//! machine that is no worker and reads all, and to no other end.
//!
//! A module of `../../stubs.rs`'s tests, kept apart since that file
//! is past the length a file may have.

use super::*;

/// What a session asks of the person, `said` its line, as a
/// presence says it: its id, kind and start, the text asked whole,
/// what it may be answered by, what it would have drawn, and that
/// it is held.
fn want(said: &str) -> Value {
    json!({
        "id": "question@2026-01-02T03:04:05Z", "kind": "question",
        "since": "2026-01-02T03:04:05Z", "said": said,
        "asked": "Two ways lie open.\n\nThe near shore or the far?",
        "ask": {
            "choices": [{"value": "near", "label": "The near shore"}],
            "allowOther": true, "raised": 2,
        },
        "panel": {"title": "The shores", "body": "near\nfar"},
        "held": true,
    })
}

/// The looks a session laid for the person, as a presence says
/// them: one, titled `title`.
fn looks(title: &str) -> Value {
    json!([{
        "id": "look-1", "title": title, "kind": "page",
        "target": "https://example.test/tide", "asks": false,
        "at": "2026-01-02T03:04:05Z",
    }])
}

/// The lane `session`, living on `machine`, its presence saying
/// each of `says` too, by its field.
fn saying(session: &str, machine: &str, says: &[(&str, Value)]) -> Presence {
    let mut lane = lane(session, machine, &[]);
    for (field, value) in says {
        Arc::make_mut(&mut lane.body)[*field] = value.clone();
    }
    lane
}

/// What a session that asks the person and laid them a look says
/// of both.
fn asks() -> [(&'static str, Value); 2] {
    [
        ("wants", want("The near shore or the far?")),
        ("looks", looks("The tide table")),
    ]
}

#[test]
fn a_machine_lent_tells_its_maker_neither_what_a_session_asks_nor_its_looks() {
    // Proves the row a machine lent tells the machine that made it
    // says who a session is and no more, whatever the session asks:
    // a maker refuses whole a row that says anything else.
    let asking = [saying("row-k1", "kestrel", &asks())];
    let quiet = [lane("row-k1", "kestrel", &[])];

    let (to_a_maker, _) = beside(&asking, "osprey", &BTreeSet::new());
    let (as_ever, _) = beside(&quiet, "osprey", &BTreeSet::new());

    assert_eq!(
        to_a_maker, as_ever,
        "a machine lent told its maker what a session asks or the looks it laid"
    );
}

#[test]
fn a_stub_that_says_what_its_session_asks_is_told_to_no_link() {
    // Proves a stub kept here is told on to no link, whatever it
    // says: the machine told what a session asks is the last to
    // hear it by a stub.
    let mut stubbed = saying("hop-k1", "kestrel", &asks());
    Arc::make_mut(&mut stubbed.body)[RELAYED_FROM] = json!("osprey");
    let kept = std::slice::from_ref(&stubbed);

    for (there, worker) in [("tern", false), ("wren", true)] {
        let on = told(kept, there, worker, workers, |_| false);

        assert!(on.stubs.is_empty(), "a stub was told on to {there}: {on:?}");
    }
}
