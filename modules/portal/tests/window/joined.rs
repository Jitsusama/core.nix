//! What the portal runs in a cell's place, by what the node says
//! of its session: the node's command for one held with no words,
//! and the program that writes a record for one that says it has
//! no screen of pi's.

use super::*;

/// What the portal says to the desktop's shell of the cell he
/// looks at, in the file named for the gate he named as it began,
/// or none where it says he looks at no cell.
fn looked_at(running: &Running) -> Option<String> {
    let said = running.home.0.join("run/portal/shows/GATE01");
    // None is no file: the portal says no look.
    let said = std::fs::read_to_string(said).ok()?;
    said.split(' ').next().map(str::to_owned)
}

/// What a portal opened on the gate, whose session is `session`,
/// told the journal of his look, from its start to his closing
/// it once `drawn` held of its rows: each line's own words.
fn looks_said(session: serde_json::Value, drawn: impl Fn(&[String]) -> bool) -> Vec<String> {
    let gate = cell("GATE01", "\u{3c0} - Gate on a Room - core.nix", "moving");
    let (node, home) = at_home(json!([gate]), session, None);
    let heard = UnixDatagram::bind(home.0.join("run").join(JOURNAL)).expect("a socket to hear on");
    let socket = node.socket.display().to_string();
    let running = started("xterm-kitty", &["--socket", &socket, "gate"], node, home);
    running.until("what it opens on", drawn);
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.type_in(":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(0), "closing it ended it badly");
    // It has ended, so all it said is there, and none is waited for.
    heard
        .set_nonblocking(true)
        .expect("a read that never waits");
    let looks = |entry: &String| entry.starts_with("MESSAGE=says he looks at");
    let said = journalled(&heard).into_iter().filter(looks);
    said.map(|entry| entry.lines().next().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn a_window_opened_on_its_record_says_no_look_of_his_from_its_first_frame_to_its_end() {
    // A cell's screen is said looked at as the window opens, so
    // the journal hears that look taken back as he closes it.
    let screen = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the held cell; cat"]});
    let said = looks_said(screen, |rows| rows[0] == "the held cell");
    let gone = "MESSAGE=says he looks at no cell, the keys here: GATE01 (Gate on a Room)";
    assert_eq!(said, [gone], "the look of a cell's screen");
    // One opened as its record never has a look said, so none is
    // taken back: not at its first frame, before anything is heard.
    let hosted = json!({"host": "h1", "conversation": "c1", "drawsNothing": true});
    let record = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo joined by the node; sleep 30"],
        "presence": {"hosted": hosted}});
    let said = looks_said(record, |rows| {
        rows[24] == "no screen of pi's: its record \u{b7} i opens your line to it"
    });
    assert_eq!(said, [""; 0], "a look said of a cell shown as its record");
}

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
    // A cell's screen is in front of him, and is said looked at.
    assert_eq!(looked_at(&running).as_deref(), Some("GATE01"), "his look");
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
    // Its page writes nothing its session asks him, so no look is
    // said: what it comes to ask rings as from a cell he can't see.
    assert_eq!(looked_at(&running), None, "a look said at its record");
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.until("his line, opened", |rows| {
        mode_named(&rows[23]) == Some("CMD") && rows[24].starts_with(":Say")
    });
}
