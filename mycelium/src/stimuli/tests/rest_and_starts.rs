//! A desk for the rest, and a desk whose cells the node starts, are
//! read from the table of what speaks, or refused in the node's own
//! words. The node reading each is kestrel's, as [`table_of`] has it.

use super::super::Table;
use super::{refused, table_of};

/// The table of `text`, which is taken.
fn taken(text: &str) -> Table {
    let (table, why) = table_of(text);
    assert_eq!(why, None, "a table of desks in shape wasn't taken: {text}");
    table
}

/// A table saying GitHub and naming one desk for reviews asked, with
/// `fields` beside its quest and reason.
fn desk(fields: &str) -> String {
    format!(
        r#"{{"say": ["github"], "desks": [{{"quest": "QEST-20261118-KESTRL",
            "reason": "review-asked", {fields}}}]}}"#
    )
}

#[test]
fn a_desk_for_the_rest_names_no_author_and_only_one_desk_is_it() {
    let rest = taken(&desk(r#""rest": true"#));
    let [desk] = rest.desks() else {
        panic!("a table of one desk holds one: {rest:?}");
    };
    assert!(
        desk.rest(),
        "a desk saying `rest` isn't the desk for the rest"
    );
    assert_eq!(
        desk.authors().count(),
        0,
        "the desk for the rest names authors"
    );
    for repo in ["jsama/tern", "jsama/skiff"] {
        assert!(
            desk.within(repo),
            "the desk for the rest that says no `in` keeps {repo} out"
        );
    }

    let beside = taken(
        r#"{"say": ["github"], "desks": [
            {"quest": "QEST-20261118-KESTRL", "reason": "review-asked", "by": ["wren"]},
            {"quest": "QEST-20261118-SKIFFS", "reason": "review-asked", "rest": true,
                "in": ["jsama/Tern"]}]}"#,
    );
    let rests: Vec<bool> = beside
        .desks()
        .iter()
        .map(crate::stimuli::Desk::rest)
        .collect();
    assert_eq!(
        rests,
        [false, true],
        "a desk naming authors is read as the rest's"
    );
    let [_, rest] = beside.desks() else {
        panic!("a table of two desks holds two: {beside:?}");
    };
    assert!(
        rest.within("jsama/tern"),
        "the desk for the rest keeps out a repository it names"
    );
    assert!(
        !rest.within("jsama/skiff"),
        "the desk for the rest takes a repository it doesn't name"
    );
}

#[test]
fn a_desk_that_starts_its_cells_keeps_four_lanes_unless_it_says_how_many() {
    let starts = |fields: &str| {
        let table = taken(&desk(&format!(r#""by": ["wren"], {fields}"#)));
        let [desk] = table.desks() else {
            panic!("a table of one desk holds one: {table:?}");
        };
        (desk.starts(), desk.lanes(), desk.on().map(str::to_owned))
    };
    assert_eq!(
        starts(r#""starts": true"#),
        (true, 4, None),
        "a desk that starts and says no `lanes` doesn't keep four"
    );
    for lanes in [1, 16] {
        assert_eq!(
            starts(&format!(r#""starts": true, "lanes": {lanes}"#)),
            (true, lanes, None),
            "a desk saying `lanes` {lanes} doesn't keep {lanes}"
        );
    }
    assert_eq!(
        starts(r#""starts": true, "on": "kestrel""#),
        (true, 4, Some("kestrel".to_owned())),
        "a desk whose cells start on this node's own machine isn't taken so"
    );
    let rest = taken(&desk(r#""rest": true, "starts": true, "lanes": 2"#));
    let [rest] = rest.desks() else {
        panic!("a table of one desk holds one: {rest:?}");
    };
    assert_eq!(
        (rest.rest(), rest.starts(), rest.lanes()),
        (true, true, 2),
        "the desk for the rest may start its cells too"
    );
    let unsaid = taken(&desk(r#""by": ["wren"]"#));
    let [unsaid] = unsaid.desks() else {
        panic!("a table of one desk holds one: {unsaid:?}");
    };
    assert!(!unsaid.starts(), "a desk saying no `starts` starts cells");
}

#[test]
fn a_desk_for_the_rest_or_that_starts_out_of_shape_is_refused_in_the_nodes_own_words() {
    let of = "desk 1, of QEST-20261118-KESTRL,";
    let no_rest = format!("{of} says `rest` as what isn't true");
    let no_starts = format!("{of} says `starts` as what isn't true");
    let no_lanes = format!("{of} says `lanes` as what is no whole number from 1 to 16");
    let no_machine = format!("{of} says `on` as what is no machine's name");
    let cases = [
        (desk(r#""rest": false"#), no_rest.clone()),
        (desk(r#""rest": "true""#), no_rest.clone()),
        (desk(r#""rest": 1"#), no_rest),
        (
            desk(r#""rest": true, "by": ["wren"]"#),
            format!(
                "{of} says `rest` and names authors in `by`, and a desk is either the desk \
                 for the rest or one for the authors it names"
            ),
        ),
        (
            r#"{"say": ["github"], "desks": [
                {"quest": "QEST-20261118-KESTRL", "reason": "review-asked", "rest": true},
                {"quest": "QEST-20261118-KESTRL", "reason": "review-asked", "by": ["wren"]},
                {"quest": "QEST-20261118-SKIFFS", "reason": "review-asked", "rest": true}]}"#
                .to_owned(),
            "desks 1 and 3 both say `rest`, and one desk at most is the desk for the rest"
                .to_owned(),
        ),
        (
            desk(r#""by": ["wren"], "starts": false"#),
            no_starts.clone(),
        ),
        (desk(r#""by": ["wren"], "starts": "yes""#), no_starts),
        (
            desk(r#""by": ["wren"], "starts": true, "lanes": 0"#),
            no_lanes.clone(),
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "lanes": 17"#),
            no_lanes.clone(),
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "lanes": -1"#),
            no_lanes.clone(),
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "lanes": 2.5"#),
            no_lanes.clone(),
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "lanes": "4""#),
            no_lanes,
        ),
        (
            desk(r#""by": ["wren"], "lanes": 2"#),
            format!(
                "{of} says `lanes` without `starts`, and `lanes` bounds only the cells a \
                 desk starts"
            ),
        ),
        (
            desk(r#""by": ["wren"], "on": "kestrel""#),
            format!(
                "{of} says `on` without `starts`, and `on` places only the cells a desk \
                 starts"
            ),
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "on": "osprey dev""#),
            no_machine.clone(),
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "on": "-kestrel""#),
            no_machine.clone(),
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "on": """#),
            no_machine.clone(),
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "on": ["kestrel"]"#),
            no_machine,
        ),
        (
            desk(r#""by": ["wren"], "starts": true, "on": "wren""#),
            "desk 1: on names wren, which isn't this node's machine; a desk's cells start \
             where it is fed until feedings cross the link"
                .to_owned(),
        ),
    ];
    for (text, expected) in cases {
        assert_eq!(
            refused(&text),
            expected,
            "{text} wasn't refused in those words and no others"
        );
    }
}
