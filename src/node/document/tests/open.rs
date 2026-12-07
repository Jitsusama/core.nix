//! A quest's open view, asked for by the name `open` where a document's
//! would stand: the record, each named document's stage and the first
//! line of each item it leaves unticked, the README's Summary, and
//! nothing else a document says. The journey, a document shaped like a
//! token and all of a quest that keeps its documents home stay unsaid.

use serde_json::{Value, json};

use super::super::Documents;
use super::{KESTRL, PLAN, kept, minted, write};

/// A README with a Summary of two paragraphs and two items, one ticked.
const README: &str = "# Teach Kestrel to Hover\n\n## \u{1f4dc} Summary\n\n\
    Kestrel learns to hover,\nsaid at 16:10.\n\nIts second paragraph stays home.\n\n\
    ## Steps\n\n- [x] find a field\n- [ ] find the wind\n  where the hill drops\n";

/// A plan in its build stage, with three unticked items, one in a
/// fenced block that is none, and one under a deeper heading.
const HOVERING: &str = "---\nid: PLAN-20261116-HOVERS\nstage: build\n---\n\
    # Hover Over the Field\n\n## Steps\n\n- [x] lift\n- [ ] hold\n  steady, a while\n\
    - [ ] turn\n\n```\n- [ ] in a fence\n```\n\n### Later\n\n- [ ] land\n";

/// What tern is answered asking `documents` for kestrel's open view,
/// as the wire says it.
fn open_view(documents: &Documents) -> Value {
    let got = documents
        .got("tern", KESTRL, "open")
        .expect("its open view");
    serde_json::to_value(got).expect("an answer the wire says")["document"]["Open"].clone()
}

/// What the open view `view` says of the document `name`.
fn document<'a>(view: &'a Value, name: &str) -> &'a Value {
    let named = |document: &&Value| document["name"] == name;
    let documents = view["documents"].as_array().expect("its documents");
    documents.iter().find(named).expect("the document named")
}

// Joel, 6 December: "any cell … get information it needs … without
// having direct file access and instead some sort of distributed
// querying mechanism". A cell read a quest's open items only where its
// room was given the quest, and then by reading each document whole.
#[test]
fn the_open_view_says_each_documents_stage_and_open_items_and_the_summary() {
    let (dir, documents) = kept("---\nstatus: active\n---\n", HOVERING);
    let readme = format!("---\nstatus: active\n---\n{README}");
    write(dir.path(), &format!("{KESTRL}/README.md"), readme);
    write(
        dir.path(),
        &format!("{KESTRL}/JOURNEY.md"),
        "- [ ] in the journey\n",
    );
    let view = open_view(&documents);
    assert_eq!(
        view["summary"],
        json!("Kestrel learns to hover, said at 16:10."),
        "the Summary's first paragraph, on one line: {view}"
    );
    assert_eq!(
        document(&view, "README.md"),
        &json!({
            "name": "README.md",
            "stage": null,
            "items": [
                {"line": 16, "heading": "Steps", "text": "- [ ] find the wind", "cut": false},
            ],
            "kept": null,
            "dropped": 0,
        }),
        "an item is its first line, where it stands and under what"
    );
    assert_eq!(
        document(&view, PLAN),
        &json!({
            "name": PLAN,
            "stage": "build",
            "items": [
                {"line": 10, "heading": "Steps", "text": "- [ ] hold", "cut": false},
                {"line": 12, "heading": "Steps", "text": "- [ ] turn", "cut": false},
                {"line": 20, "heading": "Later", "text": "- [ ] land", "cut": false},
            ],
            "kept": null,
            "dropped": 0,
        }),
        "a plan says its stage, and no ticked or fenced line"
    );
    let names: Vec<&str> = (view["documents"].as_array().into_iter().flatten())
        .filter_map(|document| document["name"].as_str())
        .collect();
    assert_eq!(names, ["README.md", PLAN], "and the journey says nothing");
    assert_eq!(
        (&view["home"], &view["more"], &view["holders"]),
        (&json!(false), &json!(false), &json!([])),
        "whole, of a quest that keeps nothing home: {view}"
    );
}

// Machine security's bounds on the view (HBZALA, 7 December): nothing
// of a document shaped like a token, and of a quest that keeps its
// documents home only the record.
#[test]
fn the_open_view_says_nothing_of_a_token_shaped_document_or_a_quest_kept_home() {
    let plan = format!("- [ ] rotate {}\n- [ ] then rest\n", minted());
    let (_dir, documents) = kept("---\nstatus: active\n---\n", plan);
    let view = open_view(&documents);
    assert_eq!(
        document(&view, PLAN),
        &json!({"name": PLAN, "stage": null, "items": [], "kept": "Token", "dropped": 0}),
        "a document holding a token's shape says no item, and why"
    );

    let (_dir, documents) = kept("---\ndocuments: home\n---\n", "- [ ] hold\n");
    let got = (documents.got("tern", KESTRL, "open")).expect("its open view");
    assert_eq!(got.record["id"], json!(KESTRL), "its record is said");
    assert_eq!(
        got.record["documents"],
        json!([]),
        "naming none of its documents"
    );
    let view = open_view(&documents);
    assert_eq!(
        (&view["home"], &view["documents"], &view["summary"]),
        (&json!(true), &json!([]), &Value::Null),
        "and nothing its documents say: {view}"
    );
}

// The log says which quest's open view was asked for, never what it
// said.
#[test]
fn the_log_says_whose_open_view_was_asked_for_and_none_of_it() {
    let (_dir, documents) = kept("---\nstatus: active\n---\n", HOVERING);
    let before = crate::lines::said().len();
    open_view(&documents);
    let said = crate::lines::said()[before..].to_vec();
    let line = format!("mycelium: tern asked for {KESTRL}'s open view, which was sent");
    assert_eq!(said, [line], "one line, naming the asker and the quest");
}
