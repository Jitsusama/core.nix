//! Pi's screen asked for a session that has none, from the window
//! (`:Pi`): which cell the node is asked for, what is asked of no
//! node at all, what the line and the journal say of how it went
//! and of what the session says of its move after, and the join
//! made in its record's place once it has pi's screen.

use std::os::unix::net::UnixDatagram;
use std::sync::mpsc;

use super::own::{on_its_record, opens_as_its_record};
use super::*;
use crate::node::moved::{Move, Moved, Screen};

/// What the line opens with where the node is asked nothing.
const UNASKED: &str = "nothing asked";

/// The window `on_its_record` gives, with what it sends to be
/// asked of the node kept to read.
fn asking() -> (Opened, mpsc::Receiver<Move>) {
    let (mut opened, _said) = on_its_record();
    let (moves, kept) = mpsc::channel();
    opened.window.beheld.moves = Some(moves);
    (opened, kept)
}

/// What the window sent to be asked, since last read.
fn asked(moved: &mpsc::Receiver<Move>) -> Vec<Move> {
    moved.try_iter().collect()
}

/// The mirror's session to be given pi's screen, called `by`.
fn the_mirror(by: &str) -> Move {
    Move {
        address: "MIRROR".to_owned(),
        by: by.to_owned(),
        session: "s2".to_owned(),
    }
}

/// What the thread that asked says came of the mirror's move.
fn came(went: Result<Screen, &str>) -> Told {
    let (address, by) = ("MIRROR".to_owned(), "The Mirror Builds".to_owned());
    let went = went.map_err(str::to_owned);
    Told::Opened(Pointed::Moved(Moved { address, by, went }))
}

/// The journal's entries of a session's screen, since last read.
fn entries(heard: &UnixDatagram) -> Vec<String> {
    let all = std::iter::from_fn(|| journal::tests::next(heard));
    all.filter(|entry| entry.contains("PORTAL_SCREEN="))
        .collect()
}

/// What the line says first of the mirror on pi's screen.
const HAS: &str = "The Mirror Builds has pi's screen";

#[test]
fn pi_asks_the_node_to_give_a_cell_that_is_its_own_record_pi_s_screen() {
    let (mut opened, moved) = asking();
    let mirror = [the_mirror("The Mirror Builds")];
    let asking = "asking for pi's screen for The Mirror Builds";
    runs(&mut opened, "Pi");
    assert_eq!(asked(&moved), mirror, "over a cell that is its record");
    notes(&opened, &[asking]);
    assert!(opened.window.is_its_record(), "the record went by asking");
    // Under a page of its own session too, which stays shown.
    runs(&mut opened, "Record");
    assert!(opened.window.record_says().is_some(), "no page shown");
    runs(&mut opened, "Pi");
    assert_eq!(asked(&moved), mirror, "under a page of its own");
    notes(&opened, &[asking]);
    assert!(opened.window.record_says().is_some(), ":Pi took the page");
    runs(&mut opened, "q");
    // A cell the node gave no name of is named by its address.
    opened.window.cell.name.clear();
    runs(&mut opened, "Pi");
    assert_eq!(asked(&moved), [the_mirror("MIRROR")], "one with no name");
    notes(&opened, &["asking for pi's screen for MIRROR"]);
    // A thread that has gone says so, and so does none.
    drop(moved);
    let unasked = [UNASKED, "nothing here can ask its node"];
    runs(&mut opened, "Pi");
    notes(&opened, &unasked);
    opened.window.beheld.moves = None;
    runs(&mut opened, "Pi");
    notes(&opened, &unasked);
}

#[test]
fn pi_asks_nothing_for_a_cell_on_pi_s_screen_another_s_record_or_the_window_s_page() {
    let (mut opened, moved) = asking();
    // Another session's record over the cell is not the cell's to
    // be asked for, and the window hasn't read that session's own.
    runs(&mut opened, "Record 1");
    opened.until("all said in s1");
    runs(&mut opened, "Pi");
    assert_eq!(asked(&moved), [], "over another's record");
    notes(&opened, &[UNASKED, "open its session's own cell first"]);
    // What the window told him is no session's.
    runs(&mut opened, "messages");
    opened.until("all said in --notes");
    runs(&mut opened, "Pi");
    assert_eq!(asked(&moved), [], "over the window's own page");
    notes(&opened, &[UNASKED, "these are the ostiole's messages"]);
    runs(&mut opened, "q");
    // A cell joined as its own screen has pi's already, under a
    // page of its own session as with none.
    runs(&mut opened, "b 1");
    opened.hears_joined("GATE01", "echo the gate; sleep 30");
    opened.until("the gate");
    let screened = [UNASKED, "this cell is pi's own screen already"];
    runs(&mut opened, "Pi");
    assert_eq!(asked(&moved), [], "over a cell on its own screen");
    notes(&opened, &screened);
    runs(&mut opened, "Record");
    opened.until("all said in s1");
    runs(&mut opened, "Pi");
    assert_eq!(asked(&moved), [], "under a page of a screened cell");
    notes(&opened, &screened);
}

#[test]
fn what_the_node_made_of_his_asking_for_pi_s_screen_is_said_and_journalled() {
    let (heard, journal, folder) = journal::tests::listening("screen-asked-here");
    let (mut opened, _moved) = asking();
    opened.window.journal = journal;
    let entries = || entries(&heard);
    // The node handed it on: the session moves once it is free,
    // and the line says it is shown here then.
    let asked = came(Ok(Screen::Asked));
    opened.window.hear(asked).expect("it hears");
    notes(
        &opened,
        &[
            "The Mirror Builds is asked to take pi's screen",
            "shown here once it has it",
        ],
    );
    let handed = entries();
    assert_eq!(
        handed.len(),
        1,
        "one entry for an ask handed on: {handed:?}"
    );
    let fields = "\nPRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SCREEN=asked\n";
    assert!(handed[0].contains(fields), "{handed:?}");
    // One the node refused is said in the node's words, and the
    // journal counts it apart.
    let unheld = "no session is held at MIRROR";
    opened.window.hear(came(Err(unheld))).expect("it hears");
    let unasked = format!("couldn't ask The Mirror Builds to take pi's screen: {unheld}");
    notes(&opened, &[&unasked]);
    let refused = entries();
    assert_eq!(
        refused.len(),
        1,
        "one entry for an ask refused: {refused:?}"
    );
    let fields = "\nPRIORITY=4\nSYSLOG_IDENTIFIER=portal\nPORTAL_SCREEN=refused\n";
    assert!(refused[0].contains(fields), "{refused:?}");
    assert!(refused[0].contains(unheld), "why: {refused:?}");
    journal::tests::gone(&folder);
}

#[test]
fn what_a_session_says_of_its_move_is_said_as_it_says_it_and_its_calling_off_journalled() {
    let (heard, journal, folder) = journal::tests::listening("screen-came-here");
    let (mut opened, _moved) = asking();
    opened.window.journal = journal;
    let mut noted = |screen: Screen| {
        opened.window.hear(came(Ok(screen))).expect("it hears");
        opened.window.modes.note.clone().unwrap_or_default()
    };
    // What holds its move is said in the session's words.
    let held = noted(Screen::Waits(Some("a run under way".to_owned())));
    let waits = "The Mirror Builds takes pi's screen once free";
    assert_eq!(held, [waits, "held: a run under way"], "a move held");
    let free = noted(Screen::Waits(None));
    assert_eq!(free, ["The Mirror Builds is taking pi's screen"], "free");
    // A node that holds nothing of it says nothing of its screen.
    let unsaid = noted(Screen::Unsaid);
    let silent = "the node says nothing of The Mirror Builds now";
    let then = "once it has pi's screen, :restart shows it";
    assert_eq!(unsaid, [silent, then], "a node that says nothing");
    assert_eq!(entries(&heard), [""; 0], "nothing settled is journalled");
    // A move called off is said with why, and counted apart.
    let off = noted(Screen::Off("it waited 45 minutes".to_owned()));
    let called = "The Mirror Builds didn't take pi's screen";
    assert_eq!(off, [called, "it waited 45 minutes"], "a move called off");
    let unsaid = noted(Screen::Off(String::new()));
    assert_eq!(unsaid, [called], "one called off with no why");
    let journalled = entries(&heard);
    assert_eq!(journalled.len(), 2, "one entry each: {journalled:?}");
    let fields = "\nPRIORITY=4\nSYSLOG_IDENTIFIER=portal\nPORTAL_SCREEN=off\n";
    assert!(journalled[0].contains(fields), "{journalled:?}");
    assert!(journalled[0].contains("45 minutes"), "why: {journalled:?}");
    assert!(opened.window.is_its_record(), "a word of its move took it");
    assert_eq!(opened.asked(), [""; 0], "the node was asked something");
    journal::tests::gone(&folder);
}

#[test]
fn a_cell_shown_as_its_record_is_joined_where_it_is_once_its_session_has_pi_s_screen() {
    let (heard, journal, folder) = journal::tests::listening("screen-given-here");
    let (mut opened, _moved) = asking();
    opened.window.journal = journal;
    let before = opened.window.before.clone();
    let mode = opened.window.modes.mode.clone();
    opened.asked();
    // The session says it runs on pi's screen: the node is asked
    // how the cell is joined, with no key of his.
    let given = came(Ok(Screen::Given));
    opened.window.hear(given).expect("it hears");
    assert_eq!(opened.asked(), ["join MIRROR"], "what the node is asked");
    notes(&opened, &[HAS, "joining it"]);
    assert_eq!(opened.window.opening, None, "as a cell he asked for");
    assert!(opened.window.is_its_record(), "before the node answered");
    // The node's words join it where its record was: the same
    // cell, the cell before it and whose the keys are unchanged.
    opened.hears_joined("MIRROR", "echo the mirror on pi; sleep 30");
    opened.until("the mirror on pi");
    assert!(!opened.window.is_its_record(), "its record is shown still");
    assert_eq!(opened.window.cell.address, "MIRROR", "the cell shown");
    assert_eq!(opened.window.before, before, "the cell before it");
    assert_eq!(opened.window.modes.mode, mode, "whose the keys are");
    notes(&opened, &[HAS]);
    let journalled = entries(&heard);
    assert_eq!(journalled.len(), 1, "one entry: {journalled:?}");
    let fields = "\nPRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_SCREEN=given\n";
    assert!(journalled[0].contains(fields), "{journalled:?}");
    // Words that come of it again are no answer to that asking.
    assert_eq!(opened.window.recorded.screen, None, "asked for still");
    // Said again of the cell now on pi's screen, nothing is asked.
    let given = came(Ok(Screen::Given));
    opened.window.hear(given).expect("it hears");
    assert_eq!(opened.asked(), [""; 0], "asked of a cell on pi's screen");
    notes(&opened, &[HAS]);
    journal::tests::gone(&folder);
}

#[test]
fn a_join_of_pi_s_screen_the_node_refuses_or_gives_a_record_for_leaves_the_record_shown() {
    let (mut opened, _moved) = asking();
    opened.asked();
    let given = || came(Ok(Screen::Given));
    // The node says nothing joins it: the record stays, and the
    // line says why.
    opened.window.hear(given()).expect("it hears");
    assert_eq!(opened.asked(), ["join MIRROR"], "what the node is asked");
    opened.hears_refused("MIRROR");
    let unjoined = format!("{HAS}, and nothing joined it");
    notes(&opened, &[&unjoined, "MIRROR has nothing to join"]);
    assert!(opened.window.is_its_record(), "a refusal took the record");
    // Words that open its record again join no screen of pi's.
    opened.window.hear(given()).expect("it hears");
    assert_eq!(opened.asked(), ["join MIRROR"], "asked again");
    let join = opened.window.join;
    let record = opens_as_its_record(&opened, "MIRROR");
    opened.window.hear(record).expect("it hears");
    notes(&opened, &[&unjoined, "its node says it has none still"]);
    assert_eq!(opened.window.join, join, "its record was joined again");
    assert!(opened.window.is_its_record(), "the record went");
}

#[test]
fn a_session_given_pi_s_screen_is_only_said_where_its_record_isn_t_the_cell_shown_bare() {
    let (mut opened, _moved) = asking();
    opened.asked();
    let given = || came(Ok(Screen::Given));
    // Under a page of its own the page is his to put away.
    runs(&mut opened, "Record");
    assert!(opened.window.record_says().is_some(), "no page shown");
    opened.window.hear(given()).expect("it hears");
    assert_eq!(opened.asked(), [""; 0], "asked under a page");
    notes(&opened, &[HAS, ":restart shows it"]);
    assert!(
        opened.window.record_says().is_some(),
        "its word took the page"
    );
    runs(&mut opened, "q");
    // While another cell is being opened that one is what he
    // asked for.
    runs(&mut opened, "b 1");
    assert_eq!(opened.asked(), ["join GATE01"], "the gate, asked for");
    opened.window.hear(given()).expect("it hears");
    assert_eq!(opened.asked(), [""; 0], "asked over what he asked for");
    notes(&opened, &[HAS, ":restart shows it"]);
    // With another cell shown, its own opens on pi's screen.
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    opened.window.hear(given()).expect("it hears");
    assert_eq!(opened.asked(), [""; 0], "asked from another cell");
    notes(&opened, &[HAS, "its cell opens on it"]);
    assert_eq!(opened.window.cell.address, "GATE01", "the cell shown");
    // Words that join the mirror with nothing asked of its screen
    // are read as ever: no join is made under another cell.
    let join = opened.window.join;
    opened.hears_joined("MIRROR", "echo the mirror on pi; sleep 30");
    assert_eq!(opened.window.join, join, "a join nobody asked for");
}
