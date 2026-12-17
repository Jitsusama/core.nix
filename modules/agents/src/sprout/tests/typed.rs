//! Cases of sprout.rs for a start whose words the person typed at the
//! surface that asks it: when the node is told so, what an ask must say
//! for it, and how a node from before the word is asked again.

use super::made_as::made_as;
use super::*;

/// Words of the person's own, as a surface says them typed at it.
fn typed(more: &Value) -> Value {
    let mut said = json!({"text": "mend the gate's hinge", "typed_here": true});
    if let (Some(said), Some(more)) = (said.as_object_mut(), more.as_object()) {
        said.extend(more.clone());
    }
    said
}

/// What a line the node was sent says of its words having been typed,
/// and the surface it says.
fn said_typed(line: &Value) -> (Option<&Value>, &Value) {
    (line["Sprout"].get("typed_here"), &line["Sprout"]["surface"])
}

#[test]
fn a_start_whose_words_were_typed_at_a_surface_of_the_persons_says_so_to_the_node() {
    // Each surface proved of what asks, the door its ask says, and the
    // surface the node is then sent.
    let prompts = [
        ("typed-launcher", LAUNCHER, Value::Null, LAUNCHER),
        ("typed-line", LAUNCHER, json!("line"), "line"),
        ("typed-portal", PORTAL, Value::Null, PORTAL),
    ];
    for (name, proved, door, surface) in prompts {
        let said = typed(&json!({"surface": door}));
        let (lines, answer, told) = made_as(name, proved, &said, vec![STARTED]);
        assert_eq!(
            lines.iter().map(said_typed).collect::<Vec<_>>(),
            [(Some(&json!(true)), &json!(surface))],
            "{name}: one line, that says the words were typed where {surface} asked"
        );
        assert_eq!(
            answer["sprouted"]["held"],
            json!("h1"),
            "{name}: and it starts"
        );
        assert_eq!(told, [""; 0], "{name}: with nothing to tell");
    }
}

#[test]
fn only_the_boolean_true_of_the_asks_own_key_says_the_words_were_typed() {
    // The count of asks that said the word, so the cases below aren't
    // passed by a daemon that never says it.
    let (lines, _, _) = made_as("typed-true", PORTAL, &typed(&json!({})), vec![STARTED]);
    assert_eq!(
        said_typed(&lines[0]).0,
        Some(&json!(true)),
        "the boolean true says it"
    );
    let unsaid = [
        json!({"typed_here": "true"}),
        json!({"typed_here": 1}),
        json!({"typed_here": false}),
        json!({"typed_here": null}),
        json!({"typed_here": [true]}),
        json!({"typed_here": {"typed_here": true}}),
        json!({"typed_here": null, "typed": true}),
        json!({"typed_here": null, "Sprout": {"typed_here": true}}),
    ];
    for (nth, more) in unsaid.into_iter().enumerate() {
        let name = format!("typed-unsaid-{nth}");
        let (lines, answer, _) = made_as(&name, PORTAL, &typed(&more), vec![STARTED]);
        assert_eq!(
            said_typed(&lines[0]).0,
            None,
            "an ask that says {more} says no words were typed: {lines:?}"
        );
        assert_eq!(
            answer["sprouted"]["held"],
            json!("h1"),
            "{more}: and it starts as any does"
        );
    }
}

#[test]
fn a_surface_with_no_prompt_of_the_persons_says_no_words_were_typed() {
    // No sprout is proved a page's today (asker.rs); should one come
    // to be, its ask's say is not enough.
    let (lines, answer, _) = made_as("typed-page", "page", &typed(&json!({})), vec![STARTED]);
    assert_eq!(
        said_typed(&lines[0]),
        (None, &json!("page")),
        "a page's ask that says the word is sent without it: {lines:?}"
    );
    assert_eq!(
        answer["sprouted"]["held"],
        json!("h1"),
        "and it starts as any does"
    );
}

#[test]
fn each_line_the_journal_is_told_once_is_kept_apart_from_the_others() {
    let lines = [UNSURFACED, UNNAMED, UNTYPED];
    for (nth, line) in lines.iter().enumerate() {
        for other in &lines[nth + 1..] {
            assert!(
                !std::ptr::eq(flag_of(line), flag_of(other)),
                "one line told would keep the other from being told: {line} and {other}"
            );
        }
    }
}

/// How a node from before the word answers a sprout that says its
/// words were typed.
const BEFORE_TYPED: &str =
    r#"{"Err": "not a request: unknown field `typed_here`, expected `words`"}"#;

/// What the journal's line of such a node says, in part.
const UNTYPED_SAYS: &str = "the node here reads no `typed_here` on a sprout";

#[test]
fn a_node_from_before_the_word_is_asked_again_without_it_and_the_start_goes_unvouched() {
    let line = typed(&json!({"surface": "line", "quest_as": "QEST-20261216-0SPREY"}));
    let replies = vec![BEFORE_TYPED, STARTED];
    let (lines, answer, told) = made_as("typed-before", LAUNCHER, &line, replies);
    let keys = |line: &Value| {
        (
            line["Sprout"].get("typed_here").is_some(),
            line["Sprout"].get("quest_as").is_some(),
            line["Sprout"]["surface"].clone(),
        )
    };
    assert_eq!(
        lines.iter().map(keys).collect::<Vec<_>>(),
        [(true, true, json!("line")), (false, true, json!("line"))],
        "first with the word, then the same without it, its id and its surface kept"
    );
    assert_eq!(
        answer["sprouted"]["held"],
        json!("h1"),
        "the work starts, vouched by nothing, and is never refused for the word"
    );
    assert_eq!(told.len(), 1, "the journal is told one line: {told:?}");
    assert!(
        told[0].contains(UNTYPED_SAYS),
        "and the line says the node reads no such word: {told:?}"
    );
    // A node from before a sprout said its surface reads none of the
    // three, and is told of by the oldest it lacks.
    let replies = vec![BEFORE_TYPED, BEFORE_TYPED, BEFORE, STARTED];
    let (lines, answer, told) = made_as("typed-oldest", LAUNCHER, &line, replies);
    assert_eq!(
        lines.iter().map(keys).collect::<Vec<_>>(),
        [
            (true, true, json!("line")),
            (false, true, json!("line")),
            (false, false, json!("line")),
            (false, false, Value::Null)
        ],
        "each word is left out in turn, the newest first, down to the plain sprout"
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

/// How the node refuses a sprout of a link alone that says its words
/// were typed (mycelium's node/marks/started.rs), in part.
const OF_A_LINK: &str = concat!(
    r#"{"Err": "`typed_here` says the person typed a sprout's words where it "#,
    r#"was asked, so nothing was started: leave `typed_here` out"}"#,
);

#[test]
fn what_the_node_refuses_of_the_word_is_passed_on_whole_and_judged_here_by_nothing() {
    // A link alone: the node's to refuse, and the daemon's to send as
    // it was said.
    let said = json!({"text": "https://github.com/o/r/issues/7", "typed_here": true});
    let (lines, answer, told) = made_as("typed-link", PORTAL, &said, vec![OF_A_LINK]);
    assert_eq!(
        lines.iter().map(said_typed).collect::<Vec<_>>(),
        [(Some(&json!(true)), &json!(PORTAL))],
        "the link is sent as it was said, once, the word with it"
    );
    assert_eq!(
        answer,
        unsprouted(
            "`typed_here` says the person typed a sprout's words where it was asked, so \
             nothing was started: leave `typed_here` out"
        ),
        "the node's refusal is the answer, in its words"
    );
    assert_eq!(told, [""; 0], "and the journal is told nothing of it");
}
