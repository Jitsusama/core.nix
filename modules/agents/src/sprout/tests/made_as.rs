//! Cases of sprout.rs for a start of the talk line's that names the id
//! its hypha is made as: what the node is sent, who may name one, and
//! how a node from before the key is asked again.

use super::*;

/// The id the void's program minted for the cell a line starts.
const MINTED: &str = "QEST-20261216-0SPREY";

/// The lines a node answering `replies` in turn is sent by an ask proved
/// `proved` that says `more`, what it is answered, and each line told.
pub(super) fn made_as(name: &str, proved: &str, more: &Value, replies: Vec<&'static str>) -> Asked {
    let (socket, stood) = nodes(name, replies);
    let mut told = Vec::new();
    let answer = answered(&ask(more), Ok(proved), Some(&socket), &mut |line| {
        told.push(line.to_owned());
    });
    (sent(&socket, stood), answer, told)
}

/// What [`made_as`] gives: the lines sent, the answer and what was told.
pub(super) type Asked = (Vec<Value>, Value, Vec<String>);

#[test]
fn a_start_of_the_talk_lines_names_the_id_its_hypha_is_made_as() {
    let line = json!({"surface": "line", "quest_as": MINTED});
    let (lines, answer, told) = made_as("as", LAUNCHER, &line, vec![STARTED]);
    assert_eq!(
        lines,
        [
            json!({"Sprout": {"words": ["https://github.com/o/r/issues/7"],
            "surface": "line", "quest_as": MINTED}})
        ],
        "the id goes as the node's key names it, beside the line's surface"
    );
    assert_eq!(answer["sprouted"]["held"], json!("h1"), "and it starts");
    assert_eq!(told, [""; 0], "with nothing to tell");
    // Only the line's own start names one: no other door mints an id.
    for (name, proved, door) in [
        ("as-row", LAUNCHER, "launcher"),
        ("as-portal", PORTAL, "line"),
    ] {
        let said = json!({"surface": door, "quest_as": MINTED});
        let (lines, _, _) = made_as(name, proved, &said, vec![STARTED]);
        assert_eq!(
            lines[0]["Sprout"].get("quest_as"),
            None,
            "an ask proved the {proved}'s from {door} names no id: {lines:?}"
        );
    }
    for odd in [
        json!("-QEST"),
        json!("two words"),
        json!("a".repeat(41)),
        json!(7),
    ] {
        let said = json!({"surface": "line", "quest_as": odd});
        assert_eq!(
            answered(
                &ask(&said),
                Ok(LAUNCHER),
                Some(Path::new("/nowhere")),
                &mut |_| {}
            ),
            unsprouted("the id named for the new work's hypha isn't one a node carries"),
            "{odd}: an id of no shape is no sprout, and no node is asked"
        );
    }
}

/// How a node from before the key answers a sprout naming an id.
const BEFORE_AS: &str = r#"{"Err": "not a request: unknown field `quest_as`, expected `words`"}"#;

#[test]
fn a_node_from_before_the_id_is_asked_again_without_it_and_then_without_its_surface() {
    let line = json!({"surface": "line", "quest_as": MINTED});
    let (lines, answer, told) = made_as("as-before", LAUNCHER, &line, vec![BEFORE_AS, STARTED]);
    let keys = |line: &Value| {
        (
            line["Sprout"].get("quest_as").is_some(),
            line["Sprout"]["surface"].clone(),
        )
    };
    assert_eq!(
        lines.iter().map(keys).collect::<Vec<_>>(),
        [(true, json!("line")), (false, json!("line"))],
        "first with the id, then the same without it, its surface kept"
    );
    assert_eq!(
        answer["sprouted"]["held"],
        json!("h1"),
        "and the work starts"
    );
    assert_eq!(
        told,
        [UNNAMED],
        "the journal's line says the node reads no id"
    );
    let replies = vec![BEFORE_AS, BEFORE, STARTED];
    let (lines, answer, told) = made_as("as-oldest", LAUNCHER, &line, replies);
    assert_eq!(
        lines.iter().map(keys).collect::<Vec<_>>(),
        [
            (true, json!("line")),
            (false, json!("line")),
            (false, Value::Null)
        ],
        "a node that reads neither is asked a third time, plainly"
    );
    assert_eq!(
        answer["sprouted"]["held"],
        json!("h1"),
        "and the work starts"
    );
    assert_eq!(
        told,
        [UNSURFACED],
        "told of the surface, which says the older node"
    );
}
