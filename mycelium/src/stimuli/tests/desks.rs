//! A desk is read from the table of what speaks, or refused in the
//! node's own words and never in what the table wrote.

use super::{refused, table_of};
use crate::receptor::Source;

#[test]
fn a_table_naming_a_desk_by_its_authors_is_taken() {
    for text in [
        r#"{"say": ["github"], "desks": [{"quest": "QEST-20261118-KESTRL",
                "reason": "review-asked", "by": ["Osprey-Dev7"]}]}"#,
        r#"{"say": ["github"], "desks": [
                {"quest": "QEST-20261118-KESTRL", "reason": "review-asked",
                    "by": ["osprey-dev", "tern9"], "in": ["jsama/Tern", "jsama/skiff.rs"]},
                {"quest": "QEST-20261118-KESTRL", "reason": "review-asked", "by": ["wren"]},
                {"quest": "QEST-20261118-SKIFFS", "reason": "review-asked", "by": ["wren"]}]}"#,
        r#"{"say": ["github"], "desks": []}"#,
        // An author elsewhere than GitHub, as an address.
        r#"{"say": ["github", "reviews"], "desks": [{"quest": "QEST-20261118-KESTRL",
                "reason": "review-asked", "by": ["Heron.Dev@Harbour.example", "wren"],
                "in": ["jsama/tern"]}]}"#,
    ] {
        let (table, why) = table_of(text);
        assert_eq!(why, None, "a table of desks in shape wasn't taken: {text}");
        assert!(
            table.says(Source::Github),
            "a table naming desks says the sources it said before: {text}"
        );
    }
}

#[test]
fn a_desk_out_of_shape_leaves_every_source_silent_and_its_line_names_no_login() {
    let desk = |rest: &str| {
        format!(r#"{{"say": ["github"], "desks": [{{"quest": "QEST-20261118-KESTRL", {rest}}}]}}"#)
    };
    let of = "desk 1, of QEST-20261118-KESTRL,";
    let no_author = format!(
        "{of} names no author, and a desk for reviews asked takes only the changes of \
         the authors it names"
    );
    for (text, expected) in [
        (desk(r#""reason": "review-asked""#), no_author.clone()),
        (
            desk(r#""reason": "review-asked", "by": []"#),
            no_author.clone(),
        ),
        (
            desk(r#""reason": "review-asked", "by": ["wren", "osprey dev"]"#),
            format!("{of} names an author that is no GitHub login and no address"),
        ),
        (
            desk(r#""reason": "review-asked", "by": ["heron@harbour@example"]"#),
            format!("{of} names an author that is no GitHub login and no address"),
        ),
        (
            desk(r#""reason": "review-asked", "by": ["osprey-dev"], "in": []"#),
            format!("{of} says `in` and names no repository"),
        ),
        (
            desk(r#""reason": "review-asked", "by": ["osprey-dev"], "in": ["tern"]"#),
            format!("{of} names a repository that isn't owner/name"),
        ),
        (
            desk(r#""reason": "review-asked", "by": ["osprey-dev"], "in": ["wren"]"#),
            format!("{of} names a repository that isn't owner/name"),
        ),
        (
            desk(r#""reason": "summary-written""#),
            format!("{of} is for summaries written, and a desk is fed only reviews asked"),
        ),
        (
            desk(r#""reason": "summary-written", "by": ["osprey-dev"]"#),
            format!("{of} is for summaries written, and a desk is fed only reviews asked"),
        ),
        (
            desk(r#""reason": "review-done", "by": ["osprey-dev"]"#),
            format!("{of} gives no reason an item is asked for"),
        ),
        (
            desk(r#""reason": "review-asked", "by": ["osprey-dev"], "loudness": 11"#),
            format!("{of} holds a field no desk has"),
        ),
        (
            r#"{"say": ["github"], "desks": [{"quest": "../QEST-20261118-KESTRL",
                    "reason": "review-asked", "by": ["osprey-dev"]}]}"#
                .to_owned(),
            "desk 1 names its hypha by what is no hypha's id".to_owned(),
        ),
        // Words of no quest id's shape, written where the quest
        // goes, which the line doesn't say back.
        (
            r#"{"say": ["github"], "desks": [{"quest": "osprey dev",
                    "reason": "review-asked", "by": ["wren"]}]}"#
                .to_owned(),
            "desk 1 names its hypha by what is no hypha's id".to_owned(),
        ),
    ] {
        assert_eq!(
            refused(&text),
            expected,
            "{text} wasn't refused in those words and no others"
        );
    }
}

#[test]
fn a_desk_is_refused_in_the_nodes_own_words_and_never_in_what_it_wrote() {
    let desk = |rest: &str| {
        format!(r#"{{"say": ["github"], "desks": [{{"quest": "QEST-20261118-KESTRL", {rest}}}]}}"#)
    };
    let table = |desks: &str| format!(r#"{{"say": ["github"], "desks": {desks}}}"#);
    let asked = r#""reason": "review-asked""#;
    let of = "desk 1, of QEST-20261118-KESTRL,";
    let no_logins = format!("{of} says `by` as what is no list of logins");
    let no_repos = format!("{of} says `in` as what is no list of repositories");
    let no_reason = format!("{of} gives no reason an item is asked for");
    for (text, expected) in [
        // A login where the list of them goes, which a reader's own
        // words for a wrong shape would say back.
        (desk(&format!(r#"{asked}, "by": "osprey-dev""#)), &no_logins),
        (desk(&format!(r#"{asked}, "by": ["wren", 7]"#)), &no_logins),
        (
            desk(&format!(r#"{asked}, "by": {{"osprey-dev": true}}"#)),
            &no_logins,
        ),
        (desk(&format!(r#"{asked}, "by": null"#)), &no_logins),
        // An `in` that names no repository is never every one.
        (
            desk(&format!(r#"{asked}, "by": ["osprey-dev"], "in": null"#)),
            &no_repos,
        ),
        (
            desk(&format!(
                r#"{asked}, "by": ["osprey-dev"], "in": "wren/tern""#
            )),
            &no_repos,
        ),
        (
            desk(&format!(
                r#"{asked}, "by": ["osprey-dev"], "in": ["jsama/tern", 7]"#
            )),
            &no_repos,
        ),
        (
            desk(r#""reason": "wren", "by": ["osprey-dev"]"#),
            &no_reason,
        ),
        (
            desk(r#""reason": ["review-asked"], "by": ["osprey-dev"]"#),
            &no_reason,
        ),
        (desk(r#""by": ["osprey-dev"]"#), &no_reason),
        // A reason as a typed reader would also take one: it is
        // said as its word and no other way.
        (
            desk(r#""reason": {"review-asked": null}, "by": ["osprey-dev"]"#),
            &no_reason,
        ),
        (
            desk(r#""reason": {"summary-written": null}, "by": ["osprey-dev"]"#),
            &no_reason,
        ),
        (
            desk(&format!(
                r#"{asked}, "by": ["osprey-dev"], "wren": "osprey-dev""#
            )),
            &format!("{of} holds a field no desk has"),
        ),
        (
            table(r#""osprey-dev""#),
            &"`desks` is no list of desks".to_owned(),
        ),
        (table("null"), &"`desks` is no list of desks".to_owned()),
        (
            table(r#"["osprey-dev"]"#),
            &"desk 1 is no set of fields".to_owned(),
        ),
        (table("[null]"), &"desk 1 is no set of fields".to_owned()),
        (
            table(&format!(
                r#"[{{"quest": ["wren"], {asked}, "by": ["osprey-dev"]}}]"#
            )),
            &"desk 1 names its hypha by what is no hypha's id".to_owned(),
        ),
    ] {
        assert_eq!(
            &refused(&text),
            expected,
            "{text} wasn't refused in those words and no others"
        );
    }
}

#[test]
fn a_desk_saying_a_field_twice_is_refused_and_a_refusal_says_the_desks_place() {
    let table = |desks: &str| format!(r#"{{"say": ["github"], "desks": [{desks}]}}"#);
    let desk = |rest: &str| format!(r#"{{"quest": "QEST-20261118-KESTRL", {rest}}}"#);
    let asked = r#""reason": "review-asked""#;
    let good = desk(&format!(r#"{asked}, "by": ["wren"]"#));
    let twice = "desk 1 says a field twice";
    for (text, expected) in [
        // A reader keeping the last of a field said twice would
        // take each of these, as a desk other than the one a
        // person reads at its first saying.
        (
            table(&desk(&format!(
                r#"{asked}, "by": ["wren"], "by": ["osprey-dev"]"#
            ))),
            twice,
        ),
        (
            table(&desk(&format!(
                r#"{asked}, "by": ["wren"], "in": ["jsama/tern"], "in": ["jsama/skiff"]"#
            ))),
            twice,
        ),
        (
            table(&desk(&format!(
                r#""reason": "summary-written", {asked}, "by": ["wren"]"#
            ))),
            twice,
        ),
        (
            table(&desk(&format!(
                r#""quest": "QEST-20261118-SKIFFS", {asked}, "by": ["wren"]"#
            ))),
            twice,
        ),
        // Which desk is refused is said by its place, counted from
        // one: a quest may have several, and three refusals name
        // none.
        (
            table(&format!("{good}, {good}, {}", desk(asked))),
            "desk 3, of QEST-20261118-KESTRL, names no author, and a desk for reviews \
             asked takes only the changes of the authors it names",
        ),
        (table(&format!("{good}, 7")), "desk 2 is no set of fields"),
        (
            table(&format!(
                r#"{good}, {{"quest": "osprey dev", {asked}, "by": ["wren"]}}"#
            )),
            "desk 2 names its hypha by what is no hypha's id",
        ),
    ] {
        assert_eq!(
            refused(&text),
            expected,
            "{text} wasn't refused in those words and no others"
        );
    }
}
