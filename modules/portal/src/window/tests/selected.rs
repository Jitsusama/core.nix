//! Selecting over a cell and copying what is selected or crossed.

use super::*;

#[test]
fn v_and_capital_v_select_on_the_cell_as_vim_s_visual_mode_and_the_line_says_how_much() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("2k0v");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "1 character"));
    assert_eq!(lit(&opened), [(0, 0)]);
    opened.type_in("e");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "3 characters"));
    assert_eq!(lit(&opened), [(0, 0), (1, 0), (2, 0)]);
    // Onto the next line it's counted in lines, and the first is
    // lit to its end and the square after, as his editor's.
    opened.type_in("j");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "2 lines"), "by lines");
    assert_eq!(lit(&opened).len(), 8 + 3);
    // The other key makes it the other kind where it stands, a
    // search takes its end on, and its own key ends it.
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "2 lines"));
    assert_eq!(lit(&opened).len(), 8 + 11);
    opened.type_in("/five");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "3 lines"));
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "1 of 1"));
    opened.type_in(":noh");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(lit(&opened), vec![], "ended, it's lit still");
    // Escape ends one too, and leaves the keys the window's.
    opened.type_in("vk");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "2 lines"), "begun again");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Nothing of it is left on the line: the counts are first again.
    assert_eq!(sides(&opened.rows()[7]), ("NOR", "W 1"));
    assert_eq!(lit(&opened), vec![], "ended, it's lit still");
    // Return, which gives the cell the keys, is refused while one
    // stands; and the command line takes it away.
    opened.type_in("v");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        opened.window.modes.mode,
        Mode::Normal,
        "Return gave them up"
    );
    assert!(opened.window.modes.selects().is_some(), "Return ended it");
    opened.type_in(":");
    assert_eq!(lit(&opened), vec![], "it stands under the command line");
}

#[test]
fn viw_selects_the_word_under_the_cursor_and_types_the_cell_nothing() {
    let mut opened = opened("printf 'on two  ab.cd  five\\nend'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // `viw` is in his hand: its i waits for the object's key,
    // said nowhere as his editor says no key that waits, and the
    // w goes to no cell.
    opened.type_in("k0wvi");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "1 character"));
    assert_eq!(under(&opened), "", "the i is said waiting");
    opened.type_in("w");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "3 characters"));
    assert_eq!(lit(&opened), [(3, 0), (4, 0), (5, 0)]);
    assert_eq!(
        opened.window.modes.mode,
        Mode::Normal,
        "the cell has the keys"
    );
    // A selection by lines is by letters once it takes a word,
    // and a count before the i takes that many, the blanks
    // between two words one of them.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "1 line"));
    opened.type_in("3iw");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "7 characters"));
    assert_eq!(
        lit(&opened),
        (3..10).map(|column| (column, 0)).collect::<Vec<_>>()
    );
    let before = opened.window.aside.len();
    opened.type_in("y");
    let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
    // "two  ab", as the clipboard is handed it.
    assert!(
        wrote.contains("\u{1b}]52;c;dHdvICBhYg==\u{1b}\\"),
        "{wrote:?}"
    );
    // A key that names no object is said not to be here, both
    // keys, and the selection stands.
    opened.type_in("vis");
    let line = opened.rows().swap_remove(7);
    assert_eq!(at_left(&line), "VIS", "it ended");
    assert_eq!(under(&opened), "i s not here", "the row under the line");
}

#[test]
fn vi_bracket_selects_what_the_brackets_hold_and_one_not_there_leaves_it_be() {
    let mut opened = opened("printf 'run (a \"b\" c) now\\nend'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // From the b, what the round brackets hold, and then with
    // them; the bracket is typed to no cell.
    opened.type_in("k0fbvi(");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "7 characters"));
    assert_eq!(
        lit(&opened),
        (5..12).map(|column| (column, 0)).collect::<Vec<_>>()
    );
    opened.type_in("ab");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "9 characters"));
    assert_eq!(
        opened.window.modes.mode,
        Mode::Normal,
        "the cell has the keys"
    );
    // A quote's are of its line, and take the quotes with a.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("0fbva\"");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "4 characters"));
    assert_eq!(
        lit(&opened),
        (7..11).map(|column| (column, 0)).collect::<Vec<_>>()
    );
    // A selection by lines stays by lines where the screen holds
    // no such bracket, and is by letters once it took one.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.type_in("i[");
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "1 line"));
    opened.type_in("i)");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "7 characters"));
}

#[test]
fn vip_selects_the_paragraph_by_lines_and_asked_too_many_leaves_it_be() {
    let mut opened = opened("printf 'one\\ntwo\\n\\nthree\\nend'; sleep 30");
    opened.until("end");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // From the first line its paragraph is two lines, and the
    // selection is by lines once it's taken; the p is typed to
    // no cell.
    opened.type_in("4kvip");
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "2 lines"));
    assert_eq!(
        opened.window.modes.mode,
        Mode::Normal,
        "the cell has the keys"
    );
    // Over two lines, `ap` goes on over the line that holds
    // nothing and the paragraph after it.
    opened.type_in("ap");
    assert_eq!(sides(&opened.rows()[7]), ("V-L", "5 lines"));
    // Asked more paragraphs than the screen holds, a selection
    // stays what it was, by letters still.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("v9ap");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "1 character"));
}

#[test]
fn y_copies_what_s_selected_to_his_clipboard_and_leaves_it_lit_a_moment() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    // Where Normal first stands is a square past the cell's last
    // letter, the line's break: selected, it holds no letter, and
    // `y` takes the line's end alone, as his editor's does.
    opened.type_in("v");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "0 characters"));
    let before = opened.window.aside.len();
    opened.type_in("y");
    let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
    // A line's end alone, as the clipboard is handed it.
    assert!(wrote.contains("\u{1b}]52;c;Cg==\u{1b}\\"), "{wrote:?}");
    opened.type_in("k0lve");
    assert_eq!(stands(&opened), (4, 1));
    let before = opened.window.aside.len();
    let copied = Instant::now();
    opened.pressed_at(KeyCode::Char('y'), copied);
    // His clipboard is asked of the window's terminal, in OSC 52.
    let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
    // "hree", as the clipboard is handed it.
    assert!(wrote.contains("\u{1b}]52;c;aHJlZQ==\u{1b}\\"), "{wrote:?}");
    // Under three lines nothing is said of it, as his editor says
    // nothing, and the cursor is back where what he copied starts.
    let line = opened.rows().swap_remove(7);
    assert_eq!(sides(&line), ("NOR", "W 1"));
    assert_eq!(line.find("yanked"), None, "a copy of a word is said");
    assert_eq!(stands(&opened), (1, 1), "the cursor isn't at its start");
    // What was copied stays lit for the language's moment.
    assert_eq!(lit(&opened), [(1, 1), (2, 1), (3, 1), (4, 1)]);
    let until = copied + language::yank_flash();
    assert_eq!(opened.window.modes.wakes(), Some(until));
    opened.window.hear(Told::Woke(until)).expect("it hears");
    assert_eq!(lit(&opened), vec![], "it's lit past its moment");
    // By lines each goes with its end, and Ctrl+C copies too.
    opened.type_in("gg02j");
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.type_in("2k");
    let before = opened.window.aside.len();
    opened.press(KeyCode::Char('c'), KeyModifiers::CONTROL);
    let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
    // "one two\nthree four\nfive\n", as the clipboard is handed it.
    let lines = "\u{1b}]52;c;b25lIHR3bwp0aHJlZSBmb3VyCmZpdmUK\u{1b}\\";
    assert!(wrote.contains(lines), "{wrote:?}");
    assert_eq!(under(&opened), "3 lines yanked");
    assert_eq!(lit(&opened).len(), 8 + 11 + 5);
    assert_eq!(
        stands(&opened),
        (0, 0),
        "the cursor isn't on its first line"
    );
    // A key puts it out sooner, and does what it does: v within
    // the moment selects from the cursor, and not what was copied.
    opened.type_in("v");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "1 character"), "v");
    assert_eq!(lit(&opened), [(0, 0)], "v took up what was copied");
}

#[test]
fn y_on_the_break_of_the_screen_s_last_line_copies_nothing_and_says_so() {
    let mut opened = opened("printf '1\\n2\\n3\\n4\\n5\\n6\\nlast'; sleep 30");
    opened.until("last");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The square past the letters of the screen's last line has
    // no line's end after it to take, as the last line of a
    // buffer of his editor's has none: his clipboard is left be.
    opened.type_in("v");
    assert_eq!(sides(&opened.rows()[7]), ("VIS", "0 characters"));
    let before = opened.window.aside.len();
    opened.type_in("y");
    let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
    assert!(
        !wrote.contains("\u{1b}]52;"),
        "nothing was copied: {wrote:?}"
    );
    assert_eq!(under(&opened), "nothing selected to yank");
}

#[test]
fn y_from_normal_copies_an_object_or_lines_with_nothing_selected_and_lights_them_a_moment() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        (caret.column, caret.row)
    };
    let wrote = |opened: &Opened, before: usize| {
        String::from_utf8_lossy(&opened.window.aside[before..]).into_owned()
    };
    opened.type_in("k0ll");
    // Nothing is said of the keys that wait, as his editor says
    // nothing of them, and nothing is selected while they do.
    let before = opened.window.aside.len();
    opened.type_in("yi");
    assert_eq!(under(&opened), "", "y i was said while it waits");
    assert_eq!(lit(&opened), vec![], "y i selected something");
    let copied = Instant::now();
    opened.pressed_at(KeyCode::Char('w'), copied);
    // "three", as the clipboard is handed it, in OSC 52.
    let word = "\u{1b}]52;c;dGhyZWU=\u{1b}\\";
    assert!(
        wrote(&opened, before).contains(word),
        "y i w wrote otherwise"
    );
    // The mode is Normal still, nothing is said of a word, and
    // the cursor is where what he copied starts.
    let line = opened.rows().swap_remove(7);
    assert_eq!(sides(&line), ("NOR", "W 1"));
    assert_eq!(stands(&opened), (0, 1), "the cursor isn't at its start");
    // What was copied is lit for the language's moment.
    assert_eq!(lit(&opened), [(0, 1), (1, 1), (2, 1), (3, 1), (4, 1)]);
    let until = copied + language::yank_flash();
    assert_eq!(opened.window.modes.wakes(), Some(until));
    opened.window.hear(Told::Woke(until)).expect("it hears");
    assert_eq!(lit(&opened), vec![], "it's lit past its moment");
    assert_eq!(sides(&opened.rows()[7]).0, "NOR", "the mode after it");
    // Lines from the cursor's, which stays where it is; of three
    // or more it's said how many, as his editor says it.
    opened.type_in("ggl");
    let before = opened.window.aside.len();
    opened.type_in("3yy");
    // "one two\nthree four\nfive\n", as the clipboard is handed it.
    let lines = "\u{1b}]52;c;b25lIHR3bwp0aHJlZSBmb3VyCmZpdmUK\u{1b}\\";
    assert!(
        wrote(&opened, before).contains(lines),
        "3 y y wrote otherwise"
    );
    assert_eq!(under(&opened), "3 lines yanked");
    assert_eq!(lit(&opened).len(), 8 + 11 + 5);
    assert_eq!(stands(&opened), (1, 0), "y y moved the cursor");
    // Where the screen holds none of what's named, his clipboard
    // is left as it was, which is said, and nothing stays lit.
    let before = opened.window.aside.len();
    opened.type_in("ya\"");
    let after = wrote(&opened, before);
    assert!(
        !after.contains("\u{1b}]52;"),
        "nothing was there: {after:?}"
    );
    assert_eq!(under(&opened), "nothing there to yank");
    assert_eq!(lit(&opened), vec![], "what the last copy lit is lit still");
}

#[test]
fn y_and_a_motion_copies_what_the_key_crosses_and_capital_y_the_lines_selected() {
    let mut opened = opened("printf 'one two\\nthree four\\nfive'; sleep 30");
    opened.until("five");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("k0ll");
    // The keys, what the clipboard is handed after them in OSC 52,
    // where the cursor then stands and how many squares are lit:
    // "ree ", "ree four", "th", and the last two lines whole.
    let copies = [
        ("yw", "cmVlIA==", (2, 1), 4),
        ("Y", "cmVlIGZvdXI=", (2, 1), 8),
        ("y0", "dGg=", (0, 1), 2),
        ("llvjY", "dGhyZWUgZm91cgpmaXZlCg==", (0, 1), 11 + 5),
    ];
    for (keys, copied, stands, squares) in copies {
        let before = opened.window.aside.len();
        opened.type_in(keys);
        let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
        let asked = format!("\u{1b}]52;c;{copied}\u{1b}\\");
        assert!(wrote.contains(&asked), "{keys} wrote {wrote:?}");
        let caret = opened.window.frame().caret.expect("a cursor is shown");
        assert_eq!((caret.column, caret.row), stands, "after {keys}");
        assert_eq!(lit(&opened).len(), squares, "lit after {keys}");
        assert_eq!(sides(&opened.rows()[7]).0, "NOR", "the mode after {keys}");
    }
    // A motion with nowhere to go copies nothing, which is said.
    opened.type_in("gg");
    let before = opened.window.aside.len();
    opened.type_in("yk");
    let wrote = String::from_utf8_lossy(&opened.window.aside[before..]).into_owned();
    assert!(!wrote.contains("\u{1b}]52;"), "y k wrote {wrote:?}");
    assert_eq!(under(&opened), "nothing there to yank");
}

/// A selection the cell drew over is before him once his terminal
/// has taken a frame drawn since, and not while one is only drawn:
/// a key pressed for it until then types nothing.
#[test]
fn a_key_for_a_selection_the_screen_ended_types_once_his_terminal_took_a_frame_of_it() {
    let script = "printf 'one two\\nthree'; read -r go; printf '\\033[2J\\033[Hnew'; sleep 30";
    let mut opened = opened(script);
    opened.until("three");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("v");
    opened.window.joined.write(b"\n".to_vec());
    opened.until("changed under");
    // A frame is drawn, and his terminal is slow to take it.
    opened.window.draw().expect("it draws");
    let long = Instant::now() + Duration::from_secs(9);
    opened.pressed_at(KeyCode::Char('o'), long);
    assert!(in_normal(&opened), "o typed for a frame not yet taken");
    let spent = "o once more \u{b7} the screen changed under what was selected";
    assert_eq!(under(&opened), spent, "o wasn't named beside why");
    // It takes the frame, and he has read it well before the next.
    opened.window.hear(Told::Took(Ok(()))).expect("it hears");
    opened.pressed_at(KeyCode::Char('o'), long + Duration::from_secs(9));
    let mode = &opened.window.modes.mode;
    assert_eq!(*mode, Mode::Cell, "o for what he has seen go didn't type");
}
