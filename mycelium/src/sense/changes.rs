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
//! What is held of a change is held one way, however its reader wrote
//! it, so the same state said twice never reads as a change: a time
//! to the second, the names of failed checks in the order they sort
//! and once each, a count as its digits. The names go with the
//! checks: a line that says how the checks stand and names none says
//! there are none, so a name never outlives the failure it was of.
//!
//! Every value is held as a term's value is written, so a sense's
//! terms compare with it letter for letter. A check's name is a
//! stranger's words. It is cut to a value's length and letters before
//! it is held ([`named`]), and told only to a sense that names the
//! field ([`shown`]); every other sense is told the count alone.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{Sense, Unit, range};

/// The source's name, as a unit opens with it.
pub const SOURCE: &str = "changes";

/// The field holding the names of failed checks, told only to a sense
/// that names it.
pub const FAILED: &str = "failed";

/// The most lines a node takes of what a receptor found at once.
pub const MOST_AT_ONCE: usize = 1024;

/// The most names of failed checks held of one change: the first of
/// them as they sort.
const MOST_FAILED: usize = 20;

/// The longest a time is read, in bytes: one with nine digits to its
/// second.
const LONGEST_TIME: usize = 30;

/// The fields that say how a change's checks stand, so a line saying
/// either says which failed, if only that none did.
const CHECKS: [&str; 2] = ["checks", "failing"];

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
pub(super) const WORDS: [(&str, &[&str]); 7] = [
    ("state", &["open", "merged", "closed"]),
    ("draft", &["yes", "no"]),
    ("checks", &["none", "pending", "passing", "failing"]),
    ("review", &["none", "asked", "approved", "changes-asked"]),
    ("conflicts", &["yes", "no", "unknown"]),
    ("queue", &["none", "queued", "running", "ejected"]),
    ("advice", &["none", "pending", "clean", "findings"]),
];

/// The fields that hold a count.
pub(super) const COUNTS: [&str; 5] = ["passing", "failing", "pending", "threads", "comments"];

/// What `line`, one a reader of [`SOURCE`] said, holds: the change and
/// each field as it is held.
///
/// A line that says how the checks stand and leaves `failed` out is
/// held as naming none. One that leaves `ends` out ends as its `state`
/// says, and goes on where it says none.
///
/// # Errors
///
/// When it is no object of `unit`, `fields` and `ends` alone, or is
/// its reader's word that it couldn't read the unit, an object holding
/// `refused`; when its unit is no change of this source, a repository
/// and a number under a host; when a field is none of this source's
/// or holds what that field may not; or when `ends` and `state`
/// disagree. Why names the field and never says a value back.
pub fn said(line: &Value) -> Result<Said, String> {
    let line = line.as_object().ok_or("a line is an object")?;
    if line.contains_key("refused") {
        return Err("its reader couldn't read the unit".to_owned());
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
    if unit.source() != SOURCE
        || unit.parts().len() != 4
        || !unit.parts().last().is_some_and(|part| numbers(part))
    {
        return Err(format!(
            "a line of {SOURCE} is of one change, {SOURCE}/HOST/OWNER/NAME/NUMBER"
        ));
    }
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
    if CHECKS.iter().any(|field| fields.contains_key(*field)) {
        fields.entry(FAILED.to_owned()).or_default();
    }
    let over = fields
        .get("state")
        .map(|state| state.iter().all(|state| state != "open"));
    let ends = match (line.get("ends"), over) {
        (None, over) => over.unwrap_or(false),
        (Some(Value::Bool(ends)), over) if over.is_none_or(|over| over == *ends) => *ends,
        (Some(Value::Bool(_)), _) => {
            return Err(
                "ends is true once the state is merged or closed, and not before".to_owned(),
            );
        }
        (Some(_), _) => return Err("ends is true or false".to_owned()),
    };
    Ok(Said { unit, fields, ends })
}

/// Whether `part` numbers a change: 1 to 10 digits.
fn numbers(part: &str) -> bool {
    (1..=10).contains(&part.len()) && part.bytes().all(|each| each.is_ascii_digit())
}

/// Whether this source can ever answer `sense`, so a cell isn't left
/// waiting on one it can't.
///
/// # Errors
///
/// When its unit is of another source, is beneath a change, which
/// holds nothing beneath it, or is a change by no number; when a term
/// of it names a field this source has none of; or when no value a
/// term names is one its field could hold or be held to.
pub fn answers(sense: &Sense) -> Result<(), String> {
    let unit = sense.unit();
    if unit.source() != SOURCE {
        return Err(format!("a unit of {SOURCE} opens with {SOURCE}"));
    }
    if unit.parts().len() > 4 {
        return Err(format!(
            "{SOURCE} holds nothing beneath a change, {SOURCE}/HOST/OWNER/NAME/NUMBER"
        ));
    }
    if unit.parts().len() == 4 && !unit.parts().last().is_some_and(|part| numbers(part)) {
        return Err(format!(
            "a change of {SOURCE} goes by a number, {SOURCE}/HOST/OWNER/NAME/NUMBER"
        ));
    }
    if let Some(field) = sense.fields().find(|field| shape(field).is_none()) {
        return Err(format!("{SOURCE} has no field {field}"));
    }
    for (field, values) in sense.terms() {
        let (counts, times) = (COUNTS.contains(&field), field == "updated");
        let could = |value: &String| {
            field == FAILED
                || range::could(value, counts, times)
                || held(field, &Value::from(&value[..])).is_some_and(|held| held == [&value[..]])
        };
        if let Some(shape) = shape(field).filter(|_| !values.iter().any(could)) {
            return Err(range::none_could(&field, &shape, values, counts || times));
        }
    }
    Ok(())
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
        FAILED => Some("a list of names".to_owned()),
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
            Value::String(digits)
                if digits.len() <= 9 && digits.bytes().all(|each| each.is_ascii_digit()) =>
            {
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
                .filter(|time| time.len() <= LONGEST_TIME && time.ends_with('Z'))?;
            let time: jiff::Timestamp = time.parse().ok()?;
            let time = jiff::Timestamp::from_second(time.as_second()).ok()?;
            Some(vec![time.to_string()])
        }
        FAILED => {
            let names: Option<BTreeSet<String>> = value
                .as_array()?
                .iter()
                .map(|name| name.as_str().map(named))
                .collect();
            Some(names?.into_iter().take(MOST_FAILED).collect())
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

/// `fields` as the cell holding `sense` is told them. The names of
/// failed checks are a stranger's words no cell is handed unasked:
/// all of them go to a sense that asks what changed of them with
/// `on`, only those a sense itself names in a term of [`FAILED`] go to
/// that one, and any other sense is told none, the field left out.
#[must_use]
pub fn shown(fields: &Fields, sense: &Sense) -> Fields {
    let mut shown = fields.clone();
    if sense.on().contains(FAILED) {
        return shown;
    }
    let named = sense.terms().find(|(field, _)| *field == FAILED);
    match (named, shown.get_mut(FAILED)) {
        (Some((_, named)), Some(held)) => held.retain(|name| named.contains(name)),
        _ => {
            shown.remove(FAILED);
        }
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
            before: Fields::new(),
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
                "the field failed holds a list of names",
            ),
            (
                json!({"failed": [4]}),
                "the field failed holds a list of names",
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
            ["checks", "failed", "failing", "head"],
            "and every field said is new of it, the names its checks imply among them"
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
        let sense = Sense::parse(&format!("{TERN} on=failed")).expect("a sense");
        assert_eq!(
            shown(&held, &sense),
            held,
            "one asking what changed of them is told all"
        );
        let sense = Sense::parse(&format!("{TERN} failed=lint,docs")).expect("a sense");
        let told = shown(&held, &sense);
        assert_eq!(
            told[FAILED],
            holds(&["lint"]),
            "one naming some is told those it named, which it knew"
        );
        assert_eq!(told.len(), 3, "beside the rest of what the change holds");
    }

    #[test]
    fn a_time_is_held_one_way_however_its_reader_wrote_it() {
        let plain = fields(&json!({"updated": "2026-12-04T19:00:00Z"})).expect("a time");
        for spelt in ["2026-12-04T19:00:00.000Z", "2026-12-04T19:00:00.999999999Z"] {
            let held = fields(&json!({"updated": spelt})).expect("a time");
            assert_eq!(
                held["updated"],
                holds(&["2026-12-04T19:00:00Z"]),
                "{spelt} is held to the second"
            );
            let (_, changed) = read(Some(&plain), &held);
            assert!(changed.is_empty(), "{spelt} is no change of the same time");
        }
        let longer = fields(&json!({"updated": "2026-12-04T19:00:00.9999999990Z"}));
        assert!(
            longer.is_err(),
            "a time longer than one is written isn't read"
        );
    }

    #[test]
    fn failed_names_are_held_once_each_as_they_sort_and_go_with_the_checks() {
        let said = |names: &[&str]| {
            fields(&json!({"checks": "failing", "failed": names})).expect("names of failed checks")
        };
        let held = said(&["lint", "build (linux)", "lint", "build_(linux)"]);
        assert_eq!(
            held[FAILED],
            holds(&["build_(linux)", "lint"]),
            "once each as held, in the order they sort"
        );
        let (_, changed) = read(Some(&held), &said(&["build (linux)", "lint"]));
        assert!(changed.is_empty(), "said in another order, nothing changed");
        // A change with more failing than are held is still read.
        let many: Vec<String> = (10..40).map(|at| format!("job-{at}")).collect();
        let many: Vec<&str> = many.iter().map(|name| &name[..]).collect();
        let kept = said(&many);
        assert_eq!(kept[FAILED].len(), 20, "the most held of one change");
        assert_eq!(
            (&kept[FAILED][0][..], &kept[FAILED][19][..]),
            ("job-10", "job-29"),
            "the first of them as they sort"
        );
        // A line that says how the checks stand and names none says
        // there are none, so no name outlives its failure.
        let passing = fields(&json!({"checks": "passing", "failing": 0})).expect("fields");
        assert_eq!(passing[FAILED], holds(&[]), "none failed");
        let (now, changed) = read(Some(&held), &passing);
        assert!(changed.contains(FAILED), "which is a change of the names");
        assert_eq!(now[FAILED], holds(&[]), "and they are gone");
        let review = fields(&json!({"review": "approved"})).expect("fields");
        assert_eq!(
            review.get(FAILED),
            None,
            "a line that says nothing of the checks says nothing of the names"
        );
        assert_eq!(read(Some(&held), &review).0[FAILED], held[FAILED]);
    }

    #[test]
    fn a_count_is_a_number_or_its_digits_below_a_thousand_million() {
        for (count, held) in [
            (json!(999_999_999), "999999999"),
            (json!("999999999"), "999999999"),
            (json!("007"), "7"),
            (json!(0), "0"),
        ] {
            let read = fields(&json!({"threads": count})).expect("a count");
            assert_eq!(read["threads"], holds(&[held]), "{count}");
        }
        for unsound in [
            json!(1_000_000_000),
            json!("1000000000"),
            json!(u64::MAX),
            json!("+5"),
            json!("5 "),
            json!(""),
            json!(null),
        ] {
            let refused = fields(&json!({"threads": unsound})).expect_err("no count");
            assert!(refused.contains("holds a count"), "{unsound}: {refused}");
        }
    }

    #[test]
    fn a_change_ends_as_its_state_says() {
        let ends = |line: Value| said(&line).map(|said| said.ends);
        let line = |fields: Value| json!({"unit": TERN, "fields": fields});
        assert_eq!(ends(line(json!({"state": "open"}))), Ok(false));
        for over in ["merged", "closed"] {
            assert_eq!(
                ends(line(json!({"state": over}))),
                Ok(true),
                "a change {over} is over though its line doesn't say so"
            );
            let goes_on = json!({"unit": TERN, "fields": {"state": over}, "ends": false});
            let refused = ends(goes_on).expect_err("its state says otherwise");
            assert!(refused.contains("ends is true once"), "{refused}");
        }
        let early = json!({"unit": TERN, "fields": {"state": "open"}, "ends": true});
        assert!(ends(early).is_err(), "an open change doesn't end");
        let stateless = json!({"unit": TERN, "fields": {"review": "none"}, "ends": true});
        assert_eq!(
            ends(stateless),
            Ok(true),
            "a line saying no state is believed"
        );
    }

    #[test]
    fn a_line_is_of_one_numbered_change_four_parts_deep_and_bounded_at_each_edge() {
        let of = |unit: &str| said(&json!({"unit": unit, "fields": {"draft": "no"}}));
        assert!(of("changes/git.example/jsama/tern/1234567890").is_ok());
        for unsound in [
            "changes/git.example/12",
            "changes/git.example/jsama/12",
            "changes/git.example/jsama/tern/12/34",
            "changes/git.example/jsama/tern/12345678901",
        ] {
            let refused = of(unsound).expect_err("no change");
            assert!(refused.contains("is of one change"), "{unsound}: {refused}");
        }
        assert!(
            fields(&json!({"head": "a".repeat(64)})).is_ok(),
            "64 of hex"
        );
        assert!(
            fields(&json!({"head": "a".repeat(65)})).is_err(),
            "and no more"
        );
        // A reader's word that it couldn't read a unit is no line, and
        // says so; nothing it wrote is said back.
        let unread = json!({"unit": TERN, "refused": "Fix the build"});
        assert_eq!(
            said(&unread),
            Err("its reader couldn't read the unit".to_owned())
        );
        let stray = json!({"unit": TERN, "fields": {}, "<script>": 1, "Fix the build": 2});
        let refused = said(&stray).expect_err("a key no line holds");
        assert!(
            !refused.contains("script") && !refused.contains("Fix"),
            "{refused}"
        );
    }

    #[test]
    fn every_word_a_field_may_hold_is_one_a_term_can_name() {
        for (field, words) in [
            ("state", &["open", "merged", "closed"][..]),
            ("draft", &["yes", "no"]),
            ("checks", &["none", "pending", "passing", "failing"]),
            ("review", &["none", "asked", "approved", "changes-asked"]),
            ("conflicts", &["yes", "no", "unknown"]),
            ("queue", &["none", "queued", "running", "ejected"]),
            ("advice", &["none", "pending", "clean", "findings"]),
        ] {
            for word in words {
                let held = fields(&json!({field: word})).expect("a word of its field");
                assert_eq!(held[field], holds(&[word]), "{field}={word}");
                let sense = Sense::parse(&format!("{TERN} {field}={word}")).expect("a term");
                assert_eq!(answers(&sense), Ok(()), "{field}={word} can be met");
            }
        }
        for field in ["passing", "failing", "pending", "threads", "comments"] {
            let sense = Sense::parse(&format!("{TERN} on={field} {field}=0")).expect("a term");
            assert_eq!(answers(&sense), Ok(()), "{field}");
        }
    }

    #[test]
    fn a_sense_no_line_could_ever_meet_is_one_the_source_cant_answer() {
        let met = format!("{TERN} checks=green,failing head=0bc687f failed=lint");
        assert_eq!(
            answers(&Sense::parse(&met).expect("a sense")),
            Ok(()),
            "a term is met by any one value its field could hold"
        );
        for (unmet, why) in [
            (
                "changes/git.example/jsama/tern/twelve".to_owned(),
                "goes by a number",
            ),
            (
                "refs/git.example/jsama/tern".to_owned(),
                "opens with changes",
            ),
            (format!("{TERN} checks=green"), "the field checks holds"),
            (format!("{TERN} state=Open,shut"), "the field state holds"),
            (format!("{TERN} failing=007"), "the field failing holds"),
            (format!("{TERN} head=main"), "the field head holds"),
            (
                format!("{TERN} updated=2026-12-04T19:00:00.5Z"),
                "the field updated holds",
            ),
        ] {
            let sense = Sense::parse(&unmet).expect("a sense");
            let refused = answers(&sense).expect_err("none a line could meet");
            assert!(refused.contains(why), "{unmet}: {refused}");
        }
    }
}
