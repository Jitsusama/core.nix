//! The contract's examples, replayed (`contract/asks.jsonl`, beside
//! the page that says what an ostiole answers). Each ask the file
//! gives a window that is neither of its own is asked of one made to
//! stand as the example's own record says, and what it answers is
//! held to the example's keys and the kind of value under each,
//! never to its values, which are made up. So a key this window
//! says that no example has is red, and so is one an example has
//! that the window doesn't say: the page's clients build on the
//! file, and neither side tests against its own reading.
//!
//! A show is asked of a window standing in for the one the example
//! is `given`, as the file's answers show that window's record: it
//! shows the cell where the record says it shows it already and
//! opens it otherwise, or does what the example's `when` says is
//! so: a slow one holds the ask and says nothing for the whole of
//! a wait cut short here, one that lets an ask go unheard drops
//! it, and a busy one is asked as many shows as it holds first.
//! What is answered is held to the example whole, its words
//! among them: a refusal's code and words are the contract's, and
//! only the window's key is this process's own.
//!
//! A line to say is asked of a window standing in the same way:
//! it says the line, or holds it, lets it go or has taken six
//! first, as the example's `when` says is so.
//!
//! Who asked a show or a line is read by an asker standing in, as the
//! example's `when` says it is: his own press, or a pi session's
//! command (tests/whose.rs says why none is read for real here).
//!
//! A line whose `of`, keys or `when` this replay doesn't know
//! fails, as the page asks: none is passed as a case that ran. A
//! line is named by its number as an editor counts it, from one.

use std::sync::mpsc;

use super::super::show::MOST;
use super::*;
use crate::door::{Came, Code, Refusal};

/// The examples, a line each.
const ASKS: &str = include_str!("../../../contract/asks.jsonl");

/// Whose answers the file holds; a line of any other is a part of
/// the contract no side replays, and is said rather than passed.
const OF: [&str; 3] = ["window", "ostioles", "door"];

/// The keys a line may hold.
const KEYS: [&str; 7] = ["of", "case", "given", "when", "ask", "answer", "then"];

/// What a line's `when` may say is so.
const WHEN: [&str; 6] = [
    "no-cell",
    "node-silent",
    "window-slow",
    "window-unheard",
    "window-busy",
    "asker-a-session",
];

/// The wait a slow window standing in is given, in place of the
/// door's five seconds: the replay sits it out whole.
const SLOW: Duration = Duration::from_millis(50);

/// How long a step that should come at once is waited for.
const SOON: Duration = Duration::from_secs(20);

/// Every example, with the line it is on, each held to an `of`,
/// keys and a `when` this replay knows.
fn examples() -> Vec<(usize, Value)> {
    let lines = ASKS.lines().enumerate();
    let examples = lines.map(|(before, line)| {
        let at = before + 1;
        let example: Value = serde_json::from_str(line).expect("a line of JSON");
        let of = example["of"].as_str().unwrap_or_default();
        assert!(
            OF.contains(&of),
            "line {at} is of {of:?}, which none replays"
        );
        for key in example.as_object().into_iter().flat_map(|held| held.keys()) {
            let known = KEYS.contains(&key.as_str());
            assert!(known, "line {at} holds {key:?}, which none reads");
        }
        if let Some(when) = example.get("when") {
            let known = when.as_str().is_some_and(|when| WHEN.contains(&when));
            assert!(known, "line {at} is when {when}, which none makes so");
        }
        (at, example)
    });
    examples.collect()
}

/// The kind of value `value` is: for a record each key's kind, for
/// a list the kinds its members are of, each once.
fn shape(value: &Value) -> Value {
    match value {
        Value::Null => json!("null"),
        Value::Bool(_) => json!("bool"),
        Value::Number(_) => json!("number"),
        Value::String(_) => json!("string"),
        Value::Array(members) => {
            let mut kinds: Vec<Value> = members.iter().map(shape).collect();
            kinds.sort_by_key(Value::to_string);
            kinds.dedup();
            Value::Array(kinds)
        }
        Value::Object(fields) => {
            let kinds = fields.iter().map(|(key, held)| (key.clone(), shape(held)));
            Value::Object(kinds.collect())
        }
    }
}

/// How a window stands that says `record` of itself.
fn stood(record: &Value) -> Stood<'static> {
    let said = |value: &Value| value.as_str().map(|said| Cow::Owned(said.to_owned()));
    let cell = &record["shows"];
    let shows = cell.is_object().then(|| Shown {
        address: said(&cell["address"]).unwrap_or_default(),
        session: said(&cell["session"]).unwrap_or_default(),
        name: said(&cell["name"]).unwrap_or_default(),
        machine: said(&cell["machine"]),
    });
    let buffers = record["buffers"].as_array().into_iter().flatten();
    Stood {
        shows,
        opening: said(&record["opening"]),
        types_to_cell: record["typing"] == "cell",
        focused: record["focused"] == true,
        buffers: buffers.filter_map(said).collect(),
    }
}

/// The example's ask as this window is asked it: a key it names is
/// a made-up window's, and this one's is its own process's.
fn asked(example: &Value) -> Value {
    let mut ask = example["ask"].clone();
    if ask["keys"].is_array() {
        ask["keys"] = json!([key()]);
    }
    ask
}

#[test]
fn a_window_answers_each_ask_of_the_contract_s_that_isn_t_a_show_in_the_example_s_shape() {
    let mut replayed = 0;
    for (at, example) in examples() {
        let own = ["show", "say"].map(Value::from);
        if example["of"] != "window" || own.contains(&example["ask"]["ask"]) {
            continue;
        }
        let case = example["case"].as_str().unwrap_or_default();
        let state = State::of(&format!("c{at}"));
        let first = &example["answer"]["records"][0];
        let terminal = first["terminal"].as_u64().map(u32::try_from);
        let terminal = terminal.and_then(Result::ok);
        let mut served = quiet(Some(&state.0), terminal);
        if first.is_object() {
            served.tell(&stood(first));
        }
        let mut caller = caller(&state);
        let answer = caller.ask(&asked(&example));
        let wanted = &example["answer"];
        assert_eq!(shape(&answer), shape(wanted), "{case}: answered {answer}");
        let code = &wanted["error"]["code"];
        assert_eq!(answer["error"]["code"], *code, "{case}: refused {answer}");
        for then in example["then"].as_array().into_iter().flatten() {
            served.tell(&stood(&then["changed"][0]));
            let told = caller.heard();
            assert_eq!(shape(&told), shape(then), "{case}: told {told}");
        }
        replayed += 1;
    }
    assert!(replayed > 0, "the contract gives a window no ask to replay");
}

/// The record the file's answers show for the window an example
/// is `given`: what a watch is told after is no part of it.
fn given(examples: &[(usize, Value)], example: &Value) -> Value {
    let key = &example["given"][0];
    let answers = examples
        .iter()
        .map(|(_, other)| &other["answer"]["records"]);
    let mut records = answers.filter_map(Value::as_array).flatten();
    let found = records.find(|record| record["key"] == *key);
    let case = &example["case"];
    found
        .unwrap_or_else(|| panic!("{case}: no answer shows its window {key}"))
        .clone()
}

/// What the window standing in says came of a show of `address`,
/// as `window` stands and `when` says is so; none where it says
/// nothing, whether it holds the ask or lets it go. A `when` with
/// no arm here fails: one the page gains is made so before a line
/// of it passes.
fn came(window: &Value, when: Option<&str>, address: &str) -> Option<Result<Came, Refusal>> {
    let wont = |code| {
        let words = "as the line door says it".to_owned();
        Some(Err(Refusal { code, words }))
    };
    match when {
        Some("no-cell") => wont(Code::NoCell),
        Some("node-silent") => wont(Code::NodeSilent),
        Some("window-slow" | "window-unheard") => None,
        // A session's ask never reaches the window, nor does one
        // past what it holds: were it told either, it would show
        // the cell as it does for any other.
        None | Some("asker-a-session" | "window-busy") => {
            let shows = window["shows"]["address"] == address;
            Some(Ok(if shows { Came::Shown } else { Came::Opening }))
        }
        Some(other) => panic!("no window stands in for when {other:?}"),
    }
}

#[test]
fn a_window_answers_each_show_of_the_contract_s_as_the_example_says_it() {
    let mut replayed = 0;
    let examples = examples();
    for (at, example) in &examples {
        let when = example["when"].as_str();
        if example["of"] != "window" || example["ask"]["ask"] != "show" {
            continue;
        }
        let whose: whose::Whose = match when {
            Some("asker-a-session") => whose::a_session_s,
            _ => whose::his,
        };
        let case = example["case"].as_str().unwrap_or_default();
        let mut wanted = example["answer"].clone();
        let window = given(&examples, example);
        let address = example["ask"]["address"].as_str().unwrap_or_default();
        let says = came(&window, when, address);
        // An asker that isn't the person, an address that is none
        // and a show past what the window holds are each refused
        // with no window told.
        let untold = ["not-the-persons", "bad-address", "busy"].map(Value::from);
        let tells = usize::from(!untold.contains(&wanted["error"]["code"]));
        let (hear, heard) = mpsc::channel();
        // A window that is slow, or holds all it takes, keeps each
        // ask unanswered to the replay's end; one that lets an ask
        // go unheard drops it here.
        let keeps = matches!(when, Some("window-slow" | "window-busy"));
        let (keep, _kept) = mpsc::channel();
        let tell = move |asked: Asked| {
            let _ = hear.send(asked.address.clone());
            if keeps {
                let _ = keep.send(asked);
            } else if let Some(came) = says.clone() {
                let _ = asked.answer.send(came);
            }
        };
        // A full window holds its shows for the replay, however
        // slow the builder: none ends at the door's five seconds.
        let patience = match when {
            Some("window-slow") => SLOW,
            Some("window-busy") => HELD,
            _ => door::PATIENCE,
        };
        let state = State::of(&format!("s{at}"));
        let terminal = window["terminal"].as_u64().map(u32::try_from);
        let terminal = terminal.and_then(Result::ok);
        // Said to no journal: a session's show is refused here, and
        // the login's own would keep a refusal no window ever gave.
        let silent = Journal::default();
        let served = Served::journalled(Some(&state.0), terminal, silent);
        let _served = served.taking_by(shows(tell), whose, patience);
        // As many shows as the window holds, asked by another and
        // each held, so the example's is one more.
        let mut other = caller(&state);
        let fills = if when == Some("window-busy") { MOST } else { 0 };
        for id in 1..=fills {
            other.send(&json!({"id": id, "ask": "show", "address": address}));
            let told = heard.recv_timeout(SOON);
            assert!(told.is_ok(), "{case}: show {id} never reached the window");
        }
        let answer = caller(&state).ask(&example["ask"]);
        if wanted["shown"].is_object() {
            // The window that answers is the one given, which here
            // is this process's own.
            let named = &wanted["shown"]["window"];
            assert_eq!(*named, window["key"], "{case}: which window");
            wanted["shown"]["window"] = json!(key());
        }
        assert_eq!(answer, wanted, "{case}");
        let told = heard.try_iter().count();
        assert_eq!(told, tells, "{case}: how often the window was told");
        replayed += 1;
    }
    assert!(
        replayed > 0,
        "the contract gives a window no show to replay"
    );
}

/// What a window standing in does with a line it is told.
#[derive(Clone, Copy)]
enum Does {
    /// Says it, and says so.
    Says,
    /// Keeps it and says nothing of it.
    Keeps,
    /// Lets it go unheard.
    Drops,
}

/// What the window standing in does with a line as `when` says is
/// so. A `when` with no arm here fails, as a show's does.
fn does(when: Option<&str>) -> Does {
    match when {
        Some("window-slow") => Does::Keeps,
        Some("window-unheard") => Does::Drops,
        // A session's line never reaches the window, nor does one
        // past what it takes: were it told either, it would say it.
        None | Some("asker-a-session" | "window-busy") => Does::Says,
        Some(other) => panic!("no window stands in for a line when {other:?}"),
    }
}

#[test]
fn a_window_answers_each_line_to_say_of_the_contract_s_as_the_example_says_it() {
    let mut replayed = 0;
    let examples = examples();
    for (at, example) in &examples {
        let when = example["when"].as_str();
        if example["of"] != "window" || example["ask"]["ask"] != "say" {
            continue;
        }
        let whose: whose::Whose = match when {
            Some("asker-a-session") => whose::a_session_s,
            _ => whose::his,
        };
        let case = example["case"].as_str().unwrap_or_default();
        let mut wanted = example["answer"].clone();
        let window = given(&examples, example);
        // An asker that isn't the person, words that are no line
        // and a line past what the window takes are each refused
        // with no window told.
        let untold = ["not-the-persons", "bad-words", "busy"].map(Value::from);
        let tells = usize::from(!untold.contains(&wanted["error"]["code"]));
        let (hear, heard) = mpsc::channel();
        let (keep, _kept) = mpsc::channel();
        let does = does(when);
        let tell = move |asked| {
            let Outside::Say(line) = asked else {
                return;
            };
            let _ = hear.send(line.words.clone());
            match does {
                Does::Says => drop(line.answer.send(Ok(()))),
                Does::Keeps => drop(keep.send(line)),
                Does::Drops => drop(line),
            }
        };
        let patience = match when {
            Some("window-slow") => SLOW,
            _ => door::PATIENCE,
        };
        let state = State::of(&format!("y{at}"));
        let silent = Journal::default();
        let served = Served::journalled(Some(&state.0), None, silent);
        let _served = served.taking_by(tell, whose, patience);
        // As many lines as the window takes in a minute, asked by
        // another and each said, so the example's is one more.
        let mut other = caller(&state);
        let fills = if when == Some("window-busy") { 6 } else { 0 };
        for id in 1..=fills {
            let said = other.ask(&json!({"id": id, "ask": "say", "words": "a line"}));
            assert!(said["said"].is_object(), "{case}: line {id}: {said}");
        }
        let before = heard.try_iter().count();
        assert_eq!(before, fills, "{case}: the lines said before it");
        let answer = caller(&state).ask(&example["ask"]);
        if wanted["said"].is_object() {
            // The window that answers is the one given, which here
            // is this process's own.
            let named = &wanted["said"]["window"];
            assert_eq!(*named, window["key"], "{case}: which window");
            wanted["said"]["window"] = json!(key());
        }
        assert_eq!(answer, wanted, "{case}");
        let told = heard.try_iter().count();
        assert_eq!(told, tells, "{case}: how often the window was told");
        replayed += 1;
    }
    assert!(
        replayed > 0,
        "the contract gives a window no line to replay"
    );
}
