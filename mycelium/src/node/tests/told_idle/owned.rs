//! An idle lane's owner that didn't start it is offered no end its
//! node refuses. A node ends a hold by its id for the cell its book
//! names the starter and for no other session, so the notice offers
//! that door to the starter alone: an owner the start named, where it
//! is another cell, is told the lane ends only itself.

use super::*;

/// The words of each finding of idle lanes `store` holds for the
/// cell `address`.
fn told_to(store: &Memory, address: &str) -> Vec<String> {
    let peer = format!("peer.{}", address.to_ascii_lowercase());
    let told = store.message_ids(0).into_iter();
    told.filter_map(|id| store.message(&id))
        .filter_map(|body| mesh::message(&body))
        .filter(|told| told.groups.iter().any(|group| group.as_str() == peer))
        .map(|told| told.text)
        .filter(|text| text.contains("sat idle"))
        .collect()
}

#[tokio::test]
async fn an_owner_that_didnt_start_an_idle_lane_is_told_it_ends_only_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().as_millisecond();
    // Skiff's book says OAR001 started the lane, and named OWN001 its
    // owner; both run here.
    let start = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                       "owner": "OWN001", "machine": "tern", "held": "5e551011"});
    fs::write(dir.path().join("starts.jsonl"), format!("{start}\n")).expect("a book");
    let store = Memory::default();
    for (session, address) in [("s-oar", "OAR001"), ("s-own", "OWN001")] {
        let stands = json!({"session": session, "addresses": [address], "groups": [],
                            "busy": false, "state": "listening",
                            "at": jiff::Timestamp::now().to_string()});
        store.start_here(session, stands, true);
    }
    lane_idle(&store, 45);
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir.path(), store.clone(), None, processes);
    skiff.held = dir.path().join("held");
    skiff.read_sessions();

    skiff.tell_idle();

    let starters = told_to(&store, "OAR001");
    assert_eq!(starters.len(), 1, "its starter is told of it: {starters:?}");
    assert_eq!(
        lane_line(&starters[0]),
        "- LANE01 on tern, held 5e551011, idle 45 min, titled \"untitled\"",
        "by its hold, which its starter ends from here"
    );
    assert!(
        !starters[0].contains("holds self end"),
        "and is sent to no other door: {}",
        starters[0]
    );
    let owners = told_to(&store, "OWN001");
    assert_eq!(owners.len(), 1, "its owner is told of it: {owners:?}");
    assert_eq!(
        lane_line(&owners[0]),
        "- LANE01 on tern, held 5e551011, idle 45 min, titled \"untitled\", which ends only \
         itself",
        "an end by its hold is refused a cell that didn't start it"
    );
    assert!(
        owners[0].contains("by asking it to run `mycelium holds self end`"),
        "so its owner is told the door that opens: {}",
        owners[0]
    );
}
