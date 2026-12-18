//! What is wanted and refused, counted by source and by field: what
//! each count is of, what is left out, how much is said at the most,
//! and that no word a strictly fenced session chose is said.

use serde_json::{Value, json};

use super::super::unmet::{MOST_FIELDS, MOST_SOURCES};
use super::super::{Open, Refusal, unmet};

/// A refused sense of a session that is not strictly fenced, by its
/// session, what it said and whether its unit is shut to it.
fn free<'a>((session, said, shut): (&'a str, &'a str, bool)) -> Refusal<'a> {
    Refusal {
        session,
        said,
        shut,
        strict: false,
    }
}

/// What is counted of `refused` under a table that opens nothing, so
/// the sources known are the node's own: `changes`, `cells` and
/// `machines`.
fn counted(refused: &[(&str, &str, bool)]) -> Option<Value> {
    unmet(refused.iter().copied().map(free), &Open::shut())
}

/// One source as it is said.
fn source(sessions: u64, shut: u64, unshaped: u64, fields: &Value) -> Value {
    json!({"sessions": sessions, "shut": shut, "unshaped": unshaped, "fields": fields})
}

// A source came to a table by a guess at what would be wanted. Here a
// source no table says is read by how many sessions want it.
#[test]
fn a_source_nothing_says_is_counted_by_the_sessions_that_want_it() {
    let said = counted(&[
        ("aaaaaa", "builds/shop/main", true),
        ("aaaaaa", "builds/shop/main on=state", true),
        ("bbbbbb", "builds/core/main state=failed", true),
        ("bbbbbb", "pages/oncall", true),
    ]);
    assert_eq!(
        said,
        Some(json!({
            "builds": source(2, 3, 0, &json!({})),
            "pages": source(1, 1, 0, &json!({})),
        })),
        "each session once, each shut sense, and no field of a source nothing is known of"
    );
}

#[test]
fn a_unit_its_source_has_no_shape_for_is_unshaped_unless_it_is_shut() {
    let beneath = "changes/git.example/jsama/tern/12/files";
    let said = counted(&[
        ("aaaaaa", beneath, false),
        ("aaaaaa", "cells/tern/skiff/AAAAAA/deeper", false),
        ("bbbbbb", beneath, true),
    ]);
    assert_eq!(
        said,
        Some(json!({
            "cells": source(1, 0, 1, &json!({})),
            "changes": source(2, 1, 1, &json!({})),
        })),
        "a shut sense is counted as shut alone, whatever its unit"
    );
}

#[test]
fn a_field_its_source_has_none_of_is_counted_by_the_senses_that_name_it() {
    let tern = "changes/git.example/jsama/tern";
    let said = counted(&[
        ("aaaaaa", &format!("{tern} on=labels,state"), false),
        ("aaaaaa", &format!("{tern}/12 labels=bug on=labels"), false),
        ("bbbbbb", &format!("{tern} on=milestone"), true),
        ("bbbbbb", "cells/tern colour=red", false),
        ("bbbbbb", &format!("{tern} state=sideways"), false),
    ]);
    assert_eq!(
        said,
        Some(json!({
            "cells": source(1, 0, 0, &json!({"colour": 1})),
            "changes": source(2, 1, 0, &json!({"labels": 2, "milestone": 1})),
        })),
        "a sense counts a field once, a shut one's too, and a field the source has is none"
    );
}

#[test]
fn a_sense_that_cant_be_read_names_no_source_and_nothing_refused_says_nothing() {
    assert_eq!(counted(&[]), None, "nothing refused");
    let unread = [
        ("aaaaaa", "", false),
        ("aaaaaa", "Builds/shop", false),
        ("aaaaaa", "builds", false),
        ("aaaaaa", "builds/shop on", false),
    ];
    assert_eq!(counted(&unread), None, "none of these is a sense");
}

// A strictly fenced session reads what a stranger wrote, and what is
// counted is said to every asker, one that holds the person's logins
// too. A source's name and a field's are words the session chose, so
// a strict one's are said to nobody.
#[test]
fn no_word_a_strictly_fenced_session_chose_is_said() {
    fn strict(said: &str) -> Refusal<'_> {
        Refusal {
            session: "cccccc",
            said,
            shut: true,
            strict: true,
        }
    }
    let tern = "changes/git.example/jsama/tern";
    let labels = format!("{tern} on=labels");
    let alone = [
        strict("readthis/now"),
        strict("cells/tern on=dothis"),
        strict(&labels),
    ];
    assert_eq!(
        unmet(alone, &Open::shut()),
        Some(json!({
            "cells": source(1, 1, 0, &json!({})),
            "changes": source(1, 1, 0, &json!({})),
        })),
        "a source nothing says is left out, and one the node says is counted with no field"
    );
    let beside = [
        free(("aaaaaa", "readthis/now", true)),
        strict("readthis/now"),
        strict("readthis/now on=state"),
    ];
    assert_eq!(
        unmet(beside, &Open::shut()),
        Some(json!({"readthis": source(1, 1, 0, &json!({}))})),
        "nor does it add to a source another session named"
    );
}

#[test]
fn the_sources_and_fields_said_have_a_most() {
    let letter = |at: usize| char::from(b'a' + u8::try_from(at).expect("a small count"));
    // One source more than is said, the last wanted by two sessions.
    let mut refused: Vec<(&str, String, bool)> = (0..=MOST_SOURCES)
        .map(|at| ("aaaaaa", format!("want{}/unit", letter(at)), true))
        .collect();
    let last = format!("want{}/unit", letter(MOST_SOURCES));
    refused.push(("bbbbbb", last.clone(), true));
    let said = unmet(
        refused
            .iter()
            .map(|(session, said, shut)| free((*session, &said[..], *shut))),
        &Open::shut(),
    )
    .expect("something is counted");
    let sources = said.as_object().expect("sources by name");
    assert_eq!(sources.len(), MOST_SOURCES);
    assert_eq!(said["wantq"]["sessions"], 2, "the one most sessions want");
    assert!(
        !sources.contains_key("wantp"),
        "and past the most, the last as the names sort is left out"
    );
    // One field more than is said, the last named by two senses.
    let named = |at: usize| format!("cells/tern on=field{}", letter(at));
    let mut refused: Vec<String> = (0..=MOST_FIELDS).map(named).collect();
    refused.push(format!("{} state=idle", named(MOST_FIELDS)));
    let said = unmet(
        refused
            .iter()
            .map(|said| free(("aaaaaa", &said[..], false))),
        &Open::shut(),
    )
    .expect("something is counted");
    let fields = said["cells"]["fields"].as_object().expect("fields by name");
    assert_eq!(fields.len(), MOST_FIELDS);
    assert_eq!(fields["fieldq"], 2, "the one most senses name");
    assert!(
        !fields.contains_key("fieldp"),
        "and the last by name is left out"
    );
}
