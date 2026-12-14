//! A carry of a room's one seat to a room beside it that a program
//! on the machine that made the room asks, handed to the room's node
//! by its own end of that machine's link. The node tells the seat,
//! keeps the carry as ordered by its own name with the unit that
//! asked named beside it, and carries it on; what it would not carry
//! it refuses before the seat is told.

use super::carried_beside::as_its_links_end;
use super::carries_itself::told_its_session;
use super::run_whole::QUEST;
use super::weighed::skiff_given_a_session;
use super::*;

/// The unit the program that asks runs in, on kestrel.
const UNIT: &str = "mover.service";

/// Why that program asks.
const WHY: &str = "tern has more room";

/// The carry of `quest`'s seat to `to` that `unit` on `from` asks for
/// `why`, as a room's end of a link hands it to its node: read from
/// its words, as the node reads what its socket is asked.
fn asked((quest, to): (&str, &str), from: &str, (unit, why): (&str, &str)) -> Request {
    let said = json!({"CarryAsked": {
        "quest": quest, "to": to, "from": from, "unit": unit, "why": why,
    }});
    serde_json::from_value(said).expect("a node of this build reads the ask")
}

/// The carry of skiff's seat to `to` that [`UNIT`] on kestrel, which
/// made skiff, asks for [`WHY`].
fn asks(to: &str) -> Request {
    asked((QUEST, to), "kestrel", (UNIT, WHY))
}

/// Why `told` was refused, where it was.
fn refused(told: &Answer) -> &str {
    match told {
        Answer::Err(why) => why,
        Answer::Refused(refused) => &refused.why,
        Answer::Ok(_) => "",
    }
}

/// Whether skiff's seat was told nothing and no carry is kept.
fn untold(dir: &Path) -> bool {
    told_its_session(dir).is_empty() && !dir.join("carries.jsonl").exists()
}

// The owner's order of 9 December 2026: a program on the machine that
// made the rooms may ask a room's seat carried to the room beside,
// with nothing of the person's hand; until then only the person's
// login and the seat itself could. The room's node tells its seat an
// ordered carry under its own name, the one a room beside takes of
// the room that asks it a seat's arrival, and names the unit that
// asked in the reason and in a word of the kept line.
#[tokio::test]
async fn a_machines_node_carries_its_session_beside_as_a_program_on_its_maker_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let before = crate::lines::said().len();
    let told = answered(&end, Ok(asks("tern"))).await;
    // Stopped, so the carry it carries on goes no further: what it
    // then keeps of failing is a later line of the file.
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let Answer::Ok(Response::Carried(carried)) = &told else {
        panic!("its node answers that it carries the seat on: {told:?}");
    };
    assert_eq!(
        (&carried["step"], &carried["machine"], &carried["handed"]),
        (&json!("handed"), &json!("tern"), &json!(["7WRKR1"])),
        "answered as a carry handed to the room's node: {carried}"
    );
    let why = format!("asked by {UNIT} on kestrel: {WHY}");
    let steers = told_its_session(dir.path());
    let [steer] = steers.as_slice() else {
        panic!("its seat is told once: {steers:?}");
    };
    assert_eq!(
        (
            &steer["act"],
            &steer["to"],
            &steer["why"],
            &steer["by"],
            &steer["from"]
        ),
        (
            &json!("ordered-carry"),
            &json!("tern"),
            &json!(why),
            &json!("node@skiff"),
            &json!("node@skiff")
        ),
        "told as a carry its own node ordered, the reason naming who asked: {steer}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    assert_eq!(
        (
            &line["by"],
            &line["session"],
            &line["quest"],
            &line["from"],
            &line["to"],
            &line["why"],
            &line["askedBy"],
            &line["itself"]
        ),
        (
            &json!("node@skiff"),
            &json!("01b2"),
            &json!(QUEST),
            &json!("skiff"),
            &json!("tern"),
            &json!(why),
            &json!({"machine": "kestrel", "unit": UNIT}),
            &Value::Null
        ),
        "kept as its node's, naming the machine and the unit that asked: {line}"
    );
    let said = format!(
        "7WRKR1 is told the carry of {QUEST} to tern that {UNIT} on kestrel asks, and this \
         node carries it on"
    );
    assert!(
        crate::lines::said()[before..].contains(&said),
        "and its node's log says which seat, where to and who asked"
    );
}

// Whoever opens a node's socket may say the ask, so the node believes
// it as it believes a mark asked laid or lifted: only of an asker
// it takes to hand on a link's word, which where a person works is
// any it judges the person's, and only where it reads the machine
// named as the one that made it. Anyone else is refused before
// anything is read of the seat, in words that name nothing the
// asker chose.
#[tokio::test]
async fn a_programs_carry_is_believed_only_as_its_makers_word_handed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let unbelieved = "this asker isn't believed to hand on that machine's word";
    // No process stands behind this ask, so it is judged an agent's.
    let nobody = answered(&machine, Ok(asks("tern"))).await;
    assert!(
        refused(&nobody).contains(unbelieved),
        "an asker that is no link's end is refused: {nobody:?}"
    );
    let other = asked((QUEST, "tern"), "wren", (UNIT, WHY));
    let other = answered(&end, Ok(other)).await;
    assert!(
        refused(&other).contains(unbelieved),
        "its link's end saying another machine than its maker asks is refused: {other:?}"
    );
    assert!(
        !refused(&other).contains("wren"),
        "in words that name nothing the asker chose: {other:?}"
    );
    assert!(untold(dir.path()), "so its seat is told nothing by either");
    // The same end, saying its maker asks, is believed.
    let told = answered(&end, Ok(asks("tern"))).await;
    // Asked again while that carry waits on its seat, the seat is
    // told no other: a program that asks twice has one carry.
    let again = answered(&end, Ok(asks("tern"))).await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(told, Answer::Ok(Response::Carried(_))),
        "and the end of its maker's link is believed: {told:?}"
    );
    assert!(
        refused(&again).contains("was told a carry to tern at "),
        "a second ask while the first is on its way is refused: {again:?}"
    );
}

// A seat told to carry ends, so whatever the node or the room beside
// would refuse is refused first: a room its maker didn't say was
// given the quest, its maker and itself among them; a quest no seat
// here runs; a reason or a unit's name the room beside would not
// take; a hold its node says runs strict; and a quest with a second
// session standing here, since a program's asking carries one seat.
#[tokio::test]
async fn a_session_is_told_nothing_of_a_programs_carry_its_node_would_not_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    for to in ["heron", "kestrel", "skiff"] {
        let told = answered(&end, Ok(asks(to))).await;
        let ungiven = format!("the machine that made skiff never said {to:?} was given {QUEST}");
        assert!(
            refused(&told).contains(&ungiven),
            "{to} was never given the quest by its maker's word: {told:?}"
        );
    }
    let elsewhere = asked(("QEST-20261106-OTHER1", "tern"), "kestrel", (UNIT, WHY));
    let told = answered(&end, Ok(elsewhere)).await;
    assert!(
        refused(&told).contains("no session of QEST-20261106-OTHER1 stands on skiff"),
        "a quest no seat here runs: {told:?}"
    );
    let long = "x".repeat(1100);
    let unit_long = "u".repeat(129);
    let unsaid = [
        (UNIT, " "),
        (UNIT, long.as_str()),
        (UNIT, "a line\nand another"),
        ("", WHY),
        ("mover\u{7}.service", WHY),
        (unit_long.as_str(), WHY),
    ];
    for (unit, why) in unsaid {
        let told = asked((QUEST, "tern"), "kestrel", (unit, why));
        let told = answered(&end, Ok(told)).await;
        assert!(
            refused(&told).contains("so nothing was asked"),
            "a unit of {} bytes and a reason of {} are no carry's: {told:?}",
            unit.len(),
            why.len()
        );
    }
    hold::say_fenced(&machine.held, "5e551011", crate::declared::Kind::Strict)
        .expect("said strict");
    let told = answered(&end, Ok(asks("tern"))).await;
    assert!(
        refused(&told).contains("this node says 5e551011 runs strictly fenced"),
        "a strict hold's seat is carried at no program's asking: {told:?}"
    );
    let other = json!({"session": "01b3", "addresses": ["8WRKR2"], "groups": [],
                       "busy": false, "state": "listening", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    store.start_here("01b3", other, true);
    machine.read_sessions();
    let told = answered(&end, Ok(asks("tern"))).await;
    assert!(
        refused(&told).contains("more than one session of"),
        "with a second session of its quest standing here: {told:?}"
    );
    assert!(untold(dir.path()), "and its seat was told nothing by any");
}

// A carry's share step gives the room it goes to the quest to write,
// so a program's carry to a room a person took the quest back from
// would give again what the person took back, with nothing of the
// person's hand (council 20261209T234509716-000002). The node reads
// the taking back before the seat is told, as it does of a carry it
// makes to ease itself. The first test here is this one without the
// taking back, and carries.
#[tokio::test]
async fn a_programs_carry_gives_nothing_again_that_a_person_took_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let shares = machine.shares.clone().expect("skiff shares quests");
    shares.take_back("tern", QUEST).expect("taken back by hand");
    let told = answered(&end, Ok(asks("tern"))).await;
    let why = format!("{QUEST} was taken back from tern here at ");
    assert!(
        refused(&told).contains(&why)
            && refused(&told).contains("isn't carried there at a program's asking"),
        "what a person took back stays back: {told:?}"
    );
    assert!(untold(dir.path()), "and its seat is told nothing");
}
