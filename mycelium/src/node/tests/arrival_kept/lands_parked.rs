//! An arrival that lands parked, read by each node as the ordered
//! arrival it says it is: by the node its session leaves, which
//! finds the carry it kept by who ordered it and why, and by the
//! node it lands on, which keeps the word that the carry was kept
//! and starts it as it starts an ordered arrival.
//!
//! A carry software orders of a session at rest gives its arrival a
//! start that runs `pi-carry arrive` alone and starts no pi. A node
//! that read only a waking arrival's words would take it for any
//! other start: counted as new work of the cell that ordered it,
//! said to leave no carry kept behind it, and begun where it lands
//! as a start that fences nothing itself.

use super::*;

/// The start that lands `session` of `quest` parked, from the first
/// of `machines` on the second, as a carry `by` ordered for `why`
/// gives it, asked as often as wanted.
fn landing(quest: &str, session: &str, machines: (&str, &str), (by, why): (&str, &str)) -> Start {
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    let ordered = crate::carry::Ordered {
        by: by.to_owned(),
        why: why.to_owned(),
    };
    let (from, to) = machines;
    let start = crate::carry::parked_arriving(quest, from, to, &one, &ordered)
        .expect("a cell's order, with its reason, rides a parked arrival");
    Start {
        once: None,
        ..start
    }
}

/// What the newest start's line of the book of starts in `dir`
/// says under `key`, null where it says nothing there.
fn booked_under(dir: &Path, key: &str) -> Value {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    let last = starts_said(&book).last().expect("the book holds a start");
    let line: Value = serde_json::from_str(last).expect("a line of the book");
    line[key].clone()
}

// KP0L6A's term of 18 December 2026: the node a session leaves finds
// the carry it kept by who the parked arrival says ordered it and
// why, as it does an ordered arrival's. So it says on the start it
// relays that it kept the carry, and its book keeps the starter the
// session left with; and of one ordered by another cell, or for
// another reason, it says and keeps neither.
#[tokio::test]
async fn the_node_a_session_leaves_finds_its_carry_by_who_a_parked_arrival_says_ordered_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    let now = jiff::SignedDuration::ZERO;
    let mut ferrys = carry_line(QUEST, "s-ferry", "tern", ("WCJQSG", WHY), now);
    ferrys["starter"] = json!("OSPREY");
    fs::write(&skiff.carries, format!("{ferrys}\n")).expect("its carry is kept");
    let to_tern = ("skiff", "tern");
    let cases = [
        (("WCJQSG", WHY), Some(json!(true)), json!("OSPREY")),
        (("WCJQSG", "for no carry"), None, Value::Null),
        (("XUBK2E", WHY), None, Value::Null),
    ];
    for (nth, (order, kept, starter)) in cases.into_iter().enumerate() {
        let start = landing(QUEST, "s-ferry", to_tern, order);
        let began = skiff
            .counted(agents(), start, 0, Whither::Placed, None)
            .await;
        assert!(
            began.is_ok(),
            "tern's node answers it as started: {began:?}"
        );
        let relayed = relayed.lock().expect("no test panicked holding it").clone();
        let said = relayed.get(nth).and_then(|one| one.get("arrival_kept"));
        assert_eq!(
            said,
            kept.as_ref(),
            "ordered by {order:?}, what it says of a carry kept: {relayed:?}"
        );
        assert_eq!(
            booked_under(dir.path(), "left_started_by"),
            starter,
            "ordered by {order:?}, the starter its book says the session left with"
        );
    }
}

// An orchestrator carrying a session at rest begins no new work, so
// its parked arrival spends none of the cell's starts this hour, as
// the waking arrival of the same carry spends none; one that
// differs from the carry kept counts as any start does.
#[tokio::test]
async fn a_carry_an_orchestrator_ordered_starts_a_parked_arrival_uncounted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let why = "it needs the camera";
    let lines = [carry_line(
        QUEST,
        "s-harbour",
        "tern",
        ("WCJQSG", why),
        jiff::SignedDuration::ZERO,
    )];
    let (socket, _stop, _node, _client) = spent_cell(dir.path(), &lines).await;
    let parked = |why| landing(QUEST, "s-harbour", ("skiff", "tern"), ("WCJQSG", why));
    assert!(
        counts(&socket, parked("for no carry")).await,
        "one ordered for another reason counts"
    );
    assert!(
        !counts(&socket, parked(why)).await,
        "the carry's parked arrival is uncounted"
    );
    let newest = booked(socket).await;
    assert!(
        newest.iter().any(|kept| kept["carried"] == "s-harbour"),
        "and is booked as carried: {newest:?}"
    );
}

// What a carry's own line lends its arrival is read off the line of
// the very carry: a parked arrival is lent the bookings of the
// address its carry's line names, by who ordered it and why, and
// one ordered for another reason is lent none.
#[tokio::test]
async fn a_parked_arrival_is_lent_what_its_carrys_line_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "WCJQSG", "tern", jiff::SignedDuration::ZERO);
    let parked = |why| {
        let order = ("WCJQSG", why);
        landing(HARBOURS_QUEST, "s-harbour", ("skiff", "tern"), order)
    };
    assert_eq!(
        shared.carried_as(false, &parked("skiff is short of memory")),
        Some(("s-harbour".to_owned(), "HARBOR".to_owned())),
        "the session it brings, and the address its carry's line names"
    );
    assert_eq!(
        shared.carried_as(false, &parked("for no carry")),
        None,
        "one ordered for another reason is no line's arrival"
    );
}

// The node a parked arrival lands on keeps the word that the carry
// was kept as it keeps it of an ordered arrival: of that machine's
// arrival, word for word, relayed by a proved end. It begins in the
// fence the ordered arrival of the same order begins in. One only
// shaped as a parked arrival, saying neither who ordered it nor
// why, is no arrival there: it begins as any start does and its
// line says nothing of a carry kept.
#[tokio::test]
async fn a_machine_begins_a_parked_arrival_as_an_ordered_one_and_books_its_carry_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    ends_link_with(&mut link, dir.path(), MAKER);
    let yes = json!(true);
    let parked = |session: &str, from: &str| {
        let landing = landing(QUEST, session, (from, "skiff"), ("WCJQSG", WHY));
        let start = Start {
            command: landing.command,
            ..fenced.clone()
        };
        saying_kept(&start, &yes)
    };
    let waking = saying_kept(&arriving(&fenced, "s-heron", MAKER, Some("WCJQSG")), &yes);
    let mut lines = 0;
    let as_ordered = relayed_as(&link, dir.path(), (MAKER, true, true), waking).await;
    assert_eq!(kept_last(dir.path(), &mut lines), yes, "an ordered arrival");
    let began = relayed_as(
        &link,
        dir.path(),
        (MAKER, true, true),
        parked("s-egret", MAKER),
    )
    .await;
    assert!(began.is_ok(), "a parked arrival begins: {began:?}");
    assert_eq!(
        began, as_ordered,
        "in the fence the ordered arrival of the same order begins in"
    );
    assert_eq!(
        kept_last(dir.path(), &mut lines),
        yes,
        "and is booked as its node said, its carry kept"
    );
    let mut bare = parked("s-crane", MAKER);
    bare.command.truncate(7);
    for (what, start) in [
        ("it leaves another than", parked("s-kite", BESIDE)),
        ("only shaped as one from", bare),
    ] {
        let began = relayed_as(&link, dir.path(), (MAKER, true, true), start).await;
        assert!(began.is_ok(), "{what} its maker begins: {began:?}");
        assert_eq!(
            kept_last(dir.path(), &mut lines),
            Value::Null,
            "{what} its maker is booked saying nothing of a carry kept"
        );
    }
}

// Read word for word, a parked arrival is a carry from the machine
// it names and is pi fencing itself, as an ordered arrival is; one
// that says neither who ordered it nor why is neither.
#[test]
fn a_parked_arrival_is_a_carry_from_the_machine_it_names_and_fences_itself() {
    let parked = landing(QUEST, "s-ferry", ("tern", "skiff"), ("WCJQSG", WHY));
    let carried = |from: &str, start: &Start| Shared::<Memory>::carried_back(from, start);
    assert_eq!(
        carried("tern", &parked),
        Some("s-ferry".to_owned()),
        "relayed by the machine it left, it is that session's carry"
    );
    assert_eq!(
        carried("kestrel", &parked),
        None,
        "and no carry from another machine"
    );
    assert!(
        fences_itself(&parked.command, "pi"),
        "it is held as an arrival is, where pi fences itself"
    );
    let mut bare = parked;
    bare.command.truncate(7);
    assert_eq!(carried("tern", &bare), None, "one that names no order");
    assert!(
        !fences_itself(&bare.command, "pi"),
        "is held as any other start is"
    );
}
