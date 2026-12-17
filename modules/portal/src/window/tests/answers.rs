//! The line under a cell, and what the node answers late, anew or not at all.

use super::*;

/// The gate as the node says it once its program says its line,
/// which that program draws itself or leaves to the portal.
fn gate_says_its_line(drawn: bool) -> Value {
    json!({"changed": [
        {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
            "title": "π - Gate on a Room - core.nix", "id": "s1", "standing": "moving",
            "footer": {"drawn": drawn,
                "left": [{"text": "~/src/core", "rank": 1}],
                "right": [{"text": "main", "rank": 0}]}},
    ]})
}

/// The portal's line, the row over the window's last.
fn line_of(opened: &Opened) -> String {
    let mut rows = opened.rows();
    rows.pop();
    rows.pop().unwrap_or_default()
}

/// Whether a line says the gate's own line, its left after the
/// mode and its right before the counts.
fn says_the_gate_s_line(line: &str) -> bool {
    line.contains("  ~/src/core  ") && line.ends_with("  main  W 1")
}

#[test]
fn the_line_says_the_cell_s_own_line_while_its_program_draws_none() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 9));
    opened.until("ready");
    let line = line_of(&opened);
    assert!(!line.contains("core"), "a line nobody said: {line:?}");
    let mut hears = |drawn: bool| {
        let heard = Told::Node(Heard::Answer(gate_says_its_line(drawn)));
        opened.window.hear(heard).expect("it hears");
        line_of(&opened)
    };
    let line = hears(false);
    assert!(says_the_gate_s_line(&line), "{line:?}");
    // A line the program draws itself is said once, by it.
    let line = hears(true);
    assert!(
        !line.contains("core") && !line.contains("main") && line.ends_with("W 1"),
        "a line the program draws is said under it again: {line:?}"
    );
    let line = hears(false);
    assert!(says_the_gate_s_line(&line), "{line:?}");
    // A cell the node no longer holds says nothing of its line.
    let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:GATE01"]})));
    opened.window.hear(gone).expect("it hears");
    let line = line_of(&opened);
    assert!(
        !line.contains("core"),
        "a cell gone says its line: {line:?}"
    );
}

#[test]
fn a_window_opens_saying_the_line_its_cell_s_program_draws_none_of() {
    let mut opens = opens_on("echo ready; sleep 30", Came::Named);
    opens.held.took(&gate_says_its_line(false));
    let mut opened = window_on(opens, (60, 9));
    opened.until("ready");
    let line = line_of(&opened);
    assert!(says_the_gate_s_line(&line), "{line:?}");
}

#[test]
fn a_record_s_line_says_nothing_of_the_line_of_the_cell_under_it() {
    let record = "echo all said in $1; sleep 30";
    let mut opened = recorded_by("echo the gate; sleep 30", record);
    let heard = Told::Node(Heard::Answer(gate_says_its_line(false)));
    opened.window.hear(heard).expect("it hears");
    let line = line_of(&opened);
    assert!(says_the_gate_s_line(&line), "{line:?}");
    records(&mut opened);
    let line = line_of(&opened);
    assert!(
        !line.contains("core") && !line.contains("main"),
        "a record's line says the line of the cell under it: {line:?}"
    );
    opened.type_in(":q");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    back_at_the_gate(&mut opened, ":q");
    let line = line_of(&opened);
    assert!(says_the_gate_s_line(&line), "{line:?}");
}

#[test]
fn next_goes_round_the_cells_that_need_him_by_name_from_the_place_of_the_cell_shown() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    // The node says changes, each mended into what's held. Three
    // need him now, this one among them. By name they go
    // Gate on a Room, Lanes Are Woven, The Mirror Builds, and round;
    // by address, or as the node holds them, the mirror comes
    // before the lanes.
    let hears = |opened: &mut Opened, cells: Value| {
        let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
        opened.window.hear(heard).expect("it hears");
    };
    let more = json!([
        says("GATE01", "Gate on a Room", "needs-you"),
        says("MOVING", "Busy Elsewhere", "moving"),
        says("NEARBY", "lanes Are Woven", "needs-you"),
    ]);
    hears(&mut opened, more);
    let asked_and_shown = |opened: &mut Opened, next: &str| {
        assert_eq!(opened.asked(), [format!("join {next}")]);
        // Each cell asks to hear of its terminal's focus.
        let script = format!("printf '\\033[?1004h'; echo at {next}; sleep 30");
        opened.hears_joined(next, &script);
        opened.until(&format!("at {next}"));
    };
    let goes = |opened: &mut Opened, next: &str| {
        opened.leads('n');
        asked_and_shown(opened, next);
    };
    goes(&mut opened, "NEARBY");
    // Answered, the lanes need him no more; next still goes on from
    // their place, to the mirror and not round to the gate.
    hears(
        &mut opened,
        json!([says("NEARBY", "lanes Are Woven", "quiet")]),
    );
    goes(&mut opened, "MIRROR");
    goes(&mut opened, "GATE01");
    // A cell that can't be opened is gone on from, not stuck at.
    hears(
        &mut opened,
        json!([says("NEARBY", "lanes Are Woven", "needs-you")]),
    );
    // Pressed again before the node has answered, next asks
    // nothing new and goes on from nothing: the lanes still open.
    opened.leads('n');
    assert_eq!(opened.asked(), ["join NEARBY"]);
    opened.type_in(" n");
    assert_eq!(opened.asked(), [""; 0], "next again asked anew");
    said_in_normal(&opened, "opening lanes Are Woven");
    opened.hears_refused("NEARBY");
    // Once he does anything else, a scroll here, next is counted
    // from the cell shown again, and asks for the lanes once more.
    // The scroll comes two seconds on, what was typed ahead done.
    let later = Instant::now() + Duration::from_secs(2);
    opened.struck_at(KeyCode::Char('e'), KeyModifiers::CONTROL, later);
    opened.type_in(" n");
    assert_eq!(opened.asked(), ["join NEARBY"]);
    // This time its join can't start, which is gone on from too.
    let lanes = cells::at(&opened.window.held, "NEARBY").expect("it's held");
    let words = vec!["no-such-program-for-a-portal".to_owned()];
    let unjoined = Told::Reach(Answered::Words(Box::new(lanes), Ok(words)));
    opened.window.hear(unjoined).expect("it hears");
    // Pressed again with nothing of his between, whatever the
    // terminal says of its focus, which the cell shown hears of,
    // it goes on to the mirror. The keys are the window's since
    // the scroll, so the leader and its n are all he presses.
    let focus = Told::Terminal(Event::FocusGained, Instant::now());
    opened.window.hear(focus).expect("it hears");
    opened.type_in(" n");
    asked_and_shown(&mut opened, "MIRROR");
    // A cell shown is the place again: one that comes to need him
    // between the lanes and the mirror isn't gone back to.
    hears(
        &mut opened,
        json!([says("LISTS1", "Lists Are Edited", "needs-you")]),
    );
    goes(&mut opened, "GATE01");
    // Only next goes on from a cell refused: back to the mirror,
    // refused, leaves next counting from the cell shown, to the
    // lanes and not to the zones after the mirror.
    hears(
        &mut opened,
        json!([says("ZONES1", "Zones Open", "needs-you")]),
    );
    opened.type_in(" b");
    assert_eq!(opened.asked(), ["join MIRROR"]);
    opened.hears_refused("MIRROR");
    opened.type_in(" n");
    assert_eq!(opened.asked(), ["join NEARBY"]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // A node gone silent may hold cells that need him unheard, so
    // with none to go to next says that, as the line's counts do.
    let quiet = ["NEARBY", "MIRROR", "LISTS1", "ZONES1"].map(|cell| says(cell, cell, "quiet"));
    hears(&mut opened, json!(quiet));
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    opened.type_in(" n");
    said_in_normal(&opened, "no word on who needs you");
    assert_eq!(opened.asked(), [""; 0], "next asked a silent node");
}

#[test]
fn return_read_as_a_cell_is_refused_wipes_nothing_said_of_it() {
    // The node says nothing joins it; or it gives words no program
    // answers to.
    for refused in [true, false] {
        let (mut opened, now) = chose_the_mirror_long_ago();
        let answer = if refused {
            refuses(&opened, "MIRROR")
        } else {
            let mirror = cells::at(&opened.window.held, "MIRROR").expect("it's held");
            let words = vec!["no-such-program-for-a-portal".to_owned()];
            Told::Reach(Answered::Words(Box::new(mirror), Ok(words)))
        };
        opened.window.hear(answer).expect("it hears");
        let said = under(&opened);
        assert!(
            names_normal(&opened.rows()[13])
                && said.to_lowercase().contains("mirror")
                && !said.contains("opening"),
            "{said:?}"
        );
        for wait in [100, 400] {
            opened.returns(now + Duration::from_millis(wait));
        }
        assert_eq!(under(&opened), said, "Return wiped what was said unread");
    }
}

#[test]
fn a_cell_the_node_let_go_while_it_opened_stands_as_nothing_it_last_said() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.finds();
    opened.type_in("mirror");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let joined = joins(&opened, "MIRROR", "echo the mirror; sleep 30");
    let gone = json!({"gone": ["cell:MIRROR"]});
    opened
        .window
        .hear(Told::Node(Heard::Answer(gone)))
        .expect("it hears");
    opened.window.hear(joined).expect("it hears");
    opened.until("the mirror");
    assert_eq!(opened.window.cell.address, "MIRROR");
    assert_eq!(opened.window.cell.standing, Standing::Unsaid);
}

#[test]
fn an_answer_that_comes_after_another_key_opens_nothing_under_what_s_typed() {
    let mut opened = opened_in(
        "echo ready; read -r word; echo got $word; sleep 30",
        (60, 15),
    );
    opened.until("ready");
    opened.finds();
    opened.type_in("mirror");
    let chose = Instant::now();
    opened.returns(chose);
    // Return held is still the Return that chose the cell, and so
    // is Return pressed again while a slow node is waited on, with
    // its own repeat: none goes back to the cell left.
    let again = chose + Duration::from_secs(5);
    for at in [chose + Duration::from_millis(200), again] {
        opened.returns(at);
    }
    opened.returns(again + Duration::from_millis(200));
    assert_eq!(opened.window.modes.mode, Mode::Normal);
    assert!(
        under(&opened).contains("opening The Mirror Builds"),
        "Return held gave the cell left its keys: {:?}",
        opened.rows()
    );
    // What he types ahead of the node's answer reaches neither
    // cell and leaves it opening.
    opened.type_in("ix");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert!(
        under(&opened).contains("opening The Mirror Builds"),
        "a key typed ahead left it unopened: {:?}",
        opened.rows()
    );
    // Escape leaves it unopened. He goes back to the cell he was
    // in and types; the node's answer comes after.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("ix");
    let joined = joins(&opened, "MIRROR", "echo the mirror; sleep 30");
    opened.window.hear(joined).expect("it hears");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let (rows, _) = opened.until("got x");
    assert_eq!(
        opened.window.cell.address, "GATE01",
        "a late answer swapped the cell under what was typed: {rows:#?}"
    );
    // Nor does a late refusal take the keys from the cell.
    opened.finds();
    opened.type_in("mirror");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.press(KeyCode::Char('i'), KeyModifiers::NONE);
    let refused = refuses(&opened, "MIRROR");
    opened.window.hear(refused).expect("it hears");
    let line = &opened.rows()[13];
    assert!(
        opened.window.modes.mode == Mode::Cell && !line.contains("nothing to join"),
        "a late refusal took the keys: {line:?}"
    );
}

#[test]
fn return_opens_the_cell_the_choice_was_moved_to_and_nothing_where_none_answers() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.finds();
    opened.asked();
    // What needs Joel is first, so the window's own cell is second.
    opened.press(KeyCode::Char('j'), KeyModifiers::CONTROL);
    assert_eq!(opened.asked(), ["look GATE01"]);
    opened.press(KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(opened.asked(), ["look MIRROR"]);
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    // The cell is asked for, and its session watched no more.
    assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
    opened.finds();
    opened.type_in("no such cell");
    opened.asked();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        opened.asked(),
        [""; 0],
        "Return asked for a cell none answers"
    );
    assert!(
        opened
            .rows()
            .iter()
            .any(|row| row.trim() == "no cell answers that"),
        "Return on nothing took the finder away"
    );
}

#[test]
fn a_finder_floated_again_asks_anew_and_one_the_node_couldn_t_answer_is_asked_again() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    opened.finds();
    assert_eq!(opened.asked(), ["look MIRROR"]);
    let seen = json!({"presence": {"strip": {"now": {"text": "Polishing the glass"}}}});
    // The mirror's session is s2, which is what an answer goes by.
    let answered = Answered::Seen("s2".to_owned(), Some(seen));
    opened.window.hear(Told::Reach(answered)).expect("it hears");
    opened.closes_the_finder();
    opened.type_in(" f");
    // The finder gone, no session is watched; floated again, the
    // mirror's is watched anew.
    let again = ["look away", "look MIRROR"];
    assert_eq!(opened.asked(), again, "an old answer was kept");
    let says = |opened: &Opened, words: &str| opened.rows().iter().any(|row| row.contains(words));
    assert!(
        !says(&opened, "Polishing"),
        "what the last finder was told is shown as now's"
    );
    assert!(
        says(&opened, "its lines aren't read yet"),
        "lines the node hasn't said are left blank, as if it said none"
    );
    // The node gives nothing; the next look at the choice asks again.
    let nothing = Answered::Seen("s2".to_owned(), None);
    opened.window.hear(Told::Reach(nothing)).expect("it hears");
    let elsewhere = json!({"changed": [{"key": "cell:GATE01", "standing": "quiet"}]});
    let heard = Told::Node(Heard::Answer(elsewhere));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(
        opened.asked(),
        [""; 0],
        "what the node says of another cell asked again"
    );
    opened.type_in("m");
    assert_eq!(opened.asked(), ["look MIRROR"]);
    // Its session is watched, so what the node says of it is shown
    // each time, and its cell's record moving asks nothing.
    for now in ["Polishing the glass", "The glass is clear"] {
        let seen = json!({"presence": {"strip": {"now": {"text": now}}}});
        let answered = Answered::Seen("s2".to_owned(), Some(seen));
        opened.window.hear(Told::Reach(answered)).expect("it hears");
        assert!(says(&opened, now), "the preview doesn't say {now:?}");
    }
    assert!(
        !says(&opened, "Polishing") && !says(&opened, "aren't read"),
        "what the session said before is still shown"
    );
    let moved = json!({"changed": [{"key": "cell:MIRROR", "standing": "stuck"}]});
    let heard = Told::Node(Heard::Answer(moved));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(opened.asked(), [""; 0], "a cell that moved was asked again");
    assert!(says(&opened, "The glass is clear"), "its lines went");
    // Only a cell that comes to be another session is looked at
    // again, and the first one's lines aren't shown as its own.
    let another = json!({"changed": [{"key": "cell:MIRROR", "id": "id-ANOTHER"}]});
    let heard = Told::Node(Heard::Answer(another));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(opened.asked(), ["look MIRROR"]);
    assert!(
        !says(&opened, "The glass is clear") && says(&opened, "aren't read"),
        "another session's lines are shown as this one's"
    );
    // What the first session's watch says late, before it is
    // shut, isn't taken for the session the cell is now.
    let late = json!({"presence": {"strip": {"now": {"text": "Said too late"}}}});
    let answered = Answered::Seen("s2".to_owned(), Some(late));
    opened.window.hear(Told::Reach(answered)).expect("it hears");
    assert!(
        !says(&opened, "Said too late") && says(&opened, "aren't read"),
        "a late answer of the session it was is shown as the cell's"
    );
    let seen = json!({"presence": {"strip": {"now": {"text": "Another's own"}}}});
    let answered = Answered::Seen("id-ANOTHER".to_owned(), Some(seen));
    opened.window.hear(Told::Reach(answered)).expect("it hears");
    assert!(says(&opened, "Another's own"), "its own lines aren't shown");
}

#[test]
fn a_chosen_cell_the_node_lets_go_leaves_no_session_watched() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 25));
    opened.until("ready");
    opened.finds();
    opened.type_in("mirror");
    assert_eq!(opened.asked(), ["look MIRROR"]);
    // The one cell the list holds goes: the choice rests on none,
    // and the session it looked at is watched no more.
    let gone = json!({"gone": ["cell:MIRROR"]});
    let heard = Told::Node(Heard::Answer(gone));
    opened.window.hear(heard).expect("it hears");
    assert_eq!(
        opened.asked(),
        ["look away"],
        "a cell that went left its session watched"
    );
    // Nothing is watched, so the finder going has nothing to end.
    opened.closes_the_finder();
    assert_eq!(opened.asked(), [""; 0], "a watch was ended twice");
}

#[test]
fn a_finder_whose_window_shrinks_under_it_stands_down_and_words_no_shell_runs_are_said() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.finds();
    let shrunk = Told::Terminal(Event::Resize(60, 7), Instant::now());
    opened.window.hear(shrunk).expect("it hears");
    // The finder stood down, the session it looked at is watched
    // no more, as when a key puts it away.
    let stood_down = ["look MIRROR", "look away"];
    assert_eq!(opened.asked(), stood_down, "a finder with no room");
    let rows = opened.rows();
    assert!(
        names_normal(&rows[5]) && rows[6].contains("no room"),
        "{rows:#?}"
    );
    let grown = Told::Terminal(Event::Resize(60, 15), Instant::now());
    opened.window.hear(grown).expect("it hears");
    opened.type_in(" f");
    opened.type_in("mirror");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let mirror = cells::at(&opened.window.held, "MIRROR").expect("it's held");
    let words = vec!["no-such-program-for-a-portal".to_owned()];
    let answered = Answered::Words(Box::new(mirror), Ok(words));
    opened.window.hear(Told::Reach(answered)).expect("it hears");
    let rows = opened.rows();
    assert_eq!(rows[0], "ready", "the window left its cell for nothing");
    assert!(
        names_normal(&rows[13]) && rows[14].contains("couldn't join"),
        "{:?}",
        &rows[13..]
    );
    // The join it still holds is the one it hears. By the test's
    // own word and not by how long it took to get here, that join
    // has run no while at all: one ten seconds old is a join lost,
    // which is waited for and ends nothing, and a machine at load
    // took that long once (2026-12-16).
    opened.window.rejoins.made(Instant::now());
    let ended = opened
        .window
        .hear(Told::Cell(0, Said::Exit))
        .expect("it hears");
    assert!(ended.is_some(), "the join the window kept is heard no more");
}

#[test]
fn the_list_follows_the_node_under_a_finder_with_the_choice_kept_on_its_cell() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.finds();
    opened.press(KeyCode::Down, KeyModifiers::NONE);
    let chosen = |opened: &Opened| {
        let frame = opened.window.frame();
        let turned = |row: u16| frame.get(12, row).style.looks.has(Looks::INVERSE);
        (5..7)
            .filter(|row| turned(*row))
            .map(|row| frame.row_text(row).trim().to_owned())
            .collect::<Vec<String>>()
    };
    let on_gate = chosen(&opened);
    assert!(
        on_gate.len() == 1 && on_gate[0].starts_with("Gate on a Room"),
        "{on_gate:?}"
    );
    // The mirror stops needing him, so the gate, moving, is first.
    let moved = json!({"changed": [{"key": "cell:MIRROR", "standing": "quiet"}]});
    let heard = Told::Node(Heard::Answer(moved));
    opened.window.hear(heard).expect("it hears");
    let rows = opened.rows();
    assert!(
        rows[5].trim().starts_with("Gate on a Room")
            && rows[6].trim().starts_with("The Mirror Builds"),
        "the list didn't follow the node: {rows:#?}"
    );
    let still = chosen(&opened);
    assert!(
        still.len() == 1 && still[0].starts_with("Gate on a Room"),
        "the choice left its cell as the list moved: {still:?}"
    );
    // A cell the node drops leaves the list.
    let gone = json!({"gone": ["cell:MIRROR"]});
    let heard = Told::Node(Heard::Answer(gone));
    opened.window.hear(heard).expect("it hears");
    assert!(
        !opened.rows().iter().any(|row| row.contains("MIRROR")),
        "a cell the node dropped is still listed"
    );
}

#[test]
fn tab_after_e_offers_the_cells_as_the_finder_s_list_has_them() {
    let mut opened = among_turns();
    // With nothing said: the mirror, which needs him, then the
    // lanes, the rooms and the gate by the turns they took, the
    // newest first, which isn't how their names would place them.
    opened.type_in(":e ");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 1 of 4");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e NEARBY", "lanes Are Woven \u{b7} 2 of 4");
    // A turn taken while he goes through them moves none: the
    // gate, now the list's second, is still the fourth offered.
    let later = [turned("GATE01", "Gate on a Room", "moving", 40)];
    node_says(&mut opened, &later);
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e ROOMS1", "Rooms Link to Rooms \u{b7} 3 of 4");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e GATE01", "Gate on a Room \u{b7} 4 of 4");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // With a word said, the cell whose address starts with it,
    // then those whose names hold it as the list has them: the
    // mirror, which needs him, before the gate, which its name
    // would put first.
    opened.type_in(":e ro");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e ROOMS1", "Rooms Link to Rooms \u{b7} 1 of 3");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e MIRROR", "The Mirror Builds \u{b7} 2 of 3");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "e GATE01", "Gate on a Room \u{b7} 3 of 3");
}
