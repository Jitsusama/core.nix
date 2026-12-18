//! A quest asked for by its tag, the six letters or digits its id
//! ends in: read as the one quest this node holds whose id ends in
//! it, from the folder of that id, and refused in words that name
//! them where more than one does. The id a hypha had before it was
//! renamed is read so too, from the folder of the id it was given.

use std::fs;

use serde_json::Value;

use super::{HOVERS, KESTRL, PLAN, hovering, write};
use crate::wire::Document;

/// The tag kestrel's id ends in.
const TAG: &str = "KESTRL";

/// What a reader is told of a tag `ids` end in, `found` of them in
/// all.
fn many(found: usize, ids: &str) -> String {
    format!(
        "this node holds {found} hyphae whose ids end in -{TAG}: {ids}. Ask for the one meant by \
         its whole id"
    )
}

// A hypha is named by its tag, which doesn't say the day it began, so
// a session that knew a quest by its tag alone was told this node held
// no such hypha, though its index held the quest.
#[test]
fn a_quest_is_read_by_the_tag_its_id_ends_in() {
    let (_dir, documents) = hovering();
    let record = documents.record("tern", TAG);
    assert_eq!(
        record.map(|got| (got.record["id"].clone(), got.document)),
        Ok((Value::from(KESTRL), None)),
        "its record, which says its whole id"
    );
    let plan = documents.got("tern", TAG, PLAN);
    assert_eq!(
        plan.map(|got| (got.record["id"].clone(), got.document)),
        Ok((Value::from(KESTRL), Some(Document::Said(HOVERS.to_owned())))),
        "a document of it, read from the folder of that id"
    );
    let view = documents.got("tern", TAG, "open");
    assert_eq!(
        view.map(|got| matches!(got.document, Some(Document::Open(_)))),
        Ok(true),
        "and its open view"
    );
    assert_eq!(
        crate::lines::said(),
        [
            format!("mycelium: tern asked for {KESTRL}'s record, which was sent"),
            format!("mycelium: tern asked for {KESTRL}'s {PLAN}, which was sent"),
            format!("mycelium: tern asked for {KESTRL}'s open view, which was sent"),
        ],
        "the log names the quest by its id, whichever word asked for it"
    );
}

// A session, a README and a person's notes go on naming a hypha by
// the id it had. The index found the hypha by that id, and its
// folder was then opened under it: two machines that had just
// renamed a hypha each answered that they held no such hypha.
#[test]
fn a_hypha_is_read_by_the_id_it_had_from_the_folder_of_the_id_it_was_given() {
    let (dir, documents) = hovering();
    let given = "HYPH-20261116-KESTRL";
    fs::rename(dir.path().join(KESTRL), dir.path().join(given)).expect("its folder renamed");
    let record = documents.record("tern", KESTRL);
    assert_eq!(
        record.map(|got| (got.record["id"].clone(), got.document)),
        Ok((Value::from(given), None)),
        "its record, which says the id it was given"
    );
    let plan = documents.got("tern", KESTRL, PLAN);
    assert_eq!(
        plan.map(|got| (got.record["id"].clone(), got.document)),
        Ok((Value::from(given), Some(Document::Said(HOVERS.to_owned())))),
        "a document of it, read from the folder of that id"
    );
}

#[test]
fn a_tag_more_than_one_quest_ends_in_is_refused_in_words_that_name_them() {
    let (dir, documents) = hovering();
    let later = "QEST-20261201-KESTRL";
    write(dir.path(), &format!("{later}/README.md"), "# Later\n");
    let both = many(2, &format!("{KESTRL}, {later}"));
    assert_eq!(
        documents.record("tern", TAG),
        Err(both.clone()),
        "nothing says which was meant, so neither is answered"
    );
    assert_eq!(
        documents.got("tern", TAG, PLAN),
        Err(both),
        "nor a document of either"
    );
    assert_eq!(
        documents
            .record("tern", later)
            .map(|got| got.record["id"].clone()),
        Ok(Value::from(later)),
        "each is read by its whole id still"
    );
    assert_eq!(
        crate::lines::said_holding("by a tag"),
        ["mycelium: tern asked for a hypha by a tag that 2 of the ids held here end in"],
        "and the log names none of them, since its asker made the tag"
    );
}

#[test]
fn a_refusal_of_a_tag_names_four_quests_and_counts_the_rest() {
    let (dir, documents) = hovering();
    for day in 1..=4 {
        let later = format!("QEST-2026120{day}-KESTRL/README.md");
        write(dir.path(), &later, "# Later\n");
    }
    let named = format!(
        "{KESTRL}, QEST-20261201-KESTRL, QEST-20261202-KESTRL, QEST-20261203-KESTRL and 1 more"
    );
    let refused = documents.record("tern", TAG);
    assert_eq!(
        refused,
        Err(many(5, &named)),
        "the first four by id are named, and how many more there are"
    );
    let letters = refused.err().map_or(0, |words| words.chars().count());
    assert!(
        letters < 240,
        "in a line a session reads: {letters} letters"
    );
}

#[test]
fn a_word_shaped_as_a_tag_that_ends_no_quests_id_is_no_quest() {
    let (dir, documents) = hovering();
    // A folder whose name only ends in the letters is no quest's id
    // that ends in the tag.
    write(dir.path(), "NOTKESTRL/README.md", "# Not Kestrel\n");
    write(dir.path(), "QEST-2026-KESTRL/README.md", "# No Day\n");
    for word in ["OSPREY", "kestrl", "ESTRL"] {
        assert_eq!(
            documents.record("tern", word),
            Err("this node holds no such hypha".to_owned()),
            "{word} is the tag of no quest this node holds"
        );
    }
    assert_eq!(
        documents
            .record("tern", TAG)
            .map(|got| got.record["id"].clone()),
        Ok(Value::from(KESTRL)),
        "and the one quest whose id ends in the tag is read by it"
    );
}
