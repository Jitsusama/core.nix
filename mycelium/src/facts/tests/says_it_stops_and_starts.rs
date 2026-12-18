//! The tests of the word a machine's node says where it stops and
//! starts machines, of the one it says of which node empties it
//! and of the one it says of the sessions it carried: that a
//! measure says none, and how such a word is read when another
//! node says it.

use serde_json::{Value, json};

use super::super::{Sources, measure};
use super::notes_what_it_reads_as_none::noted;
use super::says_what_it_was_built_from::{heard_from_text, held_first, said_with};

/// The key a record says the word under.
const KEY: &str = "stops_and_starts";

/// What tells the log of the word said in a way that isn't read.
const WHAT: &str = "a machine's word that it stops and starts machines";

/// What tells the log of a word of arming that isn't read.
const WHETHER: &str = "whether a machine's node that looks is armed";

/// How the log's line of such a word ends.
const NONE_SAID: &str = "which this build doesn't know and reads as none said";

/// What a record keeps of `word` heard twice under [`KEY`], and what
/// the log is told of it: heard on a thread of its own, as a node
/// that hears no other such word would.
fn heard_twice_alone(word: &str) -> ([Value; 2], Vec<String>) {
    let heard = || {
        let kept = ["first", "again"].map(|_| heard_from_text(KEY, word));
        (kept, crate::lines::said_holding(WHAT))
    };
    std::thread::scope(|scope| scope.spawn(heard).join())
        .unwrap_or_else(|_| panic!("{word} costs more than itself"))
}

// A record keeps when a machine's node last looked, from text and
// under each reader that holds the record whole first; a key more
// within it is read past; an instant said by another offset is said
// again as the instant it is, so no text a machine chose is passed
// on; the log is told nothing; and a measure says no such word,
// which only a node lays.
#[test]
fn a_record_keeps_when_a_node_that_stops_and_starts_machines_looked() {
    let whole = json!({"looked": "2026-12-15T15:00:00Z"});
    let word = r#"{"looked":"2026-12-15T15:00:00Z","more":[1]}"#;
    assert_eq!(heard_from_text(KEY, word), whole, "from text");
    for (reader, read) in held_first(&said_with(KEY, word)) {
        let machine = read.unwrap_or_else(|why| panic!("under {reader}: {why}"));
        assert_eq!(
            serde_json::to_value(machine).expect("a record")[KEY],
            whole,
            "under {reader}"
        );
    }
    assert_eq!(
        heard_from_text(KEY, r#"{"looked":"2026-12-15T16:00:00+01:00"}"#),
        whole,
        "an instant said by another offset is said again as the instant it is"
    );
    assert_eq!(
        crate::lines::said_holding(WHAT),
        [""; 0],
        "and the log is told nothing of a word it reads"
    );
    let measured = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    assert_eq!(
        measured.get(KEY),
        None,
        "a measure says no such word, which only a node lays"
    );
}

// A word that says no instant it looked at is none said, and so is
// one that can't be read at all: the record kept, and the log told
// once of it, however often it is heard. Each is heard on a thread
// of its own, as a node that hears no other such word would.
#[test]
fn a_looked_that_is_no_instant_is_none_said_and_the_log_is_told_once() {
    for (word, shown) in [
        ("7", "a number"),
        ("{}", "a map"),
        (r#"{"looked":7}"#, "a map"),
        (r#"{"looked":"soon"}"#, "a map"),
        (r#"{"looked":"2026-12-15"}"#, "a map"),
        (r#"{"looked":"2026-12-15T15:00:00"}"#, "a map"),
        (r#"["2026-12-15T15:00:00Z"]"#, "a list"),
        (r#""lately""#, "text"),
        ("null", "null or past reading"),
        ("1e999", "null or past reading"),
    ] {
        let (kept, told) = heard_twice_alone(word);
        assert_eq!(kept, [Value::Null, Value::Null], "{word} from text, twice");
        let line = format!("{WHAT} was said as {shown}, {NONE_SAID}");
        assert_eq!(told, [line], "{word}: one line, heard twice");
    }
}

// A node that looks says too whether root armed it, and a record
// keeps that as it was said, a yes or a no: which node acts is
// judged by it.
#[test]
fn a_record_keeps_whether_a_node_that_looks_says_it_is_armed() {
    for armed in [true, false] {
        let word = format!(r#"{{"looked":"2026-12-15T15:00:00Z","armed":{armed}}}"#);
        assert_eq!(
            heard_from_text(KEY, &word),
            json!({"looked": "2026-12-15T15:00:00Z", "armed": armed}),
            "wanted the word of arming kept as it was said: {armed}"
        );
    }
}

// A word of arming that is no yes or no is unsaid, as a node from
// before it says none: the record keeps when the node looked and
// nothing of arming, and the log is told once, however often it is
// heard.
#[test]
fn an_armed_that_is_no_yes_or_no_is_unsaid_and_the_log_is_told_once() {
    let word = r#"{"looked":"2026-12-15T15:00:00Z","armed":7}"#;
    let heard = || {
        let kept = ["first", "again"].map(|_| heard_from_text(KEY, word));
        (kept, crate::lines::said_holding(WHETHER))
    };
    let (kept, told) = std::thread::scope(|scope| scope.spawn(heard).join())
        .unwrap_or_else(|_| panic!("{word} costs more than itself"));
    let looked = json!({"looked": "2026-12-15T15:00:00Z"});
    assert_eq!(
        kept,
        [looked.clone(), looked],
        "wanted when it looked kept and nothing of arming, twice"
    );
    assert_eq!(
        told,
        [format!(
            "{WHETHER} was said as a number, which this build doesn't know and reads as unsaid"
        )],
        "wanted the log told once of a word of arming it doesn't read"
    );
}

// An armed node says beside when it looked the machines it cordons,
// so every node that hears its record turns new work from them. A
// record keeps them as names and nothing else: what is no text or
// could be no machine's name is passed over, eight are kept at the
// most, a word that is no list is none, and where there is none the
// key is left out, as a node from before it says its word.
#[test]
fn a_record_keeps_the_machines_a_node_says_it_cordons() {
    let looked = "2026-12-15T15:00:00Z";
    let kept = |cordons: &str| {
        let word = format!(r#"{{"looked":"{looked}","cordons":{cordons}}}"#);
        heard_from_text(KEY, &word)
    };
    assert_eq!(
        kept(r#"["osprey","kestrel"]"#),
        json!({"looked": looked, "cordons": ["osprey", "kestrel"]}),
        "the machines it says it cordons, as it says them"
    );
    assert_eq!(
        kept(r#"["osprey",7,"no name","",null,["tern"],"wren"]"#),
        json!({"looked": looked, "cordons": ["osprey", "wren"]}),
        "what could be no machine's name is passed over"
    );
    let many: Vec<String> = (0..12).map(|one| format!("skiff-{one}")).collect();
    let said = serde_json::to_string(&many).expect("a list");
    assert_eq!(
        kept(&said)["cordons"],
        json!(many[..8]),
        "the first eight and no more"
    );
    for none in ["[]", r#""osprey""#, "7", r#"{"osprey":true}"#, "[7]"] {
        assert_eq!(
            kept(none),
            json!({"looked": looked}),
            "{none} is none cordoned, and the key is left out"
        );
    }
    assert_eq!(
        heard_from_text(KEY, r#"{"cordons":["osprey"]}"#),
        Value::Null,
        "a word that says no instant it looked at is none said, whatever it cordons"
    );
}

// A node that a file of root's has empty machines says beside when
// it looked the machines it asks to empty or is emptying, and a
// record keeps them as names and nothing else, eight at the most.
// A list of none is kept as one, since it says the node empties
// and asks nothing now; a word that is no list, and no word at
// all, leave the key out, as a node that empties nothing says its
// word.
#[test]
fn a_record_keeps_the_machines_a_node_says_it_empties() {
    let looked = "2026-12-15T15:00:00Z";
    let kept = |empties: &str| {
        let word = format!(r#"{{"looked":"{looked}","empties":{empties}}}"#);
        heard_from_text(KEY, &word)
    };
    assert_eq!(
        kept(r#"["osprey","kestrel"]"#),
        json!({"looked": looked, "empties": ["osprey", "kestrel"]}),
        "wanted the machines it says it empties kept as it says them"
    );
    assert_eq!(
        kept(r#"["osprey",7,"no name","",null,["tern"],"wren"]"#),
        json!({"looked": looked, "empties": ["osprey", "wren"]}),
        "wanted what could be no machine's name passed over"
    );
    let many: Vec<String> = (0..12).map(|one| format!("skiff-{one}")).collect();
    let said = serde_json::to_string(&many).expect("a list");
    assert_eq!(
        kept(&said)["empties"],
        json!(many[..8]),
        "wanted the first eight and no more"
    );
    for none in ["[]", "[7]"] {
        assert_eq!(
            kept(none),
            json!({"looked": looked, "empties": []}),
            "wanted {none} kept as a node that empties and asks nothing now"
        );
    }
    for unsaid in [r#""osprey""#, "7", r#"{"osprey":true}"#, "null"] {
        assert_eq!(
            kept(unsaid),
            json!({"looked": looked}),
            "wanted {unsaid} read as a node that says nothing of emptying"
        );
    }
    assert_eq!(
        heard_from_text(KEY, &format!(r#"{{"looked":"{looked}"}}"#)),
        json!({"looked": looked}),
        "wanted a word that says nothing of emptying said again with no such key"
    );
}

// A machine that nodes ask to empty says which one's word it takes,
// by that node's machine's name, and a record keeps it as a name
// and nothing else: what could be no machine's name is none said,
// and a measure says none, which only a node lays.
#[test]
fn a_record_keeps_the_node_a_machine_says_empties_it() {
    assert_eq!(
        heard_from_text("emptied_by", r#""osprey""#),
        json!("osprey"),
        "wanted the machine whose node it takes kept as it says it"
    );
    for word in [r#""no name""#, r#""""#, "7", r#"["osprey"]"#, "null"] {
        assert_eq!(
            heard_from_text("emptied_by", word),
            Value::Null,
            "wanted {word}, which could be no machine's name, read as none said"
        );
    }
    let measured = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    assert_eq!(
        measured.get("emptied_by"),
        None,
        "wanted a measure to say no emptier, which only a node lays"
    );
}

// A machine's node says how many sessions it carried off that no
// settling says whole elsewhere, and a record keeps it as a count
// and nothing else: none is a count too, and what is no count is
// none said and noted, never a count of none.
#[test]
fn a_record_keeps_how_many_sessions_a_machine_carried_that_none_says_whole() {
    const KEY: &str = "carried_unwhole";
    for (word, count) in [("2", 2), ("0", 0), ("4294967295", u32::MAX)] {
        assert_eq!(
            heard_from_text(KEY, word),
            json!(count),
            "wanted the count kept as it says it"
        );
        assert_eq!(
            noted(KEY, word),
            [""; 0],
            "and {word} noted as nothing misread"
        );
    }
    for word in [r#""two""#, "-1", "1.5", "[2]", "4294967296", "true"] {
        assert_eq!(
            heard_from_text(KEY, word),
            Value::Null,
            "wanted {word}, which is no count, read as none said"
        );
        assert_eq!(
            noted(KEY, word),
            [KEY],
            "and {word} noted as said and not read"
        );
    }
    assert_eq!(
        heard_from_text(KEY, "null"),
        Value::Null,
        "wanted null read as none said"
    );
    let measured = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    assert_eq!(
        measured.get(KEY),
        None,
        "wanted a measure to say no count, which only a node makes"
    );
}
