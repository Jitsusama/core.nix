//! That the person is behind the session that asks a start, that
//! session's word alone, as a start and a sprout say it and the
//! socket reads it and writes it back. And which of the person's
//! surfaces asked a start, as its `asked` says it. And the shapes of
//! either word, in a start's or a sprout's own keys, that make it
//! no start or sprout at all.

use serde_json::{Value, json};

use crate::wire::{Sprout, Start};

/// The words a seed is hashed to, as a start's `asked` says them.
pub(super) fn words() -> String {
    "0a".repeat(32)
}

/// What a start that says `asked` of who asked it writes of that,
/// once the socket has read it.
pub(super) fn written_of(asked: &str) -> Value {
    let said = format!(r#"{{"work":{{}},"command":["pi"],"asked":{asked}}}"#);
    let start: Start = serde_json::from_str(&said).expect("a start reads");
    let written = serde_json::to_value(&start).expect("a start writes");
    written.get("asked").cloned().unwrap_or(Value::Null)
}

/// Who asked a start, a cell whose hold one terminal was joined to,
/// saying `more` after that count, each key as written.
fn a_cells(more: &str) -> String {
    let words = words();
    format!(r#"{{"by":{{"cell":"OSPREY"}},"at":1,"words":"{words}","joined":1{more}}}"#)
}

// A session the person is behind may start another to publish what
// he asked for, and that one is held from it unless its start says
// he is behind its asker. A start says that session's word beside
// how its hold stood, and leaves the key out where the session said
// nothing or no.
#[test]
fn a_start_says_its_asker_said_the_person_is_behind_it_beside_how_its_hold_stood() {
    let written = written_of(&a_cells(r#","behind":true"#));
    assert_eq!(
        written.get("behind"),
        Some(&json!(true)),
        "the asking session's word is read and written back: {written}"
    );
    assert_eq!(
        written.get("joined"),
        Some(&json!(1)),
        "beside the node's count of that hold: {written}"
    );

    for (how, more) in [("no", r#","behind":false"#), ("nothing", "")] {
        let written = written_of(&a_cells(more));
        assert_eq!(
            written.get("behind"),
            None,
            "a session that said {how} has the key left out: {written}"
        );
        assert_eq!(
            written.get("joined"),
            Some(&json!(1)),
            "said {how}, the hold's count stands: {written}"
        );
    }
}

// A sprout carries the word as its asker said it, for the node to
// keep or drop, and one that says nothing writes no such key, so a
// node from before the word reads every sprout that doesn't say it.
#[test]
fn a_sprout_says_the_person_is_behind_its_asker_and_leaves_the_key_out_where_it_says_nothing() {
    for (said, kept) in [
        (
            json!({"words": ["make", "tea"], "behind": true}),
            Some(json!(true)),
        ),
        (json!({"words": ["make", "tea"], "behind": false}), None),
        (json!({"words": ["make", "tea"]}), None),
    ] {
        let sprout: Sprout = serde_json::from_value(said.clone()).expect("a sprout reads");
        let written = serde_json::to_value(&sprout).expect("a sprout writes");
        assert_eq!(
            written.get("behind"),
            kept.as_ref(),
            "read as its asker said it and written only where it was said so: {said}"
        );
    }
}

// A word a later build writes in another shape, or a line that says
// it twice, costs a start that word alone: who asked it and how the
// asking hold stood are read all the same, and nothing is read as
// the person being behind anything.
#[test]
fn a_word_of_who_is_behind_said_twice_or_as_no_yes_is_unsaid_and_the_rest_stands() {
    for (how, more) in [
        ("twice", r#","behind":true,"behind":true"#),
        ("as text", r#","behind":"yes""#),
        ("as a number", r#","behind":1"#),
        ("as nothing", r#","behind":null"#),
    ] {
        let written = written_of(&a_cells(more));
        assert_eq!(
            written.get("behind"),
            None,
            "said {how}, it is unsaid: {written}"
        );
        assert_eq!(
            written.get("joined"),
            Some(&json!(1)),
            "said {how}, the hold's count stands: {written}"
        );
        assert_eq!(
            written.get("by"),
            Some(&json!({"cell": "OSPREY"})),
            "said {how}, who asked stands: {written}"
        );
    }
}

// The word is a session's own and proves nothing, so it is kept only
// beside the node's reading of the hold that session ran in: a start
// that says no count of terminals, or that the person asked, says
// nothing of who is behind its asker.
#[test]
fn that_the_person_is_behind_is_never_kept_without_how_the_asking_hold_stood() {
    let words = words();
    let uncounted =
        format!(r#"{{"by":{{"cell":"OSPREY"}},"at":1,"words":"{words}","behind":true}}"#);
    let written = written_of(&uncounted);
    assert_eq!(
        (written.get("behind"), written.get("joined")),
        (None, None),
        "no count of terminals, no word: {written}"
    );
    assert_eq!(
        written.get("by"),
        Some(&json!({"cell": "OSPREY"})),
        "who asked stands: {written}"
    );

    let persons = format!(r#"{{"by":"person","at":1,"words":"{words}","joined":1,"behind":true}}"#);
    let written = written_of(&persons);
    assert_eq!(
        (written.get("behind"), written.get("joined")),
        (None, None),
        "nothing of a hold is said of the person's ask: {written}"
    );
    assert_eq!(
        written.get("by"),
        Some(&json!("person")),
        "who asked stands: {written}"
    );
}

/// Who asked a start, a cell saying `said` after when it was
/// counted, each key as written.
fn a_cell_saying(said: &str) -> String {
    format!(r#"{{"by":{{"cell":"OSPREY"}},"at":1{said}}}"#)
}

// A start's `asked` that says no hash of a seed says nothing of who
// asked it, unless its asker said the person is behind it beside
// how its hold stood; and a hash said as nothing, as no hash or
// twice costs it the whole, whatever else it says.
#[test]
fn who_asked_a_start_is_unsaid_without_its_seeds_hash_where_nobody_is_said_behind_its_asker() {
    let words = words();
    let twice = format!(r#","words":"{words}","words":"{words}","joined":1,"behind":true"#);
    for (how, asked) in [
        (
            "a cell's, its hold counted, nobody behind it",
            a_cell_saying(r#","joined":1"#),
        ),
        (
            "a cell's, said behind it, no hold counted",
            a_cell_saying(r#","behind":true"#),
        ),
        ("the person's", r#"{"by":"person","at":1}"#.to_owned()),
        (
            "the person's, said as a cell's is",
            r#"{"by":"person","at":1,"joined":1,"behind":true}"#.to_owned(),
        ),
        (
            "a hash said as nothing",
            a_cell_saying(r#","words":null,"joined":1,"behind":true"#),
        ),
        (
            "a hash said empty",
            a_cell_saying(r#","words":"","joined":1,"behind":true"#),
        ),
        (
            "a hash said as a number",
            a_cell_saying(r#","words":7,"joined":1,"behind":true"#),
        ),
        ("a hash said twice", a_cell_saying(&twice)),
    ] {
        assert_eq!(
            written_of(&asked),
            Value::Null,
            "{how}: nothing is said of who asked: {asked}"
        );
    }
}

// A session's own pi asks a plain start at its node's socket, and
// says there that the person is behind it as a sprout does. The
// start carries that word to the node, and writes no such key where
// it says no or nothing, so a node from before the word reads every
// start that doesn't say it.
#[test]
fn a_start_says_the_person_is_behind_its_asker_and_leaves_the_key_out_where_it_says_nothing() {
    for (said, kept) in [
        (
            r#"{"work":{},"command":["pi"],"behind":true}"#,
            Some(json!(true)),
        ),
        (r#"{"work":{},"command":["pi"],"behind":false}"#, None),
        (r#"{"work":{},"command":["pi"]}"#, None),
    ] {
        let start: Start = serde_json::from_str(said).expect("a start reads");
        let written = serde_json::to_value(&start).expect("a start writes");
        assert_eq!(
            written.get("behind"),
            kept.as_ref(),
            "read as its asker said it and written only where it was said so: {said}"
        );
    }
}

// A plain start's command hands its session no seed, so there is no
// hash of one to say: who asked it is said with none, only where
// its asker said the person is behind it beside how its hold stood,
// and no key of a hash is written, empty or otherwise.
#[test]
fn who_asked_a_start_that_hands_no_seed_is_said_with_no_hash_where_its_asker_said_who_is_behind() {
    let written = written_of(&a_cell_saying(r#","joined":1,"behind":true"#));
    assert_eq!(
        written.get("by"),
        Some(&json!({"cell": "OSPREY"})),
        "who asked is read and written back: {written}"
    );
    assert_eq!(
        (written.get("joined"), written.get("behind")),
        (Some(&json!(1)), Some(&json!(true))),
        "with how its hold stood and its asker's word: {written}"
    );
    assert_eq!(
        written.get("words"),
        None,
        "and no hash of a seed it never had: {written}"
    );
}

/// Who asked a start, the person, saying `more` after the hash of
/// its seed, each key as written.
fn the_persons(more: &str) -> String {
    let words = words();
    format!(r#"{{"by":"person","at":1,"words":"{words}"{more}}}"#)
}

// A surface is said of the person's ask alone and as the one word a
// surface is named by. Said of a cell's, in another shape, twice or
// under a key no build knows, it is unsaid and who asked stands
// without it, so no reader keeps a word that node could not have
// proved.
#[test]
fn a_surface_said_of_a_cells_ask_in_no_word_twice_or_misnamed_is_unsaid_and_the_rest_stands() {
    let long = format!(r#","surface":"{}""#, "a".repeat(33));
    for said in [
        a_cells(r#","surface":"launcher""#),
        the_persons(r#","surface":"Launcher""#),
        the_persons(r#","surface":"""#),
        the_persons(r#","surface":true"#),
        the_persons(&long),
        the_persons(r#","surface":"launcher","surface":"portal""#),
        the_persons(r#","surfaced":"launcher""#),
    ] {
        let written = written_of(&said);
        assert_eq!(
            written.get("surface"),
            None,
            "wanted no surface kept of {said}"
        );
        assert_eq!(
            written.get("words"),
            Some(&json!(words())),
            "wanted the rest to stand of {said}"
        );
    }
}

// The launcher's start is the person's own, and a session it begins
// may act on that only where a node proved the launcher asked. The
// node that counted the start says the surface it proved beside who
// asked, and the socket reads it and writes it back.
#[test]
fn a_start_says_which_surface_its_counting_node_proved_asked_it() {
    let written = written_of(&the_persons(r#","surface":"launcher""#));
    assert_eq!(
        written.get("surface"),
        Some(&json!("launcher")),
        "wanted the surface written as it was read: {written}"
    );
    assert_eq!(
        written.get("by"),
        Some(&json!("person")),
        "wanted who asked beside it: {written}"
    );
}

/// The ways a word that is a yes or a no is said as neither, or
/// twice, each as a line's own keys.
const NO_YES_OR_NO: [(&str, &str); 4] = [
    ("twice", r#""behind":true,"behind":true"#),
    ("as text", r#""behind":"yes""#),
    ("as a number", r#""behind":1"#),
    ("as nothing", r#""behind":null"#),
];

// A start's own word of who is behind its asker is a yes or a no and
// nothing else. In a later build's other shape, or said twice, it is
// no start at all, so no node begins one whose word it couldn't
// read.
#[test]
fn a_start_that_says_who_is_behind_its_asker_twice_or_as_no_yes_or_no_is_no_start() {
    for (how, behind) in NO_YES_OR_NO {
        let said = format!(r#"{{"work":{{}},"command":["pi"],{behind}}}"#);
        let read = serde_json::from_str::<Start>(&said);
        assert!(
            read.is_err(),
            "wanted no start read where the word is said {how}: {read:?}"
        );
    }
}

// The same of a sprout, whose asker says the word in the same key.
#[test]
fn a_sprout_that_says_who_is_behind_its_asker_twice_or_as_no_yes_or_no_is_no_sprout() {
    for (how, behind) in NO_YES_OR_NO {
        let said = format!(r#"{{"words":["make","tea"],{behind}}}"#);
        let read = serde_json::from_str::<Sprout>(&said);
        assert!(
            read.is_err(),
            "wanted no sprout read where the word is said {how}: {read:?}"
        );
    }
}

// A sprout names the surface that asks it as text. Said twice, or
// as a number, a yes or a list, it is no sprout at all, and the node
// answers its asker so; said as nothing it is a sprout that names
// none.
#[test]
fn a_sprout_that_names_its_surface_twice_or_as_no_text_is_no_sprout() {
    for (how, surface) in [
        ("twice", r#""surface":"launcher","surface":"launcher""#),
        ("as a number", r#""surface":1"#),
        ("as a yes", r#""surface":true"#),
        ("as a list", r#""surface":["launcher"]"#),
    ] {
        let said = format!(r#"{{"words":["make","tea"],{surface}}}"#);
        let read = serde_json::from_str::<Sprout>(&said);
        assert!(
            read.is_err(),
            "wanted no sprout read where its surface is said {how}: {read:?}"
        );
    }
    let said = r#"{"words":["make","tea"],"surface":null}"#;
    let read = serde_json::from_str::<Sprout>(said).expect("a surface said as nothing reads");
    assert_eq!(
        read.surface, None,
        "wanted a surface said as nothing read as none named"
    );
}
