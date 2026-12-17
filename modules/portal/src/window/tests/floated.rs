//! The finder floated over a cell: its keys, its list and what it lists as changed.

use super::*;

#[test]
fn a_list_opened_is_said_to_the_journal_once_and_again_as_another_takes_its_place() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let (heard, journal, folder) = journal::tests::listening("list-opened");
    opened.window.journal = journal;
    // What the journal was told of lists by the frames drawn since.
    let drawn = |opened: &mut Opened| -> Vec<String> {
        opened.window.draw().expect("it draws");
        let entries = std::iter::from_fn(|| journal::tests::next(&heard));
        let lists = entries.filter(|entry| entry.contains(" a list opened: "));
        let said = |entry: String| entry.lines().next().unwrap_or_default().to_owned();
        lists.map(said).collect()
    };
    assert_eq!(
        drawn(&mut opened),
        [""; 0],
        "a list said with none floating"
    );
    opened.finds();
    let cells = "MESSAGE=over GATE01 (Gate on a Room) a list opened: Cells, 2 listed";
    assert_eq!(
        drawn(&mut opened),
        [cells],
        "the list of cells as it opened"
    );
    // Typed over, left for its rows and under a command line it
    // is the same list floating still.
    opened.type_in("gate");
    assert_eq!(
        drawn(&mut opened),
        [""; 0],
        "typing over it opened it again"
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(":");
    assert_eq!(
        drawn(&mut opened),
        [""; 0],
        "a command line over it opened it"
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(
        drawn(&mut opened),
        [""; 0],
        "the line left, it opened again"
    );
    // A level out is another list, said by its own title.
    opened.type_in("-");
    let out = drawn(&mut opened);
    let [out] = out.as_slice() else {
        panic!("the list a level out was said as {out:?}");
    };
    let named = "MESSAGE=over GATE01 (Gate on a Room) a list opened: Ostiole, ";
    assert!(out.starts_with(named), "said as {out:?}");
    // And once it has gone, the list of cells floated again is
    // opened again.
    runs(&mut opened, "q");
    assert_eq!(drawn(&mut opened), [""; 0], "a list gone was said");
    opened.finds();
    assert_eq!(
        drawn(&mut opened),
        [cells],
        "the list of cells opened again"
    );
    journal::tests::gone(&folder);
}

#[test]
fn the_leader_s_f_floats_the_finder_over_the_cell_and_colon_q_takes_it_away() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let led = Instant::now();
    opened.pressed_at(KeyCode::Char(' '), led);
    // Nothing is named until the leader has waited; then a float
    // in the window's middle names each key, over the cell, and
    // the line holds still.
    let rested = opened.rows();
    assert_eq!(rested[1..13], [""; 12], "the leader drew at once");
    opened
        .window
        .hear(Told::Woke(led + language::which_key()))
        .expect("it hears");
    let rows = opened.rows();
    let named: Vec<&str> = rows[3..9].iter().map(|row| row.trim()).collect();
    assert_eq!(
        named,
        [
            "b  back     the cell shown before",
            "f  find     any cell, by name",
            "n  next     the next cell that needs you",
            "w  close    leaves the cell running",
            "?  keys     every key here",
            "i  insides  notes and keys",
        ],
        "what floats after the leader has waited"
    );
    assert_eq!((&rows[0], &rows[13]), (&rested[0], &rested[13]));
    opened.press(KeyCode::Char('f'), KeyModifiers::NONE);
    let rows = opened.rows();
    assert_eq!(rows[0], "ready", "the cell doesn't show over the float");
    let titled = |row: &str, count: &str| {
        let row = row.trim();
        row.starts_with("Cells  ") && row.ends_with(count)
    };
    assert!(titled(&rows[2], "  2 of 2"), "{:?}", rows[2]);
    assert_eq!(rows[3].trim(), ">");
    let listed = |row: &str, name: &str, address: &str| {
        let row = row.trim();
        row.starts_with(name) && row.ends_with(address)
    };
    assert!(
        listed(&rows[5], "W The Mirror Builds  ", "  MIRROR")
            && listed(&rows[6], "Gate on a Room  ", "  GATE01"),
        "what needs Joel isn't listed first: {rows:#?}"
    );
    assert_eq!(rows[12], "", "no row of the cell shows over the line");
    assert_eq!(
        rows[13],
        format!("{}W 1", " ".repeat(57)),
        "the line names a mode under the finder, or moved"
    );
    assert_eq!(
        opened
            .window
            .frame()
            .caret
            .map(|caret| (caret.column, caret.row)),
        Some((10, 3)),
        "the caret isn't in the prompt"
    );
    opened.type_in("gate");
    let rows = opened.rows();
    assert!(titled(&rows[2], "  1 of 2"), "{:?}", rows[2]);
    assert_eq!(rows[3].trim(), "> gate");
    // Escape stops the typing and the list is his to move through;
    // Escape again does nothing, as it closes nothing of his.
    for _ in 0..2 {
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let rows = opened.rows();
        assert_eq!(rows[3].trim(), "> gate", "Escape took the float away");
        assert!(names_normal(&rows[13]), "the list's line names a mode");
    }
    // The command line stands over the list, and its :q closes
    // the finder and leaves the window on its cell.
    opened.type_in(":q");
    let rows = opened.rows();
    assert_eq!(rows[3].trim(), "> gate", "the line took the float away");
    assert_eq!(at_left(&rows[13]), "CMD", "{:?}", rows[13]);
    assert_eq!(rows[14], ":q");
    let caret = opened.window.frame().caret.expect("a caret");
    assert_eq!((caret.row, caret.shape), (14, Shape::Bar));
    let ended = opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert!(ended.is_none(), ":q over the list closed the window");
    let rows = opened.rows();
    assert_eq!(rows[2], "", ":q left the float up");
    assert!(
        names_normal(&rows[13]) && rows[14].is_empty(),
        ":q didn't go to normal"
    );
}

#[test]
fn the_leader_s_i_floats_the_keys_it_takes_once_it_has_waited_and_a_key_takes_them_away() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let led = Instant::now();
    opened.pressed_at(KeyCode::Char(' '), led);
    opened.pressed_at(KeyCode::Char('i'), led);
    // Nothing is named until it has waited; then a float in the
    // window's middle names its two keys, and the line holds still.
    let rested = opened.rows();
    assert_eq!(rested[1..13], [""; 12], "the leader's i drew at once");
    opened
        .window
        .hear(Told::Woke(led + language::which_key()))
        .expect("it hears");
    let rows = opened.rows();
    let named: Vec<&str> = rows[5..7].iter().map(|row| row.trim()).collect();
    let takes = [
        "n  notes  what the line said before",
        "k  keys   every key here",
    ];
    assert_eq!(named, takes, "what floats after Space i has waited");
    assert_eq!(
        (&rows[4], &rows[7]),
        (&rested[4], &rested[7]),
        "more floats"
    );
    assert_eq!((&rows[0], &rows[13]), (&rested[0], &rested[13]), "the line");
    // A key that is neither takes the float away, and is told so
    // under the line with the two that are.
    opened.pressed_at(KeyCode::Char('x'), led + Duration::from_secs(1));
    let rows = opened.rows();
    assert_eq!(rows[5..7], [""; 2], "the float outlived the key");
    let said = "Space i x not here \u{b7} n notes \u{b7} k keys";
    assert_eq!(rows[14], said, "what the key was told");
}

#[test]
fn the_keys_that_page_his_editor_move_the_finder_s_choice_by_the_float_s_page() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    // Forty quiet cells more, listed after the two by their names.
    let more: Vec<serde_json::Value> = (10..50)
        .map(|nth| {
            json!({"key": format!("cell:ROW0{nth}"), "kind": "cell", "type": "session",
                "name": format!("ROW0{nth}"), "title": format!("π - Row {nth} - world"),
                "id": format!("r{nth}"), "standing": "quiet"})
        })
        .collect();
    let heard = Told::Node(Heard::Answer(json!({ "changed": more })));
    opened.window.hear(heard).expect("it hears");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.asked();
    let page = usize::from(finder::page(60, 23, finder::Lists::Changed));
    assert!(
        (6..19).contains(&page),
        "a page of {page} rows tells no distance from another here"
    );
    // The row a place in the list holds, past the mirror and the gate.
    let at = |place: usize| vec![format!("look ROW0{}", place + 8)];
    opened.press(KeyCode::Char('d'), KeyModifiers::CONTROL);
    assert_eq!(opened.asked(), at(page / 2), "half a page down");
    opened.press(KeyCode::Char('f'), KeyModifiers::CONTROL);
    assert_eq!(opened.asked(), at(page / 2 + page), "a page down");
    opened.press(KeyCode::PageUp, KeyModifiers::NONE);
    assert_eq!(opened.asked(), at(page / 2), "a page up");
    opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
    assert_eq!(opened.asked(), ["look MIRROR"], "half a page up");
    // A count before half a page is that many rows, and before a
    // page that many pages. Two rows are fewer than half of any
    // page here, so a count that was dropped would show.
    opened.type_in("2");
    opened.press(KeyCode::Char('d'), KeyModifiers::CONTROL);
    assert_eq!(opened.asked(), at(2), "two rows down");
    opened.type_in("2");
    opened.press(KeyCode::PageDown, KeyModifiers::NONE);
    assert_eq!(opened.asked(), at(2 + 2 * page), "two pages down");
}

#[test]
fn z_held_past_closing_the_finder_leaves_the_window_open_until_pressed_anew() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Z Z closes the finder, and in normal the same pair closes
    // the window: held, the key repeats a fifth of a second on and
    // then fast, and none of that is taken for a second pair.
    let mut at = Instant::now();
    for wait in [0, 0, 200, 25, 25, 25] {
        at += Duration::from_millis(wait);
        opened.pressed_at(KeyCode::Char('Z'), at);
    }
    assert_eq!(opened.rows()[2], "", "Z Z left the float up");
    let anew = at + Duration::from_secs(1);
    let pressed = || {
        let key = KeyEvent::new(KeyCode::Char('Z'), KeyModifiers::NONE);
        Told::Terminal(Event::Key(key), anew)
    };
    assert_eq!(opened.window.hear(pressed()).expect("it hears"), None);
    assert_eq!(
        opened.window.hear(pressed()).expect("it hears"),
        Some(Ended::Left),
        "Z Z pressed anew didn't close the window"
    );
}

#[test]
fn a_command_line_over_the_list_is_gone_with_a_finder_the_window_shrank_away() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(":");
    for rows in [7, 15] {
        let sized = Told::Terminal(Event::Resize(60, rows), Instant::now());
        opened.window.hear(sized).expect("it hears");
    }
    let rows = opened.rows();
    assert_eq!(rows[2], "", "a finder floats that had no room");
    assert!(in_normal(&opened), "{:?}", rows[13]);
    // The finder is gone, so this :q is the window's.
    opened.type_in(":q");
    assert_eq!(
        opened.press(KeyCode::Enter, KeyModifiers::NONE),
        Some(Ended::Left),
        ":q closed a finder that had gone"
    );
}

#[test]
fn the_finder_s_list_is_moved_through_by_vim_s_keys_once_escape_stops_the_typing() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    opened.finds();
    assert_eq!(opened.asked(), ["look MIRROR"]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The caret is a block at the chosen row, no bar in the prompt.
    let rows = opened.rows();
    let chosen = rows
        .iter()
        .position(|row| row.contains("The Mirror Builds"));
    let caret = opened.window.frame().caret.expect("a caret");
    assert_eq!(
        (Some(usize::from(caret.row)), caret.shape),
        (chosen, Shape::Block)
    );
    opened.type_in("j");
    assert_eq!(opened.asked(), ["look GATE01"]);
    // Every row answers what was typed, so n goes on to the next
    // and round the list's end, which is said as a search says it.
    opened.type_in("n");
    assert_eq!(opened.asked(), ["look MIRROR"]);
    assert_eq!(under(&opened), "search hit BOTTOM, continuing at TOP");
    opened.type_in("N");
    assert_eq!(opened.asked(), ["look GATE01"]);
    assert_eq!(under(&opened), "search hit TOP, continuing at BOTTOM");
    // The list's ends, a row by its number, and half a page.
    opened.type_in("gg");
    assert_eq!(opened.asked(), ["look MIRROR"]);
    opened.type_in("G");
    assert_eq!(opened.asked(), ["look GATE01"]);
    opened.type_in("1G");
    assert_eq!(opened.asked(), ["look MIRROR"]);
    opened.type_in("2gg");
    assert_eq!(opened.asked(), ["look GATE01"]);
    // A row by its number on the command line, and the last by
    // `$`, as a line is gone to in his editor; the list stays.
    runs(&mut opened, "1");
    assert_eq!(opened.asked(), ["look MIRROR"], ":1 over the list");
    runs(&mut opened, "$");
    assert_eq!(opened.asked(), ["look GATE01"], ":$ over the list");
    // A sign is a row back or on, and with a number that many,
    // no further than the list's end.
    runs(&mut opened, "-");
    assert_eq!(opened.asked(), ["look MIRROR"], ":- over the list");
    runs(&mut opened, "+3");
    assert_eq!(opened.asked(), ["look GATE01"], ":+3 over the list");
    opened.press(KeyCode::Char('u'), KeyModifiers::CONTROL);
    assert_eq!(opened.asked(), ["look MIRROR"]);
    opened.press(KeyCode::Char('d'), KeyModifiers::CONTROL);
    assert_eq!(opened.asked(), ["look GATE01"]);
    opened.type_in("k");
    assert_eq!(opened.asked(), ["look MIRROR"]);
    // / finds afresh, and i takes the typing up where it stopped.
    opened.type_in("/ga");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("ite");
    assert!(
        opened.rows().iter().any(|row| row.trim() == "> gate"),
        "i didn't go on with what was typed"
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("/mir");
    assert!(
        opened.rows().iter().any(|row| row.trim() == "> mir"),
        "/ kept what was typed"
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.asked();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
}

#[test]
fn minus_goes_out_to_what_the_finder_lists_and_return_goes_in_to_what_needs_him() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    let asks = json!({"changed": [{"key": "cell:MIRROR", "asks": "Merge it?"}]});
    let heard = Told::Node(Heard::Answer(asks));
    opened.window.hear(heard).expect("it hears");
    opened.finds();
    // The list of every cell says what none asks.
    let asked = opened.rows().iter().any(|row| row.contains("Merge it?"));
    assert!(!asked, "the list of every cell says what one asks");
    opened.type_in("ga");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(opened.asked(), ["look MIRROR", "look GATE01"]);
    let row = Opened::starting;
    let chosen = Opened::rested_on;
    // Out a level is the list of what it lists, each with how many
    // rows it holds, the choice on the one he left, nothing typed
    // over it and no session watched.
    opened.type_in("-");
    assert_eq!(opened.asked(), ["look away"]);
    let (titled, needing) = (row(&opened, "Ostiole  "), row(&opened, "Needs you  "));
    assert!(titled.ends_with("  11 of 11"), "eleven lists: {titled}");
    assert!(needing.ends_with("  1"), "one needs him: {needing}");
    assert!(
        chosen(&opened).starts_with("Cells  "),
        "{}",
        chosen(&opened)
    );
    assert!(chosen(&opened).ends_with("  2"), "{}", chosen(&opened));
    assert_eq!(row(&opened, ">"), ">", "what he typed came out with him");
    // There's no further out, which the line says: the choice
    // and what's typed stay as they were.
    opened.type_in("/need");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-");
    assert_eq!(under(&opened), "nothing is further out");
    assert_eq!(row(&opened, ">"), "> need", "what he typed went");
    opened.type_in("/");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("j-");
    assert!(
        chosen(&opened).starts_with("Needs you  "),
        "{}",
        chosen(&opened)
    );
    // Return goes in to the list chosen: the cells that need him,
    // each saying what it asks, the keys the list's still.
    let went = Instant::now();
    opened.returns(went);
    assert_eq!(opened.asked(), ["look MIRROR"]);
    let titled = row(&opened, "Needs you  ");
    assert!(titled.ends_with("  1 of 1"), "one needs him: {titled}");
    let asking = chosen(&opened);
    assert_eq!(asking, "W The Mirror Builds  Merge it?  not read yet");
    let rows = opened.rows();
    let gate = rows[..23].iter().any(|row| row.contains("Gate on a Room"));
    assert!(!gate, "a cell that needs nothing is listed: {rows:#?}");
    // Return still held from going in opens nothing; pressed anew
    // it opens the cell chosen.
    opened.returns(went + Duration::from_millis(200));
    assert_eq!(opened.asked(), [""; 0], "Return held opened a cell");
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
}

/// Goes from the gate a window opened on to the rooms, has every
/// cell take a turn then, the gate he left, the rooms before him
/// and the mirror no window has shown, and gives what the finder,
/// a level out, says of its list of the cells that changed.
fn left_the_gate_for_a_turn(opened: &mut Opened) -> String {
    node_says(opened, &all_turned(10));
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(opened, "e ROOMS1");
    assert_eq!(opened.asked(), ["join ROOMS1"]);
    opened.hears_joined("ROOMS1", "echo at the rooms; sleep 30");
    opened.until("at the rooms");
    node_says(opened, &all_turned(30));
    opened.type_in(" f");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-");
    opened.starting("Changed  ")
}

/// Floats the finder again, goes a level out, and gives what it
/// says there of its list of the cells that changed.
fn counts_changed_a_level_out(opened: &mut Opened) -> String {
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-");
    opened.starting("Changed  ")
}

#[test]
fn a_changed_cell_with_nothing_to_join_is_off_the_list_once_he_asks_for_it() {
    // Refused as out of reach it may yet be shown, and stays; as
    // having nothing to join there's no more of it to see.
    for (exit, left) in [(Exit::Unavailable, "  1"), (Exit::NotFound, "  0")] {
        let mut opened = opened_in("echo ready; sleep 30", (60, 25));
        opened.until("ready");
        let counted = left_the_gate_for_a_turn(&mut opened);
        assert!(counted.ends_with("  1"), "the gate he left: {counted}");
        opened.type_in("jj");
        opened.returns(Instant::now());
        opened.returns(Instant::now() + Duration::from_secs(2));
        let asked = opened.asked();
        assert_eq!(asked.last().map(String::as_str), Some("join GATE01"));
        let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
        let refused = Failure::new(exit, "GATE01 can't be joined");
        let told = Told::Reach(Answered::Words(Box::new(gate), Err(refused)));
        opened.window.hear(told).expect("it hears");
        let counted = counts_changed_a_level_out(&mut opened);
        assert!(counted.ends_with(left), "refused as {exit:?}: {counted}");
    }
}

#[test]
fn a_cell_no_window_showed_isn_t_listed_as_changed_for_having_been_refused() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    node_says(&mut opened, &all_turned(10));
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "e MIRROR");
    assert_eq!(opened.asked(), ["join MIRROR"]);
    let told = refuses(&opened, "MIRROR");
    opened.window.hear(told).expect("it hears");
    // He never saw the mirror, so its next turn is no change of
    // one he was in.
    node_says(&mut opened, &all_turned(30));
    let counted = counts_changed_a_level_out(&mut opened);
    assert!(
        counted.ends_with("  0"),
        "the mirror he never saw: {counted}"
    );
}

#[test]
fn a_cell_he_left_is_listed_as_changed_once_it_takes_a_turn_and_until_it_s_shown_again() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    let counted = left_the_gate_for_a_turn(&mut opened);
    assert!(counted.ends_with("  1"), "one he left changed: {counted}");
    opened.type_in("jj");
    let went = Instant::now();
    opened.returns(went);
    let titled = opened.starting("Changed  ");
    assert!(titled.ends_with("  1 of 1"), "the gate alone: {titled}");
    let gate = opened.rested_on();
    assert!(gate.contains("Gate on a Room"), "not the gate: {gate}");
    // Shown again it has changed no more, and the rooms he left
    // for it have taken no turn since he saw them.
    opened.returns(went + Duration::from_secs(2));
    let asked = opened.asked();
    assert_eq!(asked.last().map(String::as_str), Some("join GATE01"));
    opened.hears_joined("GATE01", "echo at the gate; sleep 30");
    opened.until("at the gate");
    let counted = counts_changed_a_level_out(&mut opened);
    assert!(counted.ends_with("  0"), "none changed now: {counted}");
    opened.type_in("jj");
    opened.returns(Instant::now() + Duration::from_secs(4));
    let none = opened.starting("no cell you were in");
    assert_eq!(none, "no cell you were in took a turn since");
}

#[test]
fn the_cell_a_window_opens_on_is_seen_before_the_node_says_any_more_of_it() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    let later = opened.window.seen.changed("GATE01", Some("9"));
    assert!(later, "the gate it opened on would take a turn unseen");
    let other = opened.window.seen.changed("MIRROR", Some("9"));
    assert!(!other, "the mirror, which no window has shown, was seen");
}

#[test]
fn a_cell_another_window_of_the_realm_s_showed_since_is_listed_as_changed_no_more() {
    let state = State::of("seen-by-another");
    let seen = || Seen::of(Some(&state.0), Some("harbour"));
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    opened.window.seen = seen();
    let counted = left_the_gate_for_a_turn(&mut opened);
    assert!(
        counted.ends_with("  1"),
        "the gate he left changed: {counted}"
    );
    // Another window of the realm's shows the gate at the turn it
    // has taken, which this one reads as the node next speaks.
    let turn = opened.window.order.turns.get("GATE01").cloned();
    seen().saw("GATE01", turn.as_deref());
    node_says(&mut opened, &all_turned(30));
    let counted = opened.starting("Changed  ");
    assert!(
        counted.ends_with("  0"),
        "the gate was seen there: {counted}"
    );
}

#[test]
fn return_on_a_quest_goes_in_to_its_cells_and_minus_comes_out_onto_its_row() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    let works = |opened: &mut Opened, cell: &str, quest: &str| {
        let changed = json!({"key": format!("cell:{cell}"), "quest": quest});
        let heard = Told::Node(Heard::Answer(json!({"changed": [changed]})));
        opened.window.hear(heard).expect("it hears");
    };
    works(&mut opened, "GATE01", "QEST-GATE");
    works(&mut opened, "MIRROR", "QEST-MIRROR");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Out a level and in to the quests: a row for each quest a
    // cell works on, the one whose cell needs him first, each
    // ending in how many cells it has.
    opened.type_in("-/hyp");
    let went = Instant::now();
    opened.returns(went);
    let titled = opened.starting("Hyphae  ");
    assert!(titled.ends_with("  2 of 2"), "two quests: {titled}");
    assert_eq!(opened.window.modes.mode, Mode::Find(String::new()));
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let first = opened.rested_on();
    assert!(
        first.starts_with("W The Mirror Builds  ") && first.ends_with("  1"),
        "the quest that needs him isn't first, or its count is off: {first}"
    );
    // What's typed narrows the quests by name, and Return goes in
    // to the one chosen: its cells and no other's, under its name.
    opened.type_in("/gat");
    opened.asked();
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.asked(), ["look GATE01"]);
    let titled = opened.starting("Gate on a Room  ");
    assert!(titled.ends_with("  1 of 1"), "one cell: {titled}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let within = opened.rested_on();
    assert!(within.ends_with("  GATE01"), "its cell: {within}");
    let rows = opened.rows();
    let other = rows[..23]
        .iter()
        .any(|row| row.contains("The Mirror Builds"));
    assert!(!other, "another quest's cell is listed: {rows:#?}");
    // - comes out onto the quest's row with what he typed there,
    // and again onto the row of the quests with what he typed
    // there, and from there no further.
    opened.type_in("-");
    assert_eq!(opened.asked(), ["look away"]);
    assert_eq!(opened.starting(">"), "> gat", "his find of the quest");
    let left = opened.rested_on();
    assert!(
        left.starts_with("Gate on a Room  ") && left.ends_with("  1"),
        "the choice isn't on the quest he came out of: {left}"
    );
    let titled = opened.starting("Hyphae  ");
    assert!(titled.ends_with("  1 of 2"), "one of two answers: {titled}");
    opened.type_in("-");
    assert_eq!(opened.starting(">"), "> hyp", "his find of the list");
    let left = opened.rested_on();
    assert!(
        left.starts_with("Hyphae  ") && left.ends_with("  2"),
        "the choice isn't on the list he came out of: {left}"
    );
    opened.type_in("-");
    assert_eq!(under(&opened), "nothing is further out");
    // With nothing typed over the quests, - from the second one's
    // cells comes out onto the second row, not the first.
    opened.returns(went + Duration::from_secs(4));
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(6));
    // A quest is called what its cells are, as the node now says
    // them: over its cells and on its row a level out.
    let retitled = json!({"key": "cell:GATE01", "title": "π - Gate Rebuilt - core.nix"});
    let heard = Told::Node(Heard::Answer(json!({"changed": [retitled]})));
    opened.window.hear(heard).expect("it hears");
    let titled = opened.starting("Gate Rebuilt  ");
    assert!(
        titled.ends_with("  1 of 1"),
        "titled by the name it had: {titled}"
    );
    opened.type_in("-");
    let left = opened.rested_on();
    assert!(
        left.starts_with("Gate Rebuilt  "),
        "the choice isn't on the quest he came out of: {left}"
    );
    let titled = opened.starting("Hyphae  ");
    assert!(titled.ends_with("  2 of 2"), "both quests: {titled}");
    // A quest's cells follow the node: one that takes up another
    // quest leaves the list, which says so in its own words, and
    // out a level its quest has gone with its last cell.
    opened.type_in("k");
    opened.returns(went + Duration::from_secs(8));
    let within = opened.rested_on();
    assert!(within.ends_with("  MIRROR"), "the first quest's: {within}");
    works(&mut opened, "MIRROR", "QEST-GATE");
    let rows = opened.rows();
    let said = rows
        .iter()
        .any(|row| row.trim() == "no cell works on it now");
    assert!(said, "a cell of another quest is listed: {rows:#?}");
    opened.type_in("-");
    let titled = opened.starting("Hyphae  ");
    assert!(titled.ends_with("  1 of 1"), "one quest is left: {titled}");
    let both = opened.rested_on();
    assert!(
        both.starts_with("W The Mirror Builds  ") && both.ends_with("  2"),
        "the quest lacks a cell, or isn't called what its worst is: {both}"
    );
}
