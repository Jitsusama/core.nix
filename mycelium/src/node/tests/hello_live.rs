//! The tests of what hello names among the fields that change while a
//! record lives: a reader that keeps a record by its lasting words
//! keys nothing on these, and one hello leaves out is kept stale.

use super::*;

#[tokio::test]
async fn hello_names_what_a_nodes_book_says_among_what_changes_while_a_record_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let (_client, hello) = Speaking::hello(&socket).await;
    // A start's line is kept once its holder answers, which may be
    // after its session is first judged, and is let go later, so
    // what the book names comes to a living record and leaves one.
    let named = |kind: &str, fields: &[&str]| {
        let live = hello["kinds"][kind]["live"].as_array();
        live.is_some_and(|live| fields.iter().all(|field| live.contains(&json!(field))))
    };
    assert!(
        named("cell", &["started_by", "started_by_from", "made_by"])
            && named("session", &["started_by", "owner", "starter_quest"])
            && named("session", &["made_by", "asked_by"])
            && named("cell", &["asked_by"]),
        "in a cell's record and in its session's: {hello}"
    );
}

// What a holder counts of the terminals joined to it moves as
// windows join and leave, so a reader keys nothing lasting on it.
#[tokio::test]
async fn hello_names_what_a_holder_counts_joined_among_what_changes_while_a_record_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let (_client, hello) = Speaking::hello(&socket).await;
    for kind in ["cell", "session"] {
        let live = hello["kinds"][kind]["live"].as_array();
        let live = live.expect("its live fields");
        assert!(
            ["joined", "unjoined_since"].map(|field| live.contains(&json!(field))) == [true; 2],
            "in a {kind}'s record: {hello}"
        );
    }
}

/// What the node of skiff at `socket` says as it is greeted.
async fn greeted(socket: &Path) -> Value {
    let store = Memory::default();
    let (_stop, _node) = alone(&store, "skiff", socket);
    let (_client, hello) = Speaking::hello(socket).await;
    hello
}

// A session states its mission anew as its work moves past it, and
// its node judges each stating into its record. A cell's record
// named that among what changes and its session's did not, so a
// reader that keeps a session's record by its lasting words kept
// the mission it first read.
#[tokio::test]
async fn hello_names_a_mission_among_what_changes_while_a_record_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = greeted(&dir.path().join("skiff").join("work.sock")).await;
    for kind in ["cell", "session"] {
        let live = hello["kinds"][kind]["live"].as_array();
        let live = live.expect("its live fields");
        assert!(
            live.contains(&json!("mission")),
            "a {kind}'s record changes as its mission is stated anew, and hello names no \
             `mission` among what changes in one: {hello}"
        );
    }
}

// A network is given a title or loses it, its lead is named anew or
// leaves it, and builders come to its machines and go, while it
// stays the network it was. A reader that keeps a network's record
// by its lasting words kept the lead it first read.
#[tokio::test]
async fn hello_names_who_leads_a_network_among_what_changes_while_a_record_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = greeted(&dir.path().join("skiff").join("work.sock")).await;
    let live = hello["kinds"]["network"]["live"].as_array();
    let live = live.expect("its live fields");
    for field in ["title_by", "lead", "lead_by", "builders"] {
        assert!(
            live.contains(&json!(field)),
            "a network's record changes as its `{field}` does, and hello names none \
             among what changes in one: {hello}"
        );
    }
}

// A later press on a change is on another showing, and one that names
// none takes the word away, so a reader that keeps a bidding's record
// by its lasting words keys nothing on it.
#[tokio::test]
async fn hello_names_a_biddings_showing_among_what_changes_while_a_record_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = greeted(&dir.path().join("skiff").join("work.sock")).await;
    let live = hello["kinds"]["bidding"]["live"].as_array();
    let live = live.expect("its live fields");
    assert!(
        live.contains(&json!("showing")),
        "a bidding's record changes as its showing does, and hello names none among what \
         changes in one: {hello}"
    );
}

// What a cell is answered by comes as its session asks, moves as one
// ask is raised over another and goes as it is answered, so a reader
// that keeps a cell's record by its lasting words keys nothing on it.
#[tokio::test]
async fn hello_names_what_a_cell_is_answered_by_among_what_changes_while_a_record_lives() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = greeted(&dir.path().join("skiff").join("work.sock")).await;
    let live = hello["kinds"]["cell"]["live"].as_array();
    let live = live.expect("its live fields");
    for field in ["want", "raised", "choices", "other"] {
        assert!(
            live.contains(&json!(field)),
            "a cell's record changes as its session's ask does, and hello names no \
             `{field}` among what changes in one: {hello}"
        );
    }
}
