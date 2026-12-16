//! The tests of what a machine says it refused sessions because they
//! run on a worker machine: the count kept in mycelium's own folder
//! as each measure of the machine says it, what a machine that
//! refused nothing says, when it says nothing, and how such a word is
//! read when another node says it.

use std::path::Path;

use serde_json::{Value, json};

use super::super::{Machine, Sources, measure_in};
use super::says_what_it_was_built_from::{heard_from_text, said_with};
use crate::unlike::{Kind, count_in, kept_in};

/// What a machine whose folder of mycelium's own is `state` says its
/// node of `work` refused, as its record holds it, measured for
/// itself (`own`) or to stand in for another; null where it says
/// nothing.
fn said_by(state: &Path, own: bool) -> Value {
    let sources = Sources {
        taken: state.join("taken.json"),
        busy: own,
        ..Sources::nowhere()
    };
    let machine = measure_in("tern", "work", &sources);
    serde_json::to_value(machine).expect("a machine's record")["unlike"].clone()
}

/// The UTC day this second falls in, as a count says it.
fn today() -> String {
    let now = jiff::Timestamp::now().to_string();
    now.get(..10).expect("a time opens with its day").to_owned()
}

/// A count as a node of this build says one: a day in which one kind
/// was refused twice, the last time to a session, and the day before
/// with nothing in it.
fn counted() -> Value {
    json!({
        "day": "2026-12-16",
        "since": 1_797_379_200,
        "bar": 3,
        "kinds": {"link:start": {
            "count": 2, "first": 1_797_397_280, "last": 1_797_397_340,
            "about": ["link", "start", "session", "machine"], "by": "7WRKR1",
        }},
        "before": {"day": "2026-12-15"},
    })
}

// Only the file on the machine said what it refused, so a reader on
// another machine, and whatever senses a strain, had to ask a session
// there to read it. A machine measured for itself says the day's
// count with its record, each kind by its name with how often, when
// and whom, and the bar beside it; one measured to stand in for
// another says none of the machine it stands on.
#[test]
fn a_machine_says_what_it_refused_today_each_kind_by_its_name_and_the_bar() {
    let state = tempfile::tempdir().expect("a folder");
    let before = today();
    let work = kept_in(state.path(), "work");
    count_in(&work, Kind::LinkStart, None);
    count_in(&work, Kind::LinkStart, None);
    count_in(&work, Kind::SayToMachine, Some("7WRKR1"));
    count_in(&kept_in(state.path(), "home"), Kind::LinkRun, None);
    let said = said_by(state.path(), true);
    let days = [json!(before), json!(today())];
    assert!(days.contains(&said["day"]), "the day it is: {said}");
    assert_eq!(said["bar"], json!(3), "the bar rides with the count");
    assert!(said["since"].is_i64(), "kept since its first: {said}");
    assert_eq!(said["kinds"]["link:start"]["count"], json!(2));
    assert_eq!(said["kinds"]["link:start"].get("by"), None, "{said}");
    let to_machine = &said["kinds"]["socket:say-to-machine"];
    assert_eq!(to_machine["count"], json!(1));
    assert_eq!(to_machine["by"], json!("7WRKR1"));
    assert_eq!(to_machine["about"], json!(["message", "machine", "group"]));
    assert_eq!(to_machine["first"], to_machine["last"], "{said}");
    assert_eq!(
        said["kinds"].as_object().map(serde_json::Map::len),
        Some(2),
        "and no kind another realm's node refused: {said}"
    );
    assert_eq!(
        said_by(state.path(), false),
        Value::Null,
        "though not for a machine that only stands in for another"
    );
}

// A machine that counts and refused nothing says so, the day with
// nothing in it, so none refused is told from none counted; one
// with no folder of mycelium's own counts nothing and says nothing.
#[test]
fn a_machine_that_refused_nothing_says_its_day_with_nothing_in_it() {
    let state = tempfile::tempdir().expect("a folder");
    let before = today();
    let said = said_by(state.path(), true);
    let days = [
        json!({"day": before, "bar": 3}),
        json!({"day": today(), "bar": 3}),
    ];
    assert!(days.contains(&said), "its day and the bar alone: {said}");
    assert_eq!(
        said_by(&state.path().join("absent"), true),
        Value::Null,
        "a machine with no such folder counts nothing, so it says nothing"
    );
}

// What another machine's node said it refused is kept as it said it,
// and said again so; a key in it this build doesn't know is passed
// over.
#[test]
fn a_count_another_node_said_is_kept_as_it_said_it() {
    assert_eq!(heard_from_text("unlike", &counted().to_string()), counted());
    let mut newer = counted();
    newer["strained"] = json!(["link:start"]);
    newer["kinds"]["link:start"]["of"] = json!("a gate");
    assert_eq!(
        heard_from_text("unlike", &newer.to_string()),
        counted(),
        "a key a newer node says is passed over"
    );
    assert_eq!(
        heard_from_text("unlike", "{\"day\":\"2026-12-16\",\"bar\":3}"),
        json!({"day": "2026-12-16", "bar": 3}),
        "and a day with nothing in it is kept as one"
    );
}

// A need is keyed by a kind's name and put about its words, so a
// count that holds a name or a word another machine chose freely, or
// more kinds than any build counts, is kept as none: it costs the
// record that key alone, and is noted as read so.
#[test]
fn a_count_in_no_shape_known_here_reads_as_none_and_costs_its_record_only_itself() {
    let with = |change: fn(&mut Value)| {
        let mut said = counted();
        change(&mut said);
        said.to_string()
    };
    let one = counted()["kinds"]["link:start"].clone();
    let many: serde_json::Map<String, Value> = (0..65)
        .map(|n| (format!("link:kind-{n}"), one.clone()))
        .collect();
    let mut crowded = counted();
    crowded["kinds"] = Value::Object(many);
    let unread = [
        "7".to_owned(),
        "\"many\"".to_owned(),
        "[{\"day\":\"2026-12-16\",\"bar\":3}]".to_owned(),
        "{\"day\":\"2026-12-16\"}".to_owned(),
        with(|said| said["day"] = json!("today")),
        with(|said| said["bar"] = json!("three")),
        with(|said| said["kinds"] = json!({"Link Start": {"count": 1, "first": 5, "last": 5}})),
        with(|said| said["kinds"]["link:start"]["count"] = json!(-1)),
        with(|said| said["kinds"]["link:start"]["by"] = json!("two words")),
        with(|said| said["kinds"]["link:start"]["about"] = json!(["a start, of a session"])),
        with(|said| said["kinds"]["link:start"]["about"] = json!(vec!["a"; 9])),
        with(|said| said["before"] = json!({"day": "2026-12-15", "kinds": {"": {}}})),
        crowded.to_string(),
    ];
    for said in unread {
        let kept = heard_from_text("unlike", &said);
        assert_eq!(kept, Value::Null, "{said:.80} is no count, kept as {kept}");
        let machine: Machine =
            serde_json::from_str(&said_with("unlike", &said)).expect("the record is kept");
        assert_eq!(
            machine.misread,
            ["unlike"],
            "{said:.80} is noted as read as none said"
        );
    }
}
