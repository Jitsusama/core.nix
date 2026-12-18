//! A machine declares what its node proves a surface by: the one
//! program whose word of a surface is taken, and the unit it runs in.
//! And what it takes the person's keys as handed to a cell by: the
//! one program whose word of that is taken, which runs in no unit
//! of its own.

use serde_json::{Value, json};

use super::super::Declared;

/// What a machine that declares `proves` of its surfaces, where it
/// declares anything of them, says of itself once it is read and
/// written out again, as a node says it to its realm.
fn said_with(proves: Option<Value>) -> Value {
    said_declaring("proves_surfaces", proves)
}

/// What a machine that declares `proves` under `key`, where it
/// declares anything there, says of itself once it is read and
/// written out again, as a node says it to its realm.
fn said_declaring(key: &str, proves: Option<Value>) -> Value {
    let mut said = json!({"reach": ["internet"], "outlives": [], "costs_money": true,
                          "taints": []});
    if let (Some(proves), Some(said)) = (proves, said.as_object_mut()) {
        said.insert(key.to_owned(), proves);
    }
    let read = serde_json::from_value::<Declared>(said).expect("what it declares reads");
    serde_json::to_value(read).expect("it says itself")
}

// The node takes one program's word that the person's keys went to a
// cell, and only the machine's built configuration may say which: a
// link the system alone writes. The program runs in whatever window
// the person opened it in, so no unit is declared for it. Said in a
// shape this build doesn't read, by no whole path, or by a name a log
// line can't say whole, it declares none and all else stands.
#[test]
fn a_machine_declares_the_program_whose_word_of_the_persons_keys_is_taken() {
    let program = "/etc/profiles/per-user/wren/bin/portal";
    let proves = json!({"program": program});
    assert_eq!(
        said_declaring("proves_keys", Some(proves.clone())).get("proves_keys"),
        Some(&proves),
        "wanted the program read as declared and said again"
    );
    let longest = json!({"program": format!("/{}", "a".repeat(254))});
    assert_eq!(
        said_declaring("proves_keys", Some(longest.clone())).get("proves_keys"),
        Some(&longest),
        "wanted a program of 255 bytes read as declared"
    );
    for proves in [
        Value::Null,
        json!(7),
        json!(program),
        json!({"unit": "app.slice/portal.scope"}),
        json!({"program": 7}),
        json!({"program": ""}),
        json!({"program": "bin/portal"}),
        json!({"program": format!("/{}", "a".repeat(255))}),
        json!({"program": format!("{program}\nmore")}),
        json!({"program": format!("{program}\u{2028}")}),
    ] {
        let said = said_declaring("proves_keys", Some(proves.clone()));
        assert_eq!(
            said.get("proves_keys"),
            None,
            "wanted nothing declared as saying where keys go by {proves:?}"
        );
        assert_eq!(
            said.get("reach"),
            Some(&json!(["internet"])),
            "wanted the rest to stand beside {proves:?}"
        );
    }
}

// The node takes one program's word of which surface asks, and only
// the machine's built configuration may say which program that is
// and where it runs: a link the system alone writes, and the unit
// below the person's service manager.
#[test]
fn a_machine_declares_the_program_that_proves_its_surfaces_and_its_unit() {
    let proves = json!({"unit": "background.slice/agents.service",
                        "program": "/etc/profiles/per-user/wren/bin/agents"});
    let said = said_with(Some(proves.clone()));
    assert_eq!(
        said.get("proves_surfaces"),
        Some(&proves),
        "wanted the unit and the program read as declared and said again"
    );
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

// The bound is on what a far end's word may cost to keep and to say
// in a log line, and a unit or a program at the bound itself is
// still a name a machine may declare.
#[test]
fn a_unit_and_a_program_of_255_bytes_each_are_read_as_declared() {
    let proves = json!({"unit": "a".repeat(255), "program": format!("/{}", "a".repeat(254))});
    let said = said_with(Some(proves.clone()));
    assert_eq!(
        said.get("proves_surfaces"),
        Some(&proves),
        "wanted a unit and a program of 255 bytes each read as declared"
    );
}

// A name of no byte declares none, so the bound's low end is one
// byte: the shortest unit and the shortest whole path are still
// names a machine may declare.
#[test]
fn a_unit_and_a_program_of_one_byte_each_are_read_as_declared() {
    let proves = json!({"unit": "a", "program": "/"});
    assert_eq!(
        said_with(Some(proves.clone())).get("proves_surfaces"),
        Some(&proves),
        "wanted a unit and a program of one byte each read as declared"
    );
}

// What a machine declares rides in what it tells its realm, and a
// node's log says the unit and the program whole: one longer than
// 255 bytes, or holding a character a log line writes as an escape,
// declares none rather than being kept as long as it is said.
#[test]
fn a_unit_or_a_program_past_255_bytes_or_holding_what_a_log_escapes_declares_none() {
    let unit = "background.slice/agents.service";
    let program = "/etc/profiles/per-user/wren/bin/agents";
    for (what, proves) in [
        (
            "a unit of 256 bytes",
            json!({"unit": "a".repeat(256), "program": program}),
        ),
        (
            "a unit of 128 letters in 256 bytes",
            json!({"unit": "\u{e9}".repeat(128), "program": program}),
        ),
        (
            "a program of 256 bytes",
            json!({"unit": unit, "program": format!("/{}", "a".repeat(255))}),
        ),
        (
            "a unit holding a line break",
            json!({"unit": "background.slice/agents\n.service", "program": program}),
        ),
        (
            "a program holding a line break",
            json!({"unit": unit, "program": format!("{program}\nmore")}),
        ),
        (
            "a unit holding a letter that draws nothing",
            json!({"unit": format!("{unit}\u{202e}"), "program": program}),
        ),
        (
            "a program holding a letter that draws nothing",
            json!({"unit": unit, "program": format!("{program}\u{feff}")}),
        ),
        (
            "a unit holding a line separator",
            json!({"unit": format!("{unit}\u{2028}"), "program": program}),
        ),
        (
            "a unit holding a paragraph separator",
            json!({"unit": format!("{unit}\u{2029}"), "program": program}),
        ),
        (
            "a program holding a line separator",
            json!({"unit": unit, "program": format!("{program}\u{2028}")}),
        ),
        (
            "a program holding a paragraph separator",
            json!({"unit": unit, "program": format!("{program}\u{2029}")}),
        ),
        (
            "a unit of 255 bytes, the last a line break",
            json!({"unit": format!("{}\n", "a".repeat(254)), "program": program}),
        ),
        (
            "a program of 255 bytes, the last a line break",
            json!({"unit": unit, "program": format!("/{}\n", "a".repeat(253))}),
        ),
    ] {
        let said = said_with(Some(proves));
        assert_eq!(
            said.get("proves_surfaces"),
            None,
            "wanted nothing declared as proving a surface by {what}"
        );
        assert_eq!(
            said.get("reach"),
            Some(&json!(["internet"])),
            "wanted the rest to stand beside {what}"
        );
    }
}
