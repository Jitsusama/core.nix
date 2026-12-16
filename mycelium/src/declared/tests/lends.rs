//! A machine declares the share of its cores it lends to runs while
//! it holds sessions.

use std::fs;

use serde_json::{Value, json};

use super::super::read;

mod told;

/// What a machine declaring the share `lends` says of itself when it
/// is written out again, as a node says it to its realm.
fn said_with(lends: &str) -> Value {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("declared.json");
    fs::write(
        &file,
        format!(
            r#"{{"reach": ["internet"], "outlives": [], "costs_money": true,
                "taints": [], "lends_with_sessions": {lends}}}"#
        ),
    )
    .expect("the declaration is written");
    serde_json::to_value(read(&file).expect("it reads")).expect("it says itself")
}

#[test]
fn a_machine_declares_the_share_of_its_cores_it_lends_while_it_holds_sessions() {
    let shares = ["0.5", "0.3", "0", "1", "1.0"].map(|lends| {
        said_with(lends)
            .get("lends_with_sessions")
            .and_then(Value::as_f64)
    });
    assert_eq!(
        shares,
        [Some(0.5), Some(0.3), Some(0.0), Some(1.0), Some(1.0)],
        "a share from none of them to all reads as declared, and is said again when written out"
    );
}

#[test]
fn a_share_said_in_no_shape_that_is_read_declares_none_and_the_rest_stands() {
    let read_beside = |lends: &str| {
        let said = said_with(lends);
        (
            said.get("lends_with_sessions").cloned(),
            said["reach"].clone(),
        )
    };
    assert_eq!(
        read_beside("0.5"),
        (Some(json!(0.5)), json!(["internet"])),
        "a share is read"
    );
    for misshapen in ["1.5", "-0.5", r#""0.5""#, "true", "null", "[0.5]", "{}"] {
        assert_eq!(
            read_beside(misshapen),
            (None, json!(["internet"])),
            "{misshapen} is no share of a machine's cores, and spoils nothing else declared"
        );
    }
}
