//! A machine declares the one unit whose asking carries a session
//! off it.

use serde_json::{Value, json};

use super::super::Declared;

/// What a machine that declares `unit` as the one its sessions
/// leave by, where it declares anything of that, says of itself
/// once it is read and written out again, as a node says it to its
/// realm.
fn said_with(unit: Option<Value>) -> Value {
    let mut said = json!({"reach": ["internet"], "outlives": [], "costs_money": true,
                          "taints": []});
    if let (Some(unit), Some(said)) = (unit, said.as_object_mut()) {
        said.insert("leaves_by".to_owned(), unit);
    }
    let read = serde_json::from_value::<Declared>(said).expect("what it declares reads");
    serde_json::to_value(read).expect("it says itself")
}

// A node carries a session off its machine at a program's asking
// only for the unit the machine's built configuration names: a
// unit's own name, the last part of its path below the person's
// service manager, 128 bytes at the most as a carry says a unit.
// Said in any other shape it declares none, and all else the
// machine declares stands.
#[test]
fn a_machine_declares_the_unit_its_sessions_leave_by_and_none_in_any_other_shape() {
    for unit in ["mover.service", "a", &"a".repeat(128)] {
        assert_eq!(
            said_with(Some(json!(unit))).get("leaves_by"),
            Some(&json!(unit)),
            "wanted the unit read as declared and said again: {unit}"
        );
    }
    for (what, unit) in [
        ("no word of it", None),
        ("a null", Some(Value::Null)),
        ("a number", Some(json!(7))),
        ("a list", Some(json!(["mover.service"]))),
        ("an empty name", Some(json!(""))),
        ("a name of 129 bytes", Some(json!("a".repeat(129)))),
        (
            "a name of 65 letters in 130 bytes",
            Some(json!("\u{e9}".repeat(65))),
        ),
        ("a path", Some(json!("jobs.slice/mover.service"))),
        ("a name holding a space", Some(json!("mover .service"))),
        (
            "a name holding a line break",
            Some(json!("mover\n.service")),
        ),
        (
            "a name holding a line separator",
            Some(json!("mover\u{2028}.service")),
        ),
        (
            "a name holding a letter that draws nothing",
            Some(json!("mover\u{202e}.service")),
        ),
    ] {
        let said = said_with(unit);
        assert_eq!(
            said.get("leaves_by"),
            None,
            "wanted no unit declared by {what}"
        );
        assert_eq!(
            said.get("reach"),
            Some(&json!(["internet"])),
            "wanted the rest to stand beside {what}"
        );
    }
}
