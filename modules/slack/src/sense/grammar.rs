//! The reader held to the table the machine says to the node
//! (../../senses.json, which source.nix reads): every shape of unit the
//! table says is one read here and every sort of unit read here is of
//! a shape it says, and every field handed on is one it names, of the
//! kind it names it as. Mycelium refuses a line of a unit or a field
//! its table doesn't hold, and never tells a cell of a unit the reader
//! passes over, so the two are kept from drifting apart here, where a
//! change to either fails beside it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use super::tests::{lists, message, said, sense, shaped as read_here, sorted, unit};
use super::{Waits, Wanted, is_id, is_stamp, newest, thread, wanted};

/// The largest count mycelium takes.
const MOST_COUNTED: u64 = 999_999_999;

/// The id of the one signed in, in these cases.
const ME: &str = "U0123ABCD";

/// The table's shapes, each the levels after the workspace's word, and
/// its fields by their kinds.
fn table() -> (Vec<Vec<Value>>, BTreeMap<String, Value>) {
    let table: Value = serde_json::from_str(include_str!("../../senses.json")).expect("a table");
    let units = serde_json::from_value(table["units"].clone()).expect("its shapes");
    let fields = serde_json::from_value(table["fields"].clone()).expect("its fields");
    (units, fields)
}

/// Whether `value` is of `kind` as mycelium takes one: a kind by its
/// name, or one of the words a list says.
fn of_kind(kind: &Value, value: &Value) -> bool {
    match kind {
        Value::Array(words) => words.contains(value),
        Value::String(kind) => match kind.as_str() {
            "id" => value.as_str().is_some_and(is_id),
            "stamp" => value.as_str().is_some_and(is_stamp),
            "count" => value.as_u64().is_some_and(|count| count <= MOST_COUNTED),
            _ => false,
        },
        _ => false,
    }
}

/// Whether `word` is of one level of a shape: one of its words, or a
/// value of the kind it names.
fn fits(level: &Value, word: &str) -> bool {
    match level {
        Value::Array(words) => words.iter().any(|one| one.as_str() == Some(word)),
        Value::String(_) => of_kind(level, &json!(word)),
        _ => false,
    }
}

/// Whether `said`, a unit's words after the workspace's, is of `shape`.
fn shaped(shape: &[Value], said: &[&str]) -> bool {
    shape.len() == said.len()
        && shape
            .iter()
            .zip(said)
            .all(|(level, word)| fits(level, word))
}

/// A word of one level of a shape, the longest mycelium takes where
/// `longest` and it is a value.
fn word(level: &Value, longest: bool) -> String {
    match (level.as_str(), longest) {
        (Some("id"), false) => ME.to_owned(),
        (Some("id"), true) => "C".repeat(32),
        (Some("stamp"), false) => "1796497200.000200".to_owned(),
        (Some("stamp"), true) => format!("{}.000200", "1".repeat(23)),
        _ => level[0].as_str().expect("a level's first word").to_owned(),
    }
}

/// Which sort of unit `wanted` is, by a name: written so one more sort
/// doesn't build until it is named here and held to the table below.
fn sort(wanted: &Wanted) -> &'static str {
    match wanted {
        Wanted::Channel { .. } => "channel",
        Wanted::Thread { .. } => "thread",
        Wanted::Mentions => "mentions",
    }
}

#[test]
fn every_shape_the_machine_says_is_read_here_and_every_unit_read_here_is_of_one() {
    let (shapes, _) = table();
    let mut read = BTreeSet::new();
    for shape in &shapes {
        let said: Vec<String> = shape.iter().map(|level| word(level, false)).collect();
        let taken = wanted(
            &unit(&format!("slack/harbour/{}", said.join("/"))),
            "harbour",
            ME,
        );
        read.insert(sort(&taken.unwrap_or_else(|| {
            panic!("the table says the shape of {said:?}, which is read by nothing here")
        })));
    }
    assert_eq!(
        read,
        BTreeSet::from(["channel", "mentions", "thread"]),
        "each sort of unit read here is of a shape the table says"
    );
    // A conversation's unit is taken by any id and stamp mycelium takes,
    // to the longest of each, so no cell is let sense one nothing reads.
    for shape in &shapes {
        let longest: Vec<String> = shape.iter().map(|level| word(level, true)).collect();
        if longest[0] == "channels" {
            let unit = unit(&format!("slack/harbour/{}", longest.join("/")));
            assert!(
                wanted(&unit, "harbour", ME).is_some(),
                "{longest:?} is of the table's shape and read by nothing here"
            );
        }
    }
    for taken in [
        "channels/C0123ABCD",
        "channels/D0123ABCD/1796497200.000200",
        &format!("mentions/{ME}"),
    ] {
        let unit = unit(&format!("slack/harbour/{taken}"));
        assert!(
            wanted(&unit, "harbour", ME).is_some(),
            "{taken} is read here"
        );
        let said: Vec<&str> = taken.split('/').collect();
        assert!(
            shapes.iter().any(|shape| shaped(shape, &said)),
            "{taken} is read here and of no shape the table says, so the node would refuse \
             a line of it"
        );
    }
}

/// Everything handed on of a unit, of each sort, over answers that
/// make every field said.
fn handed_on() -> Vec<Map<String, Value>> {
    let channel = newest(&json!({"ok": true, "messages": [{"ts": "1796497200.000200"}]}));
    let answered = thread(&json!({"ok": true, "messages": [
        {"ts": "1796497200.000200", "reply_count": 999_999_999,
         "latest_reply": "1796497900.000700"},
    ]}));
    let waiting = said(vec![message("C2", "1796497900.000700", 1_796_497_900_000)]);
    let waits = Waits::since(0).fields(&waiting, sorted);
    let direct = sense()
        .direct(&read_here(&["slack/harbour/channels/D1"]), &lists(&["D1"]))
        .pop()
        .map(|(_, fields)| fields);
    [channel, answered, waits, direct]
        .into_iter()
        .map(|fields| fields.expect("a unit's fields"))
        .collect()
}

#[test]
fn every_field_handed_on_is_one_the_machine_says_and_of_its_kind() {
    let (_, fields) = table();
    let mut named = BTreeSet::new();
    for handed in handed_on() {
        for (name, value) in handed {
            let kind = fields.get(&name).unwrap_or_else(|| {
                panic!("the table has no field {name}, so the node would refuse it")
            });
            assert!(
                of_kind(kind, &value),
                "{name} is handed on as {value}, and the table says it is a {kind}"
            );
            named.insert(name);
        }
    }
    assert_eq!(
        named,
        fields.keys().cloned().collect::<BTreeSet<_>>(),
        "every field the table says is one handed on here"
    );
}
