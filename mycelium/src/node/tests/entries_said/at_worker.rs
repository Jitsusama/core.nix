//! A session's entries asked at this node's worker socket, by a
//! session that runs as another account than its node and so opens
//! no socket of the node's own. The node proves which session asks
//! by the hold its process runs in. A hold it says it started
//! looser than strict is read the entries of any session it keeps;
//! a strict one, and one it said no fence of, those of a session
//! it started, judged as one that asks at the node's own socket
//! is, and of no other.
//!
//! Each case asks as this process, which the stand-in for the
//! kernel's word says runs below the program of [`ASKS_IN`].

use super::super::carries_itself::{skiff_given_a_session_alone, skiff_worker_machine};
use super::super::entries_afar::as_session::{ANOTHER, NO_WORD, booked_as, refused, seen_with};
use super::*;
use crate::node::worker::tests::reads::client_of;
use crate::node::worker::tests::{Client, presence};

/// The hold this process runs in, by the kernel's word.
const ASKS_IN: &str = "5e551011";

/// The session skiff's worker socket keeps present in [`ASKS_IN`].
const ASKER: &str = "01b2";

/// The hold a case's record gives a session [`ASKER`] started.
const BEGAN_IN: &str = "0b0e11ed";

/// What skiff's worker socket answers `ask`, the first ask of a
/// connection of its own: its first line, the bytes of each piece
/// after it, and the line that ends them, none where the first
/// line refuses.
async fn asked_of_worker(node: &Shared<Memory>, ask: Value) -> (Value, String, Option<Value>) {
    let node = node.clone();
    let said = tokio::task::spawn_blocking(move || {
        let mut client = client_of(&node);
        let first = client.ask(&ask);
        if first.get("Err").is_some() {
            return (first, String::new(), None);
        }
        let mut bytes = Vec::new();
        loop {
            let line = client.next();
            let Some(piece) = line.get("Out").and_then(Value::as_str) else {
                let text = String::from_utf8(bytes).expect("what the reader said is text");
                return (first, text, Some(line));
            };
            bytes.extend(run::bytes(piece).expect("a piece is base64"));
        }
    });
    said.await.expect("it asks")
}

/// A connection to skiff's worker socket on which the session `id`
/// that answers to `address` is presented, held open as its pi
/// holds it.
async fn presented(node: &Shared<Memory>, id: &'static str, address: &'static str) -> Client {
    let node = node.clone();
    let present = tokio::task::spawn_blocking(move || {
        let mut session = client_of(&node);
        let said = session.ask(&json!({"Presence": {"presence": presence(id, address)}}));
        assert_eq!(
            said,
            json!({"Ok": "Present"}),
            "wanted the node to keep the presence of {id}"
        );
        session
    });
    present.await.expect("it presents")
}

/// Has skiff's `node` hold that [`ASKER`] stands alone in
/// [`ASKS_IN`], by its own record, as a look that finds it there
/// keeps it.
fn stands_alone(node: &Shared<Memory>) {
    seen_with(node, &[(ASKER, false)], ASKS_IN);
}

/// Keeps in `node`'s book of starts that [`ASKER`] asked here a
/// start that landed as the hold `held` and says `mark` of itself,
/// a key of a start's line and its value.
fn booked_saying(node: &Shared<Memory>, held: &str, mark: (&str, Value)) {
    let at = jiff::Timestamp::now().as_millisecond();
    let mut line = json!({
        "at": at, "by": {"Agent": "strict"}, "started_by": "4UHC5Q", "program": "pi",
        "asked": {"by": {"cell": "4UHC5Q"}, "at": at, "words": "7e".repeat(32), "asker": ASKER},
    });
    line[mark.0] = mark.1;
    let start: starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = node.starts.admit(start).expect("it may start");
    (node.starts).keep(admitted, Ok((node.machine.clone(), held.to_owned())), 0);
}

// A session on a machine whose sessions run as another account
// than its node opens no socket of the node's own, so it could read
// no session's entries at all. Asked at the worker socket, the node
// proves the session by the hold its process runs in and answers it
// as its own socket answers a session: the entries of a session it
// started, by this machine's reader, which is handed nothing of who
// asked. The fence of its hold is not weighed, so a strict hold is
// read them too, and the log says which hold asked for whose once
// the ask is begun.
#[tokio::test]
async fn a_held_session_is_read_the_entries_of_a_session_it_started_at_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = format!("{}{}", entry("e1", 5), entry("e2", 5));
    reader_saying(dir.path(), &lines, "true");
    let here = skiff_given_a_session_alone(&dir.path().join("skiff"), &Memory::default()).await;
    hold::say_fenced(&here.held, ASKS_IN, crate::declared::Kind::Strict)
        .expect("its hold is said strict");
    booked_as(&here, BEGAN_IN, None, Some(ASKER));
    seen_with(&here, &[("s-gull-31", false)], BEGAN_IN);
    stands_alone(&here);
    let ask = json!({"Entries": {"session": "s-gull-31", "after": "e0"}});

    let (first, text, ended) = asked_of_worker(&here, ask).await;

    assert_eq!(
        first,
        json!({"Ok": {"Entering": {"machine": "skiff"}}}),
        "wanted the session that started it answered, skiff's reader reading"
    );
    assert_eq!(text, lines, "wanted each line the reader said, unchanged");
    assert_eq!(ended, Some(json!("Ended")), "wanted its end after them");
    assert_eq!(
        handed(dir.path()),
        Some(json!({"session": "s-gull-31", "after": "e0"})),
        "wanted the reader handed the entries asked, and nothing of who asked"
    );
    assert_eq!(
        crate::lines::said_holding("s-gull-31"),
        ["the session in 5e551011 asks for session s-gull-31's entries"],
        "wanted the log to say once which hold asked for whose entries"
    );
}

// The person asked why only his own login could read the talk of
// a session he had started on a worker machine: a cell that reads
// no other's talk can judge none of its work. A worker machine's
// sessions are his, of one realm, so a session in a hold this node
// itself says it started looser than strict is read the entries of
// any session the node keeps: one another session started, one
// the book keeps no start of, as the person's own start is, and
// its own. The record of which session each hold is for lags a
// session's first minute, and nothing here waits on it: who asks
// changes whose turns the ask takes and nothing of what is read.
#[tokio::test]
async fn a_hold_started_looser_than_strict_is_read_any_session_the_node_keeps() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = format!("{}{}", entry("e1", 5), entry("e2", 5));
    reader_saying(dir.path(), &lines, "true");
    let here = skiff_given_a_session_alone(&dir.path().join("skiff"), &Memory::default()).await;
    booked_as(&here, BEGAN_IN, None, Some("s-heron-04"));
    seen_with(&here, &[("s-tern-02", false)], BEGAN_IN);
    seen_with(&here, &[("s-gull-09", false)], "0c0ffee5");
    let read = json!({"Ok": {"Entering": {"machine": "skiff"}}});

    let (anothers, text, ended) = asked_of_worker(&here, entries_of("s-tern-02")).await;
    let (unbooked, ..) = asked_of_worker(&here, entries_of("s-gull-09")).await;
    let (own, ..) = asked_of_worker(&here, entries_of(ASKER)).await;

    assert_eq!(
        anothers, read,
        "wanted a session another session started read to a hold started in the agent fence"
    );
    assert_eq!(text, lines, "wanted each line the reader said, unchanged");
    assert_eq!(ended, Some(json!("Ended")), "wanted its end after them");
    assert_eq!(
        unbooked, read,
        "wanted a session the book keeps no start of, as the person's own is, read too"
    );
    assert_eq!(own, read, "wanted the session that asks read its own");
    assert_eq!(
        crate::lines::said_holding("s-tern-02"),
        ["the session in 5e551011 asks for session s-tern-02's entries"],
        "wanted the log to say which hold asked for whose entries"
    );
}

// A reader reads a log by its id alone, whatever realm wrote it,
// and a machine may run a node of more than one realm over one
// account's logs. So a hold read any session's entries is read
// those of the sessions this node keeps, and an id it keeps none
// of is refused in words that say so, before any reader hears of
// it, and counted by its hold.
#[tokio::test]
async fn a_hold_started_looser_than_strict_is_refused_an_id_the_node_keeps_no_session_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let here = skiff_given_a_session_alone(&dir.path().join("skiff"), &Memory::default()).await;

    let (unkept, ..) = asked_of_worker(&here, entries_of("s-gull-77")).await;

    assert_eq!(
        unkept,
        refused(
            ASKER,
            "s-gull-77",
            "skiff",
            "node keeps no session of that id"
        ),
        "wanted an id this node keeps no session of refused, saying so"
    );
    assert_eq!(handed(dir.path()), None, "wanted no reader to hear of it");
    assert_eq!(
        crate::lines::said_holding("for a session's entries"),
        ["an ask for a session's entries made in 5e551011 was refused"],
        "wanted the ask counted by its hold alone"
    );
}

// The judge is the one the node's own socket asks, so a strictly
// fenced session proved at the worker socket is read what it began
// anew and no more. A start another session asked is another's. A start of its
// own that brought a session back, or that says it arrived, began
// nothing anew, and a hold the book keeps no start of is nobody's:
// each is refused in the standing words, which say the book keeps
// no word of who started it. No reader hears of any. An ask
// refused names what its asker likes, so the log names the hold
// alone, in one line for the four.
#[tokio::test]
async fn a_held_session_is_refused_each_session_it_did_not_begin_anew_at_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let here = skiff_given_a_session_alone(&dir.path().join("skiff"), &Memory::default()).await;
    hold::say_fenced(&here.held, ASKS_IN, crate::declared::Kind::Strict)
        .expect("its hold is said strict");
    booked_as(&here, BEGAN_IN, None, Some("s-heron-04"));
    seen_with(&here, &[("s-tern-02", false)], BEGAN_IN);
    booked_saying(&here, "5ba7ed01", ("resumes", json!("s-kite-07")));
    seen_with(&here, &[("s-kite-07", false)], "5ba7ed01");
    booked_saying(&here, "0dd5e551", ("arrives", json!(true)));
    seen_with(&here, &[("s-wren-05", false)], "0dd5e551");
    seen_with(&here, &[("s-gull-09", false)], "0c0ffee5");
    stands_alone(&here);

    let (anothers, ..) = asked_of_worker(&here, entries_of("s-tern-02")).await;
    let (back, ..) = asked_of_worker(&here, entries_of("s-kite-07")).await;
    let (arrived, ..) = asked_of_worker(&here, entries_of("s-wren-05")).await;
    let (unbooked, ..) = asked_of_worker(&here, entries_of("s-gull-09")).await;

    assert_eq!(
        anothers,
        refused(ASKER, "s-tern-02", "skiff", ANOTHER),
        "wanted a session another session here started refused"
    );
    assert_eq!(
        back,
        refused(ASKER, "s-kite-07", "skiff", NO_WORD),
        "wanted a session its own start brought back to be nobody's to read"
    );
    assert_eq!(
        arrived,
        refused(ASKER, "s-wren-05", "skiff", NO_WORD),
        "wanted a session its own start says arrived to be nobody's to read"
    );
    assert_eq!(
        unbooked,
        refused(ASKER, "s-gull-09", "skiff", NO_WORD),
        "wanted a hold the book keeps no start of to be nobody's to read"
    );
    assert_eq!(handed(dir.path()), None, "wanted no reader to hear of any");
    assert_eq!(
        crate::lines::said_holding("asks for session"),
        [""; 0],
        "wanted the log to name no session of an ask the judge refused"
    );
    assert_eq!(
        crate::lines::said_holding("for a session's entries"),
        ["an ask for a session's entries made in 5e551011 was refused"],
        "wanted one line of the hold for the four asks refused"
    );
}

// The node takes no word of the asker's for which session asks. A
// hold it lists no session in has none to read, and a hold it lists
// two in doesn't say which of them asks: each is refused in words
// that name the hold and end on whose quest to ask, before the
// judge or any reader hears of it, and counted for the log by the
// hold as one the judge refuses is. An asker in no hold is refused
// as every ask of an asker's own hold is, and the log, which has
// no hold to count it by, says nothing of it.
#[tokio::test]
async fn a_hold_that_lists_no_session_or_more_than_one_and_no_hold_are_read_no_entries() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let here = skiff_worker_machine(&dir.path().join("skiff"), &Memory::default());
    booked_as(&here, BEGAN_IN, None, Some(ASKER));
    seen_with(&here, &[("s-kite-41", false)], BEGAN_IN);
    stands_alone(&here);

    let (none, ..) = asked_of_worker(&here, entries_of("s-kite-41")).await;
    let _first = presented(&here, ASKER, "7WRKR1").await;
    let _second = presented(&here, "01c3", "8WRKR2").await;
    here.read_sessions();
    let (several, ..) = asked_of_worker(&here, entries_of("s-kite-41")).await;
    let own = dir
        .path()
        .join("skiff")
        .join("proc")
        .join(std::process::id().to_string());
    fs::write(own.join("status"), "Name:\tpi\nPPid:\t1\n").expect("its status is written");
    let (unheld, ..) = asked_of_worker(&here, entries_of("s-kite-41")).await;

    assert_eq!(
        none,
        json!({"Err": "no session is listed in 5e551011, so none is there to read a session's \
                       entries; ask that session's hypha for them"}),
        "wanted a hold that lists no session refused, naming the hold and whose quest to ask"
    );
    assert_eq!(
        several,
        json!({"Err": "more than one session is listed in 5e551011, so which of them reads \
                       can't be told; ask that session's hypha for them"}),
        "wanted a hold that lists two sessions refused, naming the hold and whose quest to ask"
    );
    assert_eq!(
        unheld,
        json!({"Err": "this process runs in no hold here"}),
        "wanted an asker in no hold refused as every ask of an asker's own hold is"
    );
    assert_eq!(handed(dir.path()), None, "wanted no reader to hear of any");
    assert_eq!(
        crate::lines::said_holding("for a session's entries"),
        ["an ask for a session's entries made in 5e551011 was refused"],
        "wanted one line for the hold's two asks and none for the asker in no hold"
    );
}

// A presence says its own id, so the one session a hold lists may
// be any a held program chose to say. The node's own record of
// which session each hold is for must keep that session alone
// there: one it keeps nowhere, and one it keeps beside another in
// that hold, are each refused in words that name the session and
// the hold, though the book says that session asked the start.
// That is of a strict hold, read only what its session started: in
// a looser one, which session asks changes nothing that is read.
#[tokio::test]
async fn a_session_the_record_does_not_keep_alone_in_its_hold_is_read_no_entries() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let here = skiff_given_a_session_alone(&dir.path().join("skiff"), &Memory::default()).await;
    hold::say_fenced(&here.held, ASKS_IN, crate::declared::Kind::Strict)
        .expect("its hold is said strict");
    booked_as(&here, BEGAN_IN, None, Some(ASKER));
    seen_with(&here, &[("s-tern-02", false)], BEGAN_IN);
    let not_alone = json!({"Err": "this node's record doesn't say session 01b2 stands alone in \
                                   5e551011, so it reads no session's entries here; ask that \
                                   session's hypha for them"});

    let (unkept, ..) = asked_of_worker(&here, entries_of("s-tern-02")).await;
    seen_with(&here, &[(ASKER, false), ("01c3", false)], ASKS_IN);
    let (beside, ..) = asked_of_worker(&here, entries_of("s-tern-02")).await;

    assert_eq!(
        unkept, not_alone,
        "wanted a session the record keeps in no hold refused, naming it and its hold"
    );
    assert_eq!(
        beside, not_alone,
        "wanted a session the record keeps beside another refused, naming it and its hold"
    );
    assert_eq!(
        handed(dir.path()),
        None,
        "wanted no reader to hear of either"
    );
}

// An ask is held to an ask's shape after its session is proved, so
// a name that is no id is refused in that shape's words, which say
// nothing of it back, as at the node's own socket. The log says
// nothing of the name either: a line that names a session is said
// of an ask begun, which names one in an id's shape, and an ask
// refused is counted by its hold alone, so no name a session makes
// up is written there.
#[tokio::test]
async fn a_name_in_no_ids_shape_is_refused_in_that_shapes_words_and_the_log_names_its_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let here = skiff_given_a_session_alone(&dir.path().join("skiff"), &Memory::default()).await;
    stands_alone(&here);
    let long = format!("../{}", "k".repeat(70));

    let (said, ..) = asked_of_worker(&here, entries_of(&long)).await;

    assert_eq!(
        said,
        json!({"Err": "a session is named by its id, of letters, digits, - and _, 96 at most"}),
        "wanted the shape's own refusal, saying back nothing of the name asked"
    );
    assert_eq!(
        crate::lines::said_holding("asks for session"),
        [""; 0],
        "wanted the log to say nothing of a name that is no id"
    );
    assert_eq!(
        crate::lines::said_holding("for a session's entries"),
        ["an ask for a session's entries made in 5e551011 was refused"],
        "wanted the ask counted by its hold alone"
    );
    assert_eq!(handed(dir.path()), None, "wanted no reader to hear of it");
}

// The connection a session presents on is held for its presence
// and answers one line for each it is asked, where entries are said
// to their end and then hung up on. So entries asked on it are
// refused a connection of their own, the presence stands, and no
// reader hears of them.
#[tokio::test]
async fn entries_asked_on_the_connection_a_session_is_held_by_are_refused_one_of_their_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    reader_saying(dir.path(), &entry("e1", 5), "true");
    let here = skiff_worker_machine(&dir.path().join("skiff"), &Memory::default());
    let mut session = presented(&here, ASKER, "7WRKR1").await;

    let asked = tokio::task::spawn_blocking(move || {
        let refused = session.ask(&entries_of("s-tern-02"));
        let again = session.ask(&json!({"Presence": {"presence": presence(ASKER, "7WRKR1")}}));
        (refused, again)
    });
    let (refused, again) = asked.await.expect("it asks");

    assert_eq!(
        refused,
        json!({"Err": "a session's entries are asked on a connection of their own"}),
        "wanted entries asked on a held connection refused one of their own"
    );
    assert_eq!(
        again,
        json!({"Ok": "Present"}),
        "wanted the connection to stand and its presence to be taken again"
    );
    assert_eq!(handed(dir.path()), None, "wanted no reader to hear of it");
}
