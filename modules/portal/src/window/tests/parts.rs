//! The parts of a cell's screen, the help, and the lists a level in.

use super::*;

/// A shell that writes as a session does: an answer on the plain
/// ground, two rows of a box on a ground of their own, and an
/// answer after them.
const TALKED: &str = "printf 'I looked at it.\\n\\n'; \
    printf '\\033[48;5;236m $ ls \\033[m\\n\\033[48;5;236m src \\033[m\\n'; \
    printf 'It is the key.\\nready\\n'; sleep 30";

/// The rows of the finder's preview, which is under its list in
/// a window of sixty: those from the last that reads as `first`
/// alone.
fn previewed(opened: &Opened, first: &str) -> Vec<String> {
    let rows = floated(opened);
    let from = rows.iter().rposition(|row| row == first);
    rows[from.unwrap_or(rows.len())..].to_vec()
}

#[test]
fn g_o_lists_the_parts_of_the_cell_s_screen_and_return_goes_to_the_one_chosen() {
    let mut opened = opened_in(TALKED, (60, 25));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gO");
    // The keys are the list's from the first, and the choice is
    // on the part he stands in: the cell's cursor is under its
    // last answer.
    let (titled, chosen) = outlined(&opened);
    assert!(titled.ends_with("  3 of 3"), "three parts: {titled}");
    assert_eq!(chosen, "It is the key.");
    let asked = opened.asked();
    assert!(asked.is_empty(), "a part has no session: {asked:?}");
    assert_eq!(previewed(&opened, "It is the key.")[1], "ready");
    // The box between the answers is one row, said as a closed
    // fold is, and its lines are the preview.
    opened.type_in("k");
    assert_eq!(outlined(&opened).1, "+-- 2 lines: $ ls");
    assert_eq!(previewed(&opened, "$ ls")[..2], ["$ ls", "src"]);
    opened.type_in("k");
    assert_eq!(outlined(&opened).1, "I looked at it.");
    // What's typed finds the parts that hold it in any line, and
    // one is shown from the line that does.
    opened.type_in("/SRC");
    let (titled, _) = outlined(&opened);
    assert!(titled.ends_with("  1 of 3"), "one part holds it: {titled}");
    assert_eq!(previewed(&opened, "src")[..2], ["src", ""]);
    let above = floated(&opened).iter().any(|row| row == "$ ls");
    assert!(!above, "the preview begins over the line that holds it");
    // Return puts the list away and goes to that line, the keys
    // the window's still.
    let went = Instant::now();
    opened.returns(went);
    let rows = opened.rows();
    let floats = rows.iter().any(|row| row.contains("Outline"));
    assert!(!floats, "the finder still floats: {rows:#?}");
    assert!(in_normal(&opened), "{:?}", rows[23]);
    let caret = opened.window.frame().caret.expect("a caret");
    assert_eq!((caret.column, caret.row), (1, 3), "the line that holds it");
    // The outline floats again on the part he is in now. `-` goes
    // out to the list that names it, on its row, and Return goes
    // in to it again, on its first part.
    opened.type_in("gO");
    assert_eq!(outlined(&opened).1, "+-- 2 lines: $ ls");
    opened.type_in("-");
    let (_, named) = outlined(&opened);
    assert!(named.starts_with("Outline  "), "{named}");
    assert!(named.ends_with("  3"), "three parts: {named}");
    opened.returns(went + Duration::from_secs(4));
    assert_eq!(outlined(&opened).1, "+-- 2 lines: $ ls");
    opened.returns(went + Duration::from_secs(8));
    let caret = opened.window.frame().caret.expect("a caret");
    assert_eq!((caret.column, caret.row), (1, 2), "the box's first line");
    // An outline closed leaves no list of parts behind it: the
    // finder floated next lists cells.
    opened.type_in("gO");
    opened.type_in("ZZ");
    opened.finds();
    let rows = floated(&opened);
    let titled = rows.iter().find(|row| row.starts_with("Cells  "));
    assert!(titled.is_some(), "the finder lists no cells: {rows:#?}");
}

#[test]
fn help_lists_the_portal_s_keys_under_where_each_works_and_only_reads_them() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let all = crate::help::holds();
    let whole = format!("  {all} of {all}");
    // Each way lists every key, the keys the list's from the
    // first and the choice on the first place keys work in.
    let lists = |opened: &Opened, by: &str| {
        let titled = opened.starting("Keys  ");
        assert!(titled.ends_with(&whole), "{by} lists {titled:?}");
        let place = opened.rested_on();
        assert!(
            place.starts_with("While the cell has the keys  ") && place.ends_with("  6"),
            "{by} rests on {place:?}"
        );
    };
    opened.press(KeyCode::F(1), KeyModifiers::NONE);
    lists(&opened, "F1");
    opened.type_in("ZZ");
    opened.type_in(" ?");
    lists(&opened, "Space ?");
    opened.type_in("ZZ");
    // The command lists them over a list that floats too, in
    // that list's place.
    let went = Instant::now();
    opened.type_in(":Ex");
    opened.returns(went);
    let cells = opened.starting("Cells  ");
    assert!(!cells.is_empty(), "no cells listed: {:#?}", opened.rows());
    opened.type_in(":help");
    opened.returns(went + Duration::from_secs(2));
    lists(&opened, ":help");
    assert_eq!(opened.starting("Cells  "), "", "the cells are listed still");
    // A key is a row under its place, and the preview says where
    // it works and, whole, what it does.
    opened.type_in("j");
    let leaves = "Escape         Take the keys from the cell";
    assert_eq!(opened.rested_on(), leaves);
    // The node's word of its cells moves nothing here: the
    // choice stays on its key.
    let heard = Told::Node(Heard::Answer(json!({"changed": []})));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(opened.rested_on(), leaves, "the node moved the choice");
    let place = "while the cell has the keys";
    assert_eq!(
        previewed(&opened, "Escape")[..4],
        ["Escape", place, "", "Take the keys from the cell"]
    );
    // Return opens nothing and presses no key, which it says,
    // and the list stays.
    opened.returns(went + Duration::from_secs(4));
    let said = under(&opened);
    let read = "nothing to open: Escape is pressed";
    assert!(said.starts_with(read), "{said:?}");
    assert_eq!(opened.rested_on(), leaves, "Return moved the choice");
    // A key is no cell, so dd closes nothing and says so.
    opened.type_in("dd");
    assert_eq!(under(&opened), "no cell on this row to close");
    // What's typed finds keys by what they do, each under the
    // place it works in: the two that close the window.
    opened.type_in("/leaving the cell running");
    let titled = opened.starting("Keys  ");
    assert!(titled.ends_with(&format!("  3 of {all}")), "{titled:?}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let found = opened.rested_on();
    assert!(
        found.starts_with("In Normal  ") && found.ends_with("  2"),
        "{found:?}"
    );
    // What follows the command's name is typed over the list.
    opened.type_in(":h asks whether");
    opened.returns(went + Duration::from_secs(6));
    let titled = opened.starting("Keys  ");
    assert!(titled.ends_with(&format!("  3 of {all}")), "{titled:?}");
    assert_eq!(opened.starting(">"), "> asks whether");
    // `-` goes out to the list that names every list, on the row
    // of the keys, and `:q` closes it, the keys the window's.
    opened.type_in("-");
    let named = opened.rested_on();
    assert!(
        named.starts_with("Keys  ") && named.ends_with(&format!("  {all}")),
        "{named:?}"
    );
    let holds = "every key here, under where it works";
    let said = opened.rows().iter().any(|row| row.contains(holds));
    assert!(
        said,
        "the list isn't said to hold them: {:#?}",
        opened.rows()
    );
    opened.type_in(":q");
    opened.returns(went + Duration::from_secs(8));
    let rows = opened.rows();
    let floats = rows.iter().any(|row| row.contains("Ostiole"));
    assert!(!floats, "the finder still floats: {rows:#?}");
    assert!(in_normal(&opened), "{:?}", rows[23]);
}

#[test]
fn a_bracket_twice_goes_from_part_to_part_of_the_cell_s_screen() {
    let mut opened = opened_in(TALKED, (60, 25));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let stands = |opened: &Opened| {
        let caret = opened.window.frame().caret.expect("a caret");
        (caret.column, caret.row)
    };
    // He's under the last answer: back is its first line, then
    // the box's over it, then the first answer's.
    opened.type_in("[[");
    assert_eq!(stands(&opened), (0, 4), "the answer he's under");
    opened.type_in("[[");
    assert_eq!(stands(&opened), (1, 2), "the box over it");
    opened.type_in("[[");
    assert_eq!(stands(&opened), (0, 0), "the first answer");
    // A count goes that many parts on.
    opened.type_in("2]]");
    assert_eq!(stands(&opened), (0, 4), "two parts on");
    // Past the last part is the screen's last line, where G goes,
    // and back from there is the last part's start.
    opened.type_in("]]");
    let past = stands(&opened);
    opened.type_in("[[");
    assert_eq!(stands(&opened), (0, 4), "back from under every part");
    opened.type_in("G");
    assert_eq!(stands(&opened), past, "past the last part");
    let rows = opened.rows();
    assert!(in_normal(&opened), "{:?}", rows[23]);
}

#[test]
fn z_and_a_fold_s_key_close_and_open_the_boxes_of_the_cell_s_screen_where_they_are() {
    let mut opened = opened_in(TALKED, (60, 25));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Under the last answer he's in no fold, said as Vim says it.
    opened.type_in("zc");
    assert_eq!(under(&opened), "No fold found");
    opened.type_in("zM");
    let closed = ["+-- 2 lines: $ ls", "It is the key.", "ready"];
    assert_eq!(opened.rows()[2..5], closed, "every fold closed");
    // Back two parts he's on the box, which its own keys open,
    // close again and open with every other.
    opened.type_in("[[[[zo");
    let open = [" $ ls", " src", "It is the key."];
    assert_eq!(opened.rows()[2..5], open, "the fold he's on opened");
    opened.type_in("za");
    assert_eq!(opened.rows()[2..5], closed, "the fold he's on turned about");
    let caret = opened.window.frame().caret.expect("a caret");
    assert_eq!((caret.column, caret.row), (0, 2), "not on the fold's row");
    opened.type_in("zR");
    assert_eq!(opened.rows()[2..5], open, "every fold opened");
}

#[test]
fn return_on_a_part_goes_to_where_it_is_once_the_cell_has_drawn_its_screen_again() {
    // A session draws its whole screen again as it goes on,
    // clearing what scrolled off it too: here with three rows
    // more over what it held.
    let script = "stty -echo; printf 'I looked at it.\\n\\n'; \
        printf '\\033[48;5;236m $ ls \\033[m\\n'; printf 'It is the key.\\nready\\n'; \
        read -r go; printf '\\033[2J\\033[H\\033[3J'; printf 'Earlier.\\n\\n'; \
        printf '\\033[48;5;236m $ pwd \\033[m\\n'; printf 'I looked at it.\\n\\n'; \
        printf '\\033[48;5;236m $ ls \\033[m\\n'; printf 'It is the key.\\ndone\\n'; \
        sleep 30";
    let mut opened = opened_in(script, (60, 25));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gO");
    assert_eq!(outlined(&opened).1, "It is the key.");
    opened.told_until("done");
    // The list is as the screen was when he asked for it, and
    // Return reads where the part it names is now.
    opened.returns(Instant::now());
    let rows = opened.rows();
    let caret = opened.window.frame().caret.expect("a caret");
    assert_eq!(rows[usize::from(caret.row)], "It is the key.");
    assert_eq!((caret.column, caret.row), (0, 6), "where it is now");
}

#[test]
fn return_on_a_part_the_cell_has_drawn_over_lists_the_parts_as_they_are_now() {
    let script = "stty -echo; printf 'I looked at it.\\n\\n'; \
        printf '\\033[48;5;236m $ ls \\033[m\\n'; printf 'It is the key.\\nready\\n'; \
        read -r go; printf '\\033[2J\\033[H\\033[3J'; printf 'Begun anew.\\ndone\\n'; \
        sleep 30";
    let mut opened = opened_in(script, (60, 25));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gO");
    assert_eq!(outlined(&opened).1, "It is the key.");
    opened.told_until("done");
    // The part he chose is on the screen no more, so Return goes
    // nowhere: the list stays, of the parts there now, and says
    // why.
    opened.returns(Instant::now());
    let (titled, chosen) = outlined(&opened);
    assert!(titled.ends_with("  1 of 1"), "one part now: {titled}");
    assert_eq!(chosen, "Begun anew.");
    let said = under(&opened);
    assert!(said.contains("the screen changed"), "{said:?}");
    // And Return on what's there now goes to it.
    opened.returns(Instant::now() + Duration::from_secs(4));
    let caret = opened.window.frame().caret.expect("a caret");
    assert_eq!((caret.column, caret.row), (0, 0), "the part that's there");
}

#[test]
fn g_o_in_a_window_with_no_room_for_a_finder_says_so_and_the_next_finder_lists_cells() {
    let mut opened = opened_in(TALKED, (60, 9));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gO");
    let rows = opened.rows();
    assert!(
        names_normal(&rows[7]) && rows[8].contains("no room"),
        "{:?}",
        &rows[7..]
    );
    let grown = Told::Terminal(Event::Resize(60, 25), Instant::now());
    opened.window.hear(grown).expect("it hears");
    opened.type_in(" f");
    let rows = floated(&opened);
    let titled = rows.iter().find(|row| row.starts_with("Cells  "));
    assert!(titled.is_some(), "the finder lists no cells: {rows:#?}");
}

#[test]
fn the_receptors_are_a_list_a_level_in_and_return_on_one_opens_nothing() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    let senses = |opened: &mut Opened, source: &str, state: &str, today: u64| {
        let name = format!("{source}@kestrel");
        let changed = json!({"key": format!("cell:{name}"), "kind": "cell",
            "type": "receptor", "name": name, "machine": "kestrel", "state": state,
            "wanted": 1, "counts": {"hour": 0, "today": today, "addressed": 1}});
        let heard = Told::Node(Heard::Answer(json!({"changed": [changed]})));
        opened.window.hear(heard).expect("it hears");
    };
    senses(&mut opened, "slack", "reading", 12);
    senses(&mut opened, "mail", "failing", 5);
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // A receptor is no row of the list of every cell. Out a level
    // and in to the receptors: the one that fails first, each
    // ending in what it brought in today.
    let cells = opened.starting("Cells  ");
    assert!(cells.ends_with("  2 of 2"), "a receptor is a cell: {cells}");
    opened.type_in("-/rec");
    let went = Instant::now();
    opened.returns(went);
    let titled = opened.starting("Receptors  ");
    assert!(titled.ends_with("  2 of 2"), "two receptors: {titled}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let first = opened.rested_on();
    assert!(
        first.starts_with("mail@kestrel  ") && first.ends_with("  5 today, 1 to you"),
        "the one that fails isn't first, or its counts are off: {first}"
    );
    // Return on a receptor opens nothing and asks the node nothing,
    // which the line says; the list stays as it was.
    opened.asked();
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(
        opened.asked(),
        [""; 0],
        "Return on a receptor asked the node"
    );
    assert_eq!(
        under(&opened),
        "nothing to open: mail@kestrel is a receptor"
    );
    // From the find line Return says the same, until his next key.
    opened.type_in("i");
    opened.returns(went + Duration::from_secs(4));
    let said = |opened: &Opened| under(opened).contains("nothing to open");
    assert!(said(&opened), "Return from the find line said nothing");
    opened.type_in("m");
    assert!(!said(&opened), "the note outlived the next key typed");
    opened.press(KeyCode::Backspace, KeyModifiers::NONE);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let titled = opened.starting("Receptors  ");
    assert!(
        titled.ends_with("  2 of 2"),
        "Return left the list: {titled}"
    );
    // The list follows the node, and the choice its receptor: one
    // that fails now comes before the one chosen, which reads.
    senses(&mut opened, "slack", "failing", 12);
    senses(&mut opened, "mail", "reading", 6);
    let kept = opened.rested_on();
    assert!(
        kept.starts_with("mail@kestrel  ") && kept.ends_with("  6 today, 1 to you"),
        "the choice left its receptor, or its row is stale: {kept}"
    );
    opened.type_in("k");
    let ahead = opened.rested_on();
    assert!(
        ahead.starts_with("slack@kestrel  ") && ahead.ends_with("  12 today, 1 to you"),
        "the one that fails now isn't before it: {ahead}"
    );
    // What's typed narrows them, and - comes out onto their row
    // with what he typed there.
    opened.type_in("/sla");
    let titled = opened.starting("Receptors  ");
    assert!(titled.ends_with("  1 of 2"), "one answers: {titled}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-");
    assert_eq!(opened.starting(">"), "> rec", "his find of the list");
    let left = opened.rested_on();
    assert!(
        left.starts_with("Receptors  ") && left.ends_with("  2"),
        "the choice isn't on the list he came out of: {left}"
    );
}

#[test]
fn a_list_a_level_in_is_narrowed_by_what_s_typed_and_follows_the_node() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let listed = |opened: &Opened, words: &str| {
        let rows = opened.rows();
        rows.iter().any(|row| row.trim().starts_with(words))
    };
    let stands = |opened: &mut Opened, gate: &str, mirror: &str| {
        let gate = json!({"key": "cell:GATE01", "standing": gate});
        let mirror = json!({"key": "cell:MIRROR", "standing": mirror});
        let heard = Told::Node(Heard::Answer(json!({"changed": [gate, mirror]})));
        opened.window.hear(heard).expect("it hears");
    };
    stands(&mut opened, "needs-you", "needs-you");
    // Out a level what's typed narrows the lists by their titles,
    // and Return at the prompt goes in with the keys still the
    // prompt's, so what's typed on narrows the list gone into.
    opened.type_in("-/need");
    assert!(listed(&opened, "Ostiole  "), "{:#?}", opened.rows());
    assert!(!listed(&opened, "Cells  "), "a title that doesn't answer");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert!(listed(&opened, "Needs you  "), "{:#?}", opened.rows());
    assert!(
        listed(&opened, "W The Mirror Builds"),
        "{:#?}",
        opened.rows()
    );
    assert!(listed(&opened, "W Gate on a Room"), "{:#?}", opened.rows());
    assert_eq!(opened.window.modes.mode, Mode::Find(String::new()));
    opened.type_in("gat");
    assert!(listed(&opened, "W Gate on a Room"), "{:#?}", opened.rows());
    assert!(
        !listed(&opened, "W The Mirror"),
        "a cell that doesn't answer"
    );
    opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Neither needs him any longer: the list has nothing in it,
    // and says so in its own words.
    stands(&mut opened, "moving", "quiet");
    assert!(listed(&opened, "no cell needs you"), "{:#?}", opened.rows());
    // Out and in again is every cell, as the finder first
    // floated.
    opened.type_in("-");
    let caret = opened.window.frame().caret.expect("a caret");
    let left = opened.rows()[usize::from(caret.row)].trim().to_owned();
    assert!(
        left.starts_with("Needs you  ") && left.ends_with("  0"),
        "the choice left it, or it counts cells that have gone: {left}"
    );
    assert!(
        listed(&opened, "> need"),
        "his find didn't come out with him"
    );
    opened.type_in("/");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gg");
    opened.asked();
    opened.returns(Instant::now() + Duration::from_secs(2));
    assert!(listed(&opened, "Cells  "), "{:#?}", opened.rows());
    assert_eq!(opened.asked(), ["look GATE01"]);
}

#[test]
fn return_on_the_cell_already_here_leaves_him_in_normal_where_he_stood() {
    let mut opened = opened_in(
        "seq 40; echo ready; read -r word; echo got $word; sleep 30",
        (60, 15),
    );
    opened.until("ready");
    opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
    let back = opened.window.joined.back();
    assert_ne!(back, 0, "nothing was scrolled back");
    opened.type_in(" f");
    opened.type_in("gate");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    // Nothing was opened, so nothing moves: the list goes, and
    // the keys are the window's as they are over any cell shown.
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    assert_eq!(
        opened.window.joined.back(),
        back,
        "the view moved under a list that opened nothing"
    );
    let line = &opened.rows()[13];
    assert!(names_normal(line), "the line doesn't say Normal: {line:?}");
    // The cell has the keys once he asks, at its newest.
    opened.gives();
    assert_eq!(opened.window.joined.back(), 0, "i left the view back");
    opened.type_in("x");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("got x");
}
