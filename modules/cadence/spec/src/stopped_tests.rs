//! What a read that stopped leaves a place serving, and what the
//! journal says of it.

use super::*;

// A place whose rows went with a read that stopped has them back,
// under a headline read, by the next read that makes them: the rows
// are the ones that read made, not the last served, which are none.
#[test]
fn rows_that_went_with_a_stopped_read_come_back_with_the_next_read() {
    let unread = || {
        Some(json!({"key": "head:spec", "kind": "head",
        "head": {"said": "can't read what's in spec now", "glyph": "failed",
            "unread": true}}))
    };
    let made = || Made {
        rows: Some(vec![json!({"key": "row:spec:a"})]),
        head: json!({"key": "head:spec", "kind": "head", "head": {"said": "1 due"}}),
    };
    let mut kept = Kept::default();
    let moved = [
        took(&mut kept, Some(made()), unread, false),
        took(&mut kept, None, unread, false),
    ];
    let gone = last_rows(&kept).len();
    let back = took(&mut kept, Some(made()), unread, false);
    let keys: Vec<Value> = last_rows(&kept)
        .iter()
        .map(|row| row["key"].clone())
        .collect();
    assert_eq!(
        (
            moved,
            gone,
            back,
            keys,
            &kept.get("head:spec").expect("its headline")["head"]
        ),
        (
            [true, true],
            0,
            true,
            vec![json!("row:spec:a")],
            &json!({"said": "1 due"})
        ),
        "a read made after one that stopped didn't bring the rows back, or left the \
         headline saying it is unread"
    );
}

// The journal says what becomes of a place's rows when a read made
// nothing of it, as the place is served: Asked For's stay beside its
// headline and Spec's go, where it said of both that they were kept.
#[test]
fn the_journal_says_what_becomes_of_each_places_rows() {
    let [asked, spec] = &PLACES;
    assert_eq!(
        [rows_after(asked), rows_after(spec)],
        [
            "asked keeps its last rows",
            "spec serves no rows until a read makes them"
        ],
        "the journal said a place keeps rows it no longer serves, or the other way"
    );
}
