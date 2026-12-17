//! The starts that began a hold, as a node's daemon interface holds
//! them in the `start` kind: named by `hello` with its two fields
//! that move, read from the node's book of starts, and told as the
//! book is.

use super::*;

/// The key the start of [`STARTED`] is listed by.
const KEY: &str = "start:tern/7e4a0b12";

/// What skiff's node holds in the `start` kind, each record by its
/// key, where it holds the kind at all.
fn starts_listed(skiff: &Shared<Memory>) -> Option<BTreeMap<String, Value>> {
    let held = daemon::Holds::records(skiff, "start")?;
    Some(
        held.into_iter()
            .map(|(key, record)| (key, record.value()))
            .collect(),
    )
}

// A reader learns the kinds a node holds from `hello`, and which
// fields of a record move: the kind is named there with `ended` and
// `first_session`, and is the node's own, which no served file may
// take.
#[tokio::test]
async fn hello_names_the_start_kind_with_the_two_fields_that_move() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store) = skiff_that_started(dir.path());

    let kinds = daemon::Holds::kinds(&skiff);
    assert_eq!(
        kinds.get("start"),
        Some(&vec!["ended", "first_session"]),
        "hello names the kind and its two fields that move"
    );
    assert!(
        crate::node::HOLDS.contains(&"start"),
        "and the kind is the node's own, which no served file may take"
    );
}

// A program that began a hold hears what became of it from the
// node's own word, with no ask of every hold: the start the book
// keeps is a record of the kind, and says how its hold ended once
// the book is told.
#[tokio::test]
async fn the_start_kind_lists_a_start_the_book_keeps_and_says_how_its_hold_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store) = skiff_that_started(dir.path());

    let listed = starts_listed(&skiff).expect("the node holds the kind");
    assert_eq!(
        listed.keys().collect::<Vec<_>>(),
        [KEY],
        "the one start its book keeps, by its machine and its hold's id"
    );
    let said = listed.get(KEY).map(|one| {
        [
            one["kind"].clone(),
            one["machine"].clone(),
            one["ended"].clone(),
        ]
    });
    assert_eq!(
        said,
        Some([json!("start"), json!(TERN), Value::Null]),
        "it says its kind and where its hold landed, and no end of a hold that stands"
    );

    let ended = starts::Ended {
        after_ms: 4_000,
        exit: Some(78),
        signal: None,
    };
    skiff.starts.ended(TERN, STARTED, ended);

    let listed = starts_listed(&skiff).expect("the node holds the kind");
    assert_eq!(
        listed.get(KEY).map(|one| one["ended"].clone()),
        Some(json!({"after_ms": 4_000, "exit": 78})),
        "and how its hold ended, once the book is told"
    );
}

// A watch is sent a kind again only as the node says it moved, so a
// kind told of nothing would be read once and never again: the kind
// is told as the book keeps a start that began a hold.
#[tokio::test]
async fn a_watch_of_the_start_kind_is_told_as_the_book_keeps_a_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store) = skiff_that_started(dir.path());

    let watch = daemon::Holds::told(&skiff, "start");
    let Some(watch) = watch else {
        panic!("the node tells a watch of the kind");
    };
    assert_eq!(
        watch.has_changed().ok(),
        Some(false),
        "nothing is told while the book stands as it was"
    );

    began(&skiff, the_persons(), (TERN, ANOTHER));

    assert_eq!(
        watch.has_changed().ok(),
        Some(true),
        "a start kept in the book is told"
    );
}
