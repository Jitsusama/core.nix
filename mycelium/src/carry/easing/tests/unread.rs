//! A record of carries that can't be read: what is said of it.
//!
//! A look counts the carries its machine made within the day from
//! the node's record of carries. Where that record can't be read
//! the count can't be told, and what is said names the machine
//! whose record it is, held here from osprey, and no failed carry
//! is told from it.

use std::fs;

use super::now;
use crate::carry::easing::records;

#[test]
fn a_record_of_carries_that_cant_be_read_is_said_of_its_machine_by_name() {
    let state = tempfile::tempdir().expect("the node's state");
    let carries = state.path().join("carries.jsonl");
    fs::create_dir(&carries).expect("a folder where the record is kept");

    let read = records(&carries, "osprey", now());

    assert!(
        read.failed.is_empty(),
        "wanted no failed carry told from a record that can't be read: {:?}",
        read.failed
    );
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
