//! The cases of what a daemon reads of its watches' paces: the
//! shortest a kind in a place is told at, and none where one of its
//! watches is told at once.

use super::*;

#[test]
fn a_daemon_reads_the_shortest_pace_the_watches_of_a_kind_in_a_place_are_told_at() {
    let (shared, mut client, _folder) = served("paces", Box::new(|_| None));
    let paced = || shared.told_every("summary", "agents");
    assert_eq!(paced(), None, "nothing watches it yet");
    let home = json!({"id": "home", "ask": "watch", "kind": "summary", "place": "agents",
        "every": 10_000});
    client.ask(&home);
    assert_eq!(
        paced(),
        Some(Duration::from_secs(10)),
        "one paced watch of it is told ten seconds apart"
    );
    assert_eq!(
        (
            shared.told_every("summary", "tides"),
            shared.told_every("row", "agents")
        ),
        (None, None),
        "which says nothing of another place or another kind"
    );
    client.ask(&json!({"id": "all", "ask": "watch", "kind": "summary", "every": 4_000}));
    assert_eq!(
        paced(),
        Some(Duration::from_secs(4)),
        "a watch of every place counts, and the shortest pace is the one said"
    );
    client.ask(&json!({"id": "all", "ask": "unwatch"}));
    assert_eq!(paced(), Some(Duration::from_secs(10)), "until it ends");
    client.ask(&json!({"id": "key", "ask": "watch", "keys": ["summary:agents"]}));
    assert_eq!(
        paced(),
        Some(Duration::from_secs(10)),
        "a watch by key names no kind, so it is not among them"
    );
    let mut open = home.clone();
    open.as_object_mut().expect("an object").remove("every");
    client.send(&open);
    // Asks are answered in turn, so once this is, the watch is kept on.
    client.ask(&json!({"id": "kept", "ask": "health"}));
    assert_eq!(
        paced(),
        None,
        "and a watch told at once leaves no pace to make by"
    );
}
