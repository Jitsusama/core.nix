//! A quest's attachments: listed a line a file, each line a JSON
//! object; the list read whole or a piece an ask, as a text is; and
//! each file of it read by the name the list gives, on the terms a
//! document is sent on.

use std::os::unix::fs::symlink;
use std::path::Path;

use serde_json::{Value, json};

use super::super::Documents;
use super::{HOVERS, KESTRL, asked, hovering, kept, write};
use crate::wire::{Document, Kept};

/// The name the list of a quest's attachments is asked by.
const LIST: &str = "attachments";

/// What refuses a name that is no document and no attachment.
const UNNAMED: &str = "the hypha's record names no such document";

/// Writes `text` as kestrel's attachment `name` in `store`.
fn attach(store: &Path, name: &str, text: impl AsRef<[u8]>) {
    write(store, &format!("{KESTRL}/attachments/{name}"), text);
}

/// Each line of `text`, a list of attachments, read as JSON.
fn lines_of(text: &str) -> Vec<Value> {
    assert!(
        text.ends_with('\n'),
        "wanted every line ended, the last too: {text:?}"
    );
    let read = |line: &str| serde_json::from_str(line).expect("each line is JSON");
    text.lines().map(read).collect()
}

/// The lines of kestrel's list of attachments, which tern is sent
/// whole, each read as JSON.
fn listed(documents: &Documents) -> Vec<Value> {
    let answered = asked(documents, LIST);
    let Ok(Document::Said(text)) = &answered else {
        panic!("wanted the list sent whole as a text: {answered:?}");
    };
    lines_of(text)
}

/// Kestrel's `name` as tern reads it a piece an ask: each piece from
/// where the one before ended, under the hash the first gave, until
/// the pieces are as long as the first said the whole is.
fn in_pieces(documents: &Documents, name: &str) -> String {
    let (mut text, mut hash) = (String::new(), None::<String>);
    for _ in 0..64 {
        let begins = u64::try_from(text.len()).expect("a length");
        let piece = documents
            .got_piece((KESTRL, name), begins, hash.as_deref())
            .expect("the next piece");
        let held = serde_json::to_value(&piece.document).expect("JSON");
        let said = &held["Piece"];
        text.push_str(said["text"].as_str().expect("a piece's text"));
        hash = said["hash"].as_str().map(str::to_owned);
        if said["of"].as_u64() == u64::try_from(text.len()).ok() {
            return text;
        }
    }
    panic!("wanted {name} whole in fewer than 64 pieces");
}

// The list is a line a file, by name, of the folder and one folder
// below it: each line one JSON object that says the name an ask for
// the file says and how many bytes it holds, its keys in that order,
// and a last line that names no file. A file deeper than one folder
// below and a link are no lines of it. It comes beside the quest's
// record, as a document does.
#[test]
fn a_quests_attachments_are_listed_a_line_a_file_each_a_json_object() {
    let (dir, documents) = hovering();
    attach(dir.path(), "NOTES.md", "a note\n");
    attach(dir.path(), "a \"b\".txt", "quoted");
    attach(dir.path(), "charts/DATA.csv", "1,2\n3,4\n");
    attach(dir.path(), "charts/deeper/UNDER.md", "too deep");
    let quest = dir.path().join(KESTRL);
    symlink(quest.join("README.md"), quest.join("attachments/LINKED.md")).expect("a link");

    let answered = documents.got("tern", KESTRL, LIST).expect("the list");

    let Some(Document::Said(text)) = &answered.document else {
        panic!("wanted the list sent whole as a text: {answered:?}");
    };
    assert_eq!(
        lines_of(text),
        [
            json!({"name": "attachments/NOTES.md", "bytes": 7}),
            json!({"name": "attachments/a \"b\".txt", "bytes": 6}),
            json!({"name": "attachments/charts/DATA.csv", "bytes": 8}),
            json!({"unsaid": 0, "past": 0}),
        ],
        "wanted a line a file by name and a last line that names none"
    );
    assert!(
        text.starts_with("{\"name\":\"attachments/NOTES.md\",\"bytes\":7}\n"),
        "wanted the name said first and the bytes after it: {text}"
    );
    assert_eq!(
        answered.record["id"], KESTRL,
        "wanted the quest's record beside the list: {}",
        answered.record
    );
}

// A quest with no folder of attachments lists none, and so does one
// whose folder of them is a link: the list is its last line alone,
// and no file is read through the link, in it or a folder below.
#[test]
fn a_quest_with_no_attachments_or_a_link_for_them_lists_none() {
    let (dir, documents) = hovering();
    let none = [json!({"unsaid": 0, "past": 0})];
    let below = format!("{KESTRL}/plans/charts/DATA.csv");
    write(dir.path(), &below, "1,2\n");

    assert_eq!(
        listed(&documents),
        none,
        "wanted the last line alone where no folder of attachments stands"
    );

    let quest = dir.path().join(KESTRL);
    symlink(quest.join("plans"), quest.join("attachments")).expect("a link");
    assert_eq!(
        listed(&documents),
        none,
        "wanted the last line alone where the folder is a link"
    );
    for name in [
        "attachments/PLAN-20261116-HOVERS.md",
        "attachments/charts/DATA.csv",
    ] {
        assert_eq!(
            asked(&documents, name),
            Err(UNNAMED.to_owned()),
            "wanted {name} unread through a link that stands for the folder"
        );
    }
}

// A name is not said where it says a secret, is shaped like a token,
// holds a control letter, stands in a folder whose name isn't said,
// or would make a line past a thousand bytes; each such file is
// counted on the last line.
#[test]
fn a_name_that_is_not_said_is_counted_on_the_lists_last_line() {
    let (dir, documents) = hovering();
    let minted = format!("kes_{}.md", "a1B2c3".repeat(6));
    let quotes = "\"".repeat(250);
    attach(dir.path(), "kept.md", "kept");
    attach(dir.path(), "token.txt", "a secret by its name");
    attach(dir.path(), "bad\u{1b}[2J.md", "a control letter");
    attach(dir.path(), &minted, "shaped like a token");
    attach(dir.path(), "credentials/plain.md", "in a secret's folder");
    attach(dir.path(), &format!("{quotes}/{quotes}"), "a long line");

    assert_eq!(
        listed(&documents),
        [
            json!({"name": "attachments/kept.md", "bytes": 4}),
            json!({"unsaid": 5, "past": 0}),
        ],
        "wanted the one plain name said and the five others counted"
    );
}

// The list looks at 4,096 entries and counts those past them, to
// 4,096 more and no further: a folder of 4,100 files says 4,096 of
// them and counts four, and one of 8,200 counts 4,096.
#[test]
fn a_list_looks_at_4096_entries_and_counts_those_past_them() {
    let (dir, documents) = hovering();
    for file in 0..4_100 {
        attach(dir.path(), &format!("f{file:04}"), "");
    }

    let lines = listed(&documents);

    assert_eq!(
        lines.len(),
        4_097,
        "wanted 4,096 files named and the last line"
    );
    assert_eq!(
        lines.last(),
        Some(&json!({"unsaid": 0, "past": 4})),
        "wanted the four entries past those looked at counted"
    );

    for file in 4_100..8_200 {
        attach(dir.path(), &format!("f{file:04}"), "");
    }
    let lines = listed(&documents);
    assert_eq!(
        lines.last(),
        Some(&json!({"unsaid": 0, "past": 4_096})),
        "wanted the count stopped at 4,096 past those looked at"
    );
}

// A list past what one answer holds is kept as too long where it is
// asked for whole and comes whole a piece an ask, as a document does:
// every file's line, in order by name, and the last line.
#[test]
fn a_list_past_one_answer_comes_whole_a_piece_an_ask() {
    let (dir, documents) = hovering();
    let long = "a-long-name-".repeat(8);
    for file in 0..3_000 {
        attach(dir.path(), &format!("{long}{file:04}.md"), "");
    }

    assert_eq!(
        asked(&documents, LIST),
        Ok(Document::Kept(Kept::Long)),
        "wanted a list past one answer kept as too long, asked for whole"
    );
    let lines = lines_of(&in_pieces(&documents, LIST));

    assert_eq!(lines.len(), 3_001, "wanted every file's line and the last");
    assert_eq!(
        lines.first(),
        Some(&json!({"name": format!("attachments/{long}0000.md"), "bytes": 0})),
        "wanted the first name first"
    );
    assert_eq!(
        lines.get(2_999),
        Some(&json!({"name": format!("attachments/{long}2999.md"), "bytes": 0})),
        "wanted the last name last of the files"
    );
    assert_eq!(
        lines.last(),
        Some(&json!({"unsaid": 0, "past": 0})),
        "wanted the last line last"
    );
}

// A file of the list is read by the name the list gives, in the
// folder and one folder below, on a document's terms: whole where it
// fits one answer, a piece an ask where it doesn't, and kept where its
// text holds something shaped like a token.
#[test]
fn an_attachment_is_read_by_the_name_its_list_gives_on_a_documents_terms() {
    let (dir, documents) = hovering();
    let long = "a measured line\n".repeat(20_000);
    attach(dir.path(), "NOTES.md", "a note\n");
    attach(dir.path(), "charts/DATA.csv", "1,2\n3,4\n");
    attach(dir.path(), "LONG.txt", &long);
    let minted = format!("the key is kes_{}\n", "a1B2c3".repeat(6));
    attach(dir.path(), "MINTED.md", minted);

    assert_eq!(
        asked(&documents, "attachments/NOTES.md"),
        Ok(Document::Said("a note\n".to_owned())),
        "wanted a file of the folder sent whole"
    );
    assert_eq!(
        asked(&documents, "attachments/charts/DATA.csv"),
        Ok(Document::Said("1,2\n3,4\n".to_owned())),
        "wanted a file one folder below sent whole"
    );
    assert_eq!(
        asked(&documents, "attachments/LONG.txt"),
        Ok(Document::Kept(Kept::Long)),
        "wanted a file past one answer kept as too long, asked for whole"
    );
    let read = in_pieces(&documents, "attachments/LONG.txt");
    assert!(
        read == long,
        "wanted it whole a piece an ask: {} bytes of {}",
        read.len(),
        long.len()
    );
    assert_eq!(
        asked(&documents, "attachments/MINTED.md"),
        Ok(Document::Kept(Kept::Token)),
        "wanted a file that holds something shaped like a token kept"
    );
}

// A file that isn't text is refused in words that say so and that no
// ask sends one. A name that says a secret is kept unopened, in the
// folder's name as in the file's. A name the list would never say is
// no attachment: one deeper than a folder below, one that climbs out
// of the folder, a link, a file in a folder that is a link, and one
// with a control letter or shaped like a token, though each stands.
#[test]
fn an_attachment_that_is_no_text_or_no_file_of_the_list_is_refused_or_kept() {
    let (dir, documents) = hovering();
    let minted = format!("kes_{}.md", "a1B2c3".repeat(6));
    attach(dir.path(), "CHART.png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
    attach(dir.path(), "token.txt", "a secret by its name");
    attach(dir.path(), "credentials/plain.md", "in a secret's folder");
    attach(dir.path(), "charts/deeper/UNDER.md", "too deep");
    attach(dir.path(), "bad\u{1b}[2J.md", "a control letter");
    attach(dir.path(), &minted, "shaped like a token");
    let quest = dir.path().join(KESTRL);
    symlink(quest.join("README.md"), quest.join("attachments/LINKED.md")).expect("a link");
    symlink(quest.join("plans"), quest.join("attachments/linked")).expect("a link");

    assert_eq!(
        asked(&documents, "attachments/CHART.png"),
        Err(
            "the attachment isn't text, and no ask sends one that isn't: tell your \
             orchestrator, as a finding"
                .to_owned()
        ),
        "wanted a file that isn't text refused in words that say no ask sends it"
    );
    for name in ["attachments/token.txt", "attachments/credentials/plain.md"] {
        assert_eq!(
            asked(&documents, name),
            Ok(Document::Kept(Kept::Token)),
            "wanted {name} kept, as a name that says a secret is"
        );
    }
    let plan = "PLAN-20261116-HOVERS.md";
    for name in [
        "attachments/ABSENT.md".to_owned(),
        "attachments/charts/deeper/UNDER.md".to_owned(),
        "attachments/../README.md".to_owned(),
        "attachments/./CHART.png".to_owned(),
        "attachments//CHART.png".to_owned(),
        "attachments/".to_owned(),
        "attachments/charts".to_owned(),
        "attachments/LINKED.md".to_owned(),
        format!("attachments/linked/{plan}"),
        "attachments/bad\u{1b}[2J.md".to_owned(),
        format!("attachments/{minted}"),
    ] {
        assert_eq!(
            asked(&documents, &name),
            Err(UNNAMED.to_owned()),
            "wanted {name:?} refused as no document and no attachment"
        );
    }
}

// A quest that keeps its documents home keeps its attachments home:
// their list and each file of it are answered by the record alone.
#[test]
fn a_quest_that_keeps_its_documents_home_keeps_its_attachments_home() {
    let (dir, documents) = kept("---\ndocuments: home\n---\n", HOVERS);
    attach(dir.path(), "NOTES.md", "a note\n");

    for name in [LIST, "attachments/NOTES.md"] {
        assert_eq!(
            asked(&documents, name),
            Ok(Document::Kept(Kept::Home)),
            "wanted {name} kept home with the quest's documents"
        );
    }
}

// The log says a list and a file of it as it says a document: who
// asked for which and how it went, by a name only once the node holds
// what it names, and never a word of what a file holds.
#[test]
fn the_log_says_a_list_and_an_attachment_as_it_says_a_document() {
    let (dir, documents) = hovering();
    attach(dir.path(), "NOTES.md", "a note of hovering\n");
    attach(dir.path(), "CHART.png", b"\x89PNG\0");
    let said = crate::lines::said_holding;

    let _ = documents.got("tern", KESTRL, LIST);
    let _ = documents.got("tern", KESTRL, "attachments/NOTES.md");
    let _ = documents.got("tern", KESTRL, "attachments/CHART.png");
    let _ = documents.got("tern", KESTRL, "attachments/MADE-UP.md");

    for which in [
        format!("{KESTRL}'s attachments, which was sent"),
        format!("{KESTRL}'s attachments/NOTES.md, which was sent"),
        format!("{KESTRL}'s attachments/CHART.png, which isn't text"),
        format!("a document {KESTRL} doesn't name"),
    ] {
        let lines = said(&format!("tern asked for {which}"));
        assert_eq!(lines.len(), 1, "wanted one line of {which}: {lines:?}");
    }
    let made_up = said("MADE-UP");
    assert!(
        made_up.is_empty(),
        "wanted no name an asker made up: {made_up:?}"
    );
    let told = said("hovering");
    assert!(told.is_empty(), "wanted nothing of a file's text: {told:?}");
}
