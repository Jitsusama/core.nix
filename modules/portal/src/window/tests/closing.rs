//! Cells closed from a list and brought back.

use super::*;

#[test]
fn d_d_asks_once_naming_the_cell_and_what_stays_and_only_return_closes_it() {
    let (mut opened, _) = over_three_cells_in(160);
    opened.asked();
    // The node has said the mirror's session, which works in a
    // worktree: the ask says what stays as his launcher's does.
    let seen = json!({"presence": {"cwd": "/home/kestrel/work/trees/mirror-1"}});
    let answered = Answered::Seen("MIRROR".to_owned(), Some(seen));
    opened.window.hear(Told::Reach(answered)).expect("it hears");
    opened.type_in("dd");
    assert_eq!(
        under(&opened),
        "close The Mirror Builds? \u{b7} its worktree and branch stay \u{b7} it still needs \
         you \u{b7} Return closes it \u{b7} Escape keeps it"
    );
    assert_eq!(opened.closes(), [""; 0], "asking closed it");
    assert!(
        opened.rested_on().contains("The Mirror Builds"),
        "asking moved the choice"
    );
    // Return closes that cell by the node, and opens nothing.
    let answered = Instant::now();
    opened.returns(answered);
    assert_eq!(opened.closes(), ["MIRROR"]);
    assert_eq!(opened.asked(), [""; 0], "Return opened the cell too");
    assert_eq!(
        under(&opened),
        "closing The Mirror Builds \u{b7} its row goes once it has ended"
    );
    // Held, it does no more: the row under it isn't opened.
    opened.returns(answered + Duration::from_millis(40));
    assert_eq!(opened.closes(), [""; 0], "a held Return closed again");
    assert_eq!(opened.asked(), [""; 0], "a held Return opened a cell");
    // The node took it, which says nothing more, and the row
    // goes as the node says the cell has ended.
    let mirror = cells::at(&opened.window.held, "MIRROR").expect("it's held");
    let took = Answered::Closed {
        asked: vec![(mirror, Ok(None))],
        unasked: Vec::new(),
    };
    opened.window.hear(Told::Reach(took)).expect("it hears");
    assert_eq!(
        under(&opened),
        "closing The Mirror Builds \u{b7} its row goes once it has ended"
    );
    let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:MIRROR"]})));
    opened.window.hear(gone).expect("it hears");
    let listed = opened.rows()[..23].join("\n");
    assert!(
        !listed.contains("The Mirror Builds"),
        "a cell that ended is still listed: {listed}"
    );
    // And the line, which said it was closing, says it closed.
    assert_eq!(under(&opened), "closed The Mirror Builds");
}

/// Has the node say the cell at `address` has gone.
fn node_lets_go(opened: &mut Opened, address: &str) {
    let gone = json!({"gone": [format!("cell:{address}")]});
    let heard = Told::Node(Heard::Answer(gone));
    opened.window.hear(heard).expect("it hears");
}

#[test]
fn the_line_says_cells_closed_once_the_node_holds_none_of_them() {
    let (mut opened, _) = over_three_cells_in(160);
    // A fourth cell, listed under the three by its older turn.
    let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
    node_says(&mut opened, &[keys]);
    opened.type_in("jj2dd");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), ["ROOMS1 KEYS02"]);
    let closing = "closing 2 cells \u{b7} their rows go once they have ended";
    node_lets_go(&mut opened, "ROOMS1");
    assert_eq!(under(&opened), closing, "one of the two is held still");
    node_lets_go(&mut opened, "KEYS02");
    assert_eq!(under(&opened), "closed 2 cells");
    // Words that took the line since are left as they are.
    opened.type_in("ggdd");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), ["MIRROR"]);
    opened.type_in("u");
    let nothing = under(&opened);
    node_lets_go(&mut opened, "MIRROR");
    assert_eq!(under(&opened), nothing, "the line's words were taken");
}

#[test]
fn an_ask_about_several_is_let_go_once_other_cells_lie_on_its_rows() {
    let (mut opened, _) = over_three_cells_in(160);
    opened.type_in("2dd");
    // A cell listed under the rows asked over moves none of them,
    // and the ask stands.
    let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
    node_says(&mut opened, &[keys]);
    assert!(
        under(&opened).starts_with("close 2 cells?"),
        "the ask went though its rows hold the same cells: {}",
        under(&opened)
    );
    // That cell comes to need him and is listed among them, no
    // key pressed: the line named neither cell, so it asks no
    // more, and Return closes nothing.
    let keys = turned("KEYS02", "Keys for Rooms", "needs-you", 11);
    node_says(&mut opened, &[keys]);
    assert_eq!(
        under(&opened),
        "the list moved under these rows \u{b7} nothing closed"
    );
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), [""; 0], "cells it never named closed");
}

#[test]
fn escape_or_any_other_key_keeps_the_cell_and_return_is_then_the_list_s() {
    let (mut opened, _) = over_three_cells_in(160);
    opened.asked();
    opened.type_in("dd");
    assert!(
        under(&opened).starts_with("close The Mirror Builds?"),
        "nothing asked: {}",
        under(&opened)
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(at_right(&opened.rows()[23]).find("close"), None);
    assert!(
        opened.rested_on().contains("The Mirror Builds"),
        "Escape did more than keep it"
    );
    // Return after it opens the row, as it does with nothing asked.
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), [""; 0], "a cell kept was closed");
    assert_eq!(opened.asked(), ["look away", "join MIRROR"]);
    // A key that moves the choice keeps the cell too, and Return
    // then is of the row it moved to: the rooms', two down.
    let (mut opened, _) = over_three_cells_in(160);
    opened.type_in("ddj");
    assert_eq!(at_right(&opened.rows()[23]).find("close"), None);
    opened.type_in("j");
    opened.asked();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), [""; 0], "a cell kept was closed");
    assert_eq!(opened.asked(), ["look away", "join ROOMS1"]);
    // A cell kept is no part of what is asked after it: Return
    // then closes the cell that ask names, and it alone.
    let (mut opened, _) = over_three_cells_in(160);
    opened.type_in("dd");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("jdd");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), ["GATE01"], "a cell kept was closed");
}

#[test]
fn a_count_or_rows_selected_are_asked_about_once_naming_how_many() {
    let (mut opened, top) = over_three_cells_in(160);
    opened.type_in("2dd");
    assert_eq!(
        under(&opened),
        "close 2 cells? \u{b7} their worktrees and folders stay \u{b7} 1 turn is cut short \
         \u{b7} Return closes them \u{b7} Escape keeps them"
    );
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), ["MIRROR GATE01"]);
    assert_eq!(
        under(&opened),
        "closing 2 cells \u{b7} their rows go once they have ended"
    );
    // V selects rows and one d asks about them, as it takes a
    // selection of his editor's: the selection ends as it asks.
    opened.press(KeyCode::Char('V'), KeyModifiers::SHIFT);
    opened.type_in("jjd");
    assert!(
        under(&opened).starts_with("close 3 cells? \u{b7} their worktrees"),
        "the three selected aren't asked about: {}",
        under(&opened)
    );
    assert_eq!(
        rows_looking(&opened, top, Looks::INVERSE),
        [2],
        "rows are selected still"
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), [""; 0], "cells kept were closed");
}

#[test]
fn return_closes_the_cell_asked_about_whatever_the_list_lays_under_it() {
    let (mut opened, _) = over_three_cells_in(160);
    opened.type_in("dd");
    // The mirror ends by itself while the line asks, so the
    // choice rests on another cell's row: Return is still of the
    // cell the line names, and the node says what became of it.
    let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:MIRROR"]})));
    opened.window.hear(gone).expect("it hears");
    assert!(
        !opened.rested_on().contains("The Mirror Builds"),
        "the mirror is listed still"
    );
    assert!(
        under(&opened).starts_with("close The Mirror Builds?"),
        "the ask went with the row: {}",
        under(&opened)
    );
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), ["MIRROR"], "another cell was closed");
}

#[test]
fn a_cell_the_node_won_t_close_is_said_in_its_words_and_takes_a_standing_ask() {
    let (mut opened, _) = over_three_cells_in(160);
    opened.type_in("dd");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), ["MIRROR"]);
    // He asks about another cell before the node has answered.
    opened.type_in("jjdd");
    assert!(
        under(&opened).starts_with("close Rooms Link to Rooms?"),
        "the rooms aren't asked about: {}",
        under(&opened)
    );
    let mirror = cells::at(&opened.window.held, "MIRROR").expect("it's held");
    let refused = Failure::new(Exit::Refused, "the node refused to close MIRROR")
        .because("it answered: only its person closes it");
    let answered = Answered::Closed {
        asked: vec![(mirror, Err(refused))],
        unasked: Vec::new(),
    };
    opened.window.hear(Told::Reach(answered)).expect("it hears");
    assert_eq!(
        under(&opened),
        "can't close The Mirror Builds \u{b7} it answered: only its person closes it"
    );
    // Return under those words answers no ask: the rooms are
    // kept, and their row is opened as Return opens any.
    opened.asked();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), [""; 0], "closed under other words");
    assert_eq!(opened.asked(), ["look away", "join ROOMS1"]);
}

#[test]
fn a_row_that_is_no_cell_has_nothing_to_close_and_u_has_nothing_to_bring_back() {
    let (mut opened, _) = over_three_cells_in(160);
    // A level out the rows are lists, which nothing closes.
    opened.type_in("-dd");
    assert_eq!(under(&opened), "no cell on this row to close");
    opened.type_in("2dd");
    assert_eq!(under(&opened), "no cell among these rows to close");
    // Nothing was closed from this window, which u says in words
    // no close that failed would be read in.
    opened.type_in("u");
    let said = under(&opened);
    assert_eq!(said, "no cell closed here to bring back");
    for failed in ["fail", "can't", "not closed", "nothing"] {
        assert!(!said.contains(failed), "it reads as a failed close: {said}");
    }
    assert_eq!(opened.closes(), [""; 0], "something was closed");
    assert_eq!(opened.reopens(), [""; 0], "something was reopened");
}

/// Closes the cells `keys` take in the finder's list, Return
/// answering, and hears the node say it handed each on, its
/// session then as `session` says it by its address: null for
/// one the node said nothing of.
fn closes_with(opened: &mut Opened, keys: &str, session: impl Fn(&str) -> Value) {
    opened.type_in(keys);
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let cells = opened.closed.try_iter().last().expect("cells are closed");
    let asked = cells.into_iter().map(|cell| {
        let session = Some(session(&cell.address)).filter(|said| !said.is_null());
        (cell, Ok(session))
    });
    let took = Answered::Closed {
        asked: asked.collect(),
        unasked: Vec::new(),
    };
    opened.window.hear(Told::Reach(took)).expect("it hears");
}

#[test]
fn a_cell_that_ran_under_a_fence_comes_back_under_it_and_one_that_names_none_doesn_t() {
    let (mut opened, _) = over_three_cells_in(160);
    closes_with(&mut opened, "dd", |address| {
        fenced(address, &json!("strict"))
    });
    node_lets_go(&mut opened, "MIRROR");
    opened.type_in("u");
    assert_eq!(
        opened.reopens(),
        ["MIRROR /home/kestrel/work/trees/mirror under strict"]
    );
    // A record that says nothing of a fence might be a fenced
    // cell's: it is brought back by nothing here.
    closes_with(&mut opened, "dd", |address| fenced(address, &Value::Null));
    node_lets_go(&mut opened, "GATE01");
    opened.type_in("u");
    assert_eq!(
        under(&opened),
        "can't bring Gate on a Room back \u{b7} its record names no fence it can come back \
         under"
    );
    assert_eq!(
        opened.reopens(),
        [""; 0],
        "a cell that names no fence was handed to the shell"
    );
}

#[test]
fn u_brings_back_the_cell_last_closed_once_it_has_ended_and_says_its_row_returns() {
    let (mut opened, _) = over_three_cells_in(160);
    closes_with(&mut opened, "dd", works_here);
    // The node holds it still: it hasn't ended, so nothing is
    // handed to the shell, and u asks again once it has.
    opened.type_in("u");
    assert_eq!(
        under(&opened),
        "The Mirror Builds hasn't ended yet \u{b7} u brings it back once it has"
    );
    assert_eq!(
        opened.reopens(),
        [""; 0],
        "a cell still running was reopened"
    );
    node_lets_go(&mut opened, "MIRROR");
    opened.type_in("u");
    assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
    let bringing = "bringing The Mirror Builds back \u{b7} its row returns once it runs";
    assert_eq!(under(&opened), bringing);
    // The shell took it, which says nothing more.
    let mirror = turned("MIRROR", "The Mirror Builds", "quiet", 11);
    let back = Back {
        id: "MIRROR".to_owned(),
        folder: "/home/kestrel/work/trees/mirror".to_owned(),
        fence: None,
    };
    let cell = Cell {
        address: "MIRROR".to_owned(),
        name: "The Mirror Builds".to_owned(),
        session: "MIRROR".to_owned(),
        standing: Standing::NeedsYou,
        quest: String::new(),
    };
    let took = Answered::Reopened(vec![(cell, back)], Ok(()));
    opened.window.hear(Told::Reach(took)).expect("it hears");
    assert_eq!(under(&opened), bringing);
    // Its row returns as the node holds it again, and the line,
    // which said it was coming, says it is back.
    node_says(&mut opened, &[mirror]);
    let listed = opened.rows()[..23].join("\n");
    assert!(
        listed.contains("The Mirror Builds"),
        "a cell brought back isn't listed: {listed}"
    );
    assert_eq!(under(&opened), "The Mirror Builds is back");
    // It is closed no more, so u has nothing left to bring back.
    opened.type_in("u");
    assert_eq!(under(&opened), "no cell closed here to bring back");
    assert_eq!(opened.reopens(), [""; 0], "a cell was reopened twice");
}

#[test]
fn u_takes_back_one_close_whole_and_u_again_the_close_before_it() {
    let (mut opened, _) = over_three_cells_in(160);
    let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
    node_says(&mut opened, &[keys]);
    closes_with(&mut opened, "dd", works_here);
    node_lets_go(&mut opened, "MIRROR");
    // Two more at one count, one of them in a room.
    let in_a_room = |address: &str| match address {
        "KEYS02" => json!({"here": false, "machine": "kestrel"}),
        here => works_here(here),
    };
    closes_with(&mut opened, "j2dd", in_a_room);
    node_lets_go(&mut opened, "ROOMS1");
    // One of the two hasn't ended: neither is brought back yet.
    opened.type_in("u");
    assert_eq!(
        under(&opened),
        "2 cells haven't all ended yet \u{b7} u brings them back once they have"
    );
    assert_eq!(
        opened.reopens(),
        [""; 0],
        "one was reopened without the other"
    );
    node_lets_go(&mut opened, "KEYS02");
    opened.type_in("u");
    assert_eq!(opened.reopens(), ["ROOMS1 /home/kestrel/work/trees/rooms1"]);
    assert_eq!(
        under(&opened),
        "bringing Rooms Link to Rooms back \u{b7} its row returns once it runs \u{b7} 1 can't \
         come back"
    );
    // And u again brings back what the close before it took.
    opened.type_in("u");
    assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
    opened.type_in("u");
    assert_eq!(under(&opened), "no cell closed here to bring back");
}

#[test]
fn a_count_before_u_takes_back_that_many_closes_at_once_the_last_of_them_first() {
    let (mut opened, _) = over_three_cells_in(160);
    let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
    node_says(&mut opened, &[keys]);
    for closed in ["MIRROR", "GATE01", "ROOMS1"] {
        closes_with(&mut opened, "dd", works_here);
        node_lets_go(&mut opened, closed);
    }
    // A fourth close, whose cell hasn't ended: a count that
    // reaches it and the close before hands neither over.
    closes_with(&mut opened, "dd", works_here);
    opened.type_in("2u");
    assert_eq!(
        under(&opened),
        "2 cells haven't all ended yet \u{b7} u brings them back once they have"
    );
    assert_eq!(opened.reopens(), [""; 0], "one was reopened early");
    // Each is its own close still, the last of them the last.
    opened.type_in("u");
    assert_eq!(
        under(&opened),
        "Keys for Rooms hasn't ended yet \u{b7} u brings it back once it has"
    );
    node_lets_go(&mut opened, "KEYS02");
    opened.type_in("u");
    assert_eq!(opened.reopens(), ["KEYS02 /home/kestrel/work/trees/keys02"]);
    // Two closes at one count, handed over together, the later
    // close's cell first.
    opened.type_in("2u");
    let both = "ROOMS1 /home/kestrel/work/trees/rooms1, GATE01 /home/kestrel/work/trees/gate01";
    assert_eq!(opened.reopens(), [both]);
    assert_eq!(
        under(&opened),
        "bringing 2 cells back \u{b7} their rows return once they run"
    );
    // A count past the closes kept takes back what there is.
    opened.type_in("5u");
    assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
    opened.type_in("2u");
    assert_eq!(under(&opened), "no cell closed here to bring back");
}

#[test]
fn a_dot_asks_again_over_as_many_rows_as_the_last_close_took_and_closes_nothing() {
    let (mut opened, _) = over_three_cells_in(160);
    let keys = turned("KEYS02", "Keys for Rooms", "quiet", 9);
    let links = turned("LINKS3", "Links Carry It", "quiet", 8);
    let ports = turned("PORTS4", "Ports Open Late", "quiet", 7);
    let doors = turned("DOORS5", "Doors Stay Shut", "quiet", 6);
    node_says(&mut opened, &[keys, links, ports, doors]);
    // With no close yet there is nothing to do again, whatever
    // the count, and an ask Escape kept was no close.
    opened.type_in("2.");
    assert_eq!(under(&opened), "no close here yet to do again");
    opened.type_in("2dd");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(".");
    assert_eq!(under(&opened), "no close here yet to do again");
    // A count of three over the last two rows closes those two,
    // and the count is what a dot asks over again, whole.
    closes_with(&mut opened, "jjjjj3dd", works_here);
    node_lets_go(&mut opened, "PORTS4");
    node_lets_go(&mut opened, "DOORS5");
    // The last close is the window's, as what `u` brings back
    // is: a finder put away and floated again asks as it asked.
    opened.type_in("ZZ");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gg.");
    let asks = |opened: &Opened| {
        let says = under(opened);
        says.split(" \u{b7} ").next().unwrap_or_default().to_owned()
    };
    assert_eq!(asks(&opened), "close 3 cells?");
    assert_eq!(opened.closes(), [""; 0], "asking again closed them");
    // A count before it takes that count's place, and Escape
    // keeps the cells: an ask kept is no close to do again.
    opened.type_in("2.");
    assert_eq!(asks(&opened), "close 2 cells?");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("gg.");
    assert_eq!(asks(&opened), "close 3 cells?");
    // It asks from the chosen row, over what rows the list has.
    opened.type_in("jjj.");
    assert_eq!(asks(&opened), "close 2 cells?");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Return on a dot's ask closes what it named, and the count
    // that took its place is what the next dot asks over.
    opened.type_in("gg1.");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), ["MIRROR"]);
    node_lets_go(&mut opened, "MIRROR");
    opened.type_in(".");
    assert_eq!(asks(&opened), "close Gate on a Room?");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Rows selected are as many as they are.
    closes_with(&mut opened, "ggVjd", works_here);
    node_lets_go(&mut opened, "GATE01");
    node_lets_go(&mut opened, "ROOMS1");
    opened.type_in("gg.");
    assert_eq!(asks(&opened), "close 2 cells?");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(opened.closes(), ["KEYS02 LINKS3"]);
}

#[test]
fn a_cell_nothing_here_reopens_is_said_with_why_and_one_the_shell_refuses_is_kept() {
    let (mut opened, _) = over_three_cells_in(160);
    let in_a_room = |_: &str| json!({"here": false, "machine": "kestrel"});
    closes_with(&mut opened, "dd", in_a_room);
    node_lets_go(&mut opened, "MIRROR");
    opened.type_in("u");
    assert_eq!(
        under(&opened),
        "can't bring The Mirror Builds back \u{b7} it ran on kestrel, where nothing reopens \
         one yet"
    );
    assert_eq!(
        opened.reopens(),
        [""; 0],
        "a room's cell was handed to the shell"
    );
    // One the node closed while saying nothing of its session.
    closes_with(&mut opened, "dd", |_| Value::Null);
    node_lets_go(&mut opened, "GATE01");
    opened.type_in("u");
    assert_eq!(
        under(&opened),
        "can't bring Gate on a Room back \u{b7} the node never said its session"
    );
    // One the node refused to close was never closed, so u has
    // nothing of it to bring back.
    opened.type_in("dd");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let rooms = opened.closed.try_iter().last().expect("it's closed");
    let refused = Failure::new(Exit::Refused, "the node refused to close ROOMS1");
    let unclosed = Answered::Closed {
        asked: vec![(rooms[0].clone(), Err(refused))],
        unasked: Vec::new(),
    };
    opened.window.hear(Told::Reach(unclosed)).expect("it hears");
    opened.type_in("u");
    assert_eq!(under(&opened), "no cell closed here to bring back");
    // The shell refuses one: said in its words, and u asks again.
    closes_with(&mut opened, "dd", works_here);
    node_lets_go(&mut opened, "ROOMS1");
    opened.type_in("u");
    let handed = opened.reopened.try_iter().last().expect("it's handed over");
    let refusal = Failure::new(Exit::Refused, "the shell didn't reopen it")
        .because("it said: refused: no session with an id and a folder");
    let refused = Answered::Reopened(handed, Err(refusal));
    opened.window.hear(Told::Reach(refused)).expect("it hears");
    let said = "can't bring Rooms Link to Rooms back \u{b7} it said: refused: no session with \
        an id and a folder";
    assert_eq!(under(&opened), said);
    opened.type_in("u");
    assert_eq!(opened.reopens(), ["ROOMS1 /home/kestrel/work/trees/rooms1"]);
    // A shell that says no reason is said by what it didn't do.
    let handed = vec![(rooms[0].clone(), handed_back())];
    let bare = Failure::new(Exit::Unavailable, "the shell may not have reopened it");
    let silent = Answered::Reopened(handed, Err(bare));
    opened.window.hear(Told::Reach(silent)).expect("it hears");
    assert_eq!(
        under(&opened),
        "can't bring Rooms Link to Rooms back \u{b7} the shell may not have reopened it"
    );
    // A shell too slow to answer that opened it all the same: the
    // node holds it again by then, so nothing more is said of it
    // and it is closed no more.
    opened.type_in("u");
    let runs = turned("ROOMS1", "Rooms Link to Rooms", "quiet", 10);
    node_says(&mut opened, &[runs]);
    let handed = vec![(rooms[0].clone(), handed_back())];
    let late = Failure::new(Exit::Unavailable, "the shell may not have reopened it");
    let slow = Answered::Reopened(handed, Err(late));
    opened.window.hear(Told::Reach(slow)).expect("it hears");
    assert_eq!(under(&opened), "Rooms Link to Rooms is back");
    opened.type_in("u");
    assert_eq!(under(&opened), "no cell closed here to bring back");
}

#[test]
fn cells_brought_back_together_are_back_once_each_runs_and_why_not_is_the_first_s() {
    let (mut opened, _) = over_three_cells_in(160);
    closes_with(&mut opened, "2dd", works_here);
    node_lets_go(&mut opened, "MIRROR");
    node_lets_go(&mut opened, "GATE01");
    opened.type_in("u");
    let bringing = "bringing 2 cells back \u{b7} their rows return once they run";
    assert_eq!(under(&opened), bringing);
    // One of the two runs again: the line waits for the other.
    let mirror = turned("MIRROR", "The Mirror Builds", "quiet", 11);
    node_says(&mut opened, &[mirror]);
    assert_eq!(under(&opened), bringing);
    let gate = turned("GATE01", "Gate on a Room", "quiet", 12);
    node_says(&mut opened, &[gate]);
    assert_eq!(under(&opened), "2 cells are back");
    // Neither of two can come back, each for a reason of its own:
    // the line names the first and says why of it.
    let (mut opened, _) = over_three_cells_in(160);
    let neither = |address: &str| match address {
        "MIRROR" => json!({"here": false, "machine": "kestrel"}),
        _ => Value::Null,
    };
    closes_with(&mut opened, "2dd", neither);
    node_lets_go(&mut opened, "MIRROR");
    node_lets_go(&mut opened, "GATE01");
    opened.type_in("u");
    assert_eq!(
        under(&opened),
        "can't bring 2 cells back \u{b7} The Mirror Builds \u{b7} it ran on kestrel, where \
         nothing reopens one yet"
    );
}

#[test]
fn a_close_is_taken_back_from_another_list_and_from_a_finder_floated_again() {
    let (mut opened, _) = over_three_cells_in(160);
    closes_with(&mut opened, "dd", works_here);
    node_lets_go(&mut opened, "MIRROR");
    // A level out, where the rows are lists, u takes it back.
    opened.type_in("-u");
    assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
    // A finder put away and floated again holds what was closed
    // from the one before it: the closes are the window's.
    let (mut opened, _) = over_three_cells_in(160);
    closes_with(&mut opened, "dd", works_here);
    node_lets_go(&mut opened, "MIRROR");
    opened.type_in("ZZ");
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("u");
    assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
}

/// What brings the rooms' session back.
fn handed_back() -> Back {
    Back {
        id: "ROOMS1".to_owned(),
        folder: "/home/kestrel/work/trees/rooms1".to_owned(),
        fence: None,
    }
}

#[test]
fn a_cell_that_came_back_another_way_is_closed_no_more_and_other_words_are_left() {
    let (mut opened, _) = over_three_cells_in(160);
    closes_with(&mut opened, "dd", works_here);
    node_lets_go(&mut opened, "MIRROR");
    // His launcher reopened it: the node holds it again.
    let mirror = turned("MIRROR", "The Mirror Builds", "quiet", 11);
    node_says(&mut opened, std::slice::from_ref(&mirror));
    opened.type_in("u");
    assert_eq!(under(&opened), "no cell closed here to bring back");
    assert_eq!(opened.reopens(), [""; 0], "a cell that runs was reopened");
    // Words that took the line while a cell was coming back are
    // left as they are once it is back.
    let (mut opened, _) = over_three_cells_in(160);
    closes_with(&mut opened, "dd", works_here);
    node_lets_go(&mut opened, "MIRROR");
    opened.type_in("u");
    assert_eq!(opened.reopens(), ["MIRROR /home/kestrel/work/trees/mirror"]);
    opened.type_in("-dd");
    node_says(&mut opened, &[mirror]);
    assert_eq!(under(&opened), "no cell on this row to close");
}
