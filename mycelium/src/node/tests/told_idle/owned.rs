//! An idle lane's owner that didn't start it is offered no end its
//! node refuses. A node ends a hold by its id for the session that
//! runs in it and for the cell its book names the starter, and for no
//! other, so the notice offers that door to the starter alone: an
//! owner the start named, where it is another cell, is told the lane
//! ends only itself.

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

/// Skiff's node over `dir`, its book the one line `start`, with
/// LANE01 idle 45 minutes on tern and OAR001 and OWN001 running here
/// in `store`: its sessions not yet read, and no cell told.
fn skiff_booking(dir: &Path, store: &Memory, start: &Value) -> Shared<Memory> {
    fs::write(dir.join("starts.jsonl"), format!("{start}\n")).expect("a book");
    for (session, address) in [("s-oar", "OAR001"), ("s-own", "OWN001")] {
        let stands = json!({"session": session, "addresses": [address], "groups": [],
                            "busy": false, "state": "listening",
                            "at": jiff::Timestamp::now().to_string()});
        store.start_here(session, stands, true);
    }
    lane_idle(store, 45);
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.held = dir.join("held");
    skiff
}

/// How a notice `told` a cell ends on what to do of its lanes.
fn closing(told: &str) -> &str {
    told.lines().last().unwrap_or(told)
}

// A notice closes on the doors its own lanes open. An owner whose
// every lane ends only itself was told, first, to end each with
// `mycelium holds HELD end`, the end its node refuses it, beside
// the hold's id.
#[tokio::test]
async fn a_cell_whose_every_lane_ends_only_itself_is_told_no_end_by_a_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().as_millisecond();
    let start = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                       "owner": "OWN001", "machine": "tern", "held": "5e551011"});
    let store = Memory::default();
    let skiff = skiff_booking(dir.path(), &store, &start);
    skiff.read_sessions();

    skiff.tell_idle();

    let owners = told_to(&store, "OWN001");
    assert_eq!(owners.len(), 1, "its owner is told of it: {owners:?}");
    assert_eq!(
        closing(&owners[0]),
        "Give each work, or end it by asking it to run `mycelium holds self end`. Each is \
         told once until it runs a turn and goes idle again.",
        "its owner is told the one door that opens"
    );
    let starters = told_to(&store, "OAR001");
    assert_eq!(starters.len(), 1, "its starter is told of it: {starters:?}");
    assert_eq!(
        closing(&starters[0]),
        "Give each work, or end it with `mycelium holds HELD end`. Each is told once until \
         it runs a turn and goes idle again.",
        "and its starter the end by its hold, as before"
    );
}

// A node judges an end by the one address its asker's presence
// lists first. A starter renamed keeps the address the book names
// among its others and asks by its new one, so it was told to run
// `mycelium holds HELD end` and refused it as a cell that neither
// runs in the hold nor started it.
#[tokio::test]
async fn a_starter_that_asks_by_another_address_is_told_its_lane_ends_only_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().as_millisecond();
    let start = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                       "machine": "tern", "held": "5e551011"});
    let store = Memory::default();
    let skiff = skiff_booking(dir.path(), &store, &start);
    let renamed = json!({"session": "s-oar", "addresses": ["NEW001", "OAR001"], "groups": [],
                         "busy": false, "state": "listening",
                         "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-oar", renamed, true);
    skiff.read_sessions();

    skiff.tell_idle();

    let starters = told_to(&store, "OAR001");
    assert_eq!(starters.len(), 1, "its starter is told of it: {starters:?}");
    assert_eq!(
        lane_line(&starters[0]),
        "- LANE01 on tern, held 5e551011, idle 45 min, titled \"untitled\", which ends only \
         itself",
        "its end by its hold is refused the address it asks by"
    );
}

// The book says a start landed on tern and names no starter of it,
// as of the person's start, and tern's own book names OAR001. An
// end OAR001 asks here is judged by this book, which refuses it,
// and the lane was told to OAR001 as one its hold ends from here.
#[tokio::test]
async fn a_lane_elsewhere_this_book_names_no_starter_of_is_told_to_end_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now();
    let start = json!({"at": now.as_millisecond(), "by": "Person",
                       "machine": "tern", "held": "5e551011"});
    let store = Memory::default();
    let skiff = skiff_booking(dir.path(), &store, &start);
    let ended = now - jiff::SignedDuration::from_mins(45);
    let mut lane = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                          "state": "idle", "at": now.to_string(),
                          "usage": {"turns": {"last": {"at": ended.to_string()}}}});
    lane[mesh::HELD_AS] = json!("5e551011");
    lane[mesh::STARTED_BY_AS] = json!("OAR001");
    store.start_elsewhere("0e51", "tern", lane);
    skiff.read_sessions();

    skiff.tell_idle();

    let starters = told_to(&store, "OAR001");
    assert_eq!(
        starters.len(),
        1,
        "tern's starter is told of it: {starters:?}"
    );
    assert_eq!(
        lane_line(&starters[0]),
        "- LANE01 on tern, held 5e551011, idle 45 min, titled \"untitled\", which ends only \
         itself",
        "this node's book names no starter to end it for"
    );
}

// The id of a hold this node can't tell from one of its own stays
// unsaid to every cell told, its owner as its starter: an owner is
// told a lane ends only itself, and by no id where its starter is.
#[tokio::test]
async fn an_owner_is_told_by_no_id_of_a_lane_whose_hold_lies_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().as_millisecond();
    let start = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                       "owner": "OWN001", "machine": "tern", "held": "5e551011"});
    let store = Memory::default();
    let skiff = skiff_booking(dir.path(), &store, &start);
    stood_asked::holds(&skiff.held, "5e551011");
    skiff.read_sessions();

    skiff.tell_idle();

    for cell in ["OAR001", "OWN001"] {
        let told = told_to(&store, cell);
        assert_eq!(told.len(), 1, "{cell} is told of it: {told:?}");
        assert_eq!(
            lane_line(&told[0]),
            "- LANE01 on tern, held under an id this node can't tell from a hold of its \
             own, so it isn't repeated, idle 45 min, titled \"untitled\", which ends only \
             itself",
            "{cell} is told it by no id"
        );
        assert!(
            !told[0].contains("5e551011"),
            "and nothing {cell} is told repeats the id: {}",
            told[0]
        );
    }
}

// A lane no cell started is the person's start. Its owner is no
// starter of it, and is told it ends only itself.
#[tokio::test]
async fn the_owner_of_a_lane_no_cell_started_is_told_it_ends_only_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().as_millisecond();
    let start = json!({"at": at, "by": "Person", "owner": "OWN001",
                       "machine": "tern", "held": "5e551011"});
    let store = Memory::default();
    let skiff = skiff_booking(dir.path(), &store, &start);
    skiff.read_sessions();

    skiff.tell_idle();

    assert_eq!(told_to(&store, "OAR001"), [""; 0], "no cell started it");
    let owners = told_to(&store, "OWN001");
    assert_eq!(owners.len(), 1, "its owner is told of it: {owners:?}");
    assert_eq!(
        lane_line(&owners[0]),
        "- LANE01 on tern, held 5e551011, idle 45 min, titled \"untitled\", which ends only \
         itself",
        "an end by its hold is refused a cell that didn't start it"
    );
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
