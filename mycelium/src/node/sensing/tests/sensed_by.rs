//! What a receptor's record says its node counted of the cells it
//! reads for, each a case of `super`: how many cells hold a taken
//! sense of its source (`sensed_by`), and how many times a moved unit
//! of it was passed to a cell in the hour and the day (`fed`), each
//! the node's word alone, as `wanted` is.

use super::*;

/// What each receptor the node serves says as `word`, by its record's
/// key.
fn said_of_each(shared: &Shared<Memory>, word: &str) -> Vec<(String, Value)> {
    daemon::Holds::records(shared, receptor::KIND)
        .expect("the node holds the kind")
        .into_iter()
        .map(|(key, record)| (key, record.value()[word].clone()))
        .collect()
}

/// What the receptors of changes and of slack say as `word`, in that
/// order, as [`said_of_each`] gives it.
fn says(changes: Value, slack: Value) -> Vec<(String, Value)> {
    vec![
        ("receptor:changes".to_owned(), changes),
        ("receptor:slack".to_owned(), slack),
    ]
}

#[tokio::test]
async fn a_receptors_record_says_how_many_cells_sense_its_source_and_how_often_it_fed_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = sensing_node(dir.path());
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    receptors_of(&shared, &["changes", "slack"]);
    assert_eq!(
        (
            said_of_each(&shared, "sensed_by"),
            said_of_each(&shared, "fed")
        ),
        (
            says(Value::Null, Value::Null),
            says(Value::Null, Value::Null)
        ),
        "until its cells' senses are gathered a node says no count of either, knowing none"
    );
    shared.gather_senses_once(&open).await;
    let none = json!({"hour": 0, "today": 0});
    assert_eq!(
        (
            said_of_each(&shared, "sensed_by"),
            said_of_each(&shared, "fed")
        ),
        (says(json!(0), Value::Null), says(none, Value::Null)),
        "once they are, a receptor no cell senses says so and that it fed none, and one of a \
         source no cell's sense is read for says no count"
    );
    let (twelve, seven) = (format!("{TERN}/12"), format!("{TERN}/7"));
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", None, &[&twelve, &seven]), true);
    store.start_here("bbbbbb", presence("BBBBBB", None, &[&twelve]), true);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        said_of_each(&shared, "sensed_by"),
        says(json!(2), Value::Null),
        "each cell is counted once, however many of its senses are of the source"
    );
    let mut told = daemon::Holds::told(&shared, receptor::KIND).expect("its watchers");
    told.mark_unchanged();
    store.start_here("cccccc", presence("CCCCCC", None, &[&twelve]), true);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        (said_of_each(&shared, "sensed_by"), told.has_changed().ok()),
        (says(json!(3), Value::Null), Some(true)),
        "a cell sensing a unit already in the cover moves the count though not the cover, \
         and the records' watchers are told"
    );
    told.mark_unchanged();
    let now = jiff::Timestamp::now().as_millisecond();
    let line = json!({"unit": twelve, "fields": {"draft": "no"}});
    let found = shared
        .sensing
        .tray
        .found("changes", &[line], now)
        .expect("taken");
    shared.tie_fed("changes", &found.fed, now);
    assert_eq!(
        (said_of_each(&shared, "fed"), told.has_changed().ok()),
        (
            says(json!({"hour": 3, "today": 3}), Value::Null),
            Some(true)
        ),
        "a move of a unit three cells sense is passed to each, counted in the hour and the \
         day, and the records' watchers are told"
    );
}
