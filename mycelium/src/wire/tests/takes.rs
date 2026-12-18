//! A take as the protocol writes it and as it is answered: what
//! says it was passed on, that it goes onward, and which worker
//! machines it names.

use crate::wire::{Request, Response};

#[test]
fn a_take_is_said_and_answered_as_the_protocol_writes_it() {
    let said =
        r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium"}}"#;
    let take = Request::Take(crate::wire::TakeAsked {
        machine: "kestrel".to_owned(),
        kind: crate::take::Kind::Mycelium,
        path: "/nix/store/abc-mycelium".into(),
        from: None,
        passed: false,
        vouched: None,
        onward: crate::take::Onward::No,
    });
    assert_eq!(
        serde_json::from_str::<Request>(said).expect("a take reads"),
        take,
        "{said}"
    );
    let for_tern = r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium","from":"tern"}}"#;
    assert!(
        matches!(
            serde_json::from_str::<Request>(for_tern),
            Ok(Request::Take(crate::wire::TakeAsked { from: Some(from), .. })) if from == "tern"
        ),
        "a link's end says which machine it asks for: {for_tern}"
    );
    assert_eq!(
        serde_json::to_string(&take).expect("a take writes"),
        said,
        "it names the machine, the kind and the path, and no key"
    );
    let taken = serde_json::json!({"kind": "harness", "path": "/nix/store/abc-harness",
        "ended": "took", "at": "2026-12-01T12:00:00Z"});
    assert_eq!(
        serde_json::to_value(Response::Taken(taken.clone())).expect("its answer writes"),
        serde_json::json!({"Taken": taken}),
        "the answer is the `taken` fact"
    );
}

// A link's end hands its node a take with whether a machine beside its own
// said its node proved the build and passes it on. A take that says nothing
// of it, as an older end hands one and a client asks one, reads as one that
// wasn't, and is written without the word, so an older node reads it.
#[test]
fn a_take_says_it_was_passed_on_only_where_it_was() {
    let passed = r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium","from":"tern","passed":true}}"#;
    let written = |said: &str| {
        let take = serde_json::from_str::<Request>(said).expect("a take reads");
        serde_json::to_string(&take).expect("a take writes")
    };
    assert_eq!(written(passed), passed, "the word crosses whole");
    let asked = passed.replace(r#","passed":true"#, "");
    assert_eq!(written(&asked), asked, "one that wasn't says nothing of it");
    assert_eq!(
        written(&passed.replace("true", "false")),
        asked,
        "and one said not to be is written as one that says nothing"
    );
}

// KP0L6A ae8eebc8, 6 December 2026: a take asks for its build to
// go onward, from the machine that takes it to the rooms beside
// it, with a word of its own. A take that says nothing of it, as
// each did before the word, is of the one machine, and is written
// without it, so an older node reads the take it always read.
#[test]
fn a_take_says_it_goes_onward_only_where_it_was_asked_so() {
    let onward = r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium","from":"tern","passed":true,"onward":true}}"#;
    let written = |said: &str| {
        let take = serde_json::from_str::<Request>(said).expect("a take reads");
        serde_json::to_string(&take).expect("a take writes")
    };
    assert_eq!(written(onward), onward, "the word crosses whole");
    let alone = onward.replace(r#","onward":true"#, "");
    assert_eq!(
        written(&alone),
        alone,
        "one of the one machine says nothing"
    );
    assert_eq!(
        written(&onward.replace(r#""onward":true"#, r#""onward":false"#)),
        alone,
        "and one said not to go onward is written as one that says nothing"
    );
}

// KP0L6A a64e853f, 7 December 2026: the word went to every room
// in reach of each room that took the build. A take names the
// rooms its build may go onward to, and is written with them and
// never with the bare word beside them: a node from before rooms
// were named drops the names and reads a take of the one machine,
// where the bare word would have it pass the build to every room.
#[test]
fn a_take_that_names_its_worker_machines_is_written_with_them_and_without_the_bare_word() {
    let take = |word: &str| {
        let asked =
            r#"{"Take":{"machine":"kestrel","kind":"mycelium","path":"/nix/store/abc-mycelium""#;
        format!("{asked}{word}}}}}")
    };
    let written = |said: &str| {
        let take = serde_json::from_str::<Request>(said).expect("a take reads");
        serde_json::to_string(&take).expect("a take writes")
    };
    let named = take(r#","to":["tern","wren"]"#);
    assert_eq!(written(&named), named, "the rooms cross whole");
    assert_eq!(
        written(&take(r#","onward":true,"to":["wren","tern"]"#)),
        named,
        "rooms said with the bare word beside them are the word, and it is dropped"
    );
    let all = take(r#","onward":true,"to_all":true"#);
    assert_eq!(
        written(&all),
        all,
        "every room is said in a word of its own, with the bare word a node from before \
         reads as it"
    );
}
