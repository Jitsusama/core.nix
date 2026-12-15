//! A cell shown because a caller at the portal's door asked for it.

use super::super::*;
use crate::door::{self, Came, Code, Refusal};

/// Where a window says what came of an ask from outside.
type Answered = mpsc::Receiver<Result<Came, Refusal>>;

/// A refusal as the window makes one: its code and its words.
fn refused(code: Code, words: &str) -> Result<Came, Refusal> {
    let words = words.to_owned();
    Err(Refusal { code, words })
}

/// Asks the window from outside to show the cell at `address`, as
/// the door does, and gives where it says what came of it.
fn asks_outside(opened: &mut Opened, address: &str) -> Answered {
    asked_outside_at(opened, address, Instant::now())
}

/// Asks it so as a door that heard its caller at `at`.
fn asked_outside_at(opened: &mut Opened, address: &str, at: Instant) -> Answered {
    let (answer, answered) = mpsc::channel();
    let asked = door::Asked {
        address: address.to_owned(),
        by: None,
        at,
        answer,
    };
    let ended = opened.window.hear(Told::Outside(asked)).expect("it hears");
    assert_eq!(ended, None, "an ask from outside ended the window");
    answered
}

#[test]
fn a_cell_asked_for_from_outside_is_shown_with_the_keys_the_window_s_and_says_so() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    // He is typing into the gate as the ask comes, for another cell
    // and by its address as a shell types one.
    opened.gives();
    opened.asked();
    opened.gathers();
    let answered = asks_outside(&mut opened, "mirror");
    let begun = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), begun, "a cell the node holds");
    assert_eq!(opened.asked(), ["join MIRROR"], "what the node was asked");
    let opening = [
        "opening The Mirror Builds",
        "asked from outside",
        "Esc leaves it",
    ];
    notes(&opened, &opening);
    let mode = |opened: &Opened| opened.window.modes.mode.clone();
    assert_eq!(
        mode(&opened),
        Mode::Normal,
        "whose the keys are as it opens"
    );
    // Read by the terminal before the cell came, as what he was
    // typing into the gate was.
    let before = Instant::now();
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    assert_eq!(opened.window.cell.address, "MIRROR", "the cell shown");
    assert!(in_normal(&opened), "the keys aren't the window's over it");
    notes(&opened, &["shown from outside"]);
    // No key of his in this window came to it, so its session is
    // told of no look he saw there.
    assert_eq!(opened.gathers(), 0, "the node was asked what it points at");
    // What he was typing as it came was the gate's: an i among it
    // would give the mirror what follows.
    opened.pressed_at(KeyCode::Char('i'), before);
    assert_eq!(mode(&opened), Mode::Normal, "an i typed as it came");
    // Once he could have read it, i gives it the keys as anywhere.
    let later = Instant::now() + Duration::from_secs(60);
    opened.pressed_at(KeyCode::Char('i'), later);
    assert_eq!(mode(&opened), Mode::Cell, "an i typed once he had read it");
}

#[test]
fn a_cell_the_window_can_t_show_is_refused_from_outside_and_his_typing_is_left() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    opened.gives();
    opened.asked();
    let left = |opened: &Opened, what: &str| {
        assert_eq!(opened.asked(), [""; 0], "{what} asked the node something");
        let modes = &opened.window.modes;
        assert_eq!(modes.mode, Mode::Cell, "{what} took the keys");
        assert_eq!(modes.note, None, "{what} said something on the line");
    };
    let answered = asks_outside(&mut opened, "NOPE01");
    let none = refused(Code::NoCell, "it holds no cell at NOPE01");
    assert_eq!(
        answered.try_recv(),
        Ok(none),
        "a cell the node holds none of"
    );
    left(&opened, "a cell it holds none of");
    // The cell shown already is shown: nothing of his is moved.
    let answered = asks_outside(&mut opened, "GATE01");
    let shown = Ok(Ok(Came::Shown));
    assert_eq!(answered.try_recv(), shown, "the cell shown already");
    left(&opened, "the cell shown already");
    // A caller that gave up before the window answered is told
    // nothing, and the window goes on.
    let (answer, gone) = mpsc::channel();
    drop(gone);
    let asked = door::Asked {
        address: "GATE01".to_owned(),
        by: None,
        at: Instant::now(),
        answer,
    };
    let ended = opened.window.hear(Told::Outside(asked));
    assert_eq!(ended.expect("it hears"), None, "a caller that left");
    // An ask heard only once its caller was told the window didn't
    // answer, as by a window that waited on its node, shows nothing.
    let long = door::PATIENCE + Duration::from_secs(1);
    if let Some(since) = Instant::now().checked_sub(long) {
        let answered = asked_outside_at(&mut opened, "MIRROR", since);
        let late = refused(Code::TooLate, "its window heard too late to answer");
        assert_eq!(answered.try_recv(), Ok(late), "an ask heard late");
        left(&opened, "an ask heard late");
    }
    // What a silent node last said is no word on what cells there are.
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    let answered = asks_outside(&mut opened, "NOPE01");
    let words = "its node isn't answering, and it holds no cell at NOPE01";
    let silent = refused(Code::NodeSilent, words);
    assert_eq!(answered.try_recv(), Ok(silent), "asked of a silent node");
}

#[test]
fn a_cell_asked_for_from_outside_over_a_list_has_the_list_left_for_it() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    // Over the cell shown already, the list is put away and the
    // line says why it went.
    opened.finds();
    assert!(opened.window.sought().is_some(), "no list floated");
    let answered = asks_outside(&mut opened, "GATE01");
    let shown = Ok(Ok(Came::Shown));
    assert_eq!(answered.try_recv(), shown, "the cell under the list");
    assert!(opened.window.sought().is_none(), "the list stayed over it");
    assert!(in_normal(&opened), "the keys aren't the window's");
    notes(&opened, &["shown from outside"]);
    // Over another cell, it is left for that cell as it opens.
    opened.finds();
    opened.asked();
    let answered = asks_outside(&mut opened, "MIRROR");
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "another cell than the list's");
    assert!(
        opened.window.sought().is_none(),
        "the list stayed as it opens"
    );
    assert_eq!(opened.asked(), ["join MIRROR"], "what the node was asked");
}

#[test]
fn what_came_of_an_ask_from_outside_is_journalled_in_a_word_of_three() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    let (heard, journal, folder) = journal::tests::listening("asked-outside");
    opened.window.journal = journal;
    asks_outside(&mut opened, "GATE01");
    asks_outside(&mut opened, "NOPE01");
    // An ask heard late was refused nothing its caller heard of:
    // the caller was told the window didn't answer.
    let long = door::PATIENCE + Duration::from_secs(1);
    let late = Instant::now().checked_sub(long);
    if let Some(since) = late {
        asked_outside_at(&mut opened, "MIRROR", since);
    }
    let entries: Vec<_> = std::iter::from_fn(|| journal::tests::next(&heard)).collect();
    let came = |address: &str| {
        let of_it = format!("PORTAL_ASKED={address}\n");
        let entry = entries.iter().find(|entry| entry.contains(&of_it));
        let entry = entry.unwrap_or_else(|| panic!("no entry of {address}: {entries:?}"));
        let came = |line| str::strip_prefix(line, "PORTAL_ASKED_CAME=");
        entry.lines().find_map(came).unwrap_or_default().to_owned()
    };
    assert_eq!(came("GATE01"), "shown", "the cell shown already");
    assert_eq!(came("NOPE01"), "refused", "a cell it holds none of");
    if late.is_some() {
        assert_eq!(came("MIRROR"), "unanswered", "an ask heard late");
    }
    journal::tests::gone(&folder);
}
