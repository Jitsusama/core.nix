//! A worker machine that comes to ask of a change nothing here
//! sensed since a receptor last said it, where the change holds what
//! it held, on the helpers of `machines.rs`: it is told nothing
//! until a receptor says the change again, and then the change,
//! though it moved at no count past the one the worker asks after.

use super::machines::{asked_by_its_link, asks_as};
use super::*;

/// The lines and the count of what `shared` answers wren asking of
/// `unit` of changes after `after`.
fn told(shared: &Shared<Memory>, unit: &str, after: u64) -> (Vec<Value>, u64) {
    match asks_as(shared, "wren", "changes", &[unit], after) {
        Ok(Response::MachineSensed { lines, count, .. }) => (lines, count),
        other => panic!("a worker's ask is answered what it senses: {other:?}"),
    }
}

#[tokio::test]
async fn a_change_said_again_as_it_was_is_told_to_the_machine_that_waited_on_its_reading() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let change = format!("{TERN}/12");
    let said = || line(12, json!({"state": "open", "draft": "no"}));
    tray.stand(&one(&[&change]), 1_000);
    found(tray, &[said()], 2);
    tray.stand(&BTreeMap::new(), 3_000);
    let (lines, count) = told(&shared, &change, 0);
    assert_eq!(
        lines,
        [json!(null); 0],
        "what an earlier asker's reading held is told to no worker that asks since"
    );
    let again = found(tray, &[said()], 60);
    assert_eq!((again.same, again.moved), (1, 0), "said again as it was");
    let mut whole = said();
    whole["ends"] = json!(false);
    let (lines, next) = told(&shared, &change, count);
    assert_eq!(
        lines,
        [whole],
        "the worker, asking on after the count it was answered, is told the change as \
         it was read for its ask"
    );
    assert!(next > count, "at a count past the one it asked after");
    assert_eq!(told(&shared, &change, next).0, [json!(null); 0], "and once");
}
