//! A list that follows the node, and the window as it opens on a cell.

use super::*;

mod outside;
mod said;
mod serving;

#[test]
fn a_list_keeps_the_order_it_floated_in_as_cells_take_turns_until_he_types() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let hears = |opened: &mut Opened, cells: Value| {
        let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
        opened.window.hear(heard).expect("it hears");
    };
    let both = json!([
        turned("GATE01", "Gate on a Room", "moving", 10),
        turned("ROOMS1", "Rooms Link to Rooms", "moving", 20),
    ]);
    hears(&mut opened, both);
    opened.finds();
    let listed = |opened: &Opened| -> Vec<String> {
        let rows = opened.rows();
        // A cell that needs him has the theme's mark before it.
        let unmarked = |row: &String| row.trim().trim_start_matches("W ").to_owned();
        let named = |row: &String| unmarked(row).chars().take(5).collect();
        rows[5..8].iter().map(named).collect()
    };
    // The mirror needs him; of the two moving, the rooms' turn was
    // the later, which isn't how their names would place them.
    let floated = ["The M", "Rooms", "Gate "];
    assert_eq!(listed(&opened), floated);
    let later = json!([turned("GATE01", "Gate on a Room", "moving", 30)]);
    hears(&mut opened, later);
    assert_eq!(listed(&opened), floated, "a turn moved the list under him");
    opened.press(KeyCode::Down, KeyModifiers::NONE);
    assert_eq!(
        listed(&opened),
        floated,
        "moving along the list laid it anew"
    );
    // Nor do the list's own keys lay it anew: the row he counted
    // to is the cell Return then opens.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    for keys in ["n", "N", "2G", "1gg"] {
        opened.type_in(keys);
        assert_eq!(listed(&opened), floated, "{keys} laid the list anew");
    }
    for pages in ['d', 'f', 'b', 'u'] {
        opened.press(KeyCode::Char(pages), KeyModifiers::CONTROL);
        assert_eq!(listed(&opened), floated, "Ctrl+{pages} laid it anew");
    }
    // Typed into, it is laid by the turns taken since.
    opened.type_in("i");
    opened.press(KeyCode::Char('o'), KeyModifiers::NONE);
    assert_eq!(listed(&opened), ["The M", "Gate ", "Rooms"]);
    // And a list floated again is laid as the cells now stand.
    opened.closes_the_finder();
    let again = json!([turned("ROOMS1", "Rooms Link to Rooms", "moving", 40)]);
    hears(&mut opened, again);
    opened.finds();
    assert_eq!(listed(&opened), floated);
}

#[test]
fn a_row_says_how_long_ago_its_cell_took_a_turn_as_of_now_where_it_floated() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    let hears = |opened: &mut Opened, cells: Value| {
        let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
        opened.window.hear(heard).expect("it hears");
    };
    // A cell as the node says one that took a turn at a time of
    // the day the window under test reads its clock on.
    let turned_at = |address: &str, name: &str, time: &str| {
        let mut said = says(address, name, "moving");
        said["usage"] = json!({"last_turn": format!("2026-12-08T{time}.000Z")});
        said
    };
    let both = json!([
        turned_at("GATE01", "Gate on a Room", "11:40:00"),
        turned_at("ROOMS1", "Rooms Link to Rooms", "08:30:00"),
    ]);
    hears(&mut opened, both);
    opened.finds();
    let row = |opened: &Opened, name: &str| -> (usize, String) {
        let rows = opened.rows();
        let at = rows.iter().position(|row| row.contains(name));
        let at = at.unwrap_or_else(|| panic!("no row names {name}: {rows:?}"));
        (at, rows[at].trim_end().to_owned())
    };
    let (gate, said) = row(&opened, "Gate on a Room");
    assert!(said.ends_with("  20 min  GATE01"), "{said:?}");
    let (rooms, said) = row(&opened, "Rooms Link");
    assert!(said.ends_with("  3 h  ROOMS1"), "{said:?}");
    assert_eq!(rooms, gate + 1, "the newer turn isn't the row above");
    // The rooms take a turn while the list floats: their row stays
    // where it is, and says the turn they took.
    let later = json!([turned_at("ROOMS1", "Rooms Link to Rooms", "11:58:00")]);
    hears(&mut opened, later);
    let (stayed, said) = row(&opened, "Rooms Link");
    assert!(said.ends_with("  2 min  ROOMS1"), "{said:?}");
    assert_eq!(stayed, rooms, "a turn moved the row under him");
}

#[test]
fn next_goes_round_the_cells_that_need_him_by_name_whatever_turns_they_take() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let hears = |opened: &mut Opened, cells: Value| {
        let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
        opened.window.hear(heard).expect("it hears");
    };
    // By the turns they took the mirror would come before the
    // lanes; by name the lanes are next after the gate, shown.
    let named = [
        ("NEARBY", "Lanes Are Woven"),
        ("MIRROR", "The Mirror Builds"),
        ("UNSAID", "A Cell That Said No Turn"),
        ("NEARBY", "Lanes Are Woven"),
    ];
    let cells = json!([
        turned("GATE01", "Gate on a Room", "moving", 50),
        turned("MIRROR", "The Mirror Builds", "needs-you", 30),
        turned("NEARBY", "Lanes Are Woven", "needs-you", 20),
        says("UNSAID", "A Cell That Said No Turn", "needs-you"),
    ]);
    hears(&mut opened, cells);
    for (minute, (next, name)) in (51..).zip(named) {
        opened.leads('n');
        assert_eq!(opened.asked(), [format!("join {next}")]);
        let script = format!("echo at {next}; sleep 30");
        opened.hears_joined(next, &script);
        opened.until(&format!("at {next}"));
        // He answers the cell shown, which is then the one whose
        // turn was last and needs him still: an order by turns
        // would start over from it and never reach the third.
        hears(
            &mut opened,
            json!([turned(next, name, "needs-you", minute)]),
        );
    }
}

#[test]
fn the_choice_s_session_is_shown_under_the_list_once_the_node_says_it() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    opened.finds();
    let seen = json!({"presence": {"strip": {"now": {"text": "Polishing the glass"}}}});
    let answered = Answered::Seen("s2".to_owned(), Some(seen));
    opened.window.hear(Told::Reach(answered)).expect("it hears");
    let rows = opened.rows();
    assert!(
        rows.iter()
            .any(|row| row.trim() == "now       Polishing the glass"),
        "the chosen cell's line isn't shown: {rows:#?}"
    );
    // The choice moves on, and the cell it left is shown no more.
    opened.press(KeyCode::Down, KeyModifiers::NONE);
    let rows = opened.rows();
    assert!(
        !rows.iter().any(|row| row.contains("Polishing the glass")),
        "one cell's line is shown beside another: {rows:#?}"
    );
}

#[test]
fn a_window_too_small_to_float_a_finder_says_so_and_stays_in_normal() {
    let mut opened = opened_in("echo ready; sleep 30", (100, 9));
    opened.until("ready");
    opened.finds();
    let rows = opened.rows();
    let small = "no room to find \u{b7} the window is too small";
    assert!(names_normal(&rows[7]) && rows[8] == small, "{rows:?}");
    // A window too narrow for all of that still says the first.
    let mut narrow = opened_in("echo ready; sleep 30", (33, 25));
    narrow.until("ready");
    narrow.finds();
    let rows = narrow.rows();
    assert!(
        names_normal(&rows[23]) && rows[24] == "no room to find",
        "{rows:?}"
    );
}

#[test]
fn the_cell_has_every_row_but_the_last_which_is_the_portal_s_line() {
    let mut opened = opened("stty size; sleep 30");
    let (rows, _) = opened.until("7 60");
    assert_eq!(rows[0], "7 60", "the cell wasn't given all but two rows");
    // It opens with the keys the window's, and the line opens
    // with Normal in the three capitals of every mode.
    assert_eq!(rows[7], format!("NOR{}W 1", " ".repeat(54)));
    opened.gives();
    assert_eq!(opened.rows()[7], format!("INS{}W 1", " ".repeat(54)));
}

#[test]
fn a_cell_named_anew_is_known_by_that_name_and_the_line_names_no_cell() {
    // The name is the node's record of the cell, taken again at
    // each thing the node says: a session named anew is known so
    // to a window still open on it, whose line never names it.
    let mut opened = opened("echo ready; sleep 30");
    opened.until("ready");
    let renamed = json!({"key": "cell:GATE01", "title": "π - Gate Rebuilt - core.nix"});
    let heard = Told::Node(Heard::Answer(json!({"changed": [renamed]})));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(opened.window.cell.name, "Gate Rebuilt", "the old name");
    assert_eq!(opened.rows()[7], format!("NOR{}W 1", " ".repeat(54)));
}

#[test]
fn what_s_typed_goes_to_the_cell_and_its_cursor_is_the_window_s() {
    let mut opened = opened("read word; echo got-$word; sleep 30");
    opened.gives();
    for letter in "this".chars() {
        opened.press(KeyCode::Char(letter), KeyModifiers::NONE);
    }
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.until("got-this");
    let at = |opened: &mut Opened| {
        let caret = opened.window.frame().caret;
        let caret = caret.expect("the cell shows a cursor");
        (caret.column, caret.row)
    };
    // The line's end may come in a read after its words, so the
    // cursor is read once the cell has said that too.
    let started = Timed::start();
    while at(&mut opened) != (0, 2) && started.within(PATIENCE) {
        opened.hears_for(Duration::from_millis(100));
    }
    assert_eq!(at(&mut opened), (0, 2), "where the cell's cursor is");
}

#[test]
fn a_cell_that_moves_is_said_on_the_line_as_the_node_says_it() {
    let mut opened = opened("sleep 30");
    opened.gives();
    let change = json!({"changed": [
        {"key": "cell:GATE01", "standing": "needs-you"},
    ]});
    opened
        .window
        .hear(Told::Node(Heard::Answer(change)))
        .expect("it hears");
    // Neither says since when, so by name the gate is first.
    opened.waits(&[]);
    // The line counts every cell that needs him, the shown one
    // among them, whoever has the keys.
    let (rows, _) = opened.until("  W 2");
    assert_eq!(rows[7], format!("INS{}W 2", " ".repeat(54)));
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(opened.rows()[7], format!("NOR{}W 2", " ".repeat(54)));
    opened
        .window
        .hear(Told::Node(Heard::Silent))
        .expect("it hears");
    opened.until("the node isn't answering");
    // A node that answers again says every cell whole, and the
    // counts are now's once more.
    let whole = json!({"records": [
        {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
            "title": "π - Gate on a Room - core.nix", "id": "s1", "standing": "quiet"},
    ]});
    opened
        .window
        .hear(Told::Node(Heard::Answer(whole)))
        .expect("it hears");
    assert_eq!(opened.window.cell.standing, Standing::Quiet);
    assert_eq!(opened.rows()[7], "NOR", "a count last heard is still said");
}

#[test]
fn a_cell_the_node_no_longer_holds_stands_as_nothing_it_last_said() {
    let mut opened = opened("sleep 30");
    opened.gives();
    for change in [
        json!({"changed": [{"key": "cell:GATE01", "standing": "needs-you"}]}),
        json!({"gone": ["cell:GATE01"]}),
    ] {
        opened
            .window
            .hear(Told::Node(Heard::Answer(change)))
            .expect("it hears");
    }
    assert_eq!(opened.window.cell.standing, Standing::Unsaid);
    assert_eq!(
        opened.window.frame().row_text(7),
        format!("INS{}W 1", " ".repeat(54)),
        "the cell that went is still counted, or the one elsewhere isn't"
    );
}

#[test]
fn a_window_of_one_row_is_all_the_cell_s() {
    let held = held("moving");
    let (tell, _told) = mpsc::channel();
    let opens = Opens {
        cell: cells::at(&held, "GATE01").expect("it's held"),
        words: ["sh".to_owned(), "-c".to_owned(), "sleep 30".to_owned()].to_vec(),
        held,
        theme: Theme::of(&[], &[]),
        reach: nowhere(),
        came: Came::Named,
        shut: Vec::new(),
        tells: true,
        waits: Some((Waits::new(), Vec::new())),
        last: Last::default(),
        shows: Shows::default(),
        seen: Seen::default(),
        logs: None,
    };
    let outs = (Vec::new(), Vec::new());
    let mut window = Window::open(outs, opens, (60, 1), (0, 0), tell).expect("a shell joins");
    assert_eq!(window.joined.size().rows, 1, "the cell was given no row");
    let frame = window.frame();
    assert_eq!(frame.rows, 1);
    assert_eq!(frame.row_text(0), "", "the portal's line took the only row");
    // So is one of two: the line and the row under it are drawn
    // together or not at all.
    let taller = Told::Terminal(Event::Resize(60, 2), Instant::now());
    window.hear(taller).expect("it hears");
    assert_eq!(window.joined.size().rows, 1, "the cell was given no row");
    let frame = window.frame();
    let rows = [frame.row_text(0), frame.row_text(1)];
    assert_eq!(rows, ["", ""], "the portal's line took a row of two");
}

#[test]
fn a_window_on_the_first_cell_listed_has_the_finder_over_it_with_that_cell_chosen() {
    let mut opened = came_in("sleep 30", (60, 15), Came::Listed);
    assert_eq!(opened.window.modes.mode, Mode::Find(String::new()));
    let rows = opened.rows();
    // Both cells the node holds are listed, though nothing was typed
    // to list them by.
    assert!(
        rows.iter().any(|row| {
            let row = row.trim();
            row.starts_with("Cells ") && row.ends_with("2 of 2")
        }),
        "no finder lists the cells over the one opened: {rows:?}"
    );
    // The mirror needs him and so is listed first, but the gate is
    // the cell under the float, as it is where the mirror couldn't
    // be joined: Return there puts the list away over the cell he
    // is looking at, the keys the window's still, and asks the
    // node for no other: only that no session be watched, the
    // finder gone.
    opened.returns(Instant::now() + Duration::from_secs(60));
    assert_eq!(
        opened.asked(),
        ["look away"],
        "the finder's choice wasn't on the cell it floats over"
    );
    assert_eq!(opened.window.modes.mode, Mode::Normal);
}

#[test]
fn a_window_too_small_for_the_finder_it_opens_with_says_so_in_normal() {
    let opened = came_in("sleep 30", (100, 9), Came::Listed);
    let rows = opened.rows();
    let small = "no room to find \u{b7} the window is too small";
    assert!(names_normal(&rows[7]) && rows[8] == small, "{rows:?}");
}

#[test]
fn what_s_typed_as_a_window_opens_on_a_cell_he_didn_t_name_reaches_no_cell() {
    // One that needs him, and the one he was in last, which he
    // named no more than that.
    for came in [Came::Needing, Came::Back] {
        // Read as the window opened, or before: the terminal held
        // it from while the window was starting.
        let before = Instant::now();
        let mut opened = came_in(ONCE, (60, 9), came);
        assert_eq!(
            opened.window.modes.mode,
            Mode::Normal,
            "the keys aren't the window's over the cell {came:?} opened on"
        );
        opened.until_drawn();
        // An i among it would give the cell the keys and the
        // rest, were it Normal's as what he types later is.
        typed_at(&mut opened, "ino", before);
        assert_eq!(opened.window.modes.mode, Mode::Normal, "an i typed blind");
        // What's typed once he could have read the cell is his:
        // i gives the cell the keys, and the rest is the cell's.
        let later = Instant::now() + Duration::from_secs(60);
        typed_at(&mut opened, "iyes", later);
        let (rows, _) = opened.until("got [");
        assert!(
            rows.iter().any(|row| row == "got [yes]"),
            "what was typed before he could read the cell reached it: {rows:?}"
        );
    }
}
