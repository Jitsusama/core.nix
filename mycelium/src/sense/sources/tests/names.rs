//! A level a table says as `name`: one part of a unit's path spelt
//! by whoever senses it, as a branch's name is, where `id` and
//! `stamp` hold only what a source mints. It is a level's kind and
//! never a field's, and a sense above nothing but names is refused,
//! since a named unit is told only to a sense of that very unit.

use super::*;

/// A source of branch heads, as a table might say one: a
/// repository's main, the two refs it keeps beside its branches, and
/// a branch by its name of one part or two.
const REFS: &str = r#"{"refs": {
    "units": [[["library"], ["main"]],
              [["library"], ["kept"], ["green"]],
              [["library"], ["heads"], "name"],
              [["library"], ["heads"], "name", "name"]],
    "fields": {"head": "hex"}}}"#;

const BRANCH: &str = "refs/library/heads/jsama/tern-2.x_Y";
const HEAD: &str = "0bc687f08f4940df609ab8bb4776c364fc4bae7e";

fn refs() -> Sources {
    sources(REFS).expect("a table whose levels are of this build's kinds")
}

/// What a line of `unit` holding a head is read as.
fn line(unit: &str) -> Result<String, String> {
    refs()
        .said("refs", &json!({"unit": unit, "fields": {"head": HEAD}}))
        .map(|(said, _)| said.unit.to_string())
}

#[test]
fn a_level_said_as_a_name_holds_one_part_as_its_senser_spelt_it() {
    for unit in [
        BRANCH,
        "refs/library/heads/tern",
        "refs/library/heads/Tern_2/v1.0-rc",
        "refs/library/main",
        "refs/library/kept/green",
    ] {
        assert_eq!(line(unit), Ok(unit.to_owned()), "{unit}");
    }
    let longest = format!("refs/library/heads/{}", "n".repeat(100));
    assert_eq!(line(&longest), Ok(longest.clone()), "a part at its longest");
    for (unit, what) in [
        ("refs/library/heads", "one above every named shape"),
        ("refs/library/heads/a/b/c", "one deeper than any shape"),
        ("refs/library/next", "a word the table doesn't list"),
        ("refs/library/kept/tern", "a name where a word is listed"),
        ("refs/archive/heads/tern", "a name under another word"),
    ] {
        let refused = line(unit).expect_err(what);
        assert!(
            refused.contains("a line of refs is of a unit shaped as this machine's table says"),
            "{what}: {refused}"
        );
    }
    for (unit, what) in [
        ("refs/library/heads/-tern", "a name opening with a dash"),
        ("refs/library/heads/..", "a name of dots alone"),
        ("refs/library/heads/a b", "a name holding a space"),
        ("refs/library/heads/a:b", "a name holding a colon"),
    ] {
        let refused = line(unit).expect_err(what);
        assert!(refused.contains("a unit's part is"), "{what}: {refused}");
    }
    let past = format!("refs/library/heads/{}", "n".repeat(101));
    assert!(line(&past).is_err(), "a part past its longest");
}

#[test]
fn a_name_is_a_levels_kind_and_never_a_fields() {
    let shape = json!([[["library"], ["heads"], "name"]]);
    let text = one("refs", &shape, &json!({"head": "hex"}));
    assert!(sources(&text).is_ok(), "a level may be a name");
    let text = one("refs", &shape, &json!({"head": "hex", "branch": "name"}));
    let refused = sources(&text).expect_err("a field of no kind");
    assert!(
        refused.contains("the field branch of refs is of no kind"),
        "a field holds no name, so no reader says one of its own: {refused}"
    );
    let text = one(
        "refs",
        &json!([[["library"], "names"]]),
        &json!({"head": "hex"}),
    );
    let refused = sources(&text).expect_err("a level of no kind");
    assert!(
        refused.contains("neither `id`, `stamp`, `name` nor a list"),
        "the refusal names each kind a level may be: {refused}"
    );
}

#[test]
fn a_sense_above_nothing_but_names_is_refused_and_one_of_a_name_whole_is_taken() {
    let refs = refs();
    let answers = |said: &str| refs.answers(&Sense::parse(said).expect("a sense"));
    for sound in [
        BRANCH.to_owned(),
        format!("{BRANCH} on=head"),
        "refs/library/heads/jsama".to_owned(),
        "refs/library/main on=head".to_owned(),
        "refs/library/kept".to_owned(),
        "refs/library".to_owned(),
    ] {
        assert_eq!(answers(&sound), Some(Ok(())), "{sound}");
    }
    let refused = answers("refs/library/heads")
        .expect("a source the table says")
        .expect_err("one above names alone");
    assert!(
        refused.contains("refs tells a named unit only to a sense of that very unit"),
        "a sense that could be told nothing says why: {refused}"
    );
    let refused = answers("refs/library/heads/a/b/c")
        .expect("a source the table says")
        .expect_err("one deeper than any shape");
    assert!(refused.contains("refs holds no such unit"), "{refused}");
}

#[test]
fn a_named_unit_that_rested_is_kept_under_a_table_that_still_names_it() {
    let refs = refs();
    let line = json!({"unit": BRANCH, "fields": {"head": HEAD}});
    let said = rested(line.as_object().expect("a line")).expect("read by its shape");
    assert!(refs.keeps(&said.unit, &said.fields), "one its source left");
    let deeper = json!({"unit": format!("{BRANCH}/more"), "fields": {"head": HEAD}});
    let said = rested(deeper.as_object().expect("a line")).expect("read by its shape");
    assert!(
        !refs.keeps(&said.unit, &said.fields),
        "one deeper than any shape is let go"
    );
}
