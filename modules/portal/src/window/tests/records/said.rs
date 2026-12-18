//! His line said to the session he reads, from the window: whose it
//! goes to over a cell, its own record, another's and the window's
//! own page, and what the line and the journal say of how it went.

use std::sync::mpsc;

use super::*;
use crate::node::line::{MOST, Say};

/// What the window sent to be said, since last read.
pub(super) fn sent(said: &mpsc::Receiver<Say>) -> Vec<Say> {
    said.try_iter().collect()
}

/// A line of his for the cell at `address`, called `by`.
pub(super) fn say(address: &str, by: &str, words: &str) -> Say {
    let own = str::to_owned;
    Say {
        address: own(address),
        by: own(by),
        words: own(words),
    }
}

/// The window on the gate, the mirror its second buffer, with what
/// it sends to be said kept to read.
fn saying() -> (Opened, mpsc::Receiver<Say>) {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    let (says, said) = mpsc::channel();
    opened.window.beheld.says = Some(says);
    runs(&mut opened, "e MIRROR");
    asked_for_and_shown(&mut opened, "MIRROR");
    runs(&mut opened, "b 1");
    opened.hears_joined("GATE01", "echo the gate; sleep 30");
    opened.until("the gate");
    (opened, said)
}

#[test]
fn say_goes_to_the_session_he_reads_the_cell_shown_or_the_one_whose_record_is() {
    let (mut opened, said) = saying();
    let words = "mend the tide's flake";
    let gate = [say("GATE01", "Gate on a Room", words)];
    let telling = "telling Gate on a Room you said \"mend the tide's flake\"";
    // Over the cell shown it is that cell's session's.
    runs(&mut opened, "Say  mend the tide's flake ");
    assert_eq!(sent(&said), gate, "over the cell shown");
    notes(&opened, &[telling]);
    // Over its own record too, which stays shown.
    records(&mut opened);
    runs(&mut opened, "Say mend the tide's flake");
    assert_eq!(sent(&said), gate, "over its own record");
    notes(&opened, &[telling]);
    let record = "record of Gate on a Room \u{b7} :q goes back";
    assert_eq!(record_said(&opened), record, "the record went");
    // Over another session's record it is that session's, by the
    // cell the node holds for it, and never the cell under it.
    runs(&mut opened, "Record 2");
    opened.until("all said in s2");
    runs(&mut opened, "Say mend the tide's flake");
    let mirror = [say("MIRROR", "The Mirror Builds", words)];
    assert_eq!(sent(&said), mirror, "over another's record");
    notes(
        &opened,
        &["telling The Mirror Builds you said \"mend the tide's flake\""],
    );
    // What the window told him is no session's.
    runs(&mut opened, "messages");
    opened.until("all said in --notes");
    // Words typed over it are told no road, there being none.
    let rest = opened
        .window
        .recording(vec![Does::Send(b"this\n".to_vec())]);
    assert_eq!(rest, [], "what was sent went on");
    notes(
        &opened,
        &["nothing sent", "these are the ostiole's messages"],
    );
    runs(&mut opened, "Say mend the tide's flake");
    assert_eq!(sent(&said), [], "over the window's own page");
    notes(
        &opened,
        &["nothing said", "these are the ostiole's messages"],
    );
}

#[test]
fn keys_that_begin_typing_over_another_s_record_open_his_line_to_its_session() {
    use crate::modes::Mode;
    let (mut opened, said) = saying();
    let line = Mode::Command("Say ".to_owned());
    let mirror = [say("MIRROR", "The Mirror Builds", "mend it")];
    let telling = "telling The Mirror Builds you said \"mend it\"";
    runs(&mut opened, "Record 2");
    opened.until("all said in s2");
    // Each key is read well after the Return before it, which
    // read sooner would be that Return held on, and nobody's.
    let mut at = Instant::now();
    for begins in [KeyCode::Char('i'), KeyCode::Char('a'), KeyCode::Enter] {
        at += Duration::from_secs(5);
        // The key opens his line to the session he reads: the cell
        // under has no keys, and the record stays.
        opened.pressed_at(begins, at);
        assert_eq!(opened.window.modes.mode, line, "after {begins:?}");
        assert!(!opened.window.types_to_the_cell(), "{begins:?} gave keys");
        let stays = opened.window.record_says().is_some();
        assert!(stays, "{begins:?} took the record away");
        // What he types is his line, and Return says it.
        typed_at(&mut opened, "mend it", at);
        assert_eq!(sent(&said), mirror, "what {begins:?} and words said");
        notes(&opened, &[telling]);
        assert!(in_normal(&opened), "the keys after {begins:?} and Return");
    }
    // Escape leaves the line with nothing said, the record shown.
    opened.type_in("i");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(sent(&said), [], "a line left was said");
    assert!(in_normal(&opened), "the keys after Escape");
    let mirrors = "record of The Mirror Builds \u{b7} :q goes back";
    assert_eq!(record_said(&opened), mirrors, "the record after Escape");
    // Over his own cell's record and the window's own page the key
    // gives the cell the keys as ever, and the cell is shown.
    for (page, reads) in [("Record 1", "all said in s1"), ("messages", "--notes")] {
        runs(&mut opened, page);
        opened.until(reads);
        opened.type_in("i");
        assert_eq!(opened.window.modes.mode, Mode::Cell, "i over :{page}");
        assert_eq!(opened.window.record_says(), None, ":{page} stayed");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
    }
}

#[test]
fn a_line_that_can_t_be_said_from_here_says_why_and_where_it_is_typed() {
    let (mut opened, said) = saying();
    // The most letters go whole, and one more goes nowhere.
    let most = "a".repeat(MOST);
    opened.window.says_his_line(&most);
    assert_eq!(sent(&said), [say("GATE01", "Gate on a Room", &most)]);
    opened.window.says_his_line(&format!("{most}b"));
    assert_eq!(sent(&said), [], "a line past the most was said");
    let long = format!("nothing said: {} letters, and {MOST} is the most", MOST + 1);
    notes(&opened, &[&long, "type it in its cell"]);
    // A session the node holds no cell for now is told nothing.
    runs(&mut opened, "Record 2");
    opened.until("all said in s2");
    let gone = json!({"gone": ["cell:MIRROR"]});
    let heard = Told::Node(Heard::Answer(gone));
    opened.window.hear(heard).expect("it hears");
    runs(&mut opened, "Say mend it");
    assert_eq!(sent(&said), [], "a session the node holds no cell for");
    notes(
        &opened,
        &[
            "nothing said",
            "the node holds no cell for The Mirror Builds",
        ],
    );
    // Its own cell under a name the node gave none of is named by
    // its address, and a thread that has gone says so.
    runs(&mut opened, "Record 1");
    opened.until("all said in s1");
    opened.window.cell.name.clear();
    runs(&mut opened, "Say mend it");
    assert_eq!(sent(&said), [say("GATE01", "GATE01", "mend it")]);
    notes(&opened, &["telling GATE01 you said \"mend it\""]);
    drop(said);
    runs(&mut opened, "Say mend it");
    notes(&opened, &["nothing here can say it", "type it in its cell"]);
    opened.window.beheld.says = None;
    runs(&mut opened, "Say mend it");
    notes(&opened, &["nothing here can say it", "type it in its cell"]);
}

#[test]
fn what_the_node_and_its_session_made_of_his_line_is_said_and_journalled_without_his_words() {
    let (heard, journal, folder) = journal::tests::listening("line-said");
    let (mut opened, _said) = saying();
    opened.window.journal = journal;
    let entries = || {
        let all = std::iter::from_fn(|| journal::tests::next(&heard));
        let said: Vec<String> = all.filter(|entry| entry.contains("PORTAL_SAID=")).collect();
        said
    };
    let went = |went: Result<&str, &str>| {
        let by = "Gate on a Room".to_owned();
        let picked = Some("mend the tide's flake".to_owned());
        let went = went.map(str::to_owned).map_err(str::to_owned);
        Told::Opened(Pointed::Typed(answer::Lowered { by, went, picked }))
    };
    let record = |talk: &str, field: &str, said: Value| {
        let mut changed = json!({"key": format!("said:{talk}"), "kind": "said", "id": talk,
            "address": "GATE01", "at": "2026-12-08T11:00:00Z"});
        changed[field] = said;
        Told::Node(Heard::Said(json!({"changed": [changed]})))
    };
    let telling = "telling Gate on a Room you said \"mend the tide's flake\"";
    // The node handed it on: its session is being told, and is
    // said to be told once its record says it took the words up,
    // whenever the turn they began ends.
    opened.window.hear(went(Ok("l-1"))).expect("it hears");
    notes(&opened, &[telling]);
    let handed = entries();
    assert_eq!(
        handed.len(),
        1,
        "one entry for a line handed on: {handed:?}"
    );
    let fields = "\nPORTAL_SAID=handed\nPORTAL_NAME=Gate on a Room\n";
    assert!(handed[0].contains(fields), "{handed:?}");
    assert!(!handed[0].contains("tide"), "his words: {handed:?}");
    let taken_up = record("l-1", "taken_up", json!("2026-12-08T11:00:01Z"));
    opened.window.hear(taken_up).expect("it hears");
    notes(
        &opened,
        &["Gate on a Room is told you said \"mend the tide's flake\""],
    );
    // One its session turned away is said in the session's words,
    // and gives no question of that cell's back to him.
    opened.window.hear(went(Ok("l-2"))).expect("it hears");
    let failed = json!({"at": "2026-12-08T11:00:03Z", "why": "no node vouched for it"});
    opened
        .window
        .hear(record("l-2", "failed", failed))
        .expect("it hears");
    let refused = "Gate on a Room didn't take that you said \"mend the tide's flake\": \
        no node vouched for it";
    notes(&opened, &[refused]);
    assert_eq!(entries().len(), 1, "one entry for the second handed on");
    // One the node refused is said in the node's words, and the
    // journal counts it apart.
    let unseen = "this node didn't see the person's own login say it";
    opened.window.hear(went(Err(unseen))).expect("it hears");
    let untold =
        format!("couldn't tell Gate on a Room you said \"mend the tide's flake\": {unseen}");
    notes(&opened, &[&untold]);
    let refused = entries();
    assert_eq!(
        refused.len(),
        1,
        "one entry for a line refused: {refused:?}"
    );
    let fields = "\nPRIORITY=4\nSYSLOG_IDENTIFIER=portal\nPORTAL_SAID=refused\n";
    assert!(refused[0].contains(fields), "{refused:?}");
    assert!(refused[0].contains(unseen), "why: {refused:?}");
    journal::tests::gone(&folder);
}
