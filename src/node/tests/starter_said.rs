//! The tests of the starter a carried session left with, as the node
//! that carries it says on the start that brings it in: what a node
//! says of it to the machine it relays an arrival to, and what the
//! node an arrival is relayed to keeps of it in its own book; and
//! what a node keeps of a word no proof stands behind, where its own
//! carry of that session says the same; and what a node names of a
//! session it brings back itself once its carry failed.
//!
//! Long because each way a start may name a carried session's
//! starter, or name none, is a case of its own, on the nodes and the
//! room its helpers share.

use super::super::worker::Holdings;
use super::super::worker::tests::reads::client_with;
use super::super::worker::tests::{Client, presence};
use super::carried_beside::{as_its_links_end, tells_its_seat};
use super::carries_itself::{listed, skiff_room};
use super::carry_failed::{carried_on, carry_fails};
use super::far::{skiff_asking_tern, tern_keeping_what_it_is_asked};
use super::makers::{BESIDE, Keeps, MAKER, a_room, declaring_none, relayed_as};
use super::weighed::skiff_seated;
use super::*;

/// The quest the sessions these tests carry are in.
const QUEST: &str = "QEST-20261107-HARBOR";

/// Why the carries these tests order were ordered.
const WHY: &str = "to spread load";

/// `start` as a relaying node sends it, or as an ask says it, saying
/// `starter` of the session it carries: written and read as a line
/// is, so it says whatever a node may be sent there.
fn saying_starter(start: &Start, starter: &Value) -> Start {
    let mut said = serde_json::to_value(start).expect("a start is JSON");
    said["starter"] = starter.clone();
    serde_json::from_value(said).expect("a start reads, whatever it says of a starter")
}

/// The arrival at skiff of `session`, carried from `from` in [`QUEST`]
/// by the order of `by` or by nobody's, declaring what `fenced` does.
pub(super) fn arriving(fenced: &Start, session: &str, from: &str, by: Option<&str>) -> Start {
    let ordered = by.map(|by| crate::carry::Ordered {
        by: by.to_owned(),
        why: WHY.to_owned(),
    });
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    let asked = crate::carry::arriving(QUEST, from, "skiff", &one, ordered.as_ref());
    Start {
        command: asked.command,
        ..fenced.clone()
    }
}

/// Whether the newest line of the book of starts in `dir` is booked
/// as the person's, the machine it says relayed it, and the starter
/// it says its session left with, null where it says none: of a book
/// grown past `lines`, which is then set to how many it holds, so
/// each start is read off a line of its own.
fn left_last(dir: &Path, lines: &mut usize) -> (bool, Value, Value) {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    let had = *lines;
    *lines = book.lines().count();
    assert!(*lines > had, "the start is booked on a line of its own");
    let line: Value =
        serde_json::from_str(book.lines().last().expect("a line")).expect("the book's line");
    (
        line["by"] == json!("Person"),
        line["relayed_from"].clone(),
        line["left_started_by"].clone(),
    )
}

/// The newest line of the book of starts in `dir`.
fn booked_last(dir: &Path) -> Value {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    serde_json::from_str(book.lines().last().expect("a line")).expect("the book's line")
}

/// Stands the link's end that asks `room`, made in `dir` by [`a_room`]
/// with that end as process 31, as holding the node's claim on
/// `machine`, as the end of the link `machine` dialled does while it
/// runs: the claim's file open and locked whole, under a state folder
/// in `dir` that the node is made to say it keeps.
pub(super) fn ends_link_with(room: &mut Shared<Memory>, dir: &Path, machine: &str) {
    use std::os::unix::fs::MetadataExt;
    let state = dir.join("state");
    let mut keeps = (*room.keeps).clone().expect("it says its folders");
    keeps.state.clone_from(&state);
    room.keeps = Arc::new(Ok(keeps));
    let claims = state.join("claims");
    fs::create_dir_all(&claims).expect("the claims' folder is made");
    let claim = claims.join(format!("{machine}.lock"));
    fs::write(&claim, "").expect("the claim's file is made");
    let process = dir.join("proc").join("31");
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

// The owner seat's order of 9 December 2026 (d965d80e): a seat a carry
// took to a room kept its starter only in the book of the node it
// left, so the room named none in its own and a seat carried on from
// the room left with none. The node that carries a session says its
// starter on the arrival it relays, and the node that takes the
// arrival keeps it by the proof it counts a relay beside its
// machine's alone by.
#[tokio::test]
async fn a_room_books_the_starter_a_proved_end_says_a_carried_session_left_with() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    ends_link_with(&mut link, dir.path(), BESIDE);
    let said = |cell: &str| json!({ "cell": cell });
    // An order's arrival, an agent's where it left, comes as its
    // maker's relay and is booked the person's; the person's carry's,
    // marked, is looked at and so an agent's; and a room beside's is
    // an agent's always. Each says a cell of its own.
    let heron = arriving(&fenced, "s-heron", MAKER, Some("WCJQSG"));
    let ordered = saying_starter(&heron, &said("OSPREY"));
    let persons = Start {
        carries: true,
        ..saying_starter(
            &arriving(&fenced, "s-harbour", MAKER, None),
            &said("KESTRL"),
        )
    };
    let besides = saying_starter(&arriving(&fenced, "s-wren", BESIDE, None), &said("HARBOR"));
    let mut lines = 0;
    for (marked, by_person, cell, start) in [
        ((MAKER, true, true), true, "OSPREY", ordered),
        ((MAKER, true, true), false, "KESTRL", persons),
        ((BESIDE, true, false), false, "HARBOR", besides),
    ] {
        let began = relayed_as(&link, dir.path(), marked, start).await;
        assert!(began.is_ok(), "{marked:?} begins: {began:?}");
        assert_eq!(
            left_last(dir.path(), &mut lines),
            (by_person, json!(marked.0), json!(cell)),
            "{marked:?} is booked as relayed, naming the starter its node said"
        );
    }
}

// The same order: whatever reads the room's book takes the word as a
// session's starter, so it is kept of nothing but a carry's arrival
// from the machine relaying it, word for word, asked by the end
// holding this node's claim on that machine over a link a key proved.
// Each of the rest begins as it did and is booked naming none.
#[tokio::test]
async fn a_room_books_no_starter_said_of_any_other_relay() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    let osprey = json!({"cell": "OSPREY"});
    let said = |session: &str, from: &str| {
        saying_starter(&arriving(&fenced, session, from, None), &osprey)
    };
    let mut shaped = said("s-crane", MAKER);
    shaped.command.push("one word more".to_owned());
    let unfit = |session: &str, starter: Value| {
        saying_starter(&arriving(&fenced, session, MAKER, None), &starter)
    };
    // The room keeps the word of this end's own arrival, so each of
    // the rest is kept from it by the one thing it lacks.
    let rook = said("s-rook", MAKER);
    let began = relayed_as(&link, dir.path(), (MAKER, true, true), rook).await;
    assert!(began.is_ok(), "the proved end's begins: {began:?}");
    let mut lines = 0;
    assert_eq!(
        left_last(dir.path(), &mut lines),
        (true, json!(MAKER), json!("OSPREY")),
        "the proved end's is booked as relayed, naming the starter it said"
    );
    // Each with whether it is booked the person's, as its maker's
    // relay over a link a key proved is.
    let auk = said("s-auk", MAKER);
    let wren = said("s-wren", BESIDE);
    let kite = said("s-kite", BESIDE);
    let trees = said(QUEST, MAKER);
    let nothing = saying_starter(&declaring_none(&fenced), &osprey);
    let tern = unfit("s-tern", json!("person"));
    let no_address = unfit("s-teal", json!({"cell": "no address"}));
    let swan = unfit("s-swan", json!(7));
    for (what, marked, by_person, start) in [
        ("no key proved", (MAKER, false, true), false, auk),
        ("no claim held on", (BESIDE, true, false), false, wren),
        ("it leaves another than", (MAKER, true, true), true, kite),
        ("only shaped as one from", (MAKER, true, true), true, shaped),
        ("its own trees from", (MAKER, true, true), true, trees),
        ("no arrival from", (MAKER, true, true), true, nothing),
        ("the person said of", (MAKER, true, true), true, tern),
        ("no address said of", (MAKER, true, true), true, no_address),
        ("a number said of", (MAKER, true, true), true, swan),
    ] {
        let began = relayed_as(&link, dir.path(), marked, start).await;
        assert!(began.is_ok(), "{what} {marked:?} begins: {began:?}");
        assert_eq!(
            left_last(dir.path(), &mut lines),
            (by_person, json!(marked.0), Value::Null),
            "{what} {marked:?} is booked as relayed, naming no starter"
        );
    }
    // An asker that speaks for no link, then sessions that run as the
    // node's own account, any of which may open its socket.
    let began_at = link.client_started;
    link.client_started = Some(311);
    for session in ["s-gull", "s-dove"] {
        let began = relayed_as(&link, dir.path(), (MAKER, true, true), said(session, MAKER)).await;
        assert!(began.is_ok(), "{session}'s arrival begins: {began:?}");
        assert_eq!(
            left_last(dir.path(), &mut lines),
            (false, json!(MAKER), Value::Null),
            "{session}'s is booked as relayed, naming no starter"
        );
        (link.client_started, link.starts_apart) = (began_at, false);
    }
    // And its maker's relay, the person's and proved by a key, asked
    // by an end that holds no claim on its maker: the person's line
    // asks the claim itself.
    let bare = tempfile::tempdir().expect("a temporary folder");
    let (unclaimed, fenced) = a_room(bare.path(), Keeps::AsAWorker, false);
    let start = saying_starter(&arriving(&fenced, "s-lark", MAKER, None), &osprey);
    let began = relayed_as(&unclaimed, bare.path(), (MAKER, true, true), start).await;
    assert!(began.is_ok(), "an unclaimed end's begins: {began:?}");
    assert_eq!(
        left_last(bare.path(), &mut 0),
        (true, json!(MAKER), Value::Null),
        "an end holding no claim on its maker is booked the person's, naming no starter"
    );
}

// The same order: what a node says afar of the starter is what its
// own book read of the carry it kept, and never what the ask said,
// which any session may say of any session.
#[tokio::test]
async fn an_arrival_sent_afar_says_the_starter_this_node_read_and_never_as_the_ask_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    // Two carries this node kept to tern, each of a session its book
    // said OSPREY started: one WCJQSG ordered, one the person's.
    let now = jiff::SignedDuration::ZERO;
    let mut ferrys = carry_line(QUEST, "s-ferry", "tern", ("WCJQSG", WHY), now);
    let mut kelps = carry_line(QUEST, "s-kelp", "tern", ("person", ""), now);
    (ferrys["starter"], kelps["starter"]) = (json!("OSPREY"), json!("OSPREY"));
    fs::write(&skiff.carries, format!("{ferrys}\n{kelps}\n")).expect("its carries are kept");
    let forged = json!({"cell": "KESTRL1"});
    let agents = || {
        let by = By::Agent(crate::declared::Kind::None);
        (by, Some("s-asker".to_owned()))
    };
    let arrival = |session: &str| {
        let one = crate::carry::Done {
            session: session.to_owned(),
            started_before: None,
        };
        Start {
            once: None,
            ..crate::carry::arriving(QUEST, "skiff", "tern", &one, None)
        }
    };
    let ferry = saying_starter(
        &ordered_start(QUEST, "s-ferry", ("skiff", "tern"), WHY),
        &forged,
    );
    let unkept = saying_starter(
        &ordered_start(QUEST, "s-gull", ("skiff", "tern"), WHY),
        &forged,
    );
    let kelp = saying_starter(&arrival("s-kelp"), &forged);
    let unsaid = saying_starter(&arrival("s-kelp"), &forged);
    for (by, start) in [
        (agents(), ferry),
        (agents(), unkept),
        ((By::Person, None), kelp),
        (agents(), unsaid),
    ] {
        let began = skiff.counted(by, start, 0, Whither::Placed, None).await;
        assert!(
            began.is_ok(),
            "tern's node answers it as started: {began:?}"
        );
    }
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let said: Vec<Option<&Value>> = relayed.iter().map(|one| one.get("starter")).collect();
    let osprey = json!({"cell": "OSPREY"});
    assert_eq!(
        said,
        [Some(&osprey), None, Some(&osprey), None],
        "an ordered carry's arrival and the person's say the starter their lines kept; \
         one of no carry kept, and an agent's ask of the person's, say none: {relayed:?}"
    );
}

// The same order: on the wire the word is a cell, and anything else
// reads as none, costing the start that word alone.
#[test]
fn a_start_says_a_starter_as_a_cell_and_reads_anything_else_as_none() {
    let start = start_of_skiff();
    let read = |starter: Value| {
        let said = serde_json::to_value(saying_starter(&start, &starter)).expect("JSON");
        said.get("starter").cloned()
    };
    let osprey = json!({"cell": "OSPREY"});
    assert_eq!(read(osprey.clone()), Some(osprey), "a cell is said again");
    for unfit in [
        json!("person"),
        json!("OSPREY"),
        json!({"cell": "no address"}),
        json!({"cell": 7}),
        json!(7),
        Value::Null,
    ] {
        assert_eq!(read(unfit.clone()), None, "{unfit} is read as none");
    }
}

// The limit that order landed with: a machine whose sessions run as
// its node's account can prove no asker a link's end, so it kept no
// starter a relaying node said, and a session carried away from it
// and brought back was booked naming none, its next carry leaving
// with none. The node that carried it away kept who started it on
// that carry's line, so a word that says the same cell is kept, and
// no other: not one the session gained while away, nor none.
#[tokio::test]
async fn a_node_proving_no_end_keeps_a_said_starter_its_own_carry_there_kept_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A machine a person works on that keeps no maker, its sessions
    // running as its node's account: every link's relay is theirs.
    let (mut home, fenced) = a_room(dir.path(), Keeps::None, true);
    home.starts_apart = false;
    home.carries = dir.path().join("carries.jsonl");
    let kept = |quest: &str, session: &str, (from, to): (&str, &str)| {
        let mut line = carry_line(
            quest,
            session,
            to,
            ("person", ""),
            jiff::SignedDuration::ZERO,
        );
        (line["from"], line["starter"]) = (json!(from), json!("OSPREY"));
        format!("{line}\n")
    };
    let there = ("skiff", BESIDE);
    let carries = [
        kept(QUEST, "s-heron", there),
        kept(QUEST, "s-ibis", there),
        kept(QUEST, "s-swan", there),
        kept("QEST-20261107-TERN", "s-teal", there),
        kept(QUEST, "s-wren", (MAKER, BESIDE)),
        kept(QUEST, "s-gull", ("skiff", MAKER)),
    ];
    fs::write(&home.carries, carries.concat()).expect("its carries are kept");
    let (osprey, kestrl) = (json!({"cell": "OSPREY"}), json!({"cell": "KESTRL"}));
    let (same, none) = (json!("OSPREY"), Value::Null);
    let mut booked = 0;
    for (session, said, left) in [
        // Said as its own carry there kept it.
        ("s-heron", Some(&osprey), &same),
        // Another cell said, none said.
        ("s-ibis", Some(&kestrl), &none),
        ("s-swan", None, &none),
        // Its carry kept in another quest, as from another machine,
        // as to another machine; and no carry of it kept.
        ("s-teal", Some(&osprey), &none),
        ("s-wren", Some(&osprey), &none),
        ("s-gull", Some(&osprey), &none),
        ("s-kite", Some(&osprey), &none),
    ] {
        let unsaid = arriving(&fenced, session, BESIDE, None);
        let start = said.map_or_else(|| unsaid.clone(), |said| saying_starter(&unsaid, said));
        let began = relayed_as(&home, dir.path(), (BESIDE, true, false), start).await;
        assert!(began.is_ok(), "{session}'s arrival begins: {began:?}");
        assert_eq!(
            left_last(dir.path(), &mut booked),
            (true, json!(BESIDE), left.clone()),
            "{session}'s is booked the person's, naming {left}"
        );
    }
}

// The same on a room, of a word its maker's end relays holding no
// claim of the room's on that machine: it is kept where the room's
// own carry there kept that cell. And what a proved end says stands
// over the room's own line, its saying none too.
#[tokio::test]
async fn a_room_keeps_an_unproved_starter_its_own_carry_kept_and_a_proved_ends_over_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut room, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    room.carries = dir.path().join("carries.jsonl");
    let kept = |session: &str| {
        let mut own = carry_line(
            QUEST,
            session,
            MAKER,
            ("person", ""),
            jiff::SignedDuration::ZERO,
        );
        own["starter"] = json!("OSPREY");
        format!("{own}\n")
    };
    let carries = [kept("s-rook"), kept("s-crow"), kept("s-daw")];
    fs::write(&room.carries, carries.concat()).expect("its carries are kept");
    let (osprey, kestrl) = (json!({"cell": "OSPREY"}), json!({"cell": "KESTRL"}));
    let mut booked = 0;
    let unproved = saying_starter(&arriving(&fenced, "s-rook", MAKER, None), &osprey);
    let began = relayed_as(&room, dir.path(), (MAKER, true, true), unproved).await;
    assert!(began.is_ok(), "its arrival begins: {began:?}");
    assert_eq!(
        left_last(dir.path(), &mut booked),
        (true, json!(MAKER), json!("OSPREY")),
        "a word no claim stands behind is kept as the room's own carry says the same"
    );
    ends_link_with(&mut room, dir.path(), MAKER);
    let unsaid = arriving(&fenced, "s-crow", MAKER, None);
    let other = saying_starter(&arriving(&fenced, "s-daw", MAKER, None), &kestrl);
    for (start, left) in [(unsaid, Value::Null), (other, json!("KESTRL"))] {
        let began = relayed_as(&room, dir.path(), (MAKER, true, true), start).await;
        assert!(began.is_ok(), "its arrival begins: {began:?}");
        assert_eq!(
            left_last(dir.path(), &mut booked),
            (true, json!(MAKER), left.clone()),
            "a proved end's word stands over the room's own line: {left}"
        );
    }
}

// A session this node brings back itself, once the carry it carried
// on failed with nothing started where it went, ran here again in a
// hold booked as a new start, the starter its carry's line kept read
// by nothing: its next carry left naming none, or the cell that
// asked the failed one.
#[tokio::test]
async fn a_session_brought_back_after_its_carry_failed_keeps_the_starter_it_left_with() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    // Its carry's line as this node kept it, naming who started the
    // hold the session ran in here then.
    let kept = fs::read_to_string(&skiff.carries).expect("its carries are kept");
    let mut line: Value = serde_json::from_str(kept.trim()).expect("one carry's line");
    line["starter"] = json!("OSPREY");
    fs::write(&skiff.carries, format!("{line}\n")).expect("its carries are kept");
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
    tokio::pin!(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    let (_, relayed, left) = left_last(dir.path(), &mut 0);
    assert_eq!(
        (relayed, left),
        (Value::Null, json!("OSPREY")),
        "the start that brings it back is booked naming the starter its carry's line kept"
    );
    assert!(
        booked_last(dir.path())["left_with_no_starter"].is_null(),
        "and not as one that left with none"
    );
    assert_eq!(
        skiff.starts.starters().of(&skiff.machine, &held),
        Some("OSPREY"),
        "so the book names that cell the starter of the hold it runs in again"
    );
}

// The same bringing back where the failed carry's line names no
// starter, as of a session the person started. The start counts
// toward the cell that ordered the carry, so the book named that
// cell the starter of a hold it never started: it could end a session
// no cell could before, and the session's next carry left naming it.
#[tokio::test]
async fn a_session_brought_back_names_no_starter_where_its_failed_carry_kept_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "OSPREY");
    // OSPREY's session, which ordered the carry, runs here yet, and
    // the node asks as it was judged then: an agent, its starts
    // counted toward that session, where fences run a command.
    let orderer = json!({"session": "s-osprey", "addresses": ["OSPREY"], "groups": [],
                         "busy": false, "state": "listening", "quest": "QEST-1",
                         "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here("s-osprey", orderer, true);
    skiff.read_sessions();
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::None),
        charged: Some("s-osprey".to_owned()),
        unfenced: None,
        sprouted_from: None,
    }));
    let failing = carry_fails(&skiff, (&session, began), "OSPREY", ("push", "it failed"));
    tokio::pin!(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    let line = booked_last(dir.path());
    assert_eq!(
        (&line["started_by"], &line["left_started_by"]),
        (&json!("OSPREY"), &Value::Null),
        "the start counts toward the cell that ordered, and names no starter: {line}"
    );
    let unstarted = &line["left_with_no_starter"];
    assert_eq!(unstarted, &json!("s-harbour"), "and says so: {line}");
    assert_eq!(
        skiff.starts.starters().of(&skiff.machine, &held),
        None,
        "so the book names no starter of the hold it runs in again"
    );
    let named = skiff.starts.named();
    let quest = named.of(&skiff.machine, &held);
    let quest = quest.and_then(|naming| naming.quest.clone());
    assert_eq!(
        (&line["quest"], quest),
        (&json!("QEST-1"), None),
        "nor the quest its line keeps as its starter's: {line}"
    );
    let again = Session {
        held: Some(held.clone()),
        ..session.clone()
    };
    assert_eq!(
        skiff.starter_left(&again),
        None,
        "nor its next carry's line"
    );
    // The same words asked without the mark the node lays on its own
    // bringing back are no such start: asked so while the person has
    // stopped starts, they are refused for the stop and kept.
    skiff.starts.stop().expect("starts are stopped");
    let same = skiff.back_start("s-harbour");
    let asked = answered(&skiff, Ok(Request::Start(same))).await;
    let refused = booked_last(dir.path());
    let why = refused["refused"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("the person stopped") && refused["left_with_no_starter"].is_null(),
        "the same words with no mark are booked without the word: {asked:?} {refused}"
    );
}

// Our round on the change that held a carry line's starter to the
// node's own reading (000008): the line still took every other word
// its caller handed it over what the node judged, and a hold where
// the node names none. Our round on this mend (000010) added the
// word a node lays on the line as it reads it, of a carry it settled.
// No caller hands one of them yet.
#[tokio::test]
async fn a_carrys_line_keeps_what_its_node_judged_over_any_word_handed_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut room = skiff_room(dir.path(), &store);
    // Its book says KESTRL started the hold the seat runs in.
    let booked = json!({"at": 1, "by": {"Agent": "fence"}, "started_by": "KESTRL",
                        "machine": "skiff", "held": "5e551011"});
    let book = dir.path().join("starts.jsonl");
    fs::write(&book, format!("{booked}\n")).expect("its book is written");
    room.starts = Arc::new(starts::Starts::at(book));
    store.start_here("01b2", presence("01b2", "7WRKR1"), true);
    room.read_sessions();
    let target = Session {
        held: Some("5e551011".to_owned()),
        ..listed(&room, "01b2")
    };
    let said = json!({"act": ordered::ACT, "to": "tern", "why": WHY});
    let long_ago = json!("2020-01-01T00:00:00Z");
    let handed = json!({"itself": true, "by": "OSPREY", "session": "02c3",
                        "address": "OSPREY", "from": "tern", "to": "heron",
                        "why": "any", "fence": "none", "ran": "none",
                        "held": "h-9", "starter": "OSPREY", "at": &long_ago,
                        "settle": {"did": "settled"}});
    let mut lines = Vec::new();
    for extra in [json!({"itself": true}), handed] {
        let by = ("7WRKR1", ForWhom::ASeat(None, crate::declared::Kind::Fence));
        let judged = room.carry_judged_from_here(&target, "7WRKR1", &said, by, extra);
        lines.push(judged.await.expect("the carry is judged").2);
    }
    let (plain, kept) = (&lines[0], &lines[1]);
    assert_eq!(
        (&plain["starter"], &plain["by"], &plain["session"]),
        (&json!("KESTRL"), &json!("7WRKR1"), &json!("01b2")),
        "the node's own reading of the carry: {plain}"
    );
    assert_eq!(
        (plain.get("held"), plain.get("settle")),
        (None, None),
        "which names no hold where a person works, and settles nothing: {plain}"
    );
    assert_ne!(kept["at"], long_ago, "its time is the node's own: {kept}");
    let judged = [
        "by", "session", "address", "from", "to", "why", "fence", "ran", "held", "starter",
        "settle",
    ];
    for word in judged {
        assert_eq!(
            kept.get(word),
            plain.get(word),
            "`{word}` is as the node judged it, whatever it was handed: {kept}"
        );
    }
    assert_eq!(
        kept["itself"],
        json!(true),
        "and a word of its caller's own is kept"
    );
}

// The owner seat's rank (9 Dec 2026) on the crossing cell's word: a
// carry moves a hold and starts none, so it makes nobody a starter
// who was not one. The arrival of an ordered carry whose line kept no
// starter, as of a session the person started, counts toward the
// cell that asked it, and the book named that cell the starter of
// the hold it landed in: it could end there, through this node, a
// session no cell could end before it was carried.
#[tokio::test]
async fn an_ordered_carrys_arrival_names_no_starter_where_its_line_kept_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let _relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    // One carry this node kept to tern, by WCJQSG's order, of a
    // session its book named no starter of; none kept of s-heron.
    let now = jiff::SignedDuration::ZERO;
    let gulls = carry_line(QUEST, "s-gull", "tern", ("WCJQSG", WHY), now);
    fs::write(&skiff.carries, format!("{gulls}\n")).expect("its carry is kept");
    let mut booked = Vec::new();
    for session in ["s-heron", "s-gull"] {
        let by = By::Agent(crate::declared::Kind::None);
        let by = (by, Some("s-asker".to_owned()));
        let start = ordered_start(QUEST, session, ("skiff", "tern"), WHY);
        let asked = skiff.counted(by, start, 0, Whither::Placed, None).await;
        let Ok(Response::Started(began)) = &asked else {
            panic!("tern's node answers {session} as started: {asked:?}");
        };
        let starters = skiff.starts.starters();
        let starter = starters.of("tern", &began.held).map(str::to_owned);
        booked.push((booked_last(dir.path()), starter, began.held.clone()));
    }
    let (line, starter, _) = &booked[0];
    assert!(
        line["left_with_no_starter"].is_null() && starter.as_deref() == Some("KESTRL1"),
        "a start of no carry this node kept is its asker's: {line} {starter:?}"
    );
    let (line, starter, held) = &booked[1];
    assert_eq!(
        (&line["started_by"], &line["left_with_no_starter"]),
        (&json!("KESTRL1"), &json!("s-gull")),
        "the arrival counts toward the cell that asked it, and says it left with none: {line}"
    );
    assert_eq!(
        starter, &None,
        "so the book names no starter of the hold it lands in"
    );
    // The cell that asked ends it no more through this node, which
    // sends an end on only for the starter its book names.
    let sessions = skiff.lock().state.sessions();
    let asker = hold::end::Asker::Session("KESTRL1".to_owned());
    let ending = skiff.end_away(held, asker, (None, None), &sessions);
    let ended = tokio::time::timeout(PATIENCE, ending).await;
    let refused = ended
        .expect("its end is answered")
        .expect_err("nothing ends");
    assert!(
        refused.contains("didn't start it through this node"),
        "its end is refused here and sent nowhere: {refused}"
    );
}

// Our round on the change before this one (000011), and the keepers
// of a failed carry and of the mover before it: the arrival's starter
// was read off a line kept within the hour, where a carry the node
// carries on may wait an hour for its session to leave before it
// asks its arrival, and placement reads the line for two. An arrival
// asked in the second hour named the cell that asked it and lost the
// starter its line kept.
#[tokio::test]
async fn an_arrival_asked_in_its_carrys_second_hour_reads_its_line_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let _relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    // Three carries this node kept to tern by WCJQSG's order: two
    // ten minutes inside the two hours an arrival is placed by, one
    // of a session its book said OSPREY started and one of a session
    // it named no starter of, and one ten minutes past them. Our
    // round on this test (000012) had it hold each end of the bound,
    // and tell a line left unread from one read as naming none.
    let ago = jiff::SignedDuration::from_mins;
    let mut ferrys = carry_line(QUEST, "s-ferry", "tern", ("WCJQSG", WHY), ago(110));
    let kelps = carry_line(QUEST, "s-kelp", "tern", ("WCJQSG", WHY), ago(110));
    let mut gulls = carry_line(QUEST, "s-gull", "tern", ("WCJQSG", WHY), ago(130));
    (ferrys["starter"], gulls["starter"]) = (json!("OSPREY"), json!("OSPREY"));
    let kept = format!("{ferrys}\n{kelps}\n{gulls}\n");
    fs::write(&skiff.carries, kept).expect("its carries are kept");
    let mut booked = Vec::new();
    for session in ["s-ferry", "s-kelp", "s-gull"] {
        let by = By::Agent(crate::declared::Kind::None);
        let by = (by, Some("s-asker".to_owned()));
        let start = ordered_start(QUEST, session, ("skiff", "tern"), WHY);
        let asked = skiff.counted(by, start, 0, Whither::Placed, None).await;
        let Ok(Response::Started(began)) = &asked else {
            panic!("tern's node answers {session} as started: {asked:?}");
        };
        let starters = skiff.starts.starters();
        let starter = starters.of("tern", &began.held).map(str::to_owned);
        let unstarted = booked_last(dir.path())["left_with_no_starter"].clone();
        booked.push((starter, unstarted));
    }
    let named = |cell: &str| Some(cell.to_owned());
    assert_eq!(
        booked,
        [
            (named("OSPREY"), Value::Null),
            (None, json!("s-kelp")),
            (None, Value::Null),
        ],
        "each hold's starter by the book, and the session its line says left with none"
    );
    // Past the two hours the line is read no more, and the arrival
    // of a session this node carried that matches no carry names
    // nobody, by a word of its own.
    let last = booked_last(dir.path());
    assert_eq!(
        (&last["started_by"], &last["arrival_matched_no_carry"]),
        (&json!("KESTRL1"), &json!("s-gull")),
        "it counts toward its asker and says it matched no carry: {last}"
    );
}

// Our round on the protocol's words for a starter (000020): an
// ordered carry's arrival is that carry's by its words, whoever asks
// it, so the person asking one books the starter its carry's line
// kept, or that its session left with none, on a line booked as
// theirs. No test asked one as the person.
#[tokio::test]
async fn the_person_asking_an_ordered_carrys_arrival_books_what_its_line_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let _relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    // Two carries this node kept to tern by WCJQSG's order: one of a
    // session its book said OSPREY started, one of a session it
    // named no starter of.
    let now = jiff::SignedDuration::ZERO;
    let mut ferrys = carry_line(QUEST, "s-ferry", "tern", ("WCJQSG", WHY), now);
    let kelps = carry_line(QUEST, "s-kelp", "tern", ("WCJQSG", WHY), now);
    ferrys["starter"] = json!("OSPREY");
    fs::write(&skiff.carries, format!("{ferrys}\n{kelps}\n")).expect("its carries are kept");
    let mut booked = Vec::new();
    for session in ["s-ferry", "s-kelp"] {
        let start = ordered_start(QUEST, session, ("skiff", "tern"), WHY);
        let by = (By::Person, None);
        let asked = skiff.counted(by, start, 0, Whither::Placed, None).await;
        let Ok(Response::Started(began)) = &asked else {
            panic!("tern's node answers {session} as started: {asked:?}");
        };
        let starters = skiff.starts.starters();
        let starter = starters.of("tern", &began.held).map(str::to_owned);
        let line = booked_last(dir.path());
        let unstarted = line["left_with_no_starter"].clone();
        booked.push((line["by"].clone(), starter, unstarted));
    }
    let persons = json!("Person");
    assert_eq!(
        booked,
        [
            (persons.clone(), Some("OSPREY".to_owned()), Value::Null),
            (persons, None, json!("s-kelp")),
        ],
        "each is booked as the person's, with its line's starter or that it left with none"
    );
}

// The owner seat's rank of 9 December 2026 (a6b23dbb), its second
// step: a room that takes a room beside's relay as an agent's names
// whichever cell it counts the start toward, and a word on the wire
// was to say where the session left with none. A room's own end of
// the link asks such a relay, and its node writes its seats'
// presences, naming itself their owner, so no seat's claim marks
// that end: the start counts toward no cell, the very cell that
// ordered the carry seated there too, and the book names none
// already, where it names the starter a relay says.
#[tokio::test]
async fn a_room_names_no_starter_of_an_arrival_a_room_besides_relay_says_none_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), BESIDE);
    // The link's end is one the node dialled, so the node is its
    // parent, and the cell that ordered the carries is seated here,
    // its presence written as the worker socket writes one.
    let node = std::process::id();
    let procs = dir.path().join("proc");
    let dialled = format!("Name:\tmycelium\nPPid:\t{node}\n");
    fs::write(procs.join("31").join("status"), dialled).expect("its parent is the node");
    let own = procs.join(node.to_string());
    fs::create_dir_all(&own).expect("the node's own folder is made");
    fs::write(own.join("status"), "Name:\tmycelium\nPPid:\t1\n").expect("its status");
    let group = "0::/user.slice/user-1000.slice/session-4.scope\n";
    fs::write(own.join("cgroup"), group).expect("its group");
    let seat = json!({
        "session": "s-seat", "addresses": ["WCJQSG"], "groups": [],
        "state": "working", "at": "2026-12-09T09:30:00Z", "fence": "none",
    });
    (link.store)
        .put_own_presence("s-seat", &seat)
        .expect("the node writes its seat's presence");
    link.read_sessions();
    let osprey = json!({"cell": "OSPREY"});
    let heron = arriving(&fenced, "s-heron", BESIDE, Some("WCJQSG"));
    let said = saying_starter(&heron, &osprey);
    let unsaid = arriving(&fenced, "s-kite", BESIDE, Some("WCJQSG"));
    let mut named = Vec::new();
    for start in [said, unsaid] {
        let began = relayed_as(&link, dir.path(), (BESIDE, true, false), start).await;
        assert!(began.is_ok(), "a room beside's relay begins: {began:?}");
        let booked = booked_last(dir.path());
        assert!(booked["by"].get("Agent").is_some(), "an agent's: {booked}");
        assert_eq!(booked["started_by"], Value::Null, "no cell's: {booked}");
        let held = booked["held"].as_str().expect("it landed").to_owned();
        let starters = link.starts.starters();
        named.push(starters.of("skiff", &held).map(str::to_owned));
    }
    assert_eq!(
        named,
        [Some("OSPREY".to_owned()), None],
        "the book names the starter such a relay says, and nobody where it says none"
    );
}

// The crossing cell's rule of 9 December 2026 (d92c688d), on our
// round's finding (000011): a starter's name was taken off an arrival
// only where its words matched a carry's line, so a cell that asked
// the arrival of a session this node had carried away, one word
// changed or one more said, was booked the starter of the hold it
// landed in and could end it. An agent's start shaped as the arrival
// of a session this node kept a carry of names nobody where it
// matches none: not its asker, nor the starter of a line it did not
// match. Nor does an agent's asking of the person's carry's arrival,
// word for word, which only the person's asking makes that carry's.
#[tokio::test]
async fn an_arrival_worded_past_its_carrys_line_names_no_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let _relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    // Two carries this node kept to tern, each of a session its book
    // said OSPREY started: one WCJQSG ordered, one the person's; one
    // its record says left another machine; none kept of s-heron.
    let now = jiff::SignedDuration::ZERO;
    let mut gulls = carry_line(QUEST, "s-gull", "tern", ("WCJQSG", WHY), now);
    let mut kelps = carry_line(QUEST, "s-kelp", "tern", ("person", ""), now);
    (gulls["starter"], kelps["starter"]) = (json!("OSPREY"), json!("OSPREY"));
    let mut doves = carry_line(QUEST, "s-dove", "tern", ("WCJQSG", WHY), now);
    doves["from"] = json!("wren");
    let kept = format!("{gulls}\n{kelps}\n{doves}\n");
    fs::write(&skiff.carries, kept).expect("its carries are kept");
    let kelp = crate::carry::Done {
        session: "s-kelp".to_owned(),
        started_before: None,
    };
    let unordered = Start {
        once: None,
        ..crate::carry::arriving(QUEST, "skiff", "tern", &kelp, None)
    };
    let worded = |session: &str, why: &str, more: Option<&str>| {
        let mut start = ordered_start(QUEST, session, ("skiff", "tern"), why);
        start.command.extend(more.map(str::to_owned));
        start
    };
    let other = "another reason";
    let (mut named, mut held) = (Vec::new(), Vec::new());
    for start in [
        worded("s-gull", WHY, None),
        worded("s-gull", other, None),
        worded("s-gull", WHY, Some("one word more")),
        worded("s-heron", other, None),
        worded("s-dove", other, None),
        unordered,
    ] {
        let by = By::Agent(crate::declared::Kind::None);
        let by = (by, Some("s-asker".to_owned()));
        let asked = skiff.counted(by, start, 0, Whither::Placed, None).await;
        let Ok(Response::Started(began)) = &asked else {
            panic!("tern's node answers it as started: {asked:?}");
        };
        let starters = skiff.starts.starters();
        let cell = starters.of("tern", &began.held).map(str::to_owned);
        let shown = skiff.starts.named();
        let quest = shown.of("tern", &began.held);
        named.push((cell, quest.is_some_and(|naming| naming.quest.is_some())));
        held.push(began.held.clone());
    }
    let named: Vec<(Option<&str>, bool)> = named
        .iter()
        .map(|(cell, quest)| (cell.as_deref(), *quest))
        .collect();
    assert_eq!(
        named,
        [
            (Some("OSPREY"), false),
            (None, false),
            (None, false),
            (Some("KESTRL1"), true),
            (Some("KESTRL1"), true),
            (None, false),
        ],
        "its line's starter of its own arrival, nobody of that session's worded \
         otherwise, its asker and its asker's quest of a session this node carried \
         nowhere or from no machine of its own, and nobody of the person's carry's \
         arrival an agent asks"
    );
    // Neither the cell that asked it nor the starter of the line it
    // did not match ends such a hold through this node.
    let sessions = skiff.lock().state.sessions();
    for cell in ["KESTRL1", "OSPREY"] {
        let asker = hold::end::Asker::Session(cell.to_owned());
        let ending = skiff.end_away(&held[1], asker, (None, None), &sessions);
        let ended = tokio::time::timeout(PATIENCE, ending).await;
        let refused = ended
            .expect("its end is answered")
            .expect_err("nothing ends");
        assert!(
            refused.contains("didn't start it through this node"),
            "{cell}'s end is refused here and sent nowhere: {refused}"
        );
    }
}

// Our round on that change (000014) and the crossing cell's row on
// it: the log said such a start as each was asked, before the join
// under its name, so one asked again under its name, answered the
// first's start and kept on no line, was said again, and read the
// record of carries twice to say it. It is said of the start whose
// line is kept.
#[tokio::test]
async fn a_missed_arrival_asked_again_under_its_name_is_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let _relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    let now = jiff::SignedDuration::ZERO;
    let gulls = carry_line(QUEST, "s-gull", "tern", ("WCJQSG", WHY), now);
    fs::write(&skiff.carries, format!("{gulls}\n")).expect("its carry is kept");
    // The arrival as a carry gives it, its name with it, for a reason
    // the kept carry doesn't give.
    let ordered = crate::carry::Ordered {
        by: "WCJQSG".to_owned(),
        why: "another reason".to_owned(),
    };
    let gull = crate::carry::Done {
        session: "s-gull".to_owned(),
        started_before: None,
    };
    let start = crate::carry::arriving(QUEST, "skiff", "tern", &gull, Some(&ordered));
    let mut held = Vec::new();
    for _ in 0..2 {
        let by = By::Agent(crate::declared::Kind::None);
        let by = (by, Some("s-asker".to_owned()));
        let asked = skiff
            .counted(by, start.clone(), 0, Whither::Placed, None)
            .await;
        let Ok(Response::Started(began)) = &asked else {
            panic!("tern's node answers it as started: {asked:?}");
        };
        held.push(began.held.clone());
    }
    assert_eq!(held[0], held[1], "asked again, it is the first's start");
    let missed = crate::lines::said()
        .iter()
        .filter(|line| line.contains("is the arrival of no carry it kept"))
        .count();
    assert_eq!(missed, 1, "said of the start whose line is kept");
}

// The same round's rows, the edges of that reading as it stands
// that no test held: a carry kept before the week this node looks
// back is none it kept, so its arrival worded otherwise is its
// asker's; and the person's start writes no such word, whatever it
// matches.
#[tokio::test]
async fn a_missed_arrival_past_the_week_is_its_askers_and_the_persons_says_no_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let _relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    let (week, now) = (
        jiff::SignedDuration::from_hours(8 * 24),
        jiff::SignedDuration::ZERO,
    );
    let gulls = carry_line(QUEST, "s-gull", "tern", ("WCJQSG", WHY), week);
    let kelps = carry_line(QUEST, "s-kelp", "tern", ("WCJQSG", WHY), now);
    fs::write(&skiff.carries, format!("{gulls}\n{kelps}\n")).expect("its carries are kept");
    let agent = By::Agent(crate::declared::Kind::None);
    let agent = (agent, Some("s-asker".to_owned()));
    let mut read = Vec::new();
    for (by, session) in [(agent, "s-gull"), ((By::Person, None), "s-kelp")] {
        let start = ordered_start(QUEST, session, ("skiff", "tern"), "another reason");
        let asked = skiff.counted(by, start, 0, Whither::Placed, None).await;
        let Ok(Response::Started(began)) = &asked else {
            panic!("tern's node answers it as started: {asked:?}");
        };
        let word = booked_last(dir.path())["arrival_matched_no_carry"].clone();
        let starters = skiff.starts.starters();
        read.push((starters.of("tern", &began.held).map(str::to_owned), word));
    }
    assert_eq!(
        read,
        [
            (Some("KESTRL1".to_owned()), Value::Null),
            (None, Value::Null),
        ],
        "its asker's past the week, and the person's names none and says no word"
    );
}

// The owner seat's order of 9 December 2026 (d965d80e) is for the
// mover, whose carries a node keeps by its own name, which is no
// address (`ease::by`). Every carry the tests here kept was kept by
// a word that reads as an address, a cell's or `person`, so a
// reading that held a carry's orderer to an address would have cost
// each seat the mover moves the starter its arrival books and says,
// with none of them red, by our round's reading (000024).
#[tokio::test]
async fn an_arrival_of_a_carry_this_node_made_to_ease_itself_says_the_starter_its_line_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    // Two carries this node made to tern to ease itself: one of a
    // session its book said OSPREY started, one of a session it
    // named no starter of.
    let itself = ease::by("skiff");
    let eased = "skiff is short of memory";
    let now = jiff::SignedDuration::ZERO;
    let ordered = (itself.as_str(), eased);
    let mut ferrys = carry_line(QUEST, "s-ferry", "tern", ordered, now);
    let kelps = carry_line(QUEST, "s-kelp", "tern", ordered, now);
    ferrys["starter"] = json!("OSPREY");
    fs::write(&skiff.carries, format!("{ferrys}\n{kelps}\n")).expect("its carries are kept");
    let ordered = crate::carry::Ordered {
        by: itself,
        why: eased.to_owned(),
    };
    let mut booked = Vec::new();
    for session in ["s-ferry", "s-kelp"] {
        let one = crate::carry::Done {
            session: session.to_owned(),
            started_before: None,
        };
        let start = Start {
            once: None,
            ..crate::carry::arriving(QUEST, "skiff", "tern", &one, Some(&ordered))
        };
        let by = By::Agent(crate::declared::Kind::None);
        let by = (by, Some("s-asker".to_owned()));
        let asked = skiff.counted(by, start, 0, Whither::Placed, None).await;
        let Ok(Response::Started(began)) = &asked else {
            panic!("tern's node answers {session} as started: {asked:?}");
        };
        let starters = skiff.starts.starters();
        let starter = starters.of("tern", &began.held).map(str::to_owned);
        let line = booked_last(dir.path());
        let left = line["left_started_by"].clone();
        booked.push((starter, left, line["left_with_no_starter"].clone()));
    }
    assert_eq!(
        booked,
        [
            (Some("OSPREY".to_owned()), json!("OSPREY"), Value::Null),
            (None, Value::Null, json!("s-kelp")),
        ],
        "each hold's starter by the book, the starter its line says its session left \
         with, and the session it says left with none"
    );
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let said: Vec<Option<&Value>> = relayed.iter().map(|one| one.get("starter")).collect();
    assert_eq!(
        said,
        [Some(&json!({"cell": "OSPREY"})), None],
        "and tern's node is told the starter the first line kept, and none of the \
         second: {relayed:?}"
    );
}

// The same carry where it lands, and the step after it: a room books
// the starter its maker's node says of a seat that node carried to
// ease itself, on a line booked the person's as its maker's relay
// is, and the room's own carry of that seat onward keeps on its line
// the cell its book names of the hold the seat landed in
// (`starter_left`). No test read, as that carry does, the line a
// relayed arrival booked.
#[tokio::test]
async fn a_seat_its_makers_node_carried_to_ease_itself_leaves_a_room_by_the_starter_booked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    let itself = ease::by(MAKER);
    let osprey = json!({"cell": "OSPREY"});
    let heron = arriving(&fenced, "s-heron", MAKER, Some(itself.as_str()));
    let said = saying_starter(&heron, &osprey);
    let unsaid = arriving(&fenced, "s-kite", MAKER, Some(itself.as_str()));
    let mut lines = 0;
    let mut left = Vec::new();
    for (session, start) in [("s-heron", said), ("s-kite", unsaid)] {
        let began = relayed_as(&link, dir.path(), (MAKER, true, true), start).await;
        assert!(began.is_ok(), "{session}'s arrival begins: {began:?}");
        let booked = left_last(dir.path(), &mut lines);
        let kept = booked_last(dir.path());
        let held = kept["held"].as_str().expect("it landed").to_owned();
        // The seat as it stands in that hold once it has arrived,
        // among the room's sessions, so the one claim of its hold is
        // read as the carry reads it.
        let seat = Session {
            held: Some(held),
            ..on_quest(session, "HARBOR", "skiff", "idle", QUEST)
        };
        let stood = link.lock().state.sessions();
        link.lock().state.set_sessions(vec![seat.clone()]);
        left.push((booked, link.starter_left(&seat)));
        link.lock().state.set_sessions(stood);
    }
    let starter = ("starter".to_owned(), json!("OSPREY"));
    assert_eq!(
        left,
        [
            ((true, json!(MAKER), json!("OSPREY")), Some(starter)),
            ((true, json!(MAKER), Value::Null), None),
        ],
        "each booked the person's as its maker's relay, with the starter its line says \
         its seat left with, and what the room's next carry of that seat would keep"
    );
}

// Our rounds on the two pins above (000024, 000026): the first lays
// the line of a node's own carry by hand and the second asks what a
// carry would keep without making one, so neither runs the keep that
// writes the line. An older test here runs that keep as a seat's
// carry and reads the line as judged. This runs it as the carry a
// node makes to ease itself and reads the line as kept in the record
// of carries: of a session in a hold whose line in the book is an
// agent's start naming who asked it, and of one whose line differs
// only in being booked as the person's, which names nobody whatever
// it says of who asked.
#[tokio::test]
async fn a_carry_a_node_makes_to_ease_itself_keeps_who_started_the_hold_it_leaves() {
    let mut stand_ins = LetGo::default();
    let agent = By::Agent(crate::declared::Kind::Fence);
    let mut lines = Vec::new();
    // A folder of its own for each case, with nothing between it and
    // the socket: a socket's whole path is bounded, a case's name in
    // it made the socket of the hold stood here that much longer, and
    // a run under a long temporary folder failed at that bound
    // (9 December 2026).
    let cases = [("an-agents", agent), ("the-persons", By::Person)];
    let dirs = cases.map(|_| tempfile::tempdir().expect("a temporary folder"));
    for ((case, by), dir) in cases.into_iter().zip(&dirs) {
        let socket = dir.path().join("work.sock");
        let held = held_of(&socket);
        let (holder, program) = holds_for_real(&held, "5e551011");
        stand_ins.0.extend([holder, program]);
        // The hold's program is the session's own pi, as of a session
        // started held.
        records(&held, "5e551011", Some(P7003.cast_unsigned()));
        let woken = json!({"wake": hold::wake(&held, "5e551011")});
        let mut skiff = easing_skiff_with(&socket, &["remote"], &woken, &harbour_quests()).await;
        // Its book's one line of the hold the session runs in.
        let booked = json!({"at": 1, "by": by, "started_by": "KESTRL",
                            "machine": "skiff", "held": "5e551011"});
        let book = socket.with_file_name("starts.jsonl");
        fs::write(&book, format!("{booked}\n")).expect("its book is written");
        skiff.starts = Arc::new(starts::Starts::at(book));
        let read = skiff.starts.started("5e551011", "skiff");
        assert_eq!(
            read.map(|one| one.by),
            Some(by),
            "{case}: the book's line of that hold is read"
        );
        let sessions = skiff.lock().state.sessions();
        let leaving = sessions.iter().find(|one| one.id == "s-harbour");
        assert_eq!(
            leaving.and_then(|one| one.held.as_deref()),
            Some("5e551011"),
            "{case}: the node sees its session run in that hold"
        );
        let carried = skiff.carry_to_ease(&chose("s-harbour", "tern"), None).await;
        assert_eq!(carried, Ok(()), "{case}: the node carries its session");
        let kept = carry_kept(&socket);
        assert_eq!(
            (&kept["by"], &kept["session"], &kept["from"], &kept["to"]),
            (
                &json!(ease::by("skiff")),
                &json!("s-harbour"),
                &json!("skiff"),
                &json!("tern")
            ),
            "{case}: kept as the node's own carry of it to tern: {kept}"
        );
        lines.push(kept);
    }
    let starters: Vec<Option<&Value>> = lines.iter().map(|kept| kept.get("starter")).collect();
    assert_eq!(
        starters,
        [Some(&json!("KESTRL")), None],
        "the line names the cell the book says started an agent's hold, and none for \
         the person's: {lines:?}"
    );
}

/// Tells the stand-in for /proc beside `socket` that the pi of
/// s-harbour runs below process `parent`.
fn harbours_pi_below(socket: &Path, parent: i32) {
    let status = procs_of(socket).join(P7003.to_string()).join("status");
    fs::write(status, format!("Name:\tpi\nPPid:\t{parent}\n")).expect("its parent is told");
}

/// Stands a second session on `skiff`, s-above, proved owned by a pi
/// of its own, with the pi of s-harbour running below that pi.
fn above_harbours_pi(skiff: &Shared<Memory>, socket: &Path) {
    let at = jiff::Timestamp::now().to_string();
    let above = json!({
        "session": "s-above", "addresses": ["above"], "groups": [], "busy": false,
        "state": "listening", "at": at, "fence": "strict",
        "owner": {"pid": P7004, "startTicks": started_at(P7004)},
    });
    skiff.store.start_here("s-above", above, true);
    pi_runs(socket, P7004, STRICT);
    holds_log(socket, P7004, "s-above");
    harbours_pi_below(socket, P7004);
    skiff.read_sessions();
}

/// A book beside `socket` of two holds agents started on skiff:
/// 5e551011 by KESTRL and 5e552022 by OSPREY.
fn two_booked(socket: &Path) -> Arc<starts::Starts> {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let booked = [("5e551011", "KESTRL"), ("5e552022", "OSPREY")].map(|(hold, starter)| {
        json!({"at": 1, "by": agent, "started_by": starter, "machine": "skiff", "held": hold})
            .to_string()
    });
    let book = socket.with_file_name("starts.jsonl");
    fs::write(&book, format!("{}\n", booked.join("\n"))).expect("its book is written");
    Arc::new(starts::Starts::at(book))
}

// The security register's row on a carry's kept starter (9 December
// 2026): the hold a carry read its starter of was the one the
// session's own presence names. So a session that said a pi host
// holds it left with no starter kept, and one that said it was parked
// by the wake file of another hold left with that hold's. A carry
// that proves which process owns its session reads the starter of
// the hold that process runs in: its program, or below it. It reads
// none where another session's pi is that hold's program and its own
// runs below it, where by reading it left with none before, since no
// carry makes a cell its starter; and none where its process runs in
// no hold, whatever hold its presence names.
#[tokio::test]
async fn a_carrys_line_keeps_the_starter_of_the_hold_its_sessions_process_runs_in() {
    const READS: &str = "reads its starter of 5e551011, the hold its process runs in, where \
                         its presence names";
    const KEEPS_NONE: &str = "keeps no starter, where its presence names";
    // Each case, the program of the hold KESTRL started, where it is
    // no stand-in sleeping, the starter its line must keep, and
    // what the log must say of the hold the line went by.
    let cases = [
        (
            "hosted",
            Some(P7003),
            Some("KESTRL"),
            format!("{READS} no hold of its own"),
        ),
        (
            "anothers-wake",
            Some(P7003),
            Some("KESTRL"),
            format!("{READS} 5e552022"),
        ),
        (
            "below-another",
            Some(P7004),
            None,
            format!("{KEEPS_NONE} no hold of its own: another"),
        ),
        (
            "launcher-between",
            Some(P7005),
            Some("KESTRL"),
            format!("{READS} no hold of its own"),
        ),
        (
            "in-no-hold",
            None,
            None,
            format!("{KEEPS_NONE} 5e551011: its process"),
        ),
    ];
    let dirs = [(); 5].map(|()| tempfile::tempdir().expect("a temporary folder"));
    let mut stand_ins = LetGo::default();
    for ((case, program, starter, logged), dir) in cases.into_iter().zip(&dirs) {
        let socket = dir.path().join("work.sock");
        let held = held_of(&socket);
        let (holder, sleeps) = holds_for_real(&held, "5e551011");
        let (other, others) = holds_for_real(&held, "5e552022");
        stand_ins.0.extend([holder, sleeps, other, others]);
        if let Some(program) = program {
            records(&held, "5e551011", Some(program.cast_unsigned()));
        }
        // The other hold is parked, its session gone.
        records(&held, "5e552022", None);
        let says = match case {
            "hosted" => json!({"hosted": {"host": "x-background", "conversation": "c7"}}),
            "anothers-wake" => json!({"state": "parked", "wake": hold::wake(&held, "5e552022")}),
            "in-no-hold" => json!({"wake": hold::wake(&held, "5e551011")}),
            _ => json!({}),
        };
        let mut skiff = easing_skiff_with(&socket, &["remote"], &says, &harbour_quests()).await;
        match case {
            "below-another" => above_harbours_pi(&skiff, &socket),
            "launcher-between" => {
                // The hold's program is a process no session owns,
                // and the session's pi runs below it.
                pi_runs(&socket, P7005, STRICT);
                harbours_pi_below(&socket, P7005);
            }
            _ => {}
        }
        skiff.starts = two_booked(&socket);
        let before = crate::lines::said().len();
        let carried = skiff.carry_to_ease(&chose("s-harbour", "tern"), None).await;
        assert_eq!(carried, Ok(()), "{case}: the node carries its session");
        let kept = carry_kept(&socket);
        assert_eq!(
            kept.get("starter"),
            starter.map(|cell| json!(cell)).as_ref(),
            "{case}: the starter of the hold its pi runs in, or none: {kept}"
        );
        let said = crate::lines::said();
        let told = said[before..].iter().filter(|line| line.contains(&logged));
        assert_eq!(
            told.count(),
            1,
            "{case}: the log says once which hold the line went by: {said:?}"
        );
    }
}

// The owner seat's order of 9 December 2026 (d23b84ab): a room's node
// carries on the person's carry of its seat to the room beside, and
// the first run of one reads one thing where the seat lands: the
// starter its arrival is booked by. What a room books of a starter
// said to it, and what a node says of one its line kept, each had a
// test on a line the test wrote; none read the line a room's node
// itself keeps of that carry. No room stood here both seats a session
// and is linked to tern, so the line skiff's node kept is laid before
// a skiff that is linked, which is asked the arrival as a node that
// carries on asks it: by its own ask, vouched as the person's, under
// the name a carry gives it. The arrival is built here as a carry
// builds the person's, naming nobody; no carry is run to its start.
#[tokio::test]
async fn the_persons_carry_of_a_rooms_seat_says_the_starter_the_rooms_book_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated(dir.path(), &store).await;
    let seat = listed(&room, "01b2");
    assert_eq!(
        seat.held.as_deref(),
        Some("5e551011"),
        "its node sees its seat run in the hold it started: {:?}",
        seat.presence
    );
    // The room's book names KESTRL as starting that hold.
    let mut asked = as_its_links_end(dir.path(), &room);
    asked.starts = two_booked(&dir.path().join("work.sock"));
    let told = tells_its_seat(&asked, "tern").await;
    // Stopped, so the carry it carries on goes no further: what it
    // then keeps of failing is a later line of the file.
    room.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(
            &told,
            Answer::Ok(Response::Steered {
                carries_on: true,
                ..
            })
        ),
        "its seat is told, and its node carries the carry on: {told:?}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    assert_eq!(
        (&line["by"], &line["session"], line.get("starter")),
        (&json!("person"), &json!("01b2"), Some(&json!("KESTRL"))),
        "kept as the person's, naming the cell its book says started its seat's hold: {line}"
    );
    // A skiff linked to tern keeps that line, alone in a file of its
    // own, and asks as a node that carries on does: with no client,
    // vouched as the person's.
    let far = tempfile::tempdir().expect("a temporary folder");
    let mut linked = skiff_asking_tern(far.path(), &Memory::default(), &[]).await;
    let relayed = tern_keeping_what_it_is_asked(far.path());
    linked.carries = far.path().join("carries.jsonl");
    fs::write(&linked.carries, format!("{line}\n")).expect("the room's line is laid");
    (linked.client, linked.client_started) = (None, None);
    linked.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let one = crate::carry::Done {
        session: "01b2".to_owned(),
        started_before: None,
    };
    let arrival = crate::carry::arriving(seated::QUEST, "skiff", "tern", &one, None);
    let asked = answered(&linked, Ok(Request::Start(arrival))).await;
    let Answer::Ok(Response::Started(began)) = &asked else {
        panic!("tern's node answers it as started: {asked:?}");
    };
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let starters: Vec<Option<&Value>> = relayed.iter().map(|one| one.get("starter")).collect();
    assert_eq!(
        starters,
        [Some(&json!({"cell": "KESTRL"}))],
        "tern's node is told the starter the room's line kept: {relayed:?}"
    );
    let booked = linked.starts.starters();
    assert_eq!(
        (
            booked.of("tern", &began.held),
            &booked_last(far.path())["left_started_by"]
        ),
        (Some("KESTRL"), &json!("KESTRL")),
        "and skiff's own book names that cell of the hold on tern, on a line that says \
         its session left with it"
    );
}

/// Skiff as a room's node ([`skiff_room`]), all it keeps in `dir`,
/// with its seat 01b2 present through its worker socket as a seat's
/// pi presents it, but saying a pi host holds it, and the connection
/// that keeps it present.
async fn skiff_seated_saying_a_host(dir: &Path, store: &Memory) -> (Shared<Memory>, Client) {
    let room = skiff_room(dir, store);
    let door = room.clone();
    let (seat, said) = tokio::task::spawn_blocking(move || {
        let mut seat = client_with(&door, &Holdings::default());
        let mut says = presence("01b2", "7WRKR1");
        says["fence"] = json!("none");
        says["hosted"] = json!({"host": "work-background", "conversation": "c-native"});
        let said = seat.ask(&json!({"Presence": {"presence": says}}));
        (seat, said)
    })
    .await
    .expect("it presents");
    assert_eq!(
        said,
        json!({"Ok": "Present"}),
        "its node keeps its presence"
    );
    room.read_sessions();
    (room, seat)
}

/// Has `room` be a node that launches its machine's sessions as an
/// account, as a room's does, and its own record seat each of
/// `sessions` in its hold 5e551011, saying a host holds it or not,
/// as a look does that finds them all there while the hold's command
/// names one, one look for each; its seats are kept in no file from
/// here on.
pub(super) fn seats_in_its_hold(room: &mut Shared<Memory>, sessions: &[(&str, bool)]) {
    room.launches_as = Some(rustix::process::geteuid().as_raw());
    room.seats = Arc::new(ended::seats::Seats::keeping_in(None, false));
    let found: Vec<_> = (sessions.iter())
        .map(|(session, hosted)| ended::seats::Found {
            session,
            hold: "5e551011",
            hosted: *hosted,
            left: false,
            spoke: None,
        })
        .collect();
    for (session, _) in sessions {
        let command = ["pi", "--session", session].map(str::to_owned);
        let hold = ended::seats::Hold {
            id: "5e551011",
            command: &command,
            since: "2026-12-09T00:00:00Z",
        };
        room.seats
            .look(&found, &[hold], &[], jiff::Timestamp::now())
            .expect("a look");
    }
    for (session, _) in sessions {
        assert!(
            room.seats.sits(session, "5e551011"),
            "{session} sits in the hold by its node's own record"
        );
    }
}

/// The starter the first line `dir`'s carries keep names, and the
/// line.
fn starter_kept_first(dir: &Path) -> (Option<Value>, Value) {
    let kept = fs::read_to_string(dir.join("carries.jsonl")).expect("the carry is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    (line.get("starter").cloned(), line)
}

// The security register's row of 9 December 2026: a room's seat
// writes its own presence, and one that says a pi host holds it was
// read as running in no hold of its own, so the person's carry of it
// kept no starter and its arrival was booked as one that left with
// none: the cell that started it was named nowhere it landed. The
// worker's door keeps what a seat says of a host, since a real
// host's conversations say it, so the starter is read of the hold
// this node's own record seats the session in, alone.
#[tokio::test]
async fn a_rooms_seat_saying_a_host_holds_it_leaves_with_the_starter_its_book_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (mut room, _seat) = skiff_seated_saying_a_host(dir.path(), &store).await;
    let seat = listed(&room, "01b2");
    assert!(
        seat.presence["hosted"].is_object(),
        "its node keeps what its seat said of a host: {:?}",
        seat.presence
    );
    seats_in_its_hold(&mut room, &[("01b2", true)]);
    let mut asked = as_its_links_end(dir.path(), &room);
    asked.starts = two_booked(&dir.path().join("work.sock"));
    let told = tells_its_seat(&asked, "tern").await;
    room.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(&told, Answer::Ok(Response::Steered { .. })),
        "its seat is told the person's carry: {told:?}"
    );
    let (starter, line) = starter_kept_first(dir.path());
    assert_eq!(
        (&line["by"], &line["session"], starter.as_ref()),
        (&json!("person"), &json!("01b2"), Some(&json!("KESTRL"))),
        "kept naming the cell its book says started the hold it sits in: {line}"
    );
}

// The crossing cell's term on the mend above (10 December 2026): the
// book names one starter of a hold, so where this node's record
// keeps another session's seat of that hold too, as of a host's
// conversations, it can't say which of them it started, and a carry
// of one that says a host holds it keeps no starter. Held before
// the mend, which reads the seat of such a one.
#[tokio::test]
async fn a_seat_saying_a_host_whose_hold_seats_another_too_leaves_with_no_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (mut room, _seat) = skiff_seated_saying_a_host(dir.path(), &store).await;
    seats_in_its_hold(&mut room, &[("01b2", true), ("01c3", true)]);
    let mut asked = as_its_links_end(dir.path(), &room);
    asked.starts = two_booked(&dir.path().join("work.sock"));
    assert_eq!(
        asked.starts.starters().of("skiff", "5e551011"),
        Some("KESTRL"),
        "the book names a starter of that hold, so none kept is the node's choice"
    );
    let told = tells_its_seat(&asked, "tern").await;
    room.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(&told, Answer::Ok(Response::Steered { .. })),
        "its seat is told the person's carry: {told:?}"
    );
    let (starter, line) = starter_kept_first(dir.path());
    assert_eq!(
        (&line["session"], starter),
        (&json!("01b2"), None),
        "kept with no starter, the hold being two sessions' seat: {line}"
    );
}

// And the other side of it, our review round of 10 December 2026: a
// seat that says nothing of a host keeps the starter of the hold its
// presence names, though the record keeps an earlier session's seat
// of that hold, as of one that ended there before this one began.
// The mend reads the seat only where the presence names no hold.
#[tokio::test]
async fn a_seat_saying_no_host_keeps_its_starter_though_its_hold_seated_another_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated(dir.path(), &store).await;
    let mut asked = as_its_links_end(dir.path(), &room);
    seats_in_its_hold(&mut asked, &[("01b2", false), ("01c3", false)]);
    asked.starts = two_booked(&dir.path().join("work.sock"));
    let told = tells_its_seat(&asked, "tern").await;
    room.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(&told, Answer::Ok(Response::Steered { .. })),
        "its seat is told the person's carry: {told:?}"
    );
    let (starter, line) = starter_kept_first(dir.path());
    assert_eq!(
        (&line["session"], starter),
        (&json!("01b2"), Some(json!("KESTRL"))),
        "kept naming the cell its book says started the hold its presence names: {line}"
    );
}
