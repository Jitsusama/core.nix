//! The cases of the looks passed over for naming an opener this
//! cadence doesn't know: which opener the line gives, in what order
//! they are handed over, and how an opener that is no name is said.

use serde_json::json;

use super::super::*;
use super::ten;

/// The look `look` of `by`, passed over for what its file gives as
/// the `opener`.
fn passed(look: &str, by: &str, opener: Value) -> Passed {
    Passed {
        look: look.to_owned(),
        by: by.to_owned(),
        opener,
    }
}

/// What is said of `passed`, after the words that open the line.
fn said(passed: &[Passed]) -> String {
    let said = passed_over(Path::new("/looks"), passed).unwrap_or_default();
    let counted = said.rsplit("see no landing: ").next();
    counted.unwrap_or_default().to_owned()
}

#[test]
fn the_looks_passed_over_are_said_by_the_opener_the_most_of_them_give() {
    // One odd file whose id comes first, among looks a later harness
    // wrote another way: the odd one neither hides what they name nor
    // is taken for them, and the first of them is the first by its id.
    let odd = passed("0", "FORGER1", json!("x"));
    let later = |look: &str| passed(look, "GATE\n01", json!("press"));
    assert_eq!(
        said(&[odd.clone(), later("c"), later("b")]),
        "3, 2 of them whose files give press as the opener, the first of those b of GATE?01",
        "the looks passed over weren't said by the opener the most of them give with \
         how many give it, as what their files give and not as who opened them, or \
         the first of those wasn't the first by its id, or its session wasn't said \
         as one short word"
    );
    // Openers as many give: the one said doesn't turn on their order.
    for looks in [[later("b"), odd.clone()], [odd.clone(), later("b")]] {
        assert_eq!(
            said(&looks),
            "2, 1 of them whose files give press as the opener, the first of those b of GATE?01",
            "of two openers as many looks give, the one said turned on the folder's order"
        );
    }
    assert_eq!(
        passed_over(Path::new("/looks"), &[]),
        None,
        "with no look passed over something was said of them"
    );
}

#[test]
fn looks_whose_openers_are_said_alike_are_counted_as_giving_one() {
    // Records that each hold a time of their own, as a later harness
    // may write them, are one kind, and names said alike are one name:
    // the count is of the words beside it.
    let odd = passed("0", "FORGER1", json!("x"));
    let record = |look: &str, at: i64| {
        let opener = json!({"kind": "press", "at": at});
        passed(look, "GATE01", opener)
    };
    let alike = |look: &str, name: &str| passed(look, "GATE01", json!(name));
    assert_eq!(
        [
            said(&[odd.clone(), record("d", 1), record("c", 2), record("b", 3)]),
            said(&[odd, alike("c", "a press"), alike("b", "a\npress")]),
        ],
        [
            "4, 3 of them whose files give a record and no name as the opener, the first \
             of those b of GATE01",
            "3, 2 of them whose files give a?press as the opener, the first of those b of \
             GATE01",
        ],
        "looks whose openers are said alike were counted apart, so one odd file was \
         given for a harness that names openers another way"
    );
}

#[test]
fn the_looks_passed_over_are_in_the_order_of_their_ids_whatever_the_folders() {
    let named = |id: &str, by: &str| {
        format!(
            r#"{{"id":"{id}","address":"{by}","state":"opened","openedBy":"press",
                "openedAt":"2026-12-06T10:00:00.000Z"}}"#
        )
    };
    let texts = [
        named("c", "GATE01"),
        named("b", "WRITER1"),
        named("b", "GATE01"),
    ];
    let sessions = BTreeSet::from(["WRITER1", "GATE01"]);
    let (_, passed) = opened(&texts, &sessions, ten(1));
    let order: Vec<(&str, &str)> = passed
        .iter()
        .map(|one| (one.look.as_str(), one.by.as_str()))
        .collect();
    assert_eq!(
        order,
        [("b", "GATE01"), ("b", "WRITER1"), ("c", "GATE01")],
        "the looks passed over were given in the folder's order, which no two reads \
         need give alike, and not by their ids and then their sessions"
    );
}

#[test]
fn an_opener_that_is_no_name_is_said_by_its_kind_and_never_as_nothing() {
    // A record is what a later harness would likeliest write.
    let kinds = [
        Value::Null,
        json!(""),
        json!("a press"),
        json!(true),
        json!(7),
        json!(["press"]),
        json!({"kind": "press"}),
    ];
    let each: Vec<String> = kinds.iter().map(opener_said).collect();
    assert_eq!(
        each,
        [
            "no name",
            "an empty name",
            "a?press",
            "a yes or no and no name",
            "a number and no name",
            "a list and no name",
            "a record and no name",
        ],
        "an opener that is no name wasn't said by its kind, or an empty one was said \
         as nothing, or a name wasn't said as one short word"
    );
}
