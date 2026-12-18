//! The tests of the word a node says on a carry's arrival it relays,
//! that it kept the carry: what a node says of it to the machine it
//! relays an arrival to, whatever its asker said there, and what the
//! node an arrival is relayed to keeps of it on its own book's line.
//!
//! Whoever asks a start chooses its words, so a start shaped as an
//! arrival says nothing of whether the machine it names gave the
//! session up. Only that machine's node saying it kept the carry does,
//! and the node the arrival lands on lets go of what that machine is
//! still heard to say of the session by that word alone.

use super::far::{skiff_asking_tern, tern_keeping_what_it_is_asked};
use super::makers::{BESIDE, Keeps, MAKER, a_machine, declaring_none, relayed_as};
use super::starter_said::{arriving, ends_link_with};
use super::*;

// An arrival that lands parked, read as the ordered arrival it is.
mod lands_parked;
// The lines a session took where it left, said on that arrival.
mod lines_settled;

/// The quest the sessions these tests carry are in.
const QUEST: &str = "QEST-20261107-HARBOR";

/// Why the carries these tests order were ordered.
const WHY: &str = "to spread load";

/// `start` as a relaying node sends it, or as an ask says it, saying
/// `kept` of the carry it is the arrival of: written and read as a
/// line is, so it says whatever a node may be sent there.
fn saying_kept(start: &Start, kept: &Value) -> Start {
    let mut said = serde_json::to_value(start).expect("a start is JSON");
    said["arrival_kept"] = kept.clone();
    serde_json::from_value(said).expect("a start reads, whatever it says of its carry")
}

/// What the newest line of the book of starts in `dir` says of the
/// carry its start is the arrival of, null where it says nothing: of
/// a book grown past `lines`, which is then set to how many it holds,
/// so each start is read off a line of its own.
fn kept_last(dir: &Path, lines: &mut usize) -> Value {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    let had = *lines;
    *lines = book.lines().count();
    assert!(*lines > had, "the start is booked on a line of its own");
    let line: Value =
        serde_json::from_str(book.lines().last().expect("a line")).expect("the book's line");
    line["arrival_kept"].clone()
}

/// A session's asking, as an agent in no fence.
fn agents() -> (By, Option<String>) {
    let asker = Some("s-asker".to_owned());
    (By::Agent(crate::declared::Kind::None), asker)
}

/// The arrival on tern of `session`, carried there from skiff.
fn arrival(session: &str) -> Start {
    let done = crate::carry::Done {
        started_before: None,
        session: session.to_owned(),
    };
    let arrives = crate::carry::arriving(QUEST, "skiff", "tern", &done, None);
    Start {
        once: None,
        ..arrives
    }
}

/// What a machine of its own, keeping `keeps` of its maker and asked
/// by an end that holds its claim on [`MAKER`] where `claims`, books
/// of a carry kept on an arrival from [`MAKER`] that says so, relayed
/// as `marked` says.
async fn booked_on(keeps: Keeps, claims: bool, marked: (&str, bool, bool)) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), keeps, false);
    if claims {
        ends_link_with(&mut link, dir.path(), MAKER);
    }
    let start = saying_kept(&arriving(&fenced, "s-lark", MAKER, None), &json!(true));
    let began = relayed_as(&link, dir.path(), marked, start).await;
    assert!(began.is_ok(), "its arrival begins: {began:?}");
    kept_last(dir.path(), &mut 0)
}

// An arrival that presented while the machine it left was still heard
// to say its session was refused its names, and the node that took
// the arrival had nothing to tell that machine's own carry from an
// agent's asking there by. A node says on the arrival it relays that
// it kept the carry, read off its own record of carries: the word an
// ask says there is taken off, since any session may say it of any
// session.
#[tokio::test]
async fn an_arrival_sent_afar_says_its_carry_kept_as_this_node_reads_and_never_as_the_ask_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    // Two carries this node kept to tern: one WCJQSG ordered, one
    // the person's. None kept of s-gull.
    let now = jiff::SignedDuration::ZERO;
    let ferrys = carry_line(QUEST, "s-ferry", "tern", ("WCJQSG", WHY), now);
    let kelps = carry_line(QUEST, "s-kelp", "tern", ("person", ""), now);
    fs::write(&skiff.carries, format!("{ferrys}\n{kelps}\n")).expect("its carries are kept");
    let (yes, no) = (json!(true), json!(false));
    let ferry = saying_kept(
        &ordered_start(QUEST, "s-ferry", ("skiff", "tern"), WHY),
        &no,
    );
    let unkept = saying_kept(
        &ordered_start(QUEST, "s-gull", ("skiff", "tern"), WHY),
        &yes,
    );
    let kelp = arrival("s-kelp");
    let agents_kelp = saying_kept(&arrival("s-kelp"), &yes);
    for (by, start) in [
        (agents(), ferry),
        (agents(), unkept),
        ((By::Person, None), kelp),
        (agents(), agents_kelp),
    ] {
        let began = skiff.counted(by, start, 0, Whither::Placed, None).await;
        assert!(
            began.is_ok(),
            "tern's node answers it as started: {began:?}"
        );
    }
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let said: Vec<Option<&Value>> = (relayed.iter())
        .map(|one| one.get("arrival_kept"))
        .collect();
    assert_eq!(
        said,
        [Some(&yes), None, Some(&yes), None],
        "an ordered carry's arrival and the person's say their carry was kept, whatever \
         the ask said; one of no carry kept, and an agent's ask of the person's, say \
         nothing: {relayed:?}"
    );
}

// The node an arrival is relayed to keeps that word on its book's
// line by the proof it keeps a said starter by: of that machine's
// arrival, word for word, relayed over a link a key proved and asked
// by the end holding this node's claim on that machine. Each of the
// rest begins as it did and is booked saying nothing, so nothing
// read off the line gives a session up on an asker's word.
#[tokio::test]
async fn a_machine_books_a_carry_kept_only_as_a_proved_end_says_it_of_its_own_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    let yes = json!(true);
    let said = |session: &str, from: &str, by: Option<&str>| {
        saying_kept(&arriving(&fenced, session, from, by), &yes)
    };
    // An order's arrival comes as its maker's relay and is booked the
    // person's; the person's carry's, marked, is looked at and so an
    // agent's. Each says its carry was kept, and is kept saying so.
    let persons = Start {
        carries: true,
        ..said("s-harbour", MAKER, None)
    };
    let mut lines = 0;
    for (what, start) in [
        ("an order's", said("s-heron", MAKER, Some("WCJQSG"))),
        ("the person's", persons),
    ] {
        let began = relayed_as(&link, dir.path(), (MAKER, true, true), start).await;
        assert!(began.is_ok(), "{what} begins: {began:?}");
        assert_eq!(
            kept_last(dir.path(), &mut lines),
            yes,
            "{what} arrival, relayed by a proved end, is booked as its node said"
        );
    }
    let mut shaped = said("s-crane", MAKER, None);
    shaped.command.push("one word more".to_owned());
    let unsaid = arriving(&fenced, "s-rook", MAKER, None);
    let denied = saying_kept(&arriving(&fenced, "s-crow", MAKER, None), &json!(false));
    let nothing = saying_kept(&declaring_none(&fenced), &yes);
    // Marked as the person's carry's, so looked at as an agent's:
    // the road a word said is kept by, here with none said.
    let looked_at = Start {
        carries: true,
        ..arriving(&fenced, "s-teal", MAKER, None)
    };
    for (what, marked, start) in [
        ("nothing said by", (MAKER, true, true), unsaid),
        (
            "nothing said of one looked at by",
            (MAKER, true, true),
            looked_at,
        ),
        ("no carry kept said by", (MAKER, true, true), denied),
        (
            "no key proved",
            (MAKER, false, true),
            said("s-auk", MAKER, None),
        ),
        (
            "no claim held on",
            (BESIDE, true, false),
            said("s-wren", BESIDE, None),
        ),
        (
            "it leaves another than",
            (MAKER, true, true),
            said("s-kite", BESIDE, None),
        ),
        ("only shaped as one from", (MAKER, true, true), shaped),
        (
            "its own trees from",
            (MAKER, true, true),
            said(QUEST, MAKER, None),
        ),
        ("no arrival from", (MAKER, true, true), nothing),
    ] {
        let began = relayed_as(&link, dir.path(), marked, start).await;
        assert!(began.is_ok(), "{what} {marked:?} begins: {began:?}");
        assert_eq!(
            kept_last(dir.path(), &mut lines),
            Value::Null,
            "{what} {marked:?} is booked saying nothing of a carry kept"
        );
    }
    // An asker that speaks for no link, then sessions that run as the
    // node's own account, any of which may open its socket.
    let began_at = link.client_started;
    link.client_started = Some(311);
    for session in ["s-gull", "s-dove"] {
        let start = said(session, MAKER, None);
        let began = relayed_as(&link, dir.path(), (MAKER, true, true), start).await;
        assert!(began.is_ok(), "{session}'s arrival begins: {began:?}");
        assert_eq!(
            kept_last(dir.path(), &mut lines),
            Value::Null,
            "{session}'s is booked saying nothing of a carry kept"
        );
        (link.client_started, link.starts_apart) = (began_at, false);
    }
    // And its maker's relay, the person's and proved by a key, asked
    // by an end that holds no claim on its maker; then a relay no key
    // proved, which a machine keeping no maker takes as the person's
    // still, from an end that holds its claim.
    let unclaimed = booked_on(Keeps::AsAWorker, false, (MAKER, true, true)).await;
    assert_eq!(
        unclaimed,
        Value::Null,
        "an end holding no claim on its maker is booked saying nothing of a carry kept"
    );
    let unproved = booked_on(Keeps::None, true, (MAKER, false, true)).await;
    assert_eq!(
        unproved,
        Value::Null,
        "a relay no key proved is booked saying nothing of a carry kept"
    );
}

// On the wire the word is said only where it is so, so a start of
// anything else reads and is written as it was. It is a boolean and
// nothing else: a start read past a word of another shape would be
// taken as one whose relaying node said nothing, so it is no start.
#[test]
fn a_start_says_its_carry_kept_only_where_it_is_so() {
    let start = start_of_skiff();
    let read = |kept: Value| {
        let said = serde_json::to_value(saying_kept(&start, &kept)).expect("JSON");
        said.get("arrival_kept").cloned()
    };
    assert_eq!(read(json!(true)), Some(json!(true)), "it is said again");
    assert_eq!(read(json!(false)), None, "and left out where it isn't so");
    let unsaid = serde_json::to_value(&start).expect("JSON");
    assert_eq!(
        unsaid.get("arrival_kept"),
        None,
        "as of a start saying none"
    );
    for other in [json!("true"), json!(1), json!(null), json!([true])] {
        let mut said = unsaid.clone();
        said["arrival_kept"] = other.clone();
        let read = serde_json::from_value::<Start>(said);
        assert!(
            read.is_err(),
            "a word of any shape but a boolean is no start at all, and {other} read: {read:?}"
        );
    }
}
