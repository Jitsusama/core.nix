//! A quest's open view, asked for by the name `open` where a document's
//! would stand: the record, each named document's stage and the first
//! line of each item it leaves unticked, the README's Summary, and
//! nothing else a document says. The journey, a document shaped like a
//! token and all of a quest that keeps its documents home stay unsaid.

use std::fs;
use std::os::unix::fs::PermissionsExt;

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

// WCJQSG, for the person, 7 December 2026: the titles of quests kept
// home are themselves the matter, so a view of one says its id and
// that it is kept home, and no word its README says of it: no title,
// status, priority or parent, which rode in the record beside it.
#[test]
fn the_view_of_a_quest_kept_home_says_its_id_alone() {
    let front = "---\ndocuments: home\nstatus: active\npriority: driving\n\
                 parent: QEST-20261116-PARENT\n---\n";
    let (_dir, documents) = kept(front, "- [ ] hold\n");
    let got = (documents.got("tern", KESTRL, "open")).expect("its open view");
    // Its key and kind say no more than its id does, and a room's
    // node knows its lender's answer by the key (our council 000107).
    assert_eq!(
        got.record,
        json!({
            "id": KESTRL, "key": format!("hypha:{KESTRL}"), "kind": "hypha", "documents": [],
        }),
        "its record says which quest it is and no more"
    );
    // One that keeps nothing home says its record whole, as ever.
    let (_dir, documents) = kept("---\nstatus: active\n---\n", "- [ ] hold\n");
    let got = (documents.got("tern", KESTRL, "open")).expect("its open view");
    assert_eq!(
        (&got.record["title"], &got.record["status"]),
        (&json!("Teach Kestrel to Hover"), &json!("active")),
        "a quest that keeps nothing home says its record whole"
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

// Our council 000099: no test reached the most a view says, and the
// change said each bound is held by one.
#[test]
fn past_the_most_a_view_says_the_rest_is_counted_and_no_later_document_is_read() {
    let (dir, documents) = kept("---\nstatus: active\n---\n", "- [ ] hold\n");
    let item = format!("- [ ] {}\n", "hover ".repeat(40));
    let readme = format!("# Teach Kestrel to Hover\n\n{}", item.repeat(700));
    write(dir.path(), &format!("{KESTRL}/README.md"), readme);
    let view = open_view(&documents);
    let said = document(&view, "README.md");
    let items = said["items"].as_array().expect("its items").len();
    let dropped = said["dropped"].as_u64().expect("a count");
    // Each item counts its 160 letters said, the 22 of the heading
    // over it and 64 for the words the wire says it in: 246 of the
    // view's 96 KiB.
    assert_eq!(items, 96 * 1024 / 246, "96 KiB of items are said");
    assert_eq!(
        u64::try_from(items).expect("a count") + dropped,
        700,
        "and the rest of the document's are counted"
    );
    assert_eq!(view["more"], json!(true), "the view says more stands open");
    let names: Vec<&str> = (view["documents"].as_array().into_iter().flatten())
        .filter_map(|document| document["name"].as_str())
        .collect();
    assert_eq!(names, ["README.md"], "and no document after it is read");
}

// Our council 000099: a token's shape was looked for in a line as it
// was written, and the line was said with each mark that turns it
// taken out, so a token written around such a mark was said whole.
#[test]
fn a_token_hidden_around_a_mark_that_turns_the_line_is_said_nowhere() {
    let mut hidden = minted();
    hidden.insert(hidden.len() / 2, '\u{202e}');
    let whole = hidden.replace('\u{202e}', "");
    let readme = format!(
        "---\nstatus: active\n---\n# Teach Kestrel to Hover\n\n## Summary\n\nUse {hidden} \
         to hover.\n\n## Keys {hidden}\n\n- [ ] rotate {hidden}\n- [ ] then rest\n"
    );
    let (dir, documents) = kept("", "- [ ] hold\n");
    write(dir.path(), &format!("{KESTRL}/README.md"), readme);
    let view = open_view(&documents);
    assert_eq!(
        document(&view, "README.md"),
        &json!({
            "name": "README.md",
            "stage": null,
            "items": [
                {"line": 13, "heading": null, "text": "- [ ] then rest", "cut": false},
            ],
            "kept": null,
            "dropped": 1,
        }),
        "the item is dropped and counted, and its heading unsaid"
    );
    assert_eq!(view["summary"], Value::Null, "nor is the Summary said");
    assert!(!view.to_string().contains(&whole), "{view}");
}

// What counts as an item, each part of it a line a hand mutant of the
// view lived through until a test asked it so: a nested item is one,
// a line in a fence is none until a fence as long closes it, an item
// past the most is cut at a letter's end, front matter that never
// closes says nothing, and a stage is one plain word.
#[test]
fn an_item_is_its_own_first_line_nested_or_cut_and_none_in_a_fence_still_open() {
    let long = "\u{e9}".repeat(200);
    let plan = format!(
        "---\nid: PLAN-20261116-HOVERS\nkind: plan\nstage: build\n---\n\
         # Hover Over the Field\n\n## Steps\n\n- [x] lift\n- [ ] hold\n  steady, a while\n  \
         - [ ] a nested step\n- [ ] turn\n\n~~~~\n- [ ] in a fence\n~~~\n- [ ] in it still\n\
         ~~~~\n\n### Later\n\n- [ ] land\n\n  apart from it\n- [ ] {long}\n\n\
         ```sh``` is code in a line\n- [ ] after it\n"
    );
    let (_dir, documents) = kept("---\nstatus: active\n---\n", plan);
    let view = open_view(&documents);
    let said = document(&view, PLAN);
    let cut = format!("- [ ] {}", "\u{e9}".repeat(154));
    assert_eq!(
        said["items"],
        json!([
            {"line": 11, "heading": "Steps", "text": "- [ ] hold", "cut": false},
            {"line": 13, "heading": "Steps", "text": "- [ ] a nested step", "cut": false},
            {"line": 14, "heading": "Steps", "text": "- [ ] turn", "cut": false},
            {"line": 24, "heading": "Later", "text": "- [ ] land", "cut": false},
            {"line": 27, "heading": "Later", "text": cut, "cut": true},
            {"line": 30, "heading": "Later", "text": "- [ ] after it", "cut": false},
        ]),
        "no ticked item, no line under one and none in the fence: {said}"
    );
    assert_eq!(
        (&said["stage"], &said["dropped"]),
        (&json!("build"), &json!(0))
    );

    let unclosed = "---\nstage: build\n- [ ] in the matter\n";
    let (_dir, documents) = kept("---\nstatus: active\n---\n", unclosed);
    let view = open_view(&documents);
    assert_eq!(
        document(&view, PLAN),
        &json!({"name": PLAN, "stage": null, "items": [], "kept": null, "dropped": 0}),
        "front matter that never closes says no item and no stage"
    );

    let wordy = "---\nstage: two words\n---\n- [ ] one\n";
    let (_dir, documents) = kept("---\nstatus: active\n---\n", wordy);
    let view = open_view(&documents);
    assert_eq!(
        document(&view, PLAN),
        &json!({
            "name": PLAN,
            "stage": null,
            "items": [{"line": 4, "heading": null, "text": "- [ ] one", "cut": false}],
            "kept": null,
            "dropped": 0,
        }),
        "a stage is one plain word"
    );
}

/// What the open view says for the Summary of kestrel's quest where
/// its README says `readme` under its title.
fn summary_of(readme: &str) -> Value {
    let (dir, documents) = kept("", "- [ ] hold\n");
    let readme = format!("# Teach Kestrel to Hover\n\n{readme}");
    write(dir.path(), &format!("{KESTRL}/README.md"), readme);
    open_view(&documents)["summary"].clone()
}

// A Summary is the first paragraph under that heading and nothing
// under another, cut where it is long.
#[test]
fn a_summary_is_one_paragraph_under_its_heading_cut_and_none_where_none_is_said() {
    assert_eq!(
        summary_of(
            "## \u{1f4dc} Summary\n\n\"keep the boats in\",\nsaid at 16:10.\n\nBy the wall.\n"
        ),
        json!("\"keep the boats in\", said at 16:10."),
        "its first paragraph, on one line"
    );
    assert_eq!(summary_of("## Purpose\n\nElse.\n"), Value::Null);
    assert_eq!(
        summary_of("## Summary\n\n## Purpose\n\nElse.\n"),
        Value::Null,
        "one that says nothing takes no words of the heading after it"
    );
    assert_eq!(
        summary_of("## Summary\n\n### How\n\nBy the wall.\n"),
        Value::Null,
        "nor of a heading under it"
    );
    let long = summary_of(&format!("## Summary\n\n{}\n", "word ".repeat(600)));
    let said = long.as_str().expect("a long one is said, cut");
    assert_eq!(said.chars().count(), 600, "cut to the most: {said}");
}

// Our council 000099: one document that couldn't be read failed the
// whole view. Our council 000101: nothing held the mend, and one that
// isn't text went unsaid with nothing saying the view was short.
#[test]
fn a_document_that_cant_be_read_fails_no_view_which_says_more_stands_open() {
    let short = |documents: &Documents| {
        let view = open_view(documents);
        let names: Vec<&str> = (view["documents"].as_array().into_iter().flatten())
            .filter_map(|document| document["name"].as_str())
            .collect();
        assert_eq!(names, ["README.md"], "the rest is said: {view}");
        assert_eq!(view["more"], json!(true), "and that more stands open");
    };
    let (_dir, documents) = kept("---\nstatus: active\n---\n", "- [ ] hold\n\0");
    short(&documents);

    if rustix::process::geteuid().is_root() {
        // Nothing is closed to root.
        return;
    }
    let (dir, documents) = kept("---\nstatus: active\n---\n", "- [ ] hold\n");
    let plan = dir.path().join(KESTRL).join(PLAN);
    fs::set_permissions(&plan, fs::Permissions::from_mode(0o000)).expect("closed");
    short(&documents);
}

// Our council 000099: a quest of more documents than its record names
// said nothing of the rest, and `more` stayed false.
#[test]
fn a_quest_of_more_documents_than_its_record_names_says_more_stands_open() {
    let (dir, documents) = kept("---\nstatus: active\n---\n", "- [ ] hold\n");
    for at in 0..130 {
        let name = format!("{KESTRL}/plans/PLAN-20261117-{at:06}.md");
        write(dir.path(), &name, "- [ ] one more\n");
    }
    let view = open_view(&documents);
    let named = view["documents"].as_array().expect("its documents").len();
    assert!(named < 131, "the record names so many: {named}");
    assert_eq!(view["more"], json!(true), "and the view says there is more");
}
