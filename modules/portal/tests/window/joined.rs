//! What the portal runs in a cell's place, by what the node says
//! of its session: the node's command for one held with no words,
//! and the program that writes a record for one that says it has
//! no screen of pi's.

use super::*;

#[test]
fn a_session_held_here_with_no_words_is_joined_through_the_node_it_was_read_from() {
    let running = opened(json!({"key": "session:id-GATE01", "held": "h1", "here": true}));
    let joined = [
        "--socket",
        "--realm",
        "harbour",
        "attach",
        "h1",
        "the socket it was given",
    ];
    running.until("the words the portal built, run", |rows| {
        rows.iter()
            .map(String::as_str)
            .take(joined.len())
            .eq(joined)
    });
}

#[test]
fn a_session_that_says_it_has_no_screen_of_pi_s_is_opened_as_its_record() {
    // Its node gives words to join it, which would show a screen
    // that says so: none is run.
    let hosted = json!({"host": "h1", "conversation": "c1", "drawsNothing": true});
    let words = json!(["sh", "-c", "echo joined by the node; sleep 30"]);
    let running = opened(
        json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": words, "presence": {"hosted": hosted}}),
    );
    // The program beside the portal's own writes the page. The node
    // standing in says none of the session's talk, so the page says
    // that, in the program's words.
    let reads = |rows: &[String]| rows.iter().any(|row| row.contains("this session's record"));
    let rows = running.until("the record's page", reads);
    let joined = rows.iter().any(|row| row.contains("joined by the node"));
    assert!(!joined, "the node's words were run: {rows:#?}");
    // The row under the line says what he reads, and a key that
    // begins typing opens his line to the session.
    running.until("what the cell is, under the line", |rows| {
        rows[24] == "no screen of pi's: its record \u{b7} i opens your line to it"
    });
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.until("his line, opened", |rows| {
        mode_named(&rows[23]) == Some("CMD") && rows[24].starts_with(":Say")
    });
}
