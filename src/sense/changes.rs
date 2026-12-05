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

/// The most names of failed checks held of one change.
const MOST_FAILED: usize = 20;

/// The longest a check's name is held, in letters.
const LONGEST_NAME: usize = 100;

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

/// The words a field may hold, for each field that holds one of a few.
const WORDS: [(&str, &[&str]); 7] = [
    ("state", &["open", "merged", "closed"]),
    ("draft", &["yes", "no"]),
    ("checks", &["none", "pending", "passing", "failing"]),
    ("review", &["none", "asked", "approved", "changes-asked"]),
    ("conflicts", &["yes", "no", "unknown"]),
    ("queue", &["none", "queued", "running", "ejected"]),
    ("advice", &["none", "pending", "clean", "findings"]),
];

/// The fields that hold a count.
const COUNTS: [&str; 5] = ["passing", "failing", "pending", "threads", "comments"];

/// What `line`, one a reader of [`SOURCE`] said, holds: the change and
/// each field as it is held.
///
/// # Errors
///
/// When it is no object of `unit`, `fields` and `ends` alone; when its
/// unit is no change of this source, a repository and a number under a
/// host; or when a field is none of this source's or holds what that
/// field may not. Why names the field and never says a value back.
pub fn said(line: &Value) -> Result<Said, String> {
    let line = line.as_object().ok_or("a line is an object")?;
    if line.contains_key("refused") {
        return Err("its reader refused the unit".to_owned());
    }
    if let Some(other) = line
        .keys()
        .find(|key| !matches!(&key[..], "unit" | "fields" | "ends"))
    {
        return Err(format!(
            "a line holds unit, fields and ends, not {}",
            a_key(other)
        ));
    }
    let unit = line
        .get("unit")
        .and_then(Value::as_str)
        .ok_or("a line names its unit")?;
    let unit = Unit::parse(unit)?;
    let number = |part: &String| part.len() <= 10 && part.bytes().all(|each| each.is_ascii_digit());
    if unit.source() != SOURCE
        || unit.parts().len() != 4
        || !unit.parts().last().is_some_and(number)
    {
        return Err(format!(
            "a line of {SOURCE} is of one change, {SOURCE}/HOST/OWNER/NAME/NUMBER"
        ));
    }
    let ends = match line.get("ends") {
        None => false,
        Some(Value::Bool(ends)) => *ends,
        Some(_) => return Err("ends is true or false".to_owned()),
    };
    let said = line
        .get("fields")
        .and_then(Value::as_object)
        .ok_or("a line holds its fields as an object")?;
    let mut fields = Fields::new();
    for (field, value) in said {
        let held = held(field, value).ok_or_else(|| match shape(field) {
            Some(shape) => format!("the field {field} holds {shape}"),
            None => format!("{SOURCE} has no field {}", a_key(field)),
        })?;
        fields.insert(field.clone(), held);
    }
    Ok(Said { unit, fields, ends })
}

/// Whether this source can ever answer `sense`, so a cell isn't left
/// waiting on one it can't.
///
/// # Errors
///
/// When its unit is beneath a change, which holds nothing beneath it,
/// or a term of it names a field this source has none of.
pub fn answers(sense: &Sense) -> Result<(), String> {
    if sense.unit().parts().len() > 4 {
        return Err(format!(
            "{SOURCE} holds nothing beneath a change, {SOURCE}/HOST/OWNER/NAME/NUMBER"
        ));
    }
    match sense.fields().find(|field| shape(field).is_none()) {
        Some(field) => Err(format!("{SOURCE} has no field {field}")),
        None => Ok(()),
    }
}

/// `key` as a refusal says it back: itself where a term's key could be
/// it, since those are letters alone, and otherwise only that it is
/// none, so nothing a reader wrote is said back unchecked.
fn a_key(key: &str) -> &str {
    if super::is_key(key) {
        key
    } else {
        "one that no field is named by"
    }
}

/// What the field `field` may hold, in words, where this source has it.
fn shape(field: &str) -> Option<String> {
    if let Some((_, words)) = WORDS.iter().find(|(name, _)| *name == field) {
        return Some(format!("one of {}", words.join(", ")));
    }
    if COUNTS.contains(&field) {
        return Some("a count".to_owned());
    }
    match field {
        "head" => Some("7 to 64 letters of lowercase hex".to_owned()),
        "updated" => Some("a time as 2026-12-04T19:00:00Z".to_owned()),
        FAILED => Some(format!("at most {MOST_FAILED} names")),
        _ => None,
    }
}

/// `value` as the field `field` holds it, or none where this source
/// has no such field or the field may not hold that.
fn held(field: &str, value: &Value) -> Option<Vec<String>> {
    if let Some((_, words)) = WORDS.iter().find(|(name, _)| *name == field) {
        let word = value.as_str().filter(|word| words.contains(word))?;
        return Some(vec![word.to_owned()]);
    }
    if COUNTS.contains(&field) {
        let count = match value {
            Value::Number(count) => count.as_u64(),
            Value::String(digits) if !digits.is_empty() && digits.len() <= 9 => {
                digits.parse::<u64>().ok()
            }
            _ => None,
        };
        return Some(vec![
            count.filter(|count| *count < 1_000_000_000)?.to_string(),
        ]);
    }
    match field {
        "head" => {
            let hex = |each: u8| each.is_ascii_digit() || (b'a'..=b'f').contains(&each);
            let head = value.as_str()?;
            ((7..=64).contains(&head.len()) && head.bytes().all(hex)).then(|| vec![head.to_owned()])
        }
        "updated" => {
            let time = value
                .as_str()
                .filter(|time| time.len() <= 30 && time.ends_with('Z'))?;
            time.parse::<jiff::Timestamp>().ok()?;
            super::is_value(time).then(|| vec![time.to_owned()])
        }
        FAILED => {
            let names = value
                .as_array()
                .filter(|names| names.len() <= MOST_FAILED)?;
            names.iter().map(|name| name.as_str().map(named)).collect()
        }
        _ => None,
    }
}

/// A check's `name` as it is held: its first [`LONGEST_NAME`] letters,
/// each one outside a term's value read as `_`, as is a `-` it would
/// open with, so it is compared and shown as a value and never as its
/// host wrote it. An empty name is held as `_`.
#[must_use]
pub fn named(name: &str) -> String {
    let held: String = name
        .chars()
        .take(LONGEST_NAME)
        .enumerate()
        .map(|(at, letter)| match letter {
            '-' if at > 0 => letter,
            letter if super::is_value(letter.encode_utf8(&mut [0; 4])) => letter,
            _ => '_',
        })
        .collect();
    if held.is_empty() {
        "_".to_owned()
    } else {
        held
    }
}

/// What a change holds once `said` is read of it, where `before` is
/// what it held: each field said takes its new value, and a field left
/// out, which is not that reader's to say, stands as it was. With it,
/// the fields whose value changed; of a change first read, every field
/// said.
#[must_use]
pub fn read(before: Option<&Fields>, said: &Fields) -> (Fields, BTreeSet<String>) {
    let mut now = before.cloned().unwrap_or_default();
    let mut changed = BTreeSet::new();
    for (field, value) in said {
        if now.get(field) != Some(value) {
            changed.insert(field.clone());
            now.insert(field.clone(), value.clone());
        }
    }
    (now, changed)
}

/// `fields` as the cell holding `sense` is told them: all of them
/// where the sense names [`FAILED`] in a term, and otherwise all but
/// the names, which are a stranger's words no cell is handed unasked.
#[must_use]
pub fn shown(fields: &Fields, sense: &Sense) -> Fields {
    let mut shown = fields.clone();
    if !sense.names(FAILED) {
        shown.remove(FAILED);
    }
    shown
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
