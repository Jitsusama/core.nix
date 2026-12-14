//! A machine declares what its node proves a surface by: the one
//! program whose word of a surface is taken, and the unit it runs in.

use serde_json::{Value, json};

use super::super::Declared;

/// What a machine that declares `proves` of its surfaces, where it
/// declares anything of them, says of itself once it is read and
/// written out again, as a node says it to its realm.
fn said_with(proves: Option<Value>) -> Value {
    let mut said = json!({"reach": ["internet"], "outlives": [], "costs_money": true,
                          "taints": []});
    if let (Some(proves), Some(said)) = (proves, said.as_object_mut()) {
        said.insert("proves_surfaces".to_owned(), proves);
    }
    let read = serde_json::from_value::<Declared>(said).expect("what it declares reads");
    serde_json::to_value(read).expect("it says itself")
}

// A build from before the word reads none, and a later one may be
// told a shape it can't read: either way the machine declares
// nothing as proving its surfaces, and all else it declares stands.
#[test]
fn what_proves_a_surface_misshapen_or_unsaid_declares_none_and_the_rest_stands() {
    let unit = "background.slice/agents.service";
    let program = "/etc/profiles/per-user/wren/bin/agents";
    for proves in [
        None,
        Some(Value::Null),
        Some(json!(7)),
        Some(json!("agents")),
        Some(json!({"unit": unit})),
        Some(json!({"program": program})),
        Some(json!({"unit": 7, "program": program})),
        Some(json!({"unit": "", "program": program})),
        Some(json!({"unit": format!("/{unit}"), "program": program})),
        Some(json!({"unit": unit, "program": "bin/agents"})),
    ] {
        let said = said_with(proves.clone());
        assert_eq!(
            said.get("proves_surfaces"),
            None,
            "wanted nothing declared as proving a surface by {proves:?}"
        );
        assert_eq!(
            said.get("reach"),
            Some(&json!(["internet"])),
            "wanted the rest to stand beside {proves:?}"
        );
    }
}
