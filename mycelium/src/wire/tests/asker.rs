//! Which session asked a start: the id of the asking session, as its
//! own machine's node proved it, said as `asker` among who asked the
//! start, as the socket reads it and writes it back; and that the
//! node that counted a start keeps what says it. Beside it, which
//! quest that node gives the machine it relays the start to, said as
//! `gives`, read and written back the same way.
//!
//! And which cell asks the carry of a lane it started, said as
//! `starter` by a carry's asker. A word beside an asker's unit and
//! reason that is read past would let a carry that names the cell
//! asking it reach a node as a program's, carried on the word of the
//! machine that made it. So the asker keeps a `starter` it is said
//! and refuses one in any shape but a cell and a hold within their
//! bounds, and the node's own request for such a carry has its six
//! words and no other. Each is laid as JSON, as an end of any build
//! says it.

use serde_json::{Value, json};

use super::behind::{words, written_of};
use super::relayed_ended::asked_back;
use crate::wire::{Asked, ByAProgram, Request, Start};

/// Who asked a start, the cell OSPREY, saying `more` after the hash
/// of its seed, each key as written.
fn asked_by_osprey(more: &str) -> String {
    let words = words();
    format!(r#"{{"by":{{"cell":"OSPREY"}},"at":1,"words":"{words}"{more}}}"#)
}

/// The key `asker` said after the hash of a seed in each shape that
/// is no id, and twice, with how each says it.
fn no_ids() -> Vec<(&'static str, String)> {
    let long = format!(r#","asker":"{}""#, "a".repeat(65));
    let said = [
        ("twice", r#","asker":"s-1","asker":"s-1""#),
        ("as a number", r#","asker":7"#),
        ("as nothing", r#","asker":null"#),
        ("as no characters", r#","asker":"""#),
        ("in capitals", r#","asker":"S-OSPREY""#),
        ("with a blank", r#","asker":"s osprey""#),
        ("in 65 characters", long.as_str()),
    ];
    said.map(|(how, more)| (how, more.to_owned())).to_vec()
}

/// What the socket reads of who asked a start that says `asked` of
/// it, or none where it reads none.
fn read_of(asked: &str) -> Option<Asked> {
    let said = format!(r#"{{"work":{{}},"command":["pi"],"asked":{asked}}}"#);
    let start: Start = serde_json::from_str(&said).expect("a start reads");
    start.asked
}

// A node that judges which session may read another's entries has
// to know which session started it, so a start carries, among who
// asked it, which session did: an id of 1 to 64 lowercase letters,
// digits and dashes, written back as it was read.
#[test]
fn a_start_says_which_session_asked_it_and_writes_it_back() {
    let longest = "a".repeat(64);
    for id in ["s-osprey-01", "7", longest.as_str()] {
        let written = written_of(&asked_by_osprey(&format!(r#","asker":"{id}""#)));
        assert_eq!(
            written.get("asker"),
            Some(&json!(id)),
            "wanted the asking session written back as it was read: {written}"
        );
        assert_eq!(
            written.get("by"),
            Some(&json!({"cell": "OSPREY"})),
            "wanted who asked to stand beside it: {written}"
        );
    }
}

// The person's own login runs in no session, so a start the person
// asked says none, whatever its line says: an id, or any shape that
// is none.
#[test]
fn a_start_the_person_asked_says_no_asking_session() {
    let words = words();
    let an_id = ("as an id", r#","asker":"s-osprey-01""#.to_owned());
    for (how, more) in no_ids().into_iter().chain([an_id]) {
        let persons = format!(r#"{{"by":"person","at":1,"words":"{words}"{more}}}"#);
        let written = written_of(&persons);
        assert_eq!(
            written.get("asker"),
            None,
            "said {how}, wanted no asking session of the person's own ask: {written}"
        );
        assert_eq!(
            written.get("by"),
            Some(&json!("person")),
            "said {how}, wanted who asked to stand: {written}"
        );
    }
}

// A word a later build writes in another shape, or a line that says
// it twice, costs a start that word alone: who asked it is read all
// the same, and no session is read as the one that asked.
#[test]
fn an_asking_session_said_as_no_id_or_twice_costs_a_start_that_word_alone() {
    for (how, more) in no_ids() {
        let written = written_of(&asked_by_osprey(&more));
        assert_eq!(
            written.get("asker"),
            None,
            "said {how}, wanted it unsaid: {written}"
        );
        assert_eq!(
            written.get("by"),
            Some(&json!({"cell": "OSPREY"})),
            "said {how}, wanted who asked to stand: {written}"
        );
    }
}

// Which session started another is read from the line the node kept
// of that start, so the node that counted a start keeps what it said
// of who asked where that says which session did, though it says
// nothing of how a hold stood and names no surface.
#[test]
fn a_start_that_says_which_session_asked_is_kept_by_the_node_that_counted_it() {
    let asked = read_of(&asked_by_osprey(r#","asker":"s-osprey-01""#));
    let asked = asked.expect("who asked the start is read");
    assert!(
        asked.kept_by_its_counter(),
        "wanted what says which session asked kept by its counter: {asked:?}"
    );
}

// Who asked alone is what the start's line says without it, so a
// start that names no asking session, or names one in no id's shape
// or twice, is kept for nothing it says of who asked.
#[test]
fn a_start_that_says_who_asked_alone_is_not_kept_by_the_node_that_counted_it() {
    let unsaid = ("not at all", String::new());
    for (how, more) in no_ids().into_iter().chain([unsaid]) {
        let asked = read_of(&asked_by_osprey(&more));
        let asked = asked.expect("who asked the start is read");
        assert!(
            !asked.kept_by_its_counter(),
            "an asking session said {how}, wanted nothing kept for it: {asked:?}"
        );
    }
}

/// A quest's id, as a node says the one it gives.
const GIVEN: &str = "QEST-20261124-SKIFF1";

// A worker machine's node that gives the machine beside it the quest
// a lane works says which among who asked the start, so the end of
// the link there can keep that it holds the quest on that word.
#[test]
fn a_start_says_which_quest_its_node_gives_and_writes_it_back() {
    let said = format!(r#","asker":"s-osprey-01","gives":"{GIVEN}""#);
    let written = written_of(&asked_by_osprey(&said));
    assert_eq!(
        written.get("gives"),
        Some(&json!(GIVEN)),
        "wanted the quest given written back as it was read: {written}"
    );
    assert_eq!(
        (written.get("by"), written.get("asker")),
        (
            Some(&json!({"cell": "OSPREY"})),
            Some(&json!("s-osprey-01"))
        ),
        "wanted who asked and which session to stand beside it: {written}"
    );
}

// A quest given that is no quest's id, or said twice, costs a start
// that word alone, and the person's own ask gives none: only a
// machine's node says it, of a cell's lane.
#[test]
fn a_quest_given_said_as_no_id_twice_or_of_the_persons_ask_costs_a_start_that_word_alone() {
    let twice = format!(r#","gives":"{GIVEN}","gives":"{GIVEN}""#);
    let said = [
        ("twice", twice.as_str()),
        ("as a number", r#","gives":7"#),
        ("as nothing", r#","gives":null"#),
        ("as no characters", r#","gives":"""#),
        ("as a path", r#","gives":"../QEST-20261124-SKIFF1""#),
        ("as a plain word", r#","gives":"skiff""#),
    ];
    for (how, more) in said {
        let written = written_of(&asked_by_osprey(more));
        assert_eq!(
            written.get("gives"),
            None,
            "said {how}, wanted it unsaid: {written}"
        );
        assert_eq!(
            written.get("by"),
            Some(&json!({"cell": "OSPREY"})),
            "said {how}, wanted who asked to stand: {written}"
        );
    }
    let words = words();
    let persons = format!(r#"{{"by":"person","at":1,"words":"{words}","gives":"{GIVEN}"}}"#);
    let written = written_of(&persons);
    assert_eq!(
        (written.get("gives"), written.get("by")),
        (None, Some(&json!("person"))),
        "wanted no quest given of the person's own ask: {written}"
    );
}

// How a cell's hold stood and which surface the person's ask came by
// are said nowhere else on a start's line, so what says either is
// kept by the node that counted the start.
#[test]
fn a_start_that_says_how_a_hold_stood_or_which_surface_asked_is_kept_by_its_counter() {
    let words = words();
    let held = asked_by_osprey(r#","joined":1"#);
    let surfaced = format!(r#"{{"by":"person","at":1,"words":"{words}","surface":"launcher"}}"#);
    for (what, said) in [("how a hold stood", held), ("a surface", surfaced)] {
        let asked = read_of(&said).expect("who asked the start is read");
        assert!(
            asked.kept_by_its_counter(),
            "it says {what}, wanted it kept by its counter: {asked:?}"
        );
    }
}

/// A carry's asker that says `starter` beside its unit and reason.
fn asker_with(starter: &Value) -> Value {
    json!({"unit": "ab12cd34", "why": "its machine is to be emptied", "starter": starter})
}

/// The request a link's end hands its node for a starter's carry.
fn carry_start() -> Value {
    json!({"CarryStart": {
        "quest": "QEST-20261115-HARBOR", "to": "wren", "from": "tern",
        "unit": "ab12cd34", "why": "its machine is to be emptied",
        "starter": {"cell": "OSPREY", "held": "5e551011"},
    }})
}

#[test]
fn a_carrys_asker_keeps_the_starter_it_names_and_writes_it_back() {
    let said = asker_with(&json!({"cell": "OSPREY", "held": "5e551011"}));
    let read: ByAProgram = serde_json::from_value(said.clone())
        .unwrap_or_else(|error| panic!("wanted {said} to read as a carry's asker: {error}"));
    assert_eq!(
        serde_json::to_value(read).expect("an asker is JSON"),
        said,
        "wanted the starter written back as it was read, so a link carries it on"
    );
}

#[test]
fn a_carrys_asker_is_refused_whole_where_its_starter_is_no_cell_and_hold() {
    let long = "a".repeat(65);
    let shapes = [
        (json!(null), "null, which is not the key left out"),
        (json!(7), "a number"),
        (json!("OSPREY"), "a cell alone, as a string"),
        (json!(["OSPREY", "5e551011"]), "a list of the two"),
        (json!({"held": "5e551011"}), "no cell"),
        (json!({"cell": "OSPREY"}), "no hold"),
        (json!({"cell": "", "held": "5e551011"}), "an empty cell"),
        (
            json!({"cell": "OS PREY", "held": "5e551011"}),
            "a cell that is no address",
        ),
        (json!({"cell": "OSPREY", "held": ""}), "an empty hold"),
        (
            json!({"cell": "OSPREY", "held": long}),
            "a hold of 65 letters",
        ),
        (
            json!({"cell": "OSPREY", "held": "self"}),
            "the word for an asker's own hold",
        ),
        (
            json!({"cell": "OSPREY", "held": "../5e551011"}),
            "a hold that is a path",
        ),
        (
            json!({"cell": "OSPREY", "held": "5e551011", "by": "Person"}),
            "a word it doesn't know",
        ),
    ];
    for (starter, what) in shapes {
        let said = asker_with(&starter);
        let read = serde_json::from_value::<ByAProgram>(said.clone());
        assert!(
            read.is_err(),
            "wanted an asker whose starter is {what} refused whole, and {said} read as {read:?}"
        );
    }
}

#[test]
fn a_starters_carry_is_a_request_of_its_own_read_whole_and_written_back() {
    let said = carry_start();
    assert_eq!(
        asked_back(&said),
        said,
        "wanted the request written back as it was read"
    );
}

#[test]
fn a_starters_carry_is_refused_with_a_word_missing_or_one_it_doesnt_know() {
    let whole = carry_start();
    assert_eq!(
        asked_back(&whole),
        whole,
        "wanted the request read with its six words, each case below being one word from it"
    );
    for missing in ["quest", "to", "from", "unit", "why", "starter"] {
        let mut said = carry_start();
        let words = said["CarryStart"].as_object_mut().expect("its words");
        words.remove(missing);
        let read = serde_json::from_value::<Request>(said.clone());
        assert!(
            read.is_err(),
            "wanted a starter's carry with no `{missing}` refused, and {said} read as {read:?}"
        );
    }
    let more = [
        ("stands", json!(60)),
        ("withdrawn", json!(true)),
        ("checked", json!(true)),
        ("by", json!("Person")),
    ];
    for (word, value) in more {
        let mut said = carry_start();
        said["CarryStart"][word] = value;
        let read = serde_json::from_value::<Request>(said.clone());
        assert!(
            read.is_err(),
            "wanted a starter's carry that says `{word}` refused, since a word read past \
             could change by whose word it is carried, and {said} read as {read:?}"
        );
    }
    let mut unbounded = carry_start();
    unbounded["CarryStart"]["starter"] = json!({"cell": "OSPREY", "held": "self"});
    let read = serde_json::from_value::<Request>(unbounded.clone());
    assert!(
        read.is_err(),
        "wanted a starter's carry of no hold's id refused, and {unbounded} read as {read:?}"
    );
}
