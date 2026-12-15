//! The contract's examples, replayed (`contract/asks.jsonl`, beside
//! the page that says what an ostiole answers). Each ask the file
//! gives a window that isn't a show is asked of a window made to
//! stand as the example's own record says, and what it answers is
//! held to the example's keys and the kind of value under each,
//! never to its values, which are made up. So a key this window
//! says that no example has is red, and so is one an example has
//! that the window doesn't say: the page's clients build on the
//! file, and neither side tests against its own reading.

use super::*;

/// The examples, a line each.
const ASKS: &str = include_str!("../../../contract/asks.jsonl");

/// Whose answers the file holds; a line of any other is a part of
/// the contract no side replays, and is said rather than passed.
const OF: [&str; 3] = ["window", "ostioles", "door"];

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
    for (at, line) in ASKS.lines().enumerate() {
        let example: Value = serde_json::from_str(line).expect("a line of JSON");
        let of = example["of"].as_str().unwrap_or_default();
        assert!(
            OF.contains(&of),
            "line {at} is of {of:?}, which none replays"
        );
        if of != "window" || example["ask"]["ask"] == "show" {
            continue;
        }
        let case = example["case"].as_str().unwrap_or_default();
        let state = State::of(&format!("c{at}"));
        let first = &example["answer"]["records"][0];
        let terminal = first["terminal"].as_u64().map(u32::try_from);
        let terminal = terminal.and_then(Result::ok);
        let mut served = Served::open(Some(&state.0), terminal);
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
