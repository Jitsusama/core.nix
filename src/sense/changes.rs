//! The source `changes`: what a reader says of one change under
//! review, and how much of it a cell is told.
//!
//! A reader hands mycelium a line a change, the state it read now:
//! `{"unit": "changes/HOST/OWNER/NAME/NUMBER", "fields": {...},
//! "ends": false}`. What a line may hold is this list and no more
//! ([`said`]): a head, words from short lists, counts, a time, and the
//! names of failed checks. No title, body, author, branch, label,
//! comment or address is a field, so none can be said, and a line
//! holding anything else is refused whole: a reader that says one
//! thing wrongly isn't believed about the rest of it.
//!
//! Every value is held as a term's value is written, so a sense's
//! terms compare with it letter for letter. A check's name is a
//! stranger's words. It is cut to a value's length and letters before
//! it is held ([`named`]), and told only to a sense that names the
//! field ([`shown`]); every other sense is told the count alone.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{Sense, Unit};

/// The source's name, as a unit opens with it.
pub const SOURCE: &str = "changes";

/// The field holding the names of failed checks, told only to a sense
/// that names it.
pub const FAILED: &str = "failed";

/// What each field holds now: one value, or several where it is a
/// list, each written as a term's value is.
pub type Fields = BTreeMap<String, Vec<String>>;

/// What a reader said one change holds now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    /// The change, as `changes/HOST/OWNER/NAME/NUMBER`.
    pub unit: Unit,
    /// Each field the reader said, as it is held.
    pub fields: Fields,
    /// Whether the change is over, merged or closed, so nothing more
    /// will be said of it.
    pub ends: bool,
}

/// What `line`, one a reader of [`SOURCE`] said, holds.
///
/// # Errors
///
/// Always, until lines are read.
pub fn said(line: &Value) -> Result<Said, String> {
    let _ = line;
    Err("a line of this source isn't read yet".to_owned())
}

/// Whether this source can ever answer `sense`.
///
/// # Errors
///
/// Always, until senses are judged.
pub fn answers(sense: &Sense) -> Result<(), String> {
    let _ = sense;
    Err("a sense of this source isn't judged yet".to_owned())
}

/// A check's `name` as it is held.
#[must_use]
pub fn named(name: &str) -> String {
    let _ = name;
    String::new()
}

/// What a change holds once `said` is read of it, where `before` is
/// what it held, and the fields whose value changed.
#[must_use]
pub fn read(before: Option<&Fields>, said: &Fields) -> (Fields, BTreeSet<String>) {
    let _ = (before, said);
    (Fields::new(), BTreeSet::new())
}

/// `fields` as the cell holding `sense` is told them.
#[must_use]
pub fn shown(fields: &Fields, sense: &Sense) -> Fields {
    let _ = sense;
    fields.clone()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const TERN: &str = "changes/git.example/jsama/tern/12";

    /// What a reader's line holding `fields` of [`TERN`] is read as.
    fn fields(fields: &Value) -> Result<Fields, String> {
        said(&json!({"unit": TERN, "fields": fields})).map(|said| said.fields)
    }

    /// `values` as a field holds them.
    fn holds(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn a_readers_line_is_held_as_values_a_term_compares_with() {
        let line = json!({"unit": TERN, "ends": true, "fields": {
            "head": "0bc687f08f4940df609ab8bb4776c364fc4bae7e",
            "state": "merged", "draft": "no", "checks": "failing",
            "passing": 12, "failing": "2", "pending": 0,
            "failed": ["build (linux)", "lint"],
            "review": "changes-asked", "threads": 3, "comments": 40,
            "conflicts": "unknown", "queue": "ejected", "advice": "findings",
            "updated": "2026-12-04T19:00:00Z",
        }});
        let said = said(&line).expect("each field is one of the source's");
        assert_eq!(said.unit.to_string(), TERN);
        assert!(said.ends, "a change merged is over");
        assert_eq!(said.fields.len(), 15, "every field of the source");
        assert_eq!(said.fields["passing"], holds(&["12"]), "a count as digits");
        assert_eq!(
            said.fields["failing"],
            holds(&["2"]),
            "said as digits or a number"
        );
        assert_eq!(said.fields["failed"], holds(&["build_(linux)", "lint"]));
        assert_eq!(said.fields["updated"], holds(&["2026-12-04T19:00:00Z"]));
        // A sense's terms compare with what is held, letter for letter.
        let sense =
            Sense::parse(&format!("{TERN} on=checks failed=build_(linux)")).expect("a sense");
        let event = crate::sense::Event {
            unit: Some(said.unit.clone()),
            changed: BTreeSet::from(["checks".to_owned()]),
            fields: said.fields,
        };
        assert!(
            sense.takes(&event),
            "a held name is a value a term can name"
        );
        let quiet = json!({"unit": TERN, "fields": {}});
        let quiet = super::said(&quiet).expect("a line may say no field");
        assert!(
            !quiet.ends && quiet.fields.is_empty(),
            "and ends unless it says so"
        );
    }

    #[test]
    fn a_line_holding_anything_but_the_sources_fields_is_refused_whole() {
        for (unsound, why) in [
            (json!({"title": "Fix the build"}), "no field"),
            (json!({"author": "jsama", "checks": "passing"}), "no field"),
            (
                json!({"url": "https://git.example/jsama/tern/pull/12"}),
                "no field",
            ),
            (json!({"Checks": "passing"}), "no field"),
            (json!({"checks": "green"}), "the field checks holds one of"),
            (
                json!({"checks": ["passing"]}),
                "the field checks holds one of",
            ),
            (json!({"draft": true}), "the field draft holds one of"),
            (json!({"head": "0BC687F"}), "the field head holds"),
            (json!({"head": "0bc687"}), "the field head holds"),
            (json!({"head": "main"}), "the field head holds"),
            (json!({"passing": -1}), "the field passing holds a count"),
            (json!({"passing": 1.5}), "the field passing holds a count"),
            (
                json!({"passing": "many"}),
                "the field passing holds a count",
            ),
            (
                json!({"threads": "12345678901"}),
                "the field threads holds a count",
            ),
            (
                json!({"updated": "yesterday"}),
                "the field updated holds a time",
            ),
            (
                json!({"updated": "2026-12-04T19:00:00+01:00"}),
                "the field updated holds a time",
            ),
            (
                json!({"failed": "lint"}),
                "the field failed holds at most 20 names",
            ),
            (
                json!({"failed": [4]}),
                "the field failed holds at most 20 names",
            ),
            (
                json!({"failed": vec!["lint"; 21]}),
                "the field failed holds at most 20 names",
            ),
        ] {
            let refused = fields(&unsound).expect_err("no line of this source");
            assert!(refused.contains(why), "{unsound}: {refused}");
            for value in [
                "Fix the build",
                "jsama",
                "git.example",
                "green",
                "yesterday",
                "many",
            ] {
                assert!(
                    !refused.contains(value),
                    "{unsound} is said back: {refused}"
                );
            }
        }
        // A field's name is a reader's word too: one that no key could
        // be is never said back.
        let refused = fields(&json!({"<script>": 1})).expect_err("no field");
        assert!(!refused.contains("script"), "{refused}");
        for unsound in [
            json!([TERN]),
            json!({"unit": TERN}),
            json!({"unit": TERN, "fields": []}),
            json!({"fields": {}}),
            json!({"unit": TERN, "fields": {}, "ends": "no"}),
            json!({"unit": TERN, "fields": {}, "title": "Fix the build"}),
            json!({"unit": TERN, "refused": "too many beneath it"}),
            json!({"unit": "changes/git.example/jsama/tern", "fields": {}}),
            json!({"unit": "changes/git.example/jsama/tern/twelve", "fields": {}}),
            json!({"unit": "changes/git.example/jsama/tern/12/files", "fields": {}}),
            json!({"unit": "refs/git.example/jsama/tern/12", "fields": {}}),
            json!({"unit": "changes/git.example/jsama/../12", "fields": {}}),
        ] {
            let refused = said(&unsound).expect_err("no line of one change");
            assert!(!refused.contains("Fix the build"), "{unsound}: {refused}");
        }
    }

    #[test]
    fn a_sense_naming_what_the_source_has_none_of_is_one_it_cant_answer() {
        for sound in [
            TERN.to_owned(),
            "changes/git.example/jsama".to_owned(),
            format!("{TERN} on=checks,review,failed state=open queue=none"),
        ] {
            let sense = Sense::parse(&sound).expect("a sense");
            assert_eq!(answers(&sense), Ok(()), "{sound}");
        }
        for (unsound, why) in [
            (format!("{TERN} on=title"), "changes has no field title"),
            (
                format!("{TERN} on=checks author=jsama"),
                "changes has no field author",
            ),
            (format!("{TERN}/files"), "holds nothing beneath a change"),
        ] {
            let sense = Sense::parse(&unsound).expect("a sense");
            let refused = answers(&sense).expect_err("none this source answers");
            assert!(refused.contains(why), "{unsound}: {refused}");
        }
    }

    #[test]
    fn a_checks_name_is_held_as_a_values_letters_and_no_others() {
        for (name, held) in [
            ("build (linux)", "build_(linux)"),
            ("ci/test:unit", "ci/test:unit"),
            ("lint && rm -rf /", "lint____rm_-rf_/"),
            ("--force", "_-force"),
            ("", "_"),
            ("caf\u{e9}\n$(id)", "caf___(id)"),
            ("a\tb\u{1b}[31m", "a_b__31m"),
        ] {
            assert_eq!(named(name), held, "{name:?}");
            assert!(
                super::super::is_value(&named(name)),
                "{name:?} is held as a value"
            );
        }
        let long = named(&"x".repeat(500));
        assert_eq!(long.len(), 100, "cut to a value's length");
        assert_eq!(
            named(&"\u{e9}".repeat(500)).len(),
            100,
            "by letters, each read as one"
        );
    }

    #[test]
    fn what_a_change_holds_is_what_was_said_of_it_last_field_by_field() {
        let first =
            fields(&json!({"checks": "pending", "head": "0bc687f", "failing": 0})).expect("fields");
        let (held, changed) = read(None, &first);
        assert_eq!(held, first, "a change first read holds what was said");
        assert_eq!(
            changed.iter().collect::<Vec<_>>(),
            ["checks", "failing", "head"],
            "and every field said is new of it"
        );
        // Another program of its host says the fields that are its own.
        let second =
            fields(&json!({"checks": "failing", "failing": 0, "review": "asked"})).expect("fields");
        let (held, changed) = read(Some(&held), &second);
        assert_eq!(
            changed.iter().collect::<Vec<_>>(),
            ["checks", "review"],
            "only what holds another value changed"
        );
        assert_eq!(held["head"], holds(&["0bc687f"]), "a field left out stands");
        assert_eq!(held["checks"], holds(&["failing"]));
        let (again, changed) = read(Some(&held), &second);
        assert!(
            changed.is_empty() && again == held,
            "said again, nothing changed"
        );
    }

    #[test]
    fn the_names_of_failed_checks_are_told_only_to_a_sense_that_names_them() {
        let held = fields(&json!({"checks": "failing", "failing": 2, "failed": ["lint", "build"]}))
            .expect("fields");
        for unasked in [TERN.to_owned(), format!("{TERN} on=checks checks=failing")] {
            let sense = Sense::parse(&unasked).expect("a sense");
            let told = shown(&held, &sense);
            assert_eq!(told.get(FAILED), None, "{unasked} is told no name");
            assert_eq!(
                told["failing"],
                holds(&["2"]),
                "{unasked} is told the count"
            );
            assert_eq!(told.len(), 2);
        }
        for asked in [format!("{TERN} on=failed"), format!("{TERN} failed=lint")] {
            let sense = Sense::parse(&asked).expect("a sense");
            assert_eq!(shown(&held, &sense), held, "{asked} is told them");
        }
    }
}
