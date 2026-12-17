//! A record of carries that can't be read: what is said of it.
//!
//! A look counts the carries its machine made within the day from
//! the node's record of carries. Where that record can't be read
//! the count can't be told, and what is said names the machine
//! whose record it is, held here from osprey. Where the node's
//! record of orchestrations can't be read in the same look, each
//! of the two says its own why and neither stands for the other.

use std::fs;

use super::now;
use crate::carry::easing::records;

#[test]
fn a_record_of_carries_that_cant_be_read_is_said_of_its_machine_by_name() {
    let state = tempfile::tempdir().expect("the node's state");
    let carries = state.path().join("carries.jsonl");
    fs::create_dir(&carries).expect("a folder where the record is kept");
    let orchestrations = state.path().join("orchestrations.json");

    let read = records(&orchestrations, Ok(&[]), &carries, "osprey", now());

    let why = read
        .kept_eases
        .expect_err("wanted the day's count not told");
    assert!(
        why.starts_with("the carries kept on osprey can't be read ("),
        "wanted the record that can't be read said of osprey by name: {why}"
    );
    assert!(
        why.ends_with("), so how many it carried within the day can't be told"),
        "wanted what can't be told of osprey said after why: {why}"
    );
}

#[test]
fn both_records_unread_in_one_look_each_say_their_own_why() {
    let state = tempfile::tempdir().expect("the node's state");
    let carries = state.path().join("carries.jsonl");
    fs::create_dir(&carries).expect("a folder where the record of carries is kept");
    let orchestrations = state.path().join("orchestrations.json");
    fs::create_dir(&orchestrations).expect("a folder where the record of orchestrations is kept");

    let read = records(&orchestrations, Ok(&[]), &carries, "osprey", now());

    let who = read
        .orchestrators
        .expect_err("wanted who orchestrates not told");
    assert!(
        who.starts_with("the node's record of orchestrations can't be read ("),
        "wanted the record of orchestrations said as the one that can't be read: {who}"
    );
    assert!(
        !who.contains("carries"),
        "wanted nothing of the record of carries in why who orchestrates can't be told: {who}"
    );
    let count = read
        .kept_eases
        .expect_err("wanted the day's count not told");
    assert!(
        count.starts_with("the carries kept on osprey can't be read ("),
        "wanted the record of carries said as the one that can't be read: {count}"
    );
    assert!(
        !count.contains("orchestrations"),
        "wanted nothing of the record of orchestrations in why the count can't be told: {count}"
    );
    assert!(
        read.failed.is_empty(),
        "wanted no failed carry told from a record that can't be read: {:?}",
        read.failed
    );
}
