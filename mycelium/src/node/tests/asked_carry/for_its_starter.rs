//! A carry of the lane on an agents' machine that the cell that
//! started it asks from the machine it stands on, handed to the
//! lane's node by its own end of that machine's link.
//!
//! A cell that sprouted a lane on another machine carries it as it
//! ends it, beside the person, the lane's own session and a program
//! on the machine that made the lane's machine, so its lane waits
//! on none of those. These hold the lane's node to carrying it for
//! the cell
//! its own book keeps as the one that began the hold, a start
//! relayed from the asking machine or the arrival of a lane that
//! cell began, to telling and keeping it under its own name with
//! that cell named beside, and to one refusal, with no session told
//! and no machine kept as given anything, for any other cell,
//! machine or hold and for a starter said under a program's ask.
//! Skiff holds the lane and tern relayed its start; each ask is read
//! from its words, as a node reads what its socket is asked.

use super::super::weighed::heron_given;
use super::*;

/// The hold the lane's session stands in on skiff.
const HELD: &str = "5e551011";

/// The cell that sprouted the lane.
const STARTER: &str = "OAR001";

/// The hold that cell asks from, on its own machine.
const BELOW: &str = "ab12cd34";

/// Why it asks.
const EMPTIED: &str = "skiff is to be emptied";

/// The carry of skiff's lane to `to` that `cell` asks from `from` as
/// the starter of what is held here as `held`, for `why`, as the
/// end of that machine's link hands it to skiff's node.
fn starter_asks(to: &str, from: &str, (cell, held): (&str, &str), why: &str) -> Request {
    let said = json!({"CarryStart": {
        "quest": QUEST, "to": to, "from": from, "unit": BELOW, "why": why,
        "starter": {"cell": cell, "held": held},
    }});
    serde_json::from_value(said).expect("a node of this build reads a starter's carry")
}

/// Has `skiff` read a book of its own in `dir` whose one line keeps
/// the start that landed here as [`HELD`], saying `more` of it.
fn books(skiff: &mut Shared<Memory>, dir: &Path, more: &Value) {
    let mut line = json!({"at": 1, "by": {"Agent": "fence"}, "started_by": null,
                          "machine": "skiff", "held": HELD});
    for (word, value) in more.as_object().into_iter().flatten() {
        line[word.as_str()] = value.clone();
    }
    let folder = dir.join("book");
    fs::create_dir_all(&folder).expect("the book's folder");
    let book = folder.join("starts.jsonl");
    fs::write(&book, format!("{line}\n")).expect("its book is written");
    skiff.starts = Arc::new(starts::Starts::at(book));
}

/// Skiff's end of a link, its book keeping the lane's hold as a
/// start tern relayed for [`STARTER`], whose session there asked it,
/// over a link a key proved.
fn relayed_for_the_starter(dir: &Path, machine: &Shared<Memory>) -> Shared<Memory> {
    let mut end = as_its_links_end(dir, machine);
    let asked = json!({"by": {"cell": STARTER}, "at": 1, "words": "0a".repeat(32),
                       "asker": "s-oar"});
    let relayed = json!({"relayed_from": "tern", "relay_proven": true, "asked": asked});
    books(&mut end, dir, &relayed);
    end
}

/// What skiff answers each carry its book doesn't bear out.
const NOT_ITS_LANE: &str = "skiff's book doesn't say the session asking on";

/// Whether `told` is skiff's one refusal of a lane it carries for
/// no such cell, asked from `from`.
fn not_its_lane(told: &Answer, from: &str) -> bool {
    refused(told)
        == format!(
            "{NOT_ITS_LANE} {from} began the hold named and every other a session of that \
             hypha stands in here, so none was told: ask that session to carry itself"
        )
}

// A cell on tern sprouted a lane on skiff, and that cell moves it,
// as the person, the lane's own session and a program on the
// machine that made skiff do. Skiff's node carries it
// for the cell its own book keeps as asking the start tern relayed,
// tells the lane's session an ordered carry under the node's own
// name, and names the cell in the reason and in a word of the kept
// line that is no program's.
#[tokio::test]
async fn a_lane_is_carried_beside_for_the_cell_its_book_keeps_as_asking_its_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    heron_given(dir.path());
    let end = relayed_for_the_starter(dir.path(), &machine);
    let before = crate::lines::said().len();
    let asks = starter_asks("heron", "tern", (STARTER, HELD), EMPTIED);
    let told = answered(&end, Ok(asks)).await;
    stops(&machine);
    let Answer::Ok(Response::Carried(carried)) = &told else {
        panic!("its node answers that it carries the lane on: {told:?}");
    };
    assert_eq!(
        (&carried["step"], &carried["machine"], &carried["handed"]),
        (&json!("handed"), &json!("heron"), &json!(["7WRKR1"])),
        "answered as a carry handed to the lane's node: {carried}"
    );
    let why = format!("asked by its starter {STARTER} on tern: {EMPTIED}");
    let steers = told_its_session(dir.path());
    let [steer] = steers.as_slice() else {
        panic!("the lane's session is told once: {steers:?}");
    };
    assert_eq!(
        (&steer["act"], &steer["to"], &steer["why"], &steer["by"]),
        (
            &json!("ordered-carry"),
            &json!("heron"),
            &json!(why),
            &json!("node@skiff")
        ),
        "told as a carry its own node ordered, the reason naming the cell that asked: {steer}"
    );
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carry is kept");
    let first = kept.lines().next().expect("the carry's own line");
    let line: Value = serde_json::from_str(first).expect("a JSON line");
    assert_eq!(
        (
            &line["by"],
            &line["session"],
            &line["to"],
            &line["why"],
            &line["askedByStarter"],
            &line["askedBy"]
        ),
        (
            &json!("node@skiff"),
            &json!("01b2"),
            &json!("heron"),
            &json!(why),
            &json!({"machine": "tern", "cell": STARTER}),
            &Value::Null
        ),
        "kept as its node's, naming the cell and its machine and no unit of a program: {line}"
    );
    let said = format!(
        "7WRKR1 is told the carry of {QUEST} to heron that {STARTER} asks as its starter \
         from {BELOW} on tern, and this node carries it on"
    );
    assert!(
        crate::lines::said()[before..].contains(&said),
        "and its node's log says which session, where to, and who asked from which hold"
    );
}

// A lane moves as its machine is emptied, and lands in a hold no
// machine relayed a start of: the arrival's line keeps the cell the
// lane left started by. Skiff carries such a lane on for that cell
// once it hears the cell stand on the machine the ask came from,
// and for nobody before.
#[tokio::test]
async fn a_lane_a_carry_brought_is_carried_on_for_the_starter_it_left_with() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let mut end = as_its_links_end(dir.path(), &machine);
    let arrival = json!({"by": "Person", "arrives": true, "relayed_from": "tern",
                         "relay_proven": true, "left_started_by": STARTER});
    books(&mut end, dir.path(), &arrival);
    let asks = || starter_asks("tern", "heron", (STARTER, HELD), EMPTIED);

    let unheard = answered(&end, Ok(asks())).await;
    assert!(
        not_its_lane(&unheard, "heron"),
        "its starter is heard on no machine, so the ask from heron is nobody's: {unheard:?}"
    );
    assert!(untold(dir.path()), "and the lane's session is told nothing");

    let cell = json!({"session": "s-oar", "addresses": [STARTER], "groups": [],
                      "at": jiff::Timestamp::now().to_string()});
    store.start_elsewhere("s-oar", "heron", cell);
    end.read_sessions();
    let told = answered(&end, Ok(asks())).await;
    stops(&machine);
    let Answer::Ok(Response::Carried(carried)) = &told else {
        panic!("its node carries the lane on for the starter it left with: {told:?}");
    };
    assert_eq!(
        (&carried["machine"], &carried["handed"]),
        (&json!("tern"), &json!(["7WRKR1"])),
        "answered as a carry handed to the lane's node: {carried}"
    );
    let steers = told_its_session(dir.path());
    assert_eq!(
        steers.len(),
        1,
        "and the lane's session is told once: {steers:?}"
    );
}

// What the node believes is its own book and nothing the ask says.
// Another cell, the same cell asking over another machine's link,
// the machine that made skiff among them, and a hold no session of
// the hypha stands in are each answered the one refusal, which says
// the rule and nothing of the hold; so is the right ask once a
// second session of the hypha stands here in no hold the book keeps
// as that cell's. No session is told, and no machine is kept as
// given the hypha by any of them.
#[tokio::test]
async fn a_starters_carry_is_refused_whole_for_a_cell_machine_or_hold_its_book_doesnt_bear_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = relayed_for_the_starter(dir.path(), &machine);
    let unborne = [
        (
            "tern",
            ("HERON1", HELD),
            "a cell the book's line doesn't name",
        ),
        (
            "heron",
            (STARTER, HELD),
            "the cell asking from a machine that relayed no start of the hold",
        ),
        (
            "kestrel",
            (STARTER, HELD),
            "the cell said by the machine that made skiff, which its book doesn't bear out",
        ),
        (
            "tern",
            (STARTER, "b0b0d1ce"),
            "a hold no session of the hypha stands in",
        ),
    ];
    for (from, whose, what) in unborne {
        let told = answered(&end, Ok(starter_asks("heron", from, whose, EMPTIED))).await;
        assert!(
            not_its_lane(&told, from),
            "wanted the one refusal for {what}: {told:?}"
        );
    }
    let other = json!({"session": "01b3", "addresses": ["8WRKR2"], "groups": [],
                       "busy": false, "state": "listening", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    store.start_here("01b3", other, true);
    machine.read_sessions();
    let both = starter_asks("heron", "tern", (STARTER, HELD), EMPTIED);
    let told = answered(&end, Ok(both)).await;
    stops(&machine);
    assert!(
        not_its_lane(&told, "tern"),
        "a second session of the hypha that is no lane of that cell refuses both: {told:?}"
    );
    assert!(
        !refused(&told).contains("8WRKR2"),
        "in words that name no session the asker didn't: {told:?}"
    );
    assert!(
        untold(dir.path()),
        "the lane's session is told nothing by any of them"
    );
    let kept: Vec<_> = fs::read_dir(said_given(dir.path()))
        .expect("what kestrel said is listed")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(
        kept,
        ["tern"],
        "and heron is kept as given nothing on a starter's asking"
    );
}

// A starter's word reaches a node only as its own request. Said
// under a program's, from the machine that made skiff, a word read
// past would carry the lane on that machine's word, as any program
// of it could then ask of any cell's lane. The node refuses it
// whole, in words that end on how such a carry is asked.
#[tokio::test]
async fn a_programs_carry_that_names_a_starter_is_refused_whole_and_no_session_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = relayed_for_the_starter(dir.path(), &machine);
    let said = json!({"CarryAsked": {
        "quest": QUEST, "to": "tern", "from": "kestrel", "unit": UNIT, "why": WHY,
        "starter": {"cell": STARTER, "held": HELD},
    }});
    let programs: Request = serde_json::from_value(said).expect("the ask reads");
    let told = answered(&end, Ok(programs)).await;
    stops(&machine);
    assert_eq!(
        refused(&told),
        "skiff was asked a program's carry that names a lane's starter, which is no \
         program's, so nothing was asked: that session's node asks it over its link, as \
         `CarryStart`",
        "a starter said under a program's ask is refused, whichever machine says it"
    );
    assert!(untold(dir.path()), "and the lane's session is told nothing");
}

// Whoever opens a node's socket may say the ask, so the node takes
// it as it takes a starter's end: of the end of a link, where a
// person works. And what it tells a session is one plain line, so a
// reason or a hold's name it couldn't tell is refused before any
// session is told, in words that say what to ask instead.
#[tokio::test]
async fn a_starters_carry_is_taken_of_a_links_end_alone_and_with_a_reason_it_can_tell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    heron_given(dir.path());
    let end = relayed_for_the_starter(dir.path(), &machine);
    let mut nobodys = machine.clone();
    nobodys.starts = end.starts.clone();
    let asks = starter_asks("heron", "tern", (STARTER, HELD), EMPTIED);
    // No process stands behind this ask, so it is judged an agent's.
    let nobody = answered(&nobodys, Ok(asks)).await;
    assert!(
        refused(&nobody).starts_with(
            "skiff takes a starter's carry only where no person works, as from a link's end"
        ),
        "an asker that is no link's end is refused: {nobody:?}"
    );
    let long = "x".repeat(1100);
    for why in [" ", long.as_str(), "a line\nand another"] {
        let told = starter_asks("heron", "tern", (STARTER, HELD), why);
        let told = answered(&end, Ok(told)).await;
        assert!(
            refused(&told).ends_with("so none was told: say a shorter reason"),
            "a reason of {} bytes is no carry's: {told:?}",
            why.len()
        );
    }
    stops(&machine);
    assert!(
        untold(dir.path()),
        "and the lane's session is told nothing by any of them"
    );
}
