//! What the list of stops says, after them, of stops that may stand
//! on other machines with none standing here for them.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::super::elsewhere;
use super::state;

/// Notes under `state` what each of `machines` holds of the stop kept
/// under `name`, as the daemon notes what it gave.
fn noted(state: &Path, name: &str, machines: &[(&str, Value)]) {
    let carried = state.join("carried");
    fs::create_dir_all(&carried).expect("a folder for the notes");
    let machines: Vec<Value> = machines
        .iter()
        .map(|(machine, holds)| json!({"machine": machine, "realm": null, "holds": holds}))
        .collect();
    let note = json!({"machines": machines, "sent": 5});
    fs::write(carried.join(format!("{name}.json")), note.to_string()).expect("a note is written");
}

/// A stop's record under `name`, resumed at `resumed` or standing.
fn record(name: &str, resumed: Option<u64>) -> Value {
    json!({"id": name, "shadow": false, "reaches": ["all"], "resumed": resumed})
}

/// Keeps `record` among the stops of `state`.
fn kept(state: &Path, record: &Value) {
    let name = record["id"].as_str().expect("a record names its stop");
    fs::write(state.join(format!("stops/{name}.json")), record.to_string())
        .expect("a record is written");
}

#[test]
fn the_list_says_each_machine_owed_a_resume_or_an_end_and_what_went_unread() {
    let state = state("elsewhere");
    kept(&state, &record("resumed", Some(7)));
    let lacks = json!("lacking");
    noted(
        &state,
        "resumed",
        &[("far", record("resumed", None)), ("spare", lacks.clone())],
    );
    // Two stops kept here no longer, one machine noted under both.
    let ended = record("gone", Some(9));
    noted(
        &state,
        "gone",
        &[
            ("room", record("gone", None)),
            ("near", Value::Null),
            ("done", ended),
            ("spare", lacks),
        ],
    );
    noted(&state, "gone-too", &[("near", json!("asking"))]);
    let torn = state.join("carried/torn.json");
    fs::write(&torn, "{").expect("a note torn");
    assert_eq!(
        elsewhere(&state),
        [
            "far is still owed the resume of a stop resumed here, which the daemon gives, \
             trying until it takes it"
                .to_owned(),
            "near and room are still owed the end of a stop kept here no longer, which the \
             daemon gives, trying until each takes it"
                .to_owned(),
            format!(
                "a stop given to other machines, or what is noted of one, couldn't be read \
                 here ({}), so agents on one may stay stopped",
                torn.display()
            ),
        ],
        "a line each, in this order: the machines that may hold a copy standing of a \
         stop resumed here; those that may hold one of a stop kept here no longer, \
         each named once and in name order however many such stops name it, and none \
         that holds its copy as resumed or lacks the stop; and what went unread, by \
         its path"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_list_says_nothing_of_a_machine_whose_copy_has_a_stop_standing_here_or_stands_no_longer() {
    let state = state("elsewhere-none");
    let unnoted = elsewhere(&state);
    kept(&state, &record("stands", None));
    noted(&state, "stands", &[("far", record("stands", None))]);
    noted(
        &state,
        "gone",
        &[
            ("done", record("gone", Some(9))),
            ("spare", json!("lacking")),
        ],
    );
    assert_eq!(
        (unnoted, elsewhere(&state)),
        (Vec::new(), Vec::new()),
        "with no note kept nothing is said, and nothing of a copy whose stop stands \
         here, which the list names, or of a stop kept here no longer that each \
         machine noted holds as resumed or lacks"
    );
    let _ = fs::remove_dir_all(&state);
}
