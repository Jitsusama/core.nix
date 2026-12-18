//! The holds on other machines a node's book of starts names a cell
//! as starting, as the node says them to a link's end that asks by
//! the cell's address.
//!
//! A cell that sprouts a lane on a machine beside its own is counted
//! by its own machine's book alone. The machine the lane runs on can
//! only say who its sibling said asked, and a third machine that
//! hears that word of a cell living elsewhere has nothing to hold it
//! against. So the node whose book counted the start says which holds
//! on other machines each address began, and its links say them
//! beside that address's presence.

use super::beside::a_machine;
use super::*;

/// Skiff's own cell, as [`a_machine`] makes its session answer.
const CELL: &str = "4UHC5Q";

/// A line of a book of starts: an agent's start that `cell` asked,
/// `ago` minutes before now, begun on `machine` as `held`.
fn began(cell: &str, (machine, held): (&str, &str), ago: i64) -> Value {
    let at = jiff::Timestamp::now().as_millisecond() - ago * 60_000;
    json!({"at": at, "by": {"Agent": "fence"}, "started_by": cell, "program": "pi",
           "machine": machine, "held": held})
}

/// A session by its id, with the machine and the hold it stands in.
type Standing<'a> = (&'a str, (&'a str, &'a str));

/// Skiff, made in `far` with `book` as the lines of its book of
/// starts, and each of `standing` there as its machine's link told
/// of it.
fn skiff_booked(far: &Path, book: &[Value], standing: &[Standing]) -> Shared<Memory> {
    let kept = far.join("mycelium").join("starts.jsonl");
    fs::create_dir_all(kept.parent().expect("its folder")).expect("its folder");
    let whole: Vec<String> = book.iter().map(|line| format!("{line}\n")).collect();
    fs::write(kept, whole.concat()).expect("its book");
    let (skiff, _given, _cut) = a_machine(far, "skiff");
    for (session, (machine, held)) in standing {
        let mut lane = presence(session, &format!("L{}", &held[..5]).to_ascii_uppercase());
        lane[crate::mesh::HELD_AS] = json!(held);
        skiff.store.start_elsewhere(session, machine, lane);
    }
    skiff.read_sessions();
    skiff
}

/// What `skiff` answers a link's end that asks which holds on other
/// machines its book names each of `addresses` as starting.
fn asked_of(skiff: &Shared<Memory>, addresses: &[&str]) -> Result<Value, String> {
    let asks = serde_json::from_value(json!({"StartedOn": addresses}));
    let asks: crate::wire::Request = asks.expect("an ask this node reads");
    let told = skiff.answer(asks)?;
    Ok(serde_json::to_value(told).expect("an answer in JSON"))
}

// The book that counted a start names the cell that asked it, and the
// hold it began in on another machine. Asked by the cell's address, in
// whatever case, the node says those holds, newest first: each while
// one session it lists stands in it, and none on its own machine,
// which it says by the hold as ever. A hold nothing stands in is no
// lane's, and the book can't say which of two sessions in one hold it
// began, so neither is said. An address the book names no such hold
// for is left out.
#[tokio::test]
async fn a_node_says_the_holds_on_other_machines_its_book_names_a_cell_as_starting() {
    let far = tempfile::tempdir().expect("a temporary folder");
    let book = [
        began(CELL, ("tern", "aa000001"), 5),
        began(CELL, ("kestrel", "aa000002"), 4),
        began(CELL, ("tern", "aa000003"), 3),
        began(CELL, ("skiff", "aa000004"), 2),
        began(CELL, ("tern", "aa000005"), 2),
        began(CELL, ("wren", "aa000006"), 2),
        began("OAR002", ("tern", "aa000007"), 1),
    ];
    let standing = [
        ("0b01", ("tern", "aa000001")),
        ("0b02", ("kestrel", "aa000002")),
        ("0b03", ("tern", "aa000003")),
        ("0b04", ("skiff", "aa000004")),
        ("0b06", ("wren", "aa000006")),
        ("0b16", ("wren", "aa000006")),
        ("0b07", ("tern", "aa000007")),
    ];
    let skiff = skiff_booked(far.path(), &book, &standing);

    let told = asked_of(&skiff, &["4uhc5q", "OAR002", "OAR009"]);

    assert_eq!(
        told,
        Ok(json!({"StartedOn": {
            "4uhc5q": [
                {"machine": "tern", "held": "aa000003"},
                {"machine": "kestrel", "held": "aa000002"},
                {"machine": "tern", "held": "aa000001"},
            ],
            "OAR002": [{"machine": "tern", "held": "aa000007"}],
        }})),
        "wanted each cell's standing holds on other machines, newest first, by the \
         address as asked"
    );
}

// The answer is the word of the book that counted the start, and of
// no other reading. A line the person's start left names no starter,
// whoever it keeps as asking: one relayed here keeps the cell its
// maker's node said asked, and that cell's own machine's book is the
// one that counted it. So neither is said of the cell, and a start
// that brought a session back is said of nobody.
#[tokio::test]
async fn a_node_says_a_hold_of_the_cell_its_book_counted_it_toward_and_no_other() {
    let far = tempfile::tempdir().expect("a temporary folder");
    let now = jiff::Timestamp::now().as_millisecond();
    let persons = |held: &str, more: Value| {
        let asked = json!({"by": {"cell": CELL}, "at": now - 60_000, "asker": "01a1"});
        let mut line = json!({"at": now - 60_000, "by": "Person", "started_by": null,
                              "program": "pi", "machine": "tern", "held": held,
                              "asked": asked});
        for (word, says) in more.as_object().into_iter().flatten() {
            line[word] = says.clone();
        }
        line
    };
    let relayed = json!({"relayed_from": "kestrel", "relay_proven": true});
    let mut back = began(CELL, ("tern", "aa000003"), 1);
    back["resumes"] = json!("0b03");
    back["started_by"] = Value::Null;
    let book = [
        persons("aa000001", json!({})),
        persons("aa000002", relayed),
        back,
        began(CELL, ("tern", "aa000004"), 1),
    ];
    let standing = [
        ("0b01", ("tern", "aa000001")),
        ("0b02", ("tern", "aa000002")),
        ("0b03", ("tern", "aa000003")),
        ("0b04", ("tern", "aa000004")),
    ];
    let skiff = skiff_booked(far.path(), &book, &standing);

    let told = asked_of(&skiff, &[CELL]);

    assert_eq!(
        told,
        Ok(json!({"StartedOn": {CELL: [{"machine": "tern", "held": "aa000004"}]}})),
        "wanted the one hold the book counted toward the cell, and no line's asker"
    );
}

// A cell may begin more lanes than a presence should carry, so a node
// says the newest sixty-four of one address and no more.
#[tokio::test]
async fn a_node_says_the_newest_sixty_four_holds_of_one_address_and_no_more() {
    let far = tempfile::tempdir().expect("a temporary folder");
    let holds: Vec<String> = (0..65).map(|n| format!("bb0000{n:02}")).collect();
    let sessions: Vec<String> = (0..65).map(|n| format!("0c{n:02}")).collect();
    let book: Vec<Value> = (holds.iter().zip(0..))
        .map(|(held, ago)| began(CELL, ("tern", held), ago))
        .collect();
    let standing: Vec<Standing> = (sessions.iter().zip(&holds))
        .map(|(session, held)| (session.as_str(), ("tern", held.as_str())))
        .collect();
    let skiff = skiff_booked(far.path(), &book, &standing);

    let told = asked_of(&skiff, &[CELL]).expect("an answer");

    let said = told["StartedOn"][CELL].as_array().expect("its holds");
    assert_eq!(said.len(), 64, "wanted sixty-four at most: {said:?}");
    assert_eq!(
        (&said[0]["held"], &said[63]["held"]),
        (&json!("bb000000"), &json!("bb000063")),
        "wanted the newest first and the oldest of the sixty-five left out"
    );
}

// More addresses than one ask names are refused, as more sessions
// are, by a line that ends with the ask that works.
#[tokio::test]
async fn more_addresses_than_one_ask_names_are_refused_by_the_ask_that_works() {
    let far = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_booked(far.path(), &[], &[]);
    let many: Vec<String> = (0..=1024).map(|n| format!("A{n:05}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();

    let told = asked_of(&skiff, &many).expect_err("more than it answers in one ask");

    assert!(
        told.starts_with("1025 addresses were asked of, and one ask names 1024 at most: "),
        "wanted both counts said: {told}"
    );
    assert!(
        told.ends_with(r#"each as `{"StartedOn": ["ADDRESS"]}`"#),
        "wanted it to end by the ask that works: {told}"
    );
}

// An ask is answered whole or refused whole: one that names what is
// no address is answered nothing of the addresses beside it, in a
// line that says which and ends with the ask that works.
#[tokio::test]
async fn an_ask_naming_what_is_no_address_is_refused_whole() {
    let far = tempfile::tempdir().expect("a temporary folder");
    let book = [began(CELL, ("tern", "aa000001"), 1)];
    let standing = [("0b01", ("tern", "aa000001"))];
    let skiff = skiff_booked(far.path(), &book, &standing);

    let told = asked_of(&skiff, &[CELL, "not an address"]).expect_err("no address is asked of");

    assert!(
        told.starts_with("what stands in place 2 of the 2 asked of is no address, "),
        "wanted it to say which was none: {told}"
    );
    assert!(
        told.ends_with(r#"in each place, as `{"StartedOn": ["ADDRESS"]}`"#),
        "wanted it to end by the ask that works: {told}"
    );
}
