//! What a room counts a lane from the room beside it toward: that
//! room's relays alone, where the link's key proved the relay and the
//! end holding this node's claim on that room asks, and the agents no
//! cell is charged for otherwise.

use super::beside::{a_room, skiff_beside_rooms, sprouts};
use super::*;
use crate::node::starts::CELL_AN_HOUR;

/// The start skiff's sprout sends tern, as its link hands one on.
async fn sent_to_tern() -> Start {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = skiff_beside_rooms(dir.path());
    let sent = skiff.asks.starting_as("tern", "7e7e7e7e");
    let asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
    sprouts(&skiff, asked).await.expect("it sprouts on tern");
    sent.lock().expect("what tern was asked")[0].clone()
}

/// Where the room [`a_room`] makes in `far` keeps its book of starts.
fn book_in(far: &Path) -> PathBuf {
    far.join("mycelium").join("starts.jsonl")
}

/// Fills the book of the room to be made in `far` with a cell's whole
/// number of starts in the last minute by agents no cell is charged
/// for, each as `more` says besides.
fn hour_spent(far: &Path, more: &Value) {
    let book = book_in(far);
    fs::create_dir_all(book.parent().expect("its folder")).expect("its folder");
    let at = jiff::Timestamp::now().as_millisecond() - 60_000;
    let mut line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": null,
                          "program": "pi", "machine": "tern", "held": "h"});
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    let lines = format!("{line}\n").repeat(CELL_AN_HOUR);
    fs::write(book, lines).expect("its book");
}

/// The newest line of the book of the room in `far`.
fn newest_booked(far: &Path) -> Value {
    let lines = fs::read_to_string(book_in(far)).expect("its book");
    serde_json::from_str(lines.lines().last().expect("a line")).expect("JSON")
}

/// Stands the link's end that asks `room`, made in `far` by
/// [`a_room`] with that end as process 31, as holding the node's
/// claim on `machine`, as the end of the link `machine` dialled does
/// while it runs: the claim's file open and locked whole, under a
/// state folder in `far` that the node is made to say it keeps.
fn ends_link_with(room: &mut Shared<Memory>, far: &Path, machine: &str) {
    use std::os::unix::fs::MetadataExt;
    let state = far.join("state");
    let mut keeps = (*room.keeps).clone().expect("it says its folders");
    keeps.state.clone_from(&state);
    room.keeps = Arc::new(Ok(keeps));
    let claims = state.join("claims");
    fs::create_dir_all(&claims).expect("the claims' folder is made");
    let claim = claims.join(format!("{machine}.lock"));
    fs::write(&claim, "").expect("the claim's file is made");
    let process = far.join("proc").join("31");
    for folder in ["fd", "fdinfo"] {
        fs::create_dir_all(process.join(folder)).expect("its folder is made");
    }
    let numbered = fs::metadata(&claim).expect("the claim is read").ino();
    std::os::unix::fs::symlink(&claim, process.join("fd").join(machine)).expect("it is open");
    fs::write(
        process.join("fdinfo").join(machine),
        format!(
            "pos:\t0\nflags:\t0100001\nmnt_id:\t29\nino:\t{numbered}\n\
             lock:\t1: FLOCK  ADVISORY  WRITE 31 00:1d:{numbered} 0 EOF\n"
        ),
    )
    .expect("its lock is written");
}

/// What the room in `far`, whose shared hour others spent, answers
/// `start` relayed from skiff over a link its key proved, once
/// `stood` has made the room what the case asks: its refusal, and
/// how its book keeps the line.
async fn refused_with_the_rest(
    far: &Path,
    start: Start,
    stood: impl FnOnce(&mut Shared<Memory>),
) -> (String, Value) {
    hour_spent(far, &json!({}));
    let (mut tern, _given, _cut) = a_room(far, "tern");
    stood(&mut tern);
    // It names a folder, so held strict it may still begin.
    let folder = far.join("worker").join("src");
    fs::create_dir_all(&folder).expect("a folder of the sessions'");
    let named = Start {
        folder: Some(folder),
        ..start
    };
    let refused = tern
        .relayed_over("skiff", named, true)
        .await
        .expect_err("the shared hour is spent");
    (refused, newest_booked(far))
}

// Our read of 7 December 2026 for the third word: a room counted a
// lane from the room beside it toward the agents no cell is charged
// for, one number shared by every room's relays and every agent here
// no session claims, so one busy room spent the hour of all the rest.
// A relay the link's key proved, asked by the link's own end, is
// booked so and counted beside that room's relays alone. Since our
// council 000130 the end that asks is told by the claim it holds on
// skiff, not by its word.
#[tokio::test]
async fn a_room_counts_a_lane_from_beside_it_toward_that_rooms_relays_alone() {
    let start = sent_to_tern().await;
    let far = tempfile::tempdir().expect("a temporary folder");
    // Others spent the hour of the agents no cell is charged for.
    hour_spent(far.path(), &json!({}));
    let (mut tern, _given, _cut) = a_room(far.path(), "tern");
    ends_link_with(&mut tern, far.path(), "skiff");
    match tern.relayed_over("skiff", start.clone(), true).await {
        Ok(Response::Started(started)) => assert_eq!(started.machine, "tern"),
        other => panic!("skiff's lane has room of its own: {other:?}"),
    }
    let line = newest_booked(far.path());
    assert_eq!(
        (&line["relayed_from"], &line["relay_proven"]),
        (&json!("skiff"), &json!(true)),
        "booked as a relay its key proved: {line}"
    );

    // And skiff's own hour, once spent, is said as skiff's.
    let far = tempfile::tempdir().expect("a temporary folder");
    hour_spent(
        far.path(),
        &json!({"relayed_from": "skiff", "relay_proven": true}),
    );
    let (mut tern, _given, _cut) = a_room(far.path(), "tern");
    ends_link_with(&mut tern, far.path(), "skiff");
    let refused = tern
        .relayed_over("skiff", start, true)
        .await
        .expect_err("skiff's hour is spent");
    assert!(
        refused.contains(&format!(
            "agents of no known cell relayed from skiff started {CELL_AN_HOUR} sessions"
        )),
        "naming the room whose relays they were: {refused}"
    );
}

// HBZALA, 8 December 2026: a link's end that asks over a link no key
// proved names a room nothing vouches for, and an asker that is no
// link's end could say a key proved its own relay, so neither start
// gets a number of its own: each is counted with the agents no cell
// is charged for, and booked as no proven relay.
#[tokio::test]
async fn a_relay_unproven_or_asked_by_no_links_end_counts_with_the_rest() {
    let start = sent_to_tern().await;
    for (proven, ends_a_link) in [(false, true), (true, false)] {
        let far = tempfile::tempdir().expect("a temporary folder");
        hour_spent(far.path(), &json!({}));
        let (mut tern, _given, _cut) = a_room(far.path(), "tern");
        // Its asker holds skiff's claim either way.
        ends_link_with(&mut tern, far.path(), "skiff");
        if !ends_a_link {
            // When its asker started can't be read, so it speaks as
            // no link's end.
            tern.client_started = None;
        }
        // It names a folder, so held strict it may still begin.
        let folder = far.path().join("worker").join("src");
        fs::create_dir_all(&folder).expect("a folder of the sessions'");
        let named = Start {
            folder: Some(folder),
            ..start.clone()
        };
        let refused = tern
            .relayed_over("skiff", named, proven)
            .await
            .expect_err("the shared hour is spent");
        assert!(
            refused.contains(&format!(
                "agents of no known cell started {CELL_AN_HOUR} sessions"
            )),
            "proven {proven}, a link's end {ends_a_link}, counted with the rest: {refused}"
        );
        let line = newest_booked(far.path());
        assert_eq!(
            (&line["relayed_from"], &line["relay_proven"]),
            (&json!("skiff"), &Value::Null),
            "and booked as no relay a key proved: {line}"
        );
    }
}

// Our council 000130, 8 December 2026: an asker that spoke as a
// link's end named the machine its relay came from, and each name it
// said bought a cell's number of its own, up to the node's whole
// hour. Only the end holding this node's claim on a machine relays
// as that machine: any other is counted with the agents no cell is
// charged for, and booked as no relay a key proved.
#[tokio::test]
async fn a_links_end_holding_no_claim_on_the_machine_it_names_counts_with_the_rest() {
    let start = sent_to_tern().await;
    let far = tempfile::tempdir().expect("a temporary folder");
    // It ends wren's link, and says skiff relayed the start, whose
    // claim stands too, held by its own link's end and not by this.
    let stood = |tern: &mut Shared<Memory>| {
        ends_link_with(tern, far.path(), "wren");
        let skiffs = far.path().join("state").join("claims").join("skiff.lock");
        fs::write(skiffs, "").expect("skiff's claim is made");
    };
    let (refused, line) = refused_with_the_rest(far.path(), start, stood).await;
    assert!(
        refused.contains(&format!(
            "agents of no known cell started {CELL_AN_HOUR} sessions"
        )),
        "a name its asker holds no claim on buys no hour: {refused}"
    );
    assert_eq!(
        (&line["relayed_from"], &line["relay_proven"]),
        (&json!("skiff"), &Value::Null),
        "and booked as no relay a key proved: {line}"
    );
}

// The same council: where sessions run as the node's own account a
// process of theirs that nothing marks could take a claim no link
// holds, so a claim held tells the machine only where they run as an
// account of their own.
#[tokio::test]
async fn a_claim_held_buys_no_hour_where_sessions_run_as_the_nodes_account() {
    let start = sent_to_tern().await;
    let far = tempfile::tempdir().expect("a temporary folder");
    let stood = |tern: &mut Shared<Memory>| {
        ends_link_with(tern, far.path(), "skiff");
        tern.starts_apart = false;
    };
    let (refused, line) = refused_with_the_rest(far.path(), start, stood).await;
    assert!(
        refused.contains(&format!(
            "agents of no known cell started {CELL_AN_HOUR} sessions"
        )),
        "a claim any session could take buys no hour: {refused}"
    );
    assert_eq!(
        (&line["relayed_from"], &line["relay_proven"]),
        (&json!("skiff"), &Value::Null),
        "and booked as no relay a key proved: {line}"
    );
}
