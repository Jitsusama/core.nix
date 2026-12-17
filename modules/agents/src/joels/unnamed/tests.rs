//! Cases for the journal's lines for a to-do said elsewhere whose sayer
//! names no session: each line whole, by which half went unread and by
//! what the to-do counts for, the spelling of a hostile sayer, and the
//! bound with its last line.

use serde_json::json;

use super::*;

const OPENS: &str = "agents: a to-do said on another machine";
const NONE: &str =
    "so it counts for no session, as what was read of its sayer keeps no hypha it names";

/// A to-do said elsewhere now by `of`, naming `quest`.
fn far_now(of: &str, quest: &str) -> Value {
    json!({"state": "now", "far": true, "of": of, "item": {"quest": quest}})
}

/// The lines a record is given by a set that has said nothing yet.
fn first(record: &Value) -> Vec<String> {
    unnamed_lines(&mut HashSet::new(), record)
}

#[test]
fn a_sayer_with_no_session_whose_quest_it_keeps_is_said_as_counting_for_that_quest() {
    let usual = far_now("SKIFF1/", "QEST-20261107-SKIFF1");
    assert_eq!(
        first(&usual),
        vec![format!(
            "{OPENS} gives its sayer as \"SKIFF1/\", which has no session after its address, \
             so it counts for each session with \"QEST-20261107-SKIFF1\" loaded and not for \
             its sayer alone"
        )],
        "a sayer that keeps the quest it names, with no session, wasn't said as counting \
         for each session with that quest loaded"
    );
}

#[test]
fn a_sayer_with_no_session_that_keeps_no_quest_it_names_is_said_as_counting_for_none() {
    let unkept = far_now("DRIFT1/", "QEST-20261115-EBB001");
    assert_eq!(
        first(&unkept),
        vec![format!(
            "{OPENS} gives its sayer as \"DRIFT1/\", which has no session after its \
             address, {NONE}"
        )],
        "a sayer with no session that keeps no quest it names wasn't said as counting for \
         no session"
    );
    let bare = far_now("DRIFT1", "QEST-20261115-EBB001");
    assert_eq!(
        first(&bare),
        vec![format!(
            "{OPENS} gives its sayer as \"DRIFT1\", which has no session after its address, \
             {NONE}"
        )],
        "a sayer written with no slash wasn't said as lacking a session"
    );
}

#[test]
fn a_sayer_whose_address_is_out_of_shape_is_said_by_its_address_and_not_its_session() {
    let unshaped = far_now("/s-wrack1", "QEST-20261107-SKIFF1");
    assert_eq!(
        first(&unshaped),
        vec![format!(
            "{OPENS} gives its sayer as \"/s-wrack1\", whose address has no address's \
             shape, {NONE}"
        )],
        "a sayer with a session and no address was said as naming no session"
    );
    let untold = json!({"state": "now", "far": true, "item": {"quest": "QEST-20261107-SKIFF1"}});
    assert_eq!(
        first(&untold),
        vec![format!("{OPENS} gives no sayer that is text, {NONE}")],
        "a to-do said elsewhere with no sayer written wasn't said as bearing none"
    );
}

#[test]
fn a_line_bears_the_to_dos_key_where_its_record_has_one() {
    let mut keyed = far_now("DRIFT1/", "QEST-20261115-EBB001");
    keyed["key"] = json!("row:to-do:far:7");
    assert_eq!(
        first(&keyed),
        vec![format!(
            "{OPENS} (key \"row:to-do:far:7\") gives its sayer as \"DRIFT1/\", which has no \
             session after its address, {NONE}"
        )],
        "a record's key wasn't said, so its to-do couldn't be found by the line"
    );
}

#[test]
fn a_hostile_sayer_is_spelt_out_and_a_long_one_is_said_to_go_on() {
    let hostile = far_now("A\"), so\r\n\u{1b}\u{17f}", "QEST-20261115-EBB001");
    assert_eq!(
        first(&hostile),
        vec![format!(
            "{OPENS} gives its sayer as \"A\\\"), so\\r\\n\\u{{1b}}\\u{{17f}}\", whose \
             address has no address's shape, {NONE}"
        )],
        "a sayer with a quote, line ends, an escape and a look-alike letter wasn't spelt \
         out whole inside its quotes"
    );
    let long = far_now(&"B".repeat(400), "QEST-20261115-EBB001");
    let line = first(&long).join("\n");
    assert!(
        line.contains(&format!("\"{}\" and on,", "B".repeat(OF_MOST))),
        "a long sayer wasn't cut to the most a line shows and said to go on: {line:?}"
    );
}

#[test]
fn a_hostile_quest_and_key_are_spelt_out_and_long_ones_are_said_to_go_on() {
    let mut hostile = far_now("SKIFF1/", "QEST-\u{17f}\n-SKIFF1");
    hostile["key"] = json!("row:\u{17f}");
    assert_eq!(
        first(&hostile),
        vec![format!(
            "{OPENS} (key \"row:\\u{{17f}}\") gives its sayer as \"SKIFF1/\", which has no \
             session after its address, so it counts for each session with \
             \"QEST-\\u{{17f}}\\n-SKIFF1\" loaded and not for its sayer alone"
        )],
        "a quest and a key with a look-alike letter or a line end weren't spelt out by the \
         rule the sayer is"
    );
    let quest = format!("QEST-{}-SKIFF1", "c".repeat(80));
    let mut long = far_now("SKIFF1/", &quest);
    long["key"] = json!("k".repeat(90));
    let line = first(&long).join("\n");
    assert!(
        line.contains(&format!("(key \"{}\" and on)", "k".repeat(KEY_MOST))),
        "a long key wasn't cut to the most a line shows and said to go on: {line:?}"
    );
    assert!(
        line.contains(&format!(
            "with \"QEST-{}\" and on loaded",
            "c".repeat(OF_MOST - 5)
        )),
        "a long quest wasn't cut to the most a line shows and said to go on: {line:?}"
    );
}

#[test]
fn a_record_with_no_sayer_and_one_with_an_empty_sayer_are_each_said() {
    let mut said = HashSet::new();
    let untold = json!({"state": "now", "far": true, "item": {"quest": "QEST-1"}});
    let none = unnamed_lines(&mut said, &untold);
    let empty = unnamed_lines(&mut said, &far_now("", "QEST-1"));
    assert_eq!(
        (none.len(), empty.len()),
        (1, 1),
        "a record with no sayer written and one whose sayer is empty weren't each said, \
         so one hid the other: {none:?} and {empty:?}"
    );
}

#[test]
fn two_sayers_alike_in_what_a_line_shows_are_each_said() {
    let mut said = HashSet::new();
    let stem = format!("/{}", "a".repeat(OF_MOST + 8));
    let one = unnamed_lines(&mut said, &far_now(&format!("{stem}1"), "QEST-1"));
    let other = unnamed_lines(&mut said, &far_now(&format!("{stem}2"), "QEST-1"));
    assert_eq!(
        (one.len(), other.len()),
        (1, 1),
        "two sayers that differ past what a line shows weren't each said once"
    );
    assert_eq!(
        unnamed_lines(&mut said, &far_now(&format!("{stem}1"), "QEST-2")),
        Vec::<String>::new(),
        "the same sayer naming no session was said a second time"
    );
}

#[test]
fn the_last_sayer_said_is_followed_by_a_line_saying_no_more_will_be() {
    let mut said = HashSet::new();
    for at in 1..UNNAMED_MOST {
        let lines = unnamed_lines(&mut said, &far_now(&format!("/s-{at}"), "QEST-1"));
        assert_eq!(
            lines.len(),
            1,
            "sayer {at} of the first {UNNAMED_MOST} wasn't said in one line: {lines:?}"
        );
    }
    let last = unnamed_lines(&mut said, &far_now("/s-last", "QEST-1"));
    assert_eq!(
        last.get(1).map(String::as_str),
        Some(
            "agents: that's the last such sayer said: 16 are, and any more go unsaid until \
             this daemon starts again"
        ),
        "the last sayer that will be said wasn't followed by a line saying so: {last:?}"
    );
    assert_eq!(
        unnamed_lines(&mut said, &far_now("/s-past", "QEST-1")),
        Vec::<String>::new(),
        "a sayer past the first {UNNAMED_MOST} naming no session was still said"
    );
}
