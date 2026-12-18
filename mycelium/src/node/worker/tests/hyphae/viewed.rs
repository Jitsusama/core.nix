//! A quest's open view, read through the worker socket by a session
//! in a hold, as any read of the quests is, with who works on it;
//! asked of the machine the worker hangs from where it hangs from one,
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
use super::super::reads::{client_of, worker_below};
use super::{KESTRL, PLAN, answered, sharing, write};
use crate::node::Shared;
use crate::node::tests::P4242;
use crate::store::Store;
use crate::store::memory::Memory;

/// The quest each session the machine's node knows says it works on.
const HELD: &str = "QEST-20261106-KP0L6A";

/// Skiff as a worker that hangs from no machine, its node sharing a store
/// that holds kestrel's quest with a plan that leaves one item open: the
/// asking process below `program`, or in no hold.
fn worker_sharing(dir: &Path, said: &str, program: Option<u32>) -> Shared<Memory> {
    let store = dir.join("quests");
    let readme = "---\nstatus: active\n---\n# Teach Kestrel to Hover\n";
    write(&store, &format!("{KESTRL}/README.md"), readme);
    write(
        &store,
        &format!("{KESTRL}/{PLAN}"),
        "- [x] lift\n- [ ] hold\n",
    );
    write(&store, &format!("{HELD}/README.md"), "# Mycelium\n");
    sharing(worker_below(dir, Some(said), program), &store)
}

/// The ask for the open view of `quest`.
pub(super) fn view_of(quest: &str) -> Value {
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
    let machine = worker_sharing(dir.path(), "\"fence\"", Some(P4242));
    let view = answered(&machine, view_of(KESTRL)).await;
    assert_eq!(
        open_items(&view),
        json!([{"line": 2, "heading": null, "text": "- [ ] hold", "cut": false}]),
        "it reads what the hypha leaves open: {view}"
    );
    assert_eq!(view["Ok"]["Hypha"]["record"]["id"], json!(KESTRL));
    assert_eq!(
        view["Ok"]["Hypha"]["document"]["Open"]["holders"],
        json!([]),
        "no session the node knows works on it"
    );
    // The sessions the node knows work on a quest are named with it.
    let held = answered(&machine, view_of(HELD)).await;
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
fn working(shared: &Shared<Memory>, (address, machine): (&str, &str), quest: &str, more: &Value) {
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
    (shared.store)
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
    let machine = worker_sharing(dir.path(), "\"fence\"", Some(P4242));
    let turns = json!({"turns": {"last": {"at": "2026-12-07T00:58:30Z"}}});
    // A time is said as this node reads it, never as it was written.
    let busy = json!({"busy": true, "since": "2026-12-07T00:59:00+00:00", "usage": turns});
    working(&machine, ("7WRKR1", "tern"), KESTRL, &busy);
    working(
        &machine,
        ("5IDLE1", "wren"),
        KESTRL,
        &json!({"since": "a while ago"}),
    );
    working(
        &machine,
        ("0AAAA1", "wren"),
        KESTRL,
        &json!({"state": "parked"}),
    );
    let keyed = format!("kes_{}", "a1B2c3".repeat(6));
    working(&machine, (&keyed, "wren"), KESTRL, &json!({}));
    working(
        &machine,
        ("7WRKR2 works too, it says", "wren"),
        KESTRL,
        &json!({}),
    );
    machine.read_sessions();
    let view = answered(&machine, view_of(KESTRL)).await;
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
        working(&machine, (&format!("A{at:05}"), "tern"), HELD, &json!({}));
    }
    machine.read_sessions();
    let held = answered(&machine, view_of(HELD)).await;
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
    let mut machine = hanging(dir.path(), "\"fence\"");
    let places = shares_in(dir.path());
    maker_said_given(&places, "tern", SKIFF);
    machine.shares = Some(Arc::new(places));
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let mut tern = dialled(&machine, &carry("tern")).await;
    let asked_of = "a hypha's open view is asked of osprey, the machine this node hangs from, \
                    which holds the hypha whole and knows who works on it";

    // Osprey can't answer now, and tern, beside it, is asked nothing.
    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut osprey.0, &mut read).await;
    let cant = "osprey's node gave no answer for the hypha; ask again";
    let reply = json!({"ask": asked["ask"], "reply": {"Err": cant}});
    said(&mut osprey.1, &reply).await;
    let refused = tokio::select! {
        refused = &mut read => refused.expect("the reader's run"),
        asked = heard(&mut tern.0) => panic!("a room beside is asked for no view: {asked}"),
    };
    assert_eq!(refused, json!({"Err": format!("{asked_of}: {cant}")}));

    // What osprey answers a view's word with is taken only as a view.
    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut osprey.0, &mut read).await;
    let wordy = json!({"Ok": {"Hypha": {
        "record": record_of(SKIFF), "document": {"Said": "a document's own words"},
    }}});
    said(&mut osprey.1, &json!({"ask": asked["ask"], "reply": wordy})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!("{asked_of}: osprey answered no view of the hypha")}),
        "a document's words are handed to nobody as a view"
    );

    // Nor is a record beside why a document is kept, which no view
    // comes to within its bounds (our council 000102).
    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut osprey.0, &mut read).await;
    let long = json!({"Ok": {"Hypha": {"record": record_of(SKIFF), "document": {"Kept": "Long"}}}});
    said(&mut osprey.1, &json!({"ask": asked["ask"], "reply": long})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!("{asked_of}: osprey answered no view of the hypha")}),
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
        let machine = worker_sharing(dir.path(), "\"fence\"", Some(P4242));
        let (answers, mut answer) = tokio::sync::mpsc::unbounded_channel();
        let mut client = client_of(&machine);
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

// A worker's own copy of a quest may be old, and its node knows only its
// own sessions: the machine it hangs from holds the quest whole and
// knows who works on it.
#[tokio::test]
async fn a_worker_machine_that_hangs_from_a_machine_asks_it_for_a_view_of_a_quest_it_holds_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let carry = json!({"Carry": {"machine": "osprey", "reopens": true, "hyphae": true}});
    let (mut lines, mut writing) = dialled(&machine, &carry).await;

    let mut read = asking(&machine, view_of(SKIFF));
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
    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut lines, &mut read).await;
    let refusal = json!({"Err": "osprey is too old to answer a view"});
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": refusal}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": "a hypha's open view is asked of osprey, the machine this node hangs \
                       from, which holds the hypha whole and knows who works on it: osprey is \
                       too old to answer a view"}),
    );

    // A view is asked of every quest in turn by a reader that lists
    // what stands open, so none it reads is remembered as a quest read
    // elsewhere, which would turn out what a session read by name.
    let mut read = asking(&machine, view_of(OSPREY));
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
    let index = answered(&machine, json!({"Hyphae": {}})).await;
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
    let machine = worker_sharing(strict.path(), "\"strict\"", Some(P4242));
    let refused = answered(&machine, view_of(KESTRL)).await;
    assert!(
        (refused["Err"].as_str()).is_some_and(|why| why.contains("runs in the strict fence")),
        "a strict hold reads no view: {refused}"
    );
    assert!(
        machine.hyphae.records().is_empty(),
        "nor is the store looked at for it"
    );

    let none = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_sharing(none.path(), "\"fence\"", None);
    let refused = answered(&machine, view_of(KESTRL)).await;
    assert_eq!(
        refused,
        json!({"Err": "this process runs in no hold here"}),
        "a process in no hold reads no view"
    );
    assert!(machine.hyphae.records().is_empty(), "nor is the store read");
}

/// What a link's end says as it asks to carry its node's asks of
/// `machine`, where it was started with the word that `machine`
/// keeps copies of the quests shared with it.
fn carry_keeping(machine: &str) -> Value {
    json!({"Carry": {"machine": machine, "reopens": true, "hyphae": true, "copies": true}})
}

/// A view of `quest` as a machine's node answers one, nobody at work
/// on it.
pub(super) fn view_said(quest: &str) -> Value {
    let open = json!({
        "summary": "Rows out past the bar.", "documents": [], "holders": [],
        "home": false, "more": false,
    });
    json!({"Ok": {"Hypha": {"record": record_of(quest), "document": {"Open": open}}}})
}

/// What a session reads where `keeper` answered `answer` from its
/// copy, osprey having said nothing: the answer, whose it is, who
/// was asked first, and when the copy's record says it last changed.
pub(super) fn copy_read(keeper: &str, answer: &Value) -> Value {
    let mut read = read_of(keeper, answer);
    read["Ok"]["Hypha"]["asked"] = json!("osprey");
    read["Ok"]["Hypha"]["asOf"] = json!("2026-11-30T00:53:20Z");
    read
}

/// What a view's refusal opens with on a worker that hangs from osprey.
pub(super) const ASKED_OF_OSPREY: &str = "a hypha's open view is asked of osprey, the machine \
    this node hangs from, which holds the hypha whole and knows who works on it";

/// What a view's refusal says ahead of the one machine that keeps
/// copies and why it answered none.
const NOR_COPY: &str = "; nor did the machine a line here says keeps copies of the hyphae \
                        shared with it answer one: ";

// The person, 8 December 2026: "we should not be relying on my
// laptop". A room asked a quest's open view of the machine it hangs
// from alone, so while that machine slept no session on any room
// read what a quest leaves open. HBZALA's ruling e3d9f27b, its first
// term: the read falls to the one machine a line says keeps copies,
// where the machine hung from was asked nothing or said nothing.
#[tokio::test]
async fn a_view_falls_to_the_machine_that_keeps_copies_where_the_lender_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let (mut lines, mut writing) = dialled(&machine, &carry_keeping("tern")).await;

    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        asked["asked"],
        json!({"Hypha": {
            "quest": SKIFF, "document": "open", "by": "the worker's session in 5e551011",
        }}),
        "the view's word, asked of tern as it is of osprey"
    );
    let answer = view_said(SKIFF);
    said(&mut writing, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        copy_read("tern", &answer),
        "read as tern said it, said to be tern's, with who was asked first and as of when"
    );

    // A copy whose record says no time is said to be of a time unknown.
    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut lines, &mut read).await;
    let mut timeless = view_said(SKIFF);
    timeless["Ok"]["Hypha"]["record"]["heard"] = json!(0);
    said(
        &mut writing,
        &json!({"ask": asked["ask"], "reply": timeless}),
    )
    .await;
    let read = read.await.expect("the reader's run");
    assert_eq!(
        (&read["Ok"]["Hypha"]["asked"], &read["Ok"]["Hypha"]["asOf"]),
        (&json!("osprey"), &json!("unknown")),
        "no time is made up for it: {read}"
    );

    // Only a view is taken of it, and what it says otherwise is said
    // after why osprey said nothing.
    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut lines, &mut read).await;
    let wordy = json!({"Ok": {"Hypha": {
        "record": record_of(SKIFF), "document": {"Said": "a document's own words"},
    }}});
    said(&mut writing, &json!({"ask": asked["ask"], "reply": wordy})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "{ASKED_OF_OSPREY}: no link reaches osprey now{NOR_COPY}tern (tern answered no \
             view of the hypha)"
        )}),
        "a document's words are handed to nobody as a view"
    );

    // The word is for a view alone: a record is asked of tern as of
    // any machine a link here proves, with no word that it keeps
    // copies, and what it has none of is refused as of any.
    let mut read = asking(&machine, json!({"Hyphae": {"quest": OSPREY}}));
    let asked = handed(&mut lines, &mut read).await;
    assert_eq!(
        asked["asked"],
        json!({"Hypha": {
            "quest": OSPREY, "by": "the worker's session in 5e551011", "held": "5e551011",
        }}),
        "the record's ask, as any machine beside is asked it"
    );
    let none = json!({"Err": "tern answers skiff for no such hypha"});
    said(&mut writing, &json!({"ask": asked["ask"], "reply": none})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "this node's index holds no {OSPREY}, so it asked osprey, the machine it hangs \
             from: no link reaches osprey now; nor did any machine beside it that a link \
             here proves answer for it: 1 asked"
        )}),
        "tern's copies answer no record, and it is counted as a machine that held none"
    );
}

// The same, where osprey's link stands and goes under the ask: it
// said nothing, as much as where it was asked nothing.
#[tokio::test]
async fn a_view_falls_to_it_where_the_lenders_link_goes_under_the_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let mut tern = dialled(&machine, &carry_keeping("tern")).await;

    let mut read = asking(&machine, view_of(SKIFF));
    let _unanswered = handed(&mut osprey.0, &mut read).await;
    drop(osprey);
    let asked = handed(&mut tern.0, &mut read).await;
    let answer = view_said(SKIFF);
    said(&mut tern.1, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        copy_read("tern", &answer),
        "tern's copy, osprey having gone with the ask unanswered"
    );
}

// The same, where osprey's link stands and it says nothing: tern is
// asked too once it has said nothing for ten seconds, inside the one
// wait; and osprey's word is the one taken where it comes first.
#[tokio::test]
async fn a_view_is_asked_of_it_too_once_the_lender_has_said_nothing_a_while() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let mut tern = dialled(&machine, &carry_keeping("tern")).await;

    // Short of the ten seconds tern is asked nothing: osprey answers
    // at nine, of another quest than is viewed below, so the first
    // thing tern is ever handed is seen to be no ask from here.
    let mut read = asking(&machine, view_of(OSPREY));
    let ospreys = handed(&mut osprey.0, &mut read).await;
    // The reader's own thread holds the clock still, so the wait is
    // let run by hand and by no sleep.
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(9)).await;
    tokio::time::resume();
    let early = view_said(OSPREY);
    said(
        &mut osprey.1,
        &json!({"ask": ospreys["ask"], "reply": early}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &early),
        "osprey's own word, inside the ten seconds"
    );

    let mut read = asking(&machine, view_of(SKIFF));
    let ospreys = handed(&mut osprey.0, &mut read).await;
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(10)).await;
    tokio::time::resume();
    let terns = handed(&mut tern.0, &mut read).await;
    assert_eq!(
        terns["asked"], ospreys["asked"],
        "tern is asked what osprey was"
    );
    let answer = view_said(SKIFF);
    said(
        &mut osprey.1,
        &json!({"ask": ospreys["ask"], "reply": answer}),
    )
    .await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("osprey", &answer),
        "osprey's own word, though tern was asked meanwhile, and as no copy's"
    );

    // And tern's is taken where it answers and osprey says nothing yet.
    let mut read = asking(&machine, view_of(SKIFF));
    let _unanswered = handed(&mut osprey.0, &mut read).await;
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(10)).await;
    tokio::time::resume();
    let terns = handed(&mut tern.0, &mut read).await;
    said(&mut tern.1, &json!({"ask": terns["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        copy_read("tern", &answer),
        "tern's copy, osprey having said nothing for the while"
    );
}

// HBZALA's ruling e3d9f27b names ONE machine. Where two links each
// say theirs keeps copies, nothing says which was meant, so neither
// is asked, and the refusal says so.
#[tokio::test]
async fn two_machines_that_each_say_they_keep_copies_are_asked_no_view() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut tern = dialled(&machine, &carry_keeping("tern")).await;
    let mut wren = dialled(&machine, &carry_keeping("wren")).await;

    let mut read = asking(&machine, view_of(SKIFF));
    let refused = tokio::select! {
        refused = &mut read => refused.expect("the reader's run"),
        asked = heard(&mut tern.0) => panic!("tern is asked for no view: {asked}"),
        asked = heard(&mut wren.0) => panic!("wren is asked for no view: {asked}"),
    };
    assert_eq!(
        refused,
        json!({"Err": format!(
            "{ASKED_OF_OSPREY}: no link reaches osprey now; and more than one machine a link \
             here reaches is said to keep copies of the hyphae shared with it, so none of \
             them was asked"
        )}),
    );

    // One of them gone, the other is the one.
    drop(wren);
    let mut read = asking(&machine, view_of(SKIFF));
    let mut refusals = 0;
    let asked = loop {
        tokio::select! {
            biased;
            asked = heard(&mut tern.0) => break asked,
            refused = &mut read => {
                // Wren's link is let go as its connection closes, a
                // moment after it does.
                assert!(refused.expect("the reader's run")["Err"].is_string());
                refusals += 1;
                assert!(refusals < 10_000, "wren's word outlived its link");
                tokio::task::yield_now().await;
                read = asking(&machine, view_of(SKIFF));
            }
        }
    };
    let answer = view_said(SKIFF);
    said(&mut tern.1, &json!({"ask": asked["ask"], "reply": answer})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        copy_read("tern", &answer)
    );
}

// Our council on the head before this one (000028): the machine
// that keeps copies was chosen by its link's word as a view began
// and asked by name ten seconds on, so a link that took its name
// meanwhile and said no word answered as the copy. The word is the
// link's: the ask goes to the link that says it, or to none.
#[tokio::test]
async fn a_link_that_took_the_keepers_name_without_the_word_is_asked_no_view() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let mut kept = dialled(&machine, &carry_keeping("tern")).await;

    let mut read = asking(&machine, view_of(SKIFF));
    let _unanswered = handed(&mut osprey.0, &mut read).await;
    // Another link takes tern's name inside the ten seconds, and
    // says no word.
    let mut plain = dialled(&machine, &carry("tern")).await;
    let last = kept.0.next_line().await.expect("its connection holds");
    assert_eq!(
        last, None,
        "the link whose name was taken is let go, asked nothing"
    );
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(10)).await;
    tokio::time::resume();
    drop(osprey);
    let refused = tokio::select! {
        refused = &mut read => refused.expect("the reader's run"),
        asked = heard(&mut plain.0) => panic!("the link that says no word is asked none: {asked}"),
    };
    assert_eq!(
        refused,
        json!({"Err": format!(
            "{ASKED_OF_OSPREY}: the link to osprey dropped before it answered{NOR_COPY}tern (no \
             link that alone says its machine keeps copies of the hyphae shared with it \
             reaches tern now)"
        )}),
    );
}

// A machine that was not given a quest answers its view as kept
// home and no more (HBZALA's fourth term). That is no copy of the
// quest, and ends no wait on the machine that holds it whole.
#[tokio::test]
async fn a_keepers_word_that_a_quest_is_kept_home_is_no_copy_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let (mut lines, mut writing) = dialled(&machine, &carry_keeping("tern")).await;

    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut lines, &mut read).await;
    let home = json!({"Ok": {"Hypha": {
        "record": record_of(SKIFF), "document": {"Open": {"home": true}},
    }}});
    said(&mut writing, &json!({"ask": asked["ask"], "reply": home})).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        json!({"Err": format!(
            "{ASKED_OF_OSPREY}: no link reaches osprey now{NOR_COPY}tern (tern says only \
             that the hypha keeps its documents home)"
        )}),
    );
}

// The machine a worker hangs from holds the quest whole, so whatever it
// says of a view stands, a word to ask again among them: the machine that
// keeps copies is asked nothing then, as no machine beside was before one
// kept copies.
#[tokio::test]
async fn a_lenders_word_on_a_view_stands_though_a_machine_beside_says_it_keeps_copies() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = hanging(dir.path(), "\"fence\"");
    let mut osprey = dialled(&machine, &carry("osprey")).await;
    let keeping = json!({"Carry": {
        "machine": "tern", "reopens": true, "hyphae": true, "copies": true,
    }});
    let mut tern = dialled(&machine, &keeping).await;
    let asked_of = "a hypha's open view is asked of osprey, the machine this node hangs from, \
                    which holds the hypha whole and knows who works on it";

    for cant in [
        "osprey's node gave no answer for the hypha; ask again",
        "osprey answers skiff for a quest it was given",
        "osprey's node answers no quest over this link",
    ] {
        let mut read = asking(&machine, view_of(SKIFF));
        let asked = handed(&mut osprey.0, &mut read).await;
        let reply = json!({"ask": asked["ask"], "reply": {"Err": cant}});
        said(&mut osprey.1, &reply).await;
        let refused = tokio::select! {
            refused = &mut read => refused.expect("the reader's run"),
            asked = heard(&mut tern.0) => panic!("tern is asked for no view: {asked}"),
        };
        assert_eq!(refused, json!({"Err": format!("{asked_of}: {cant}")}));
    }

    let mut read = asking(&machine, view_of(SKIFF));
    let asked = handed(&mut osprey.0, &mut read).await;
    let open = json!({
        "summary": null, "documents": [], "holders": [], "home": false, "more": false,
    });
    let answer = json!({"Ok": {"Hypha": {
        "record": record_of(SKIFF), "document": {"Open": open},
    }}});
    said(
        &mut osprey.1,
        &json!({"ask": asked["ask"], "reply": answer}),
    )
    .await;
    let read = tokio::select! {
        read = &mut read => read.expect("the reader's run"),
        asked = heard(&mut tern.0) => panic!("tern is asked for no view: {asked}"),
    };
    assert_eq!(
        read,
        read_of("osprey", &answer),
        "osprey's view as it said it, and as no copy's"
    );
}
