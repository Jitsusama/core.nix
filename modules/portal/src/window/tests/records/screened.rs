//! Pi's screen asked for a session that has none, from the window
//! (`:Pi`): which cell the node is asked for, what is asked of no
//! node at all, and what the line and the journal say of how it
//! went.

use std::sync::mpsc;

use super::own::on_its_record;
use super::*;
use crate::node::moved::{Move, Moved};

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
    }
}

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
    let entries = || {
        let all = std::iter::from_fn(|| journal::tests::next(&heard));
        let said: Vec<String> = all
            .filter(|entry| entry.contains("PORTAL_SCREEN="))
            .collect();
        said
    };
    let went = |went: Result<(), &str>| {
        let by = "The Mirror Builds".to_owned();
        let went = went.map_err(str::to_owned);
        Told::Opened(Pointed::Moved(Moved { by, went }))
    };
    // The node handed it on: the session moves once it is free,
    // and the line says what shows it then.
    opened.window.hear(went(Ok(()))).expect("it hears");
    notes(
        &opened,
        &[
            "The Mirror Builds is asked to take pi's screen",
            "it does once free: :restart shows it",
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
    opened.window.hear(went(Err(unheld))).expect("it hears");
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
