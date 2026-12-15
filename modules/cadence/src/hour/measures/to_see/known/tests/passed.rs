//! The cases of the looks passed over for naming an opener this
//! cadence doesn't know: which opener the line gives, in what order
//! they are handed over, how an opener that is no name is said, and
//! that the hour's journal is told of them.

use std::fs;

use serde_json::json;

use super::super::*;
use super::{landing, never, ten};

/// What the line ends with, however it says the looks.
const ENDS: &str = "; an opener the harness's source writes is cadence's to learn, and a \
    file that gives any other is for the session it names to be asked of";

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
        format!(
            "3, 2 of them whose files give press as the opener, the first of those b of \
             GATE?01{ENDS}"
        ),
        "the looks passed over weren't said by the opener the most of them give with \
         how many give it, as what their files give and not as who opened them, or \
         the first of those wasn't the first by its id, or its session wasn't said \
         as one short word, or what to do of them wasn't said"
    );
    assert_eq!(
        said(&[odd]),
        format!("1, 0 of FORGER1, whose file gives x as the opener{ENDS}"),
        "one look passed over wasn't said by its id, the session its file names and \
         the opener it gives, with what to do of it"
    );
    assert_eq!(
        passed_over(Path::new("/looks"), &[]),
        None,
        "with no look passed over something was said of them"
    );
}

#[test]
fn where_no_one_opener_is_given_by_the_most_none_is_said_as_if_it_were_nor_a_look_named() {
    let odd = passed("0", "FORGER1", json!("x"));
    let real = passed("b", "GATE01", json!("press"));
    // One forged file against one real look: neither its word nor its
    // id gets it named, whatever the folder's order.
    for looks in [[real.clone(), odd.clone()], [odd.clone(), real.clone()]] {
        assert_eq!(
            said(&looks),
            format!(
                "2, no one opener given by the most of them: 2 openers are each given \
                 by 1 (press, x){ENDS}"
            ),
            "of two openers as many looks give, one was said as the most given or a \
             look was named, by a word its file's writer chose or the folder's order"
        );
    }
    // Three openers, two of them each given by two: the tie is of the
    // two, and the one fewer give is neither counted nor named.
    let two = |look: &str, name: &str| passed(look, "GATE01", json!(name));
    let tied = [
        two("e", "a"),
        two("d", "a"),
        two("c", "b"),
        two("b", "b"),
        odd,
    ];
    assert_eq!(
        said(&tied),
        format!(
            "5, no one opener given by the most of them: 2 openers are each given by 2 \
             (a, b){ENDS}"
        ),
        "a tie among the openers the most looks give counted or named an opener \
         fewer give"
    );
    // More openers than the line names: the first few by their words,
    // and the rest counted.
    let each: Vec<Passed> = ["t", "s", "r", "q", "p"]
        .iter()
        .map(|name| two(name, name))
        .collect();
    assert_eq!(
        said(&each),
        format!(
            "5, no one opener given by the most of them: 5 openers are each given by 1 \
             (p, q, r and 2 more){ENDS}"
        ),
        "a tie of more openers than the line names named them all, or didn't count \
         the rest"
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
            format!(
                "4, 3 of them whose files give a record and no name as the opener, the \
                 first of those b of GATE01{ENDS}"
            ),
            format!(
                "3, 2 of them whose files give a?press as the opener, the first of those b \
                 of GATE01{ENDS}"
            ),
        ],
        "looks whose openers are said alike were counted apart, so one odd file was \
         given for a harness that names openers another way"
    );
}

#[test]
fn a_name_that_spells_a_kind_is_counted_apart_from_openers_of_that_kind() {
    // A session's file that names, as a word, what cadence says of an
    // opener that is no name: said as one short word, it is never
    // counted with the records a later harness wrote, nor named as
    // the first of them though its id comes first.
    let kinds = [
        Value::Null,
        json!(true),
        json!(7),
        json!(["press"]),
        json!({"kind": "press"}),
    ];
    for kind in kinds {
        let phrase = opener_said(&kind);
        let forged = passed("0", "FORGER1", json!(phrase));
        let real = |look: &str| passed(look, "GATE01", kind.clone());
        assert_eq!(
            (
                opener_said(&forged.opener) == phrase,
                said(&[forged, real("c"), real("b")]),
            ),
            (
                false,
                format!(
                    "3, 2 of them whose files give {phrase} as the opener, the first of \
                     those b of GATE01{ENDS}"
                )
            ),
            "a file naming the words `{phrase}` as its opener was said as an opener of \
             that kind, counted with those that are, or named as the first of them"
        );
    }
}

#[test]
fn the_hours_journal_is_told_the_looks_passed_over_once_and_apart_from_what_didnt_read() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let landed = [landing(0, "WRITER1", "core.nix#1", None)];
    let looks = root.path().join("pi/agentic-harness.pi/looks");
    fs::create_dir_all(&looks).expect("a folder of looks");
    // One look he opened, and one that names an opener other than the
    // word from away, which sees nothing.
    let look = |id: &str, more: &str| {
        let text = format!(
            r#"{{"id":"{id}","address":"WRITER1","state":"opened"{more},
                "openedAt":"2026-12-06T10:00:00Z"}}"#
        );
        fs::write(looks.join(format!("{id}.json")), text).expect("a look written");
    };
    look("a", "");
    look("b", r#","openedBy":"press""#);
    let named = read(root.path(), root.path(), ten(0), &landed, never);
    let of_looks = format!(
        "looks at {} that name an opener this cadence doesn't know, and so see no \
         landing: 1, b of WRITER1, whose file gives press as the opener{ENDS}",
        looks.display()
    );
    assert_eq!(
        (named.known.opened.len(), named.unread.len()),
        (1, 1),
        "a look naming an opener this cadence doesn't know saw a landing, or was said \
         among the sources that didn't read: {:?}",
        named.unread
    );
    assert_eq!(
        named.journal(),
        [named.unread[0].clone(), of_looks],
        "the hour's journal wasn't told what didn't read and then, once and apart \
         from it, the look passed over by the opener its file gives, its id and \
         its session"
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
