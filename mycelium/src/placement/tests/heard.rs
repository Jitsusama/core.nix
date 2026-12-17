//! A declared fence is one word its asker said, taken by the crate's
//! one reader of a heard word: a word that can't be read at all, or
//! one shaped as the library's reader of a value takes a word's text,
//! declares no fence and costs the work that holds it nothing else.

use super::Work;

// A start's asker may be newer than its node, so a fence this build
// can't read is passed over rather than refusing the start. One that
// can't be read at all, as a number past any counted, refused the
// whole of the work that held it.
#[test]
fn work_whose_fence_is_past_reading_still_reads_and_declares_none() {
    let work = serde_json::from_str::<Work>(r#"{"needs": [], "fence": 1e999}"#);
    assert_eq!(
        work.map(|work| work.fence).map_err(|why| why.to_string()),
        Ok(None),
        "a fence that is a number past any counted is passed over, and the work that \
         holds it is read"
    );
}

// The library's reader of a value takes a map keyed by a name it keeps
// to itself as the text of a word, so a fence so keyed was read as
// whatever fence the text under that name spelt. Taken by the crate's
// own reader it is the object it looks like, which names no kind.
#[test]
fn a_fence_keyed_by_the_librarys_own_name_is_the_object_it_looks_like() {
    let said = r#"{"needs": [], "fence": {"$serde_json::private::RawValue":
        "{\"kind\": \"strict\", \"from\": \"quest\"}"}}"#;
    let work = serde_json::from_str::<Work>(said);
    assert_eq!(
        work.map(|work| work.fence).map_err(|why| why.to_string()),
        Ok(None),
        "an object whose one key is the name the library keeps to itself names no \
         kind, so it declares no fence, whatever the text under that name spells"
    );
}
