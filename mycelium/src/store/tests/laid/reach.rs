//! What a laid file may say: no more than its node's socket lets a
//! worker's session say, and all of that.

use super::*;

/// A laid file says no more than its node's socket lets a worker's
/// session say: no pivot, nothing to the whole machine but a hold or
/// its end, no other's message withdrawn, and no word only a node
/// writes. A harness reads the folder itself, so this holds what the
/// node's watchers and links hear of it.
#[test]
fn a_laid_file_says_no_more_than_a_workers_session_may() {
    let (_dir, store, messages, _own) = worker_store();
    hold_here(&store, "s-osprey", "OSPREY01");
    let others = sent_by("GULL0001", 9_000, "j0");
    let beyond = [
        ("a pivot", json!({"intent": "pivot"})),
        ("word to the whole machine", json!({"to": ["#machine"]})),
        (
            "an end said to the whole machine of no hold there",
            json!({"to": ["#machine"], "endsHold": true, "re": others}),
        ),
        ("word to the receptors", json!({"to": ["#outside"]})),
        ("another's message withdrawn", json!({"supersedes": others})),
        ("an omni that is no object", json!({"omni": "words"})),
        (
            "an omni larger than a worker's",
            json!({"omni": {"said": "x".repeat(9 * 1024)}}),
        ),
        (
            "an omni deeper than a worker's",
            json!({"omni": {"a": {"b": {"c": {"d": {"e": {"f": {"g": {"h": {}}}}}}}}}}),
        ),
        ("where a node says it was said", json!({"worker": "tern"})),
        (
            "whom a node says it heard it from",
            json!({"heardFrom": "tern"}),
        ),
        (
            "the realm a node says it crossed from",
            json!({"fromRealm": "home"}),
        ),
        (
            "the realm a node says it is for",
            json!({"forRealm": "home"}),
        ),
        (
            "an intent the mesh has no word for",
            json!({"intent": "note"}),
        ),
        ("targets that are no list", json!({"to": "GULL0001"})),
        (
            "more targets than a worker names",
            json!({"to": vec!["GULL0001"; 65]}),
        ),
        (
            "a target longer than any is",
            json!({"to": ["x".repeat(129)]}),
        ),
    ];
    for (nth, (what, more)) in beyond.iter().enumerate() {
        let id = sent_by("OSPREY01", 8_000, &format!("j{}", nth + 1));
        let mut said = says(&id, "OSPREY01", "word");
        let more = more.as_object().expect("an object").clone();
        said.as_object_mut().expect("an object").extend(more);
        lay(&messages, &id, &said, true);
        assert_eq!(store.message(&id), None, "{what} is no worker's to say");
    }
    assert_eq!(
        store.message_ids(0),
        Vec::<String>::new(),
        "none of them is listed again"
    );
    assert_eq!(
        lines_saying("says a word only a node writes"),
        1,
        "said once for them all"
    );
    assert_eq!(
        lines_saying("carries an omni past a worker's bounds"),
        1,
        "in words that name an omni too, which three of them were refused for"
    );
    within_a_workers_reach(&store, &messages);
}

/// What a worker's session may say is taken from a laid file: word to
/// a peer or a group, a hold, to the whole machine too, and the end of
/// one, word to every quest at once, as many targets and as long as
/// its socket takes, its own message withdrawn, and an omni of a
/// worker's size.
fn within_a_workers_reach(store: &Folders, messages: &Path) {
    let own = sent_by("OSPREY01", 9_500, "jo");
    let within = [
        ("word to a peer", json!({"to": ["GULL0001"]})),
        ("word to a group", json!({"to": ["#harness"]})),
        ("a hold", json!({"intent": "hold"})),
        (
            "a hold to the whole machine",
            json!({"intent": "hold", "to": ["#machine"]}),
        ),
        ("a hold's end", json!({"endsHold": true, "re": own})),
        ("word to every quest at once", json!({"to": ["#quest"]})),
        (
            "as many targets as a worker names",
            json!({"to": vec!["GULL0001"; 64]}),
        ),
        (
            "a target as long as any is",
            json!({"to": ["x".repeat(128)]}),
        ),
        ("its own message withdrawn", json!({"supersedes": own})),
        (
            "an omni of a worker's size",
            json!({"omni": {"said": "words"}}),
        ),
    ];
    for (nth, (what, more)) in within.iter().enumerate() {
        let id = sent_by("OSPREY01", 7_000, &format!("jw{nth}"));
        let mut said = says(&id, "OSPREY01", "word");
        let more = more.as_object().expect("an object").clone();
        said.as_object_mut().expect("an object").extend(more);
        lay(messages, &id, &said, true);
        assert_eq!(
            store.message(&id),
            Some(said),
            "{what} is a worker's to say"
        );
    }
}
