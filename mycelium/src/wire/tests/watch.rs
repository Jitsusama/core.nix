//! What a watch asks, as the socket reads the ask and writes it back.

use crate::wire::Request;

#[test]
fn a_watch_naming_no_groups_hears_only_sessions() {
    let sessions_only = Request::Watch {
        groups: None,
        recent: 0,
    };
    for said in [
        r#"{"Watch":{}}"#,
        r#"{"Watch":{"groups":null}}"#,
        r#"{"Watch":{"recent":0}}"#,
    ] {
        assert_eq!(
            serde_json::from_str::<Request>(said).expect("a watch reads"),
            sessions_only,
            "{said}"
        );
    }
    assert_eq!(
        serde_json::to_string(&sessions_only).expect("a watch writes"),
        r#"{"Watch":{"recent":0}}"#,
        "a watch naming no groups says none"
    );
    assert!(
        serde_json::from_str::<Request>(r#"{"Watch":{"groups":[]}}"#).is_err(),
        "a pattern is one string, never a list"
    );
}

// A watch says whether it asks for messages alone by a word of its
// own, read and written back as it was asked, so a node that passes
// the ask on asks the same. A watch that says the word as false
// asks what one that leaves it out does, and is written without it,
// as every watch was before the word.
#[test]
fn a_watch_says_it_asks_for_messages_alone_and_leaves_the_word_out_otherwise() {
    let read = |said: &str| serde_json::from_str::<Request>(said).expect("a watch reads");
    let written = |watch: &Request| serde_json::to_string(watch).expect("a watch writes");
    let alone = r#"{"Watch":{"groups":">","recent":32,"messages_only":true}}"#;
    let sessions_too = r#"{"Watch":{"groups":">","recent":32}}"#;
    assert_eq!(written(&read(alone)), alone, "the word is kept as asked");
    assert_ne!(read(alone), read(sessions_too), "and asks another watch");
    let said_false = r#"{"Watch":{"groups":">","recent":32,"messages_only":false}}"#;
    for said in [sessions_too, said_false] {
        assert_eq!(read(said), read(sessions_too), "{said}");
        assert_eq!(written(&read(said)), sessions_too, "{said}");
    }
}
