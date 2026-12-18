//! What a stub says of what its session asks of the person, of
//! the looks it laid for them and of the hold that joins it, and
//! to whom.
//!
//! A session a worker runs asks the person by the `wants` of its
//! presence and lays looks on their list by its `looks`, and the
//! machine that made the worker reads both of the presence itself.
//! A machine linked beyond that one hears of the session by its
//! stub alone, so an ask laid on a worker rose at one machine of
//! the person's and at no other. These cases hold a stub to saying
//! both as the presence says them, whole or not at all, to a
//! machine that is no worker and reads all, and to no other end;
//! and to saying beside them the id the session's holder keeps it
//! by, so that machine can open the session's window.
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

/// The most bytes what a session asks may be, as JSON, for a stub
/// to say it. Said here by hand and not read from where a stub is
/// built, as each bound below is, so that a bound moved there is a
/// case red here.
const WANTS_MOST: usize = 262_144;

/// The most looks a stub says.
const LOOKS_MOST: usize = 16;

/// The most bytes one look may be, as JSON, for a stub to say its
/// session's looks.
const LOOK_MOST: usize = 8_192;

/// `value` with the text it says in `field`, which is none as
/// given, made as long as has `value` be `bytes` as JSON.
fn padded(mut value: Value, field: &str, bytes: usize) -> Value {
    let bare = serde_json::to_vec(&value).map_or(0, |written| written.len());
    value[field] = json!("x".repeat(bytes - bare));
    value
}

/// What a session asks of the person, `bytes` long as JSON.
fn want_of(bytes: usize) -> Value {
    let short = json!({
        "kind": "question", "since": "2026-01-02T03:04:05Z",
        "said": "The near shore or the far?", "asked": "",
    });
    padded(short, "asked", bytes)
}

/// A look a session laid, `bytes` long as JSON.
fn look_of(bytes: usize) -> Value {
    padded(json!({"id": "look-1", "title": ""}), "title", bytes)
}

/// The id a holder keeps a session by, as the link that carried
/// its presence here wrote it.
const HELD: &str = "5e55ab01";

/// The most letters and digits a hold's id may be for a stub to
/// say it joins its session.
const HELD_MOST: usize = 64;

/// What a stub says joins a session its holder keeps by `id`.
fn joined(id: &str) -> Value {
    json!({"held": id})
}

/// What gull is told of `lanes`: a machine that is no worker and
/// isn't known to read all, so it is told each stub bare.
fn told_gull(lanes: &[Presence]) -> Told {
    let none = BTreeSet::new();
    let there = There {
        name: "gull",
        worker: false,
        bare: true,
        many: false,
        links: &none,
        held: &none,
    };
    let reading = Reading::new(lanes.to_vec());
    let now = super::super::super::now();
    told_of(&reading, there, workers, |_| false, |_, _| false, now)
}

#[test]
fn a_machine_that_is_no_worker_is_told_what_a_workers_session_asks_and_its_looks() {
    // Proves a stub told to a machine that is no worker says what
    // its session asks of the person and the looks it laid, each as
    // the presence says it, the want dated as its session dated
    // it; and that a session saying neither is told as ever.
    let lanes = [
        saying("ask-w1", "wren", &asks()),
        lane("ask-w2", "wren", &[]),
    ];

    let to_tern = told(&lanes, "tern", false, workers, |_| false);

    let stub = &to_tern.stubs["ask-w1"];
    assert_eq!(
        stub["wants"], lanes[0].body["wants"],
        "what it asks crosses as its presence says it: {stub}"
    );
    assert_eq!(
        stub["looks"], lanes[0].body["looks"],
        "the looks it laid cross as its presence says them: {stub}"
    );
    assert_eq!(
        stub["wants"]["since"], "2026-01-02T03:04:05Z",
        "the want is dated as its session dated it"
    );
    let quiet = &to_tern.stubs["ask-w2"];
    assert!(
        quiet.get("wants").is_none() && quiet.get("looks").is_none(),
        "a session that asks nothing and laid no look is told with one: {quiet}"
    );
}

#[test]
fn a_worker_and_an_end_not_known_to_read_all_are_told_neither() {
    // Proves what a session asks and the looks it laid go only to
    // a machine that is no worker and reads all: a worker's stub
    // and one told bare say all the rest and neither, a worker is
    // told neither of a peer's session, and a want that moves alone
    // makes no worker's stub anew while the other kind says it.
    let lanes = [
        saying("bare-w1", "wren", &asks()),
        saying("bare-t1", "tern", &asks()),
    ];

    let to_tern = told(&lanes, "tern", false, workers, |_| false);
    let to_kestrel = told(&lanes, "kestrel", true, workers, |_| false);
    let to_gull = told_gull(&lanes);

    assert_eq!(
        to_tern.stubs["bare-w1"]["wants"], lanes[0].body["wants"],
        "a machine that is no worker and reads all is told what a worker's session asks"
    );
    let mut bare = (*to_tern.stubs["bare-w1"]).clone();
    for field in ["wants", "looks"] {
        bare.as_object_mut().expect("a stub").remove(field);
    }
    let each = [("a worker", &to_kestrel), ("an end told bare", &to_gull)];
    for (whom, heard) in each {
        assert_eq!(
            *heard.stubs["bare-w1"], bare,
            "{whom} is told all a stub says but what its session asks and its looks"
        );
    }
    let of_a_peer = &to_kestrel.stubs["bare-t1"];
    assert!(
        of_a_peer.get("wants").is_none() && of_a_peer.get("looks").is_none(),
        "a worker was told what a peer's session asks or its looks: {of_a_peer}"
    );
    let mut moved = lanes.clone();
    Arc::make_mut(&mut moved[0].body)["wants"] = want("The far shore, then?");
    let after = told(&moved, "kestrel", true, workers, |_| true);
    assert!(
        Arc::ptr_eq(&to_kestrel.stubs["bare-w1"], &after.stubs["bare-w1"]),
        "a want that moved made a worker's stub anew"
    );
    let to_tern = told(&moved, "tern", false, workers, |_| true);
    assert_eq!(
        to_tern.stubs["bare-w1"]["wants"]["said"], "The far shore, then?",
        "a machine that is no worker is told the want that moved"
    );
}

#[test]
fn a_stub_says_no_want_that_is_an_answer_and_no_mark_of_one() {
    // Proves a want crosses without the mark that says whether it
    // is an answer to a line of the person's, and one that is such
    // an answer crosses not at all, the looks beside it as ever.
    let mut asked = want("The near shore or the far?");
    asked["answer"] = json!(false);
    let mut answered = want("The far shore it is.");
    answered["answer"] = json!(true);
    let lanes = [
        saying("ans-w1", "wren", &[("wants", asked)]),
        saying(
            "ans-w2",
            "wren",
            &[("wants", answered), ("looks", looks("The tide table"))],
        ),
    ];

    let to_tern = told(&lanes, "tern", false, workers, |_| false);

    assert_eq!(
        to_tern.stubs["ans-w1"]["wants"],
        want("The near shore or the far?"),
        "a want crosses as its presence says it but for the mark"
    );
    let stub = &to_tern.stubs["ans-w2"];
    assert!(
        stub.get("wants").is_none(),
        "an answer to a line of the person's crossed as a want: {stub}"
    );
    assert_eq!(
        stub["looks"],
        looks("The tide table"),
        "the looks beside such an answer cross all the same"
    );
}

#[test]
fn a_stub_says_a_rehearsals_want_with_its_mark_and_its_nodes_word_beside_its_hold() {
    // Proves a want marked as a rehearsal's crosses by a stub with
    // its mark, never left out, and one marked as no rehearsal's
    // crosses without the mark; and that the stub says its session
    // is a rehearsal only as the presence it is cut from bears the
    // link's word of it, beside the hold that joins it and never
    // as a presence says it. A machine told hides a want only
    // where the mark and that word both say so, so a mark with no
    // word behind it shows there.
    let mut real = want("The near shore or the far?");
    real["rehearsal"] = json!(false);
    let mut rehearsed = want("The far shore, as a rehearsal.");
    rehearsed["rehearsal"] = json!(true);
    let held = ("heldAs", json!(HELD));
    let wants = ("wants", rehearsed.clone());
    let lanes = [
        saying("reh-w1", "wren", &[("wants", real), held.clone()]),
        saying(
            "reh-w2",
            "wren",
            &[wants.clone(), held.clone(), ("rehearsalAs", json!(true))],
        ),
        saying("reh-w3", "wren", &[wants.clone(), held.clone()]),
        saying(
            "reh-w4",
            "wren",
            &[wants.clone(), ("rehearsalAs", json!(true))],
        ),
        saying(
            "reh-w5",
            "wren",
            &[wants, held, ("rehearsalAs", json!("true"))],
        ),
    ];

    let to_tern = told(&lanes, "tern", false, workers, |_| false);

    let stub = &to_tern.stubs["reh-w1"];
    assert_eq!(
        stub["wants"],
        want("The near shore or the far?"),
        "a want crosses as its presence says it but for the mark"
    );
    assert_eq!(stub["joins"], joined(HELD), "and no word beside its hold");
    let stub = &to_tern.stubs["reh-w2"];
    assert_eq!(
        stub["wants"], rehearsed,
        "a rehearsal's want crosses with its mark: {stub}"
    );
    assert_eq!(
        stub["joins"],
        json!({"held": HELD, "rehearsal": true}),
        "its node's word crosses beside the hold that joins it: {stub}"
    );
    for (unsaid, why) in [
        ("reh-w3", "the presence bears no word of the link's"),
        ("reh-w5", "the word the presence bears is not true itself"),
    ] {
        let stub = &to_tern.stubs[unsaid];
        assert_eq!(stub["wants"], rehearsed, "the marked want crosses: {stub}");
        assert_eq!(stub["joins"], joined(HELD), "no word where {why}: {stub}");
    }
    let stub = &to_tern.stubs["reh-w4"];
    assert_eq!(stub["wants"], rehearsed, "the marked want crosses: {stub}");
    assert!(
        stub.get("joins").is_none(),
        "a word crossed of a session no hold keeps: {stub}"
    );
    for stub in to_tern.stubs.values() {
        assert!(
            stub.get("rehearsalAs").is_none(),
            "a stub said the word as a presence carried here does: {stub}"
        );
    }
    let to_a_worker = told(&lanes, "kestrel", true, workers, |_| false);
    let stub = &to_a_worker.stubs["reh-w2"];
    assert!(
        stub.get("wants").is_none() && stub.get("joins").is_none(),
        "a worker was told a rehearsal's want or its node's word: {stub}"
    );
}

#[test]
fn what_a_session_asks_and_its_looks_are_each_told_whole_or_left_out() {
    // Proves each of the two is told whole up to its bound and left
    // out whole past it, never cut, alone: the other still crosses,
    // and the stub goes whatever of it is left out. A want that is
    // no want, and looks that list none or are no list, are left
    // out the same.
    let many = |count: usize| Value::Array(vec![look_of(64); count]);
    let long = json!([look_of(64), look_of(LOOK_MOST + 1)]);
    let lanes = [
        saying(
            "most-w1",
            "wren",
            &[("wants", want_of(WANTS_MOST)), ("looks", many(LOOKS_MOST))],
        ),
        saying(
            "most-w2",
            "wren",
            &[
                ("wants", want_of(WANTS_MOST + 1)),
                ("looks", json!([look_of(LOOK_MOST)])),
            ],
        ),
        saying(
            "most-w3",
            "wren",
            &[("wants", want_of(128)), ("looks", many(LOOKS_MOST + 1))],
        ),
        saying(
            "most-w4",
            "wren",
            &[("wants", json!("a word")), ("looks", long)],
        ),
        saying("most-w5", "wren", &[("looks", json!([]))]),
        saying("most-w6", "wren", &[("looks", json!({"id": "look-1"}))]),
    ];

    let to_tern = told(&lanes, "tern", false, workers, |_| false);

    let stub = |nth: usize| &to_tern.stubs[lanes[nth].session.as_str()];
    let says = |nth: usize, field: &str| stub(nth).get(field).is_some();
    for (nth, field, why) in [
        (0, "wants", "a want at its bound"),
        (0, "looks", "as many looks as a stub says"),
        (1, "looks", "a look at its bound, beside a want left out,"),
        (2, "wants", "a want beside looks left out"),
    ] {
        assert_eq!(
            stub(nth)[field],
            lanes[nth].body[field],
            "{why} crosses whole"
        );
    }
    for (nth, field, what) in [
        (1, "wants", "a want past its bound"),
        (2, "looks", "more looks than a stub says, or some of them,"),
        (3, "wants", "a want that is a word"),
        (3, "looks", "looks with one past its bound, or without it,"),
        (4, "looks", "looks that list none"),
        (5, "looks", "looks that are no list"),
    ] {
        assert!(!says(nth, field), "{what} crossed: {}", stub(nth));
    }
    assert_eq!(
        to_tern.stubs.len(),
        lanes.len(),
        "each session's stub goes, whatever of it is left out"
    );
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

#[test]
fn a_machine_lent_tells_its_maker_nothing_of_what_joins_a_session() {
    // Proves the row a machine lent tells the machine that made it
    // says nothing of the hold that joins a session: its maker
    // hears that of the session's own presence, and refuses whole
    // a row that says anything but who a session is.
    let held = [saying("join-k1", "kestrel", &[("heldAs", json!(HELD))])];
    let quiet = [lane("join-k1", "kestrel", &[])];

    let (to_a_maker, _) = beside(&held, "osprey", &BTreeSet::new());
    let (as_ever, _) = beside(&quiet, "osprey", &BTreeSet::new());

    assert_eq!(
        to_a_maker, as_ever,
        "a machine lent told its maker what joins a session it holds"
    );
}

#[test]
fn a_machine_that_is_no_worker_is_told_the_hold_that_joins_a_workers_session() {
    // Proves a stub told to a machine that is no worker says what
    // joins its session, the id its holder keeps it by as the link
    // that carried its presence wrote it, under a word of its own
    // and never as a presence says a hold; and that a session in
    // no hold is told with no such word, whatever host it names.
    let hosted = json!({"host": "work-background", "conversation": "c-01a1"});
    let lanes = [
        saying("join-w1", "wren", &[("heldAs", json!(HELD))]),
        saying("join-w2", "wren", &[("hosted", hosted)]),
        lane("join-w3", "wren", &[]),
    ];

    let to_tern = told(&lanes, "tern", false, workers, |_| false);

    let stub = &to_tern.stubs["join-w1"];
    assert_eq!(
        stub["joins"],
        joined(HELD),
        "what joins it crosses as its hold's id: {stub}"
    );
    assert!(
        stub.get("heldAs").is_none(),
        "a stub said its hold as a presence carried here does: {stub}"
    );
    for unheld in ["join-w2", "join-w3"] {
        let stub = &to_tern.stubs[unheld];
        assert!(
            stub.get("joins").is_none() && stub.get("hosted").is_none(),
            "a session in no hold is told with what joins it: {stub}"
        );
    }
}

#[test]
fn what_joins_a_session_goes_only_to_a_machine_that_is_no_worker_and_reads_all() {
    // Proves the hold that joins a session is told with what the
    // session asks: to a machine that is no worker and reads all,
    // and neither to a worker nor to an end told bare, whose stubs
    // say all the rest; nor is a worker told it of a peer's.
    let held = ("heldAs", json!(HELD));
    let lanes = [
        saying("held-w1", "wren", std::slice::from_ref(&held)),
        saying("held-t1", "tern", std::slice::from_ref(&held)),
    ];

    let whole = told(&lanes, "tern", false, workers, |_| false);
    let lent = told(&lanes, "kestrel", true, workers, |_| false);
    let unread = told_gull(&lanes);

    let mut without = (*whole.stubs["held-w1"]).clone();
    let said = without
        .as_object_mut()
        .and_then(|stub| stub.remove("joins"));
    assert_eq!(
        said,
        Some(joined(HELD)),
        "a machine that is no worker and reads all is told what joins it"
    );
    assert_eq!(
        (&*lent.stubs["held-w1"], &*unread.stubs["held-w1"]),
        (&without, &without),
        "a worker and an end told bare are each told all the rest and no join"
    );
    let of_a_peer = &lent.stubs["held-t1"];
    assert!(
        of_a_peer.get("joins").is_none(),
        "a worker was told what joins a peer's session: {of_a_peer}"
    );
}

#[test]
fn the_hold_that_joins_a_session_is_told_as_an_id_or_left_out() {
    // Proves what joins a session is told only where the hold a
    // link wrote is an id a holder could have, letters and digits
    // up to the bound and never the word a hold says of itself,
    // and is left out otherwise, never cut or reworded, the stub
    // going all the same with what its session asks.
    let longest = "a".repeat(HELD_MOST);
    let said = [
        json!(longest),
        json!("a".repeat(HELD_MOST + 1)),
        json!("self"),
        json!("5e55 ab01"),
        json!("--on"),
        json!(""),
        json!(7),
        joined(HELD),
    ];
    let asks = want("The near shore or the far?");
    let lane_of = |(nth, held): (usize, &Value)| {
        let says = [("heldAs", held.clone()), ("wants", asks.clone())];
        saying(&format!("id-w{nth}"), "wren", &says)
    };
    let lanes: Vec<Presence> = said.iter().enumerate().map(lane_of).collect();

    let to_tern = told(&lanes, "tern", false, workers, |_| false);

    let stub = |nth: usize| &to_tern.stubs[lanes[nth].session.as_str()];
    assert_eq!(
        stub(0)["joins"],
        joined(&longest),
        "a hold's id at its bound crosses whole"
    );
    for (nth, held) in said.iter().enumerate().skip(1) {
        assert!(
            stub(nth).get("joins").is_none(),
            "a hold said as {held} crossed as what joins its session: {}",
            stub(nth)
        );
        assert_eq!(
            stub(nth)["wants"],
            asks,
            "what a session asks goes beside a hold left out"
        );
    }
}
