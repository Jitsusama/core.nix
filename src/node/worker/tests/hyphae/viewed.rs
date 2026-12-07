//! A quest's open view, read through the worker socket by a session
//! in a hold, as any read of the quests is, with who works on it;
//! asked of the machine the room hangs from where it hangs from one,
//! whether or not its own index holds the quest, and remembered as
//! no quest read elsewhere. A strict hold and a process in no hold
//! are refused it.

use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use super::super::beside::{carry, maker_said_given, shares_in};
use super::super::far::{
    OSPREY, SKIFF, asking, dialled, handed, hanging, heard, read_of, record_of, said,
};
use super::super::reads::{client_of, room_below};
use super::{KESTRL, PLAN, answered, sharing, write};
use crate::node::Shared;
use crate::node::tests::P4242;
use crate::store::Store;
use crate::store::memory::Memory;

/// The quest each session the room's node knows says it works on.
const HELD: &str = "QEST-20261106-KP0L6A";

/// Skiff as a room that hangs from no machine, its node sharing a
/// store that holds kestrel's quest with a plan that leaves one item
/// open: the asking process below `program`, or in no hold.
fn roomed(dir: &Path, said: &str, program: Option<u32>) -> Shared<Memory> {
    let store = dir.join("quests");
    let readme = "---\nstatus: active\n---\n# Teach Kestrel to Hover\n";
    write(&store, &format!("{KESTRL}/README.md"), readme);
    write(
        &store,
        &format!("{KESTRL}/{PLAN}"),
        "- [x] lift\n- [ ] hold\n",
    );
    write(&store, &format!("{HELD}/README.md"), "# Mycelium\n");
    sharing(room_below(dir, Some(said), program), &store)
}

/// The ask for the open view of `quest`.
fn view_of(quest: &str) -> Value {
    json!({"Hyphae": {"quest": quest, "document": "open"}})
}

/// The items `answer`'s open view says the plan leaves open.
fn open_items(answer: &Value) -> Value {
    answer["Ok"]["Hypha"]["document"]["Open"]["documents"][1]["items"].clone()
}

// Joel, 6 December: "any cell ... get information it needs ... without
// having direct file access". A session on a room read a quest only
// where its room was given it, and then each document whole.
#[tokio::test]
async fn a_session_in_a_hold_reads_a_quests_open_view_and_who_works_on_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = roomed(dir.path(), "\"fence\"", Some(P4242));
    let view = answered(&room, view_of(KESTRL)).await;
    assert_eq!(
        open_items(&view),
        json!([{"line": 2, "heading": null, "text": "- [ ] hold", "cut": false}]),
        "it reads what the quest leaves open: {view}"
    );
    assert_eq!(view["Ok"]["Hypha"]["record"]["id"], json!(KESTRL));
    assert_eq!(
        view["Ok"]["Hypha"]["document"]["Open"]["holders"],
        json!([]),
        "no session the node knows works on it"
    );
    // The sessions the node knows work on a quest are named with it.
    let held = answered(&room, view_of(HELD)).await;
    let holders = held["Ok"]["Hypha"]["document"]["Open"]["holders"].clone();
    let named: Vec<(&str, &str)> = (holders.as_array().into_iter().flatten())
        .filter_map(|holder| Some((holder["address"].as_str()?, holder["machine"].as_str()?)))
        .collect();
    assert_eq!(
        named,
        [("4UHC5Q", "skiff"), ("FAR001", "tern"), ("OTHER1", "skiff")],
        "each by its address and machine: {held}"
    );
}

/// Has `room`'s node hear of a session at `address` on `machine` that
/// works on `quest` and says `more` of itself.
fn working(room: &Shared<Memory>, (address, machine): (&str, &str), quest: &str, more: &Value) {
    let session = address.to_ascii_lowercase();
    let mut presence = json!({
        "session": session,
        "addresses": [address],
        "quest": quest,
        "at": "2026-12-07T01:00:00Z",
    });
    for (key, said) in more.as_object().into_iter().flatten() {
        presence[key] = said.clone();
    }
    (room.store)
        .put_presence(&session, machine, &presence)
        .expect("a session the node hears of");
}

// Who works on a quest is said with how each stands: those that run
// before those ended, then by address; a time only where one is said;
// when its last turn ended, never when it was last heard; none whose
// address is shaped like a token; and 64 at most.
#[tokio::test]
async fn holders_are_said_as_they_stand_running_first_and_no_more_than_the_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = roomed(dir.path(), "\"fence\"", Some(P4242));
    let turns = json!({"turns": {"last": {"at": "2026-12-07T00:58:30Z"}}});
    // A time is said as this node reads it, never as it was written.
    let busy = json!({"busy": true, "since": "2026-12-07T00:59:00+00:00", "usage": turns});
    working(&room, ("7WRKR1", "tern"), KESTRL, &busy);
    working(
        &room,
        ("5IDLE1", "wren"),
        KESTRL,
        &json!({"since": "a while ago"}),
    );
    working(
        &room,
        ("0AAAA1", "wren"),
        KESTRL,
        &json!({"state": "parked"}),
    );
    let keyed = format!("kes_{}", "a1B2c3".repeat(6));
    working(&room, (&keyed, "wren"), KESTRL, &json!({}));
    working(
        &room,
        ("7WRKR2 works too, it says", "wren"),
        KESTRL,
        &json!({}),
    );
    room.read_sessions();
    let view = answered(&room, view_of(KESTRL)).await;
    assert_eq!(
        view["Ok"]["Hypha"]["document"]["Open"]["holders"],
        json!([
            {"address": "5IDLE1", "machine": "wren", "state": "idle",
             "since": null, "last_turn": null},
            {"address": "7WRKR1", "machine": "tern", "state": "busy",
             "since": "2026-12-07T00:59:00Z", "last_turn": "2026-12-07T00:58:30Z"},
            {"address": "0AAAA1", "machine": "wren", "state": "ended",
             "since": null, "last_turn": null},
        ]),
        "each as it stands, and none whose address is no address: {view}"
    );
    assert_eq!(
        view["Ok"]["Hypha"]["document"]["Open"]["more"],
        json!(false)
    );

    for at in 0..62 {
        working(&room, (&format!("A{at:05}"), "tern"), HELD, &json!({}));
    }
    room.read_sessions();
    let held = answered(&room, view_of(HELD)).await;
    let open = &held["Ok"]["Hypha"]["document"]["Open"];
    assert_eq!(
        (open["holders"].as_array().map(Vec::len), &open["more"]),
        (Some(64), &json!(true)),
        "the most of 65, and the view says more stands open: {held}"
    );
}

// Our council 000101: a view went every way a document does, so a
// room beside answered one where the lender couldn't, from a copy
// that may be old and of its own sessions alone, and whatever came
// back under the view's word was handed on.
#[tokio::test]
async fn a_view_is_taken_of_the_lender_alone_and_only_where_it_is_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut room = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", SKIFF);
    room.shares = Some(Arc::new(places));
    let mut osprey = dialled(&room, &carry("osprey")).await;
    let mut tern = dialled(&room, &carry("tern")).await;
    let asked_of = "a quest's open view is asked of osprey, the machine this node hangs from, \
                    which holds the quest whole and knows who works on it";

    // Osprey can't answer now, and tern, beside it, is asked nothing.
    let mut read = asking(&room, view_of(SKIFF));
    let asked = handed(&mut osprey.0, &mut read).await;
    let cant = "osprey's node gave no answer for the quest; ask again";
    let reply = json!({"ask": asked["ask"], "reply": {"Err": cant}});
    said(&mut osprey.1, &reply).await;
    let refused = tokio::select! {
        refused = &mut read => refused.expect("the reader's run"),
        asked = heard(&mut tern.0) => panic!("a room beside is asked for no view: {asked}"),
    };
    assert_eq!(refused, json!({"Err": format!("{asked_of}: {cant}")}));

    // What osprey answers a view's word with is taken only as a view.
    let mut read = asking(&room, view_of(SKIFF));
    let asked = handed(&mut osprey.0, &mut read).await;
    let wordy = json!({"Ok": {"Hypha": {
        "record": record_of(SKIFF), "document": {"Said": "a document's own words"},
    }}});
    said(&mut osprey.1, &json!({"ask": asked["ask"], "reply": wordy})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!("{asked_of}: osprey answered no view of the quest")}),
        "a document's words are handed to nobody as a view"
    );

    // Nor is a record beside why a document is kept, which no view
    // comes to within its bounds (our council 000102).
    let mut read = asking(&room, view_of(SKIFF));
    let asked = handed(&mut osprey.0, &mut read).await;
    let long = json!({"Ok": {"Hypha": {"record": record_of(SKIFF), "document": {"Kept": "Long"}}}});
    said(&mut osprey.1, &json!({"ask": asked["ask"], "reply": long})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!("{asked_of}: osprey answered no view of the quest")}),
        "nor is a record beside why a document is kept"
    );
}

// The log names which hold read whose view, and nothing of it.
#[test]
fn the_log_says_which_hold_read_whose_open_view() {
    let one = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .expect("a runtime");
    one.block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let room = roomed(dir.path(), "\"fence\"", Some(P4242));
        let (answers, mut answer) = tokio::sync::mpsc::unbounded_channel();
        let mut client = client_of(&room);
        std::thread::spawn(move || {
            let _ = answers.send(client.ask(&view_of(KESTRL)));
        });
        let view = answer.recv().await.expect("an answer");
        assert!(view["Ok"].is_object(), "the view is answered: {view}");
        // The runtime's one blocking thread read the store and said so.
        let said = tokio::task::spawn_blocking(crate::lines::said)
            .await
            .expect("its lines");
        let line = format!(
            "mycelium: the worker's session in 5e551011 asked for {KESTRL}'s open view, \
             which was sent"
        );
        assert!(said.contains(&line), "who asked, and for what: {said:?}");
    });
}

// A room's own copy of a quest may be old, and its node knows only its
// own sessions: the machine it hangs from holds the quest whole and
// knows who works on it.
#[tokio::test]
async fn a_room_that_hangs_from_a_machine_asks_it_for_a_view_of_a_quest_it_holds_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = hanging(dir.path(), "\"fence\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&room, &carry).await;

    let mut read = asking(&room, view_of(SKIFF));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        asked,
        json!({"ask": 0, "asked": {"Hypha": {
            "quest": SKIFF, "document": "open", "by": "the worker's session in 5e551011",
        }}}),
        "the view's word, of a quest the room's own index holds"
    );
    let open = json!({"summary": null, "documents": [], "holders": [
        {"address": "7WRKR1", "machine": "tern", "state": "busy", "since": null,
         "last_turn": null},
    ], "home": false, "more": false});
    let answer = json!({"Ok": {"Hypha": {
        "record": record_of(SKIFF), "document": {"Open": open},
    }}});
    said(&mut writing, &json!({"ask": 0, "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer),
        "read as osprey said it, and said to be osprey's"
    );

    // What osprey refuses is said as what came of asking it for a view.
    let mut read = asking(&room, view_of(SKIFF));
    let asked = handed(&mut lines, &mut read).await;
    let refusal = json!({"Err": "osprey is too old to answer a view"});
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": refusal}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": "a quest's open view is asked of osprey, the machine this node hangs \
                       from, which holds the quest whole and knows who works on it: osprey is \
                       too old to answer a view"}),
    );

    // A view is asked of every quest in turn by a reader that lists
    // what stands open, so none it reads is remembered as a quest read
    // elsewhere, which would turn out what a session read by name.
    let mut read = asking(&room, view_of(OSPREY));
    let asked = handed(&mut lines, &mut read).await;
    // As a node answers a view of a quest kept home: its id alone,
    // with the key this node knows its lender's answer by.
    let record = json!({
        "id": OSPREY, "key": format!("hypha:{OSPREY}"), "kind": "hypha", "documents": [],
    });
    let answer = json!({"Ok": {"Hypha": {
        "record": record, "document": {"Open": {"home": true}},
    }}});
    said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert!(read.await.expect("the reader's run")["Ok"].is_object());
    let index = answered(&room, json!({"Hyphae": {}})).await;
    let page = &index["Ok"]["Hyphae"];
    assert!(
        page["records"].is_array() && page.get("elsewhere").is_none(),
        "a view read of osprey's quest is listed as none read elsewhere: {index}"
    );
}

// HBZALA 50648724: a process below any hold is judged by that hold,
// so a strict one is refused a view as it is everything, with no
// look at the store; and a process in no hold is refused it too,
// since nothing yet tells one from a process that left a strict hold
// behind (our council 000099).
#[tokio::test]
async fn a_strict_hold_and_a_process_in_no_hold_are_refused_a_view() {
    let strict = tempfile::tempdir().expect("a temporary folder");
    let room = roomed(strict.path(), "\"strict\"", Some(P4242));
    let refused = answered(&room, view_of(KESTRL)).await;
    assert!(
        (refused["Err"].as_str()).is_some_and(|why| why.contains("runs in the strict fence")),
        "a strict hold reads no view: {refused}"
    );
    assert!(
        room.hyphae.records().is_empty(),
        "nor is the store looked at for it"
    );

    let none = tempfile::tempdir().expect("a temporary folder");
    let room = roomed(none.path(), "\"fence\"", None);
    let refused = answered(&room, view_of(KESTRL)).await;
    assert_eq!(
        refused,
        json!({"Err": "this process runs in no hold here"}),
        "a process in no hold reads no view"
    );
    assert!(room.hyphae.records().is_empty(), "nor is the store read");
}
