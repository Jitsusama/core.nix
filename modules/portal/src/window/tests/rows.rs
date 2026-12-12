//! Rows of a list selected and copied.

use super::*;

/// A window whose finder lists the mirror, the gate and the rooms,
/// the keys the list's and the choice on its first row, the
/// mirror's, with the row of the window that row is on.
fn over_three_cells() -> (Opened, u16) {
    over_three_cells_in(60)
}

/// What the window's terminal was handed since it held `before`
/// bytes: his clipboard is asked of it there, in OSC 52.
fn handed_since(opened: &Opened, before: usize) -> String {
    String::from_utf8_lossy(&opened.window.aside[before..]).into_owned()
}

/// His clipboard handed the gate's row and the rooms', the last
/// two of three cells, as they read:
/// "Gate on a Room  GATE01\nRooms Link to Rooms  ROOMS1\n".
const LAST_TWO: &str = "\u{1b}]52;c;R2F0ZSBvbiBhIFJvb20gIEdBVEUwMQpSb29tcyBMaW5rIHRv\
    IFJvb21zICBST09NUzEK\u{1b}\\";

#[test]
fn rows_selected_stay_the_rows_he_chose_as_the_node_lays_the_list_again() {
    let (mut opened, top) = over_three_cells();
    opened.type_in("j");
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.type_in("j");
    assert_eq!(rows_looking(&opened, top, Looks::INVERSE), [1, 2]);
    // A cell that comes to need him is listed above them, with no
    // key of his, and the rows he chose are the ones still lit.
    let keys = turned("KEYS02", "Keys for Rooms", "needs-you", 11);
    node_says(&mut opened, &[keys]);
    let listed = opened.rows().join("\n");
    assert!(listed.contains("Keys for Rooms"), "no fourth: {listed}");
    assert_eq!(rows_looking(&opened, top, Looks::INVERSE), [2, 3]);
    assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
    // And y copies those two, not the rows now where they stood.
    let before = opened.window.aside.len();
    opened.type_in("y");
    let wrote = handed_since(&opened, before);
    assert!(wrote.contains(LAST_TWO), "not the rows chosen: {wrote:?}");
    assert!(opened.rested_on().contains("Gate on a Room"), "it moved");
}

#[test]
fn g_v_selects_again_the_rows_last_selected_from_where_they_began_to_where_they_ended() {
    let (mut opened, top) = over_three_cells_in(160);
    let lit = |opened: &Opened| rows_looking(opened, top, Looks::INVERSE);
    // With no rows selected yet in this finder the line says so,
    // and the keys are the list's still, with none selected.
    opened.type_in("gv");
    assert_eq!(under(&opened), "no rows selected here yet");
    assert_eq!(lit(&opened), [0]);
    // Rows selected from the gate's down to the rooms' and let go.
    opened.type_in("j");
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.type_in("j");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gg");
    assert_eq!(lit(&opened), [0]);
    // g v selects them again, the choice on the row it ended on.
    opened.type_in("gv");
    assert_eq!(lit(&opened), [1, 2]);
    assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
    assert!(opened.rested_on().contains("Rooms Link"), "not its end");
    // y copies them and leaves the choice on the first, and g v
    // then ends where the selection did all the same.
    opened.type_in("y");
    assert_eq!(sides(&opened.rows()[23]).0, "NOR", "y left rows selected");
    assert!(
        opened.rested_on().contains("Gate on a Room"),
        "not the first"
    );
    opened.type_in("gv");
    assert_eq!(lit(&opened), [1, 2]);
    assert!(opened.rested_on().contains("Rooms Link"), "not its end");
    // The choice moved takes the selection's end with it, above
    // the row it began on too, and that is then the last.
    opened.type_in("kk");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("Ggv");
    assert_eq!(lit(&opened), [0, 1]);
    assert!(
        opened.rested_on().contains("The Mirror Builds"),
        "not its end"
    );
    opened.type_in("jj");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // A cell that comes to need him is listed above the gate's
    // row and the rooms', and g v selects from the row he began
    // on to the one he ended on, not the rows where those stood.
    let keys = turned("KEYS02", "Keys for Rooms", "needs-you", 11);
    node_says(&mut opened, &[keys]);
    opened.type_in("gggv");
    assert_eq!(lit(&opened), [2, 3]);
    assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
    assert!(opened.rested_on().contains("Rooms Link"), "not the row");
    // Over rows selected the pair is no key, and they stay.
    opened.type_in("gv");
    assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
    assert_eq!(under(&opened), "g v not here", "the row under the line");
    assert_eq!(lit(&opened), [2, 3]);
    // The list of the portal's keys is another list, and so is a
    // finder floated again: neither has rows selected before.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(":help");
    opened.returns(Instant::now());
    opened.type_in("gv");
    assert_eq!(under(&opened), "no rows selected here yet");
    opened.type_in("Vj");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("ZZ");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gv");
    assert_eq!(under(&opened), "no rows selected here yet");
}

#[test]
fn rows_of_the_finder_s_list_are_copied_as_they_read_and_lit_a_moment() {
    let (mut opened, top) = over_three_cells();
    let first = opened.rested_on();
    let looking = |opened: &Opened, look: Looks| rows_looking(opened, top, look);
    // y y hands his clipboard the chosen row as it reads, its
    // name and the address it ends in, with a line's end.
    let before = opened.window.aside.len();
    opened.type_in("y");
    let copied = Instant::now();
    opened.pressed_at(KeyCode::Char('y'), copied);
    // "The Mirror Builds  MIRROR\n", as the clipboard is handed it.
    let mirror = "\u{1b}]52;c;VGhlIE1pcnJvciBCdWlsZHMgIE1JUlJPUgo=\u{1b}\\";
    let wrote = handed_since(&opened, before);
    assert!(wrote.contains(mirror), "not the mirror's row: {wrote:?}");
    let line = opened.rows().swap_remove(23);
    assert_eq!(line.find("yanked"), None, "a copy of one row is said");
    // It's lit for the language's moment, dimmed where no theme
    // colours the chosen row, and no longer.
    assert_eq!(looking(&opened, Looks::DIM), [0]);
    let until = copied + language::yank_flash();
    assert_eq!(opened.window.modes.wakes(), Some(until));
    opened.window.hear(Told::Woke(until)).expect("it hears");
    assert_eq!(
        looking(&opened, Looks::DIM),
        [0u16; 0],
        "lit past its moment"
    );
    // V selects from the chosen row, the keys that move the choice
    // taking its end on, and the line says how much as it says of
    // lines selected on a cell.
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    assert_eq!(sides(&opened.rows()[23]), ("V-L", "1 line"));
    opened.type_in("jj");
    assert_eq!(sides(&opened.rows()[23]), ("V-L", "3 lines"));
    assert_eq!(looking(&opened, Looks::INVERSE), [0, 1, 2]);
    // y copies them, each with its end, says how many past two as
    // his editor does, and leaves the choice on the first of them.
    let before = opened.window.aside.len();
    opened.type_in("y");
    let all = "\u{1b}]52;c;VGhlIE1pcnJvciBCdWlsZHMgIE1JUlJPUgpHYXRlIG9uIGEgUm9vbSAgR0FURTAx\
        ClJvb21zIExpbmsgdG8gUm9vbXMgIFJPT01TMQo=\u{1b}\\";
    let wrote = handed_since(&opened, before);
    assert!(wrote.contains(all), "not the three rows: {wrote:?}");
    let line = opened.rows().swap_remove(23);
    assert_eq!(
        (at_left(&line), under(&opened).as_str()),
        ("NOR", "3 lines yanked")
    );
    assert_eq!(opened.rested_on(), first, "the choice isn't on the first");
    assert_eq!(looking(&opened, Looks::DIM), [0, 1, 2]);
    // A key puts the light out, and a selection Escape ends
    // leaves the chosen row alone lit and copies nothing.
    opened.type_in("j");
    assert_eq!(looking(&opened, Looks::DIM), [0u16; 0], "lit past a key");
    // It begins where the choice is, wherever that is by then.
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.type_in("j");
    assert_eq!(sides(&opened.rows()[23]), ("V-L", "2 lines"));
    assert_eq!(looking(&opened, Looks::INVERSE), [1, 2]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(looking(&opened, Looks::INVERSE), [2]);
    assert_eq!(at_left(&opened.rows()[23]), "NOR", "selecting still");
}

#[test]
fn a_count_of_rows_past_the_list_s_end_copies_those_it_has_and_no_row_copies_none() {
    let (mut opened, top) = over_three_cells();
    // A count past the list's end copies as many rows as it has,
    // and two are too few to say how many, as in his editor.
    opened.type_in("j");
    let before = opened.window.aside.len();
    opened.type_in("9yy");
    let rest = LAST_TWO;
    let wrote = handed_since(&opened, before);
    assert!(wrote.contains(rest), "not the last two rows: {wrote:?}");
    assert_eq!(rows_looking(&opened, top, Looks::DIM), [1, 2]);
    let line = opened.rows().swap_remove(23);
    assert_eq!(line.find("yanked"), None, "a copy of two rows is said");
    assert!(opened.rested_on().contains("Gate on a Room"), "it moved");
    // A selection taken upward holds the rows one taken down
    // would, and leaves the choice on the first of them.
    opened.type_in("j");
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.type_in("k");
    assert_eq!(rows_looking(&opened, top, Looks::INVERSE), [1, 2]);
    let before = opened.window.aside.len();
    opened.type_in("y");
    let wrote = handed_since(&opened, before);
    assert!(wrote.contains(rest), "not the same two rows: {wrote:?}");
    assert!(
        opened.rested_on().contains("Gate on a Room"),
        "not on its first"
    );
    // A list with no row has none to copy, and says so.
    opened.type_in("izzzz");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let before = opened.window.aside.len();
    opened.type_in("yy");
    let nothing = handed_since(&opened, before);
    assert!(!nothing.contains("\u{1b}]52;"), "copied: {nothing:?}");
    assert_eq!(under(&opened), "no row to yank");
}
