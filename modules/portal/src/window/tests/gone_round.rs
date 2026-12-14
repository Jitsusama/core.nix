//! The buffers gone round, and a buffer whose cell the node no longer holds.

use super::*;

mod ended;

#[test]
fn bn_and_bp_go_round_the_buffers_by_number_and_keep_the_keys() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let more = [
        says("NEARBY", "lanes Are Woven", "quiet"),
        says("MOVING", "Busy Elsewhere", "moving"),
    ];
    node_says(&mut opened, &more);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The gate the window opened on is the one buffer: the node
    // holds three cells more, and none is one until he opens it.
    runs(&mut opened, "bn");
    said_in_normal(&opened, "no other buffer");
    assert_eq!(opened.asked(), [""; 0], "a cell that is no buffer");
    // The lanes and the mirror opened, in that order, are the
    // second and the third. Busy Elsewhere is never one, so it
    // is never gone to, though every list of cells holds it.
    buffered(&mut opened, &["NEARBY", "MIRROR"]);
    runs(&mut opened, "bn");
    said_in_normal(&opened, "opening lanes Are Woven");
    asked_for_and_shown(&mut opened, "NEARBY");
    runs(&mut opened, "bnext");
    asked_for_and_shown(&mut opened, "MIRROR");
    // Round the last to the first, and back round it.
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "GATE01");
    runs(&mut opened, "bp");
    asked_for_and_shown(&mut opened, "MIRROR");
    runs(&mut opened, "bN");
    asked_for_and_shown(&mut opened, "NEARBY");
    // The first and the last, wherever he is among them.
    runs(&mut opened, "bl");
    asked_for_and_shown(&mut opened, "MIRROR");
    runs(&mut opened, "bf");
    asked_for_and_shown(&mut opened, "GATE01");
    runs(&mut opened, "blast");
    asked_for_and_shown(&mut opened, "MIRROR");
    runs(&mut opened, "brewind");
    asked_for_and_shown(&mut opened, "GATE01");
    // His editor's own keys for the two go the same way.
    opened.type_in("]B");
    asked_for_and_shown(&mut opened, "MIRROR");
    opened.type_in("[B");
    asked_for_and_shown(&mut opened, "GATE01");
}

#[test]
fn a_count_before_bn_or_a_number_after_it_goes_that_many_buffers_round() {
    // From the first of three, as Neovim 0.12.6 went from the
    // second of five: a count before `:bn` or `:bp`, or a number
    // after it, goes that many round, and so does one before the
    // pair of keys.
    let steps = [
        ("2bn", "join NEARBY"),
        ("bn 2", "join NEARBY"),
        ("2bp", "join MIRROR"),
        ("4bn", "join MIRROR"),
    ];
    for (line, asks) in steps {
        let mut among = among_turns();
        buffered(&mut among, &["MIRROR", "NEARBY"]);
        runs(&mut among, line);
        assert_eq!(among.asked(), [asks], "what :{line} asks");
    }
    let mut among = among_turns();
    buffered(&mut among, &["MIRROR", "NEARBY"]);
    among.type_in("2]b");
    assert_eq!(among.asked(), ["join NEARBY"], "what 2 ] b asks");
    // As many as come round to the one shown stay on it and say
    // nothing, as his editor does.
    let mut among = among_turns();
    buffered(&mut among, &["MIRROR", "NEARBY"]);
    runs(&mut among, "3bn");
    assert_eq!(among.asked(), [""; 0], "what :3bn asks");
    notes(&among, &[]);
}

#[test]
fn bn_run_again_goes_on_past_a_buffer_that_can_t_be_opened() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    buffered(&mut opened, &["NEARBY", "MIRROR"]);
    runs(&mut opened, "bn");
    assert_eq!(opened.asked(), ["join NEARBY"]);
    opened.hears_refused("NEARBY");
    // Run again with nothing else of his between, it goes on from
    // the lanes to the mirror, and from the mirror to none: the
    // gate is the cell shown, and the other two can't be opened.
    runs(&mut opened, "bn");
    assert_eq!(opened.asked(), ["join MIRROR"]);
    opened.hears_refused("MIRROR");
    runs(&mut opened, "bn");
    assert_eq!(
        opened.asked(),
        [""; 0],
        "a cell refused was asked for again"
    );
    said_in_normal(&opened, "can't open any other buffer");
    // Once he does anything else, a scroll here, it's counted from
    // the cell shown again.
    let later = Instant::now() + Duration::from_secs(2);
    opened.struck_at(KeyCode::Char('e'), KeyModifiers::CONTROL, later);
    runs(&mut opened, "bn");
    assert_eq!(opened.asked(), ["join NEARBY"]);
}

#[test]
fn bn_goes_up_the_buffers_numbers_whatever_turn_a_cell_takes_and_bp_down_them() {
    let mut opened = among_turns();
    // Every list of cells has the mirror, the lanes, the rooms
    // and the gate. Opened as the rooms, the mirror and the
    // lanes, they are the second, third and fourth buffers after
    // the gate, and that is the order gone round.
    buffered(&mut opened, &["ROOMS1", "MIRROR", "NEARBY"]);
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "ROOMS1");
    // The gate he left takes a turn, which puts it second in the
    // lists of cells: a buffer keeps its number, so he goes on
    // to the mirror, the lanes and then the gate, each once.
    let later = [turned("GATE01", "Gate on a Room", "moving", 40)];
    node_says(&mut opened, &later);
    for next in ["MIRROR", "NEARBY", "GATE01"] {
        runs(&mut opened, "bn");
        asked_for_and_shown(&mut opened, next);
    }
    runs(&mut opened, "bp");
    asked_for_and_shown(&mut opened, "NEARBY");
    // His own keys for them go the same way.
    opened.type_in("[b");
    asked_for_and_shown(&mut opened, "MIRROR");
    opened.type_in("]b");
    asked_for_and_shown(&mut opened, "NEARBY");
}

#[test]
fn a_buffer_whose_cell_the_node_let_go_is_gone_past_and_said_gone_by_its_number() {
    let mut opened = among_turns();
    buffered(&mut opened, &["MIRROR", "NEARBY", "ROOMS1"]);
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "MIRROR");
    // The lanes are the next by number; the node holds them no
    // more, so the next is the rooms.
    let gone = json!({"gone": ["cell:NEARBY"]});
    let heard = Told::Node(Heard::Answer(gone));
    opened.window.hear(heard).expect("it hears");
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "ROOMS1");
    // It stays a buffer under its number, which says what it
    // was and how long ago the node let it go. Its session's
    // log is on no disk of this machine, another session's is:
    // nothing says its record is read here.
    let folder = crate::wrote::Folder::of("gone-read");
    let wrote = [crate::wrote::typed("e1", "Weave the lanes")];
    folder.log("2026-12-09T10-00-00-000Z_ROOMS1.jsonl", None, &wrote);
    opened.window.logs = Some(folder.0.clone());
    runs(&mut opened, "b 3");
    notes(&opened, &["no cell: lanes Are Woven", "gone 1 min"]);
    assert_eq!(opened.asked(), [""; 0], "a cell the node let go");
    // With its log here, in a folder of pi's as pi keeps them,
    // it says how what was said in its session is read still.
    folder.log(
        "--src--/2026-12-09T10-00-00-000Z_NEARBY.jsonl",
        None,
        &wrote,
    );
    runs(&mut opened, "b 3");
    let reads = ":Record 3 reads it";
    notes(&opened, &["no cell: lanes Are Woven", "gone 1 min", reads]);
    // And is still his to take off the list, by its address.
    runs(&mut opened, "bd nearby");
    said_in_normal(&opened, "buffer 3 deleted");
    runs(&mut opened, "b 3");
    said_in_normal(&opened, "E86: Buffer 3 does not exist");
}

#[test]
fn a_buffer_with_no_cell_says_what_its_session_was_for_in_the_room_its_row_leaves() {
    // What the node still says the lanes' session is for: its
    // quest's title, which is the buffer's name but for one
    // letter's case, then what the quest is about.
    let works = "Lanes Are Woven: the lanes of a room are woven two at a time, \
        the widest first, each named for its room";
    let asked_at = |columns: u16| {
        let mut opened = opened_in("echo ready; sleep 30", (columns, 15));
        opened.until("ready");
        let lanes = says("NEARBY", "lanes Are Woven", "quiet");
        node_says(&mut opened, std::slice::from_ref(&lanes));
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        buffered(&mut opened, &["NEARBY"]);
        let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:NEARBY"]})));
        opened.window.hear(gone).expect("it hears");
        let ended = json!([{"key": "session:NEARBY", "kind": "session",
            "state": "ended", "machine": "kestrel", "at": "2026-12-08T11:48:00.000Z",
            "presence": {"worksOn": works}}]);
        let heard = Told::Reach(Answered::States(ended.as_array().cloned()));
        opened.window.hear(heard).expect("it hears");
        runs(&mut opened, "b 2");
        let note = opened.window.modes.note.clone().unwrap_or_default();
        (opened.starting("no cell:"), note)
    };
    // At his screen's width the row says all of it after why
    // there is no cell, the name said once.
    let (row, note) = asked_at(139);
    let about = "about: the lanes of a room are woven two at a time, the widest first, \
        each named for its room";
    assert_eq!(note, ["no cell: lanes Are Woven", "ended 12 min", about]);
    assert!(row.ends_with(about), "{row:?} at 139 squares");
    // At eighty it is cut at a whole word to the room the
    // name and the why leave, and neither gives way to it.
    let (row, note) = asked_at(80);
    let cut = "about: the lanes of a room are woven\u{2026}";
    assert_eq!(note, ["no cell: lanes Are Woven", "ended 12 min", cut]);
    assert!(row.ends_with(cut), "{row:?} at 80 squares");
    assert!(width(&row) <= 80, "{row:?} is wider than its row");
    // With no room to say enough of it, it isn't said.
    let (_, note) = asked_at(60);
    assert_eq!(note, ["no cell: lanes Are Woven", "ended 12 min"]);
}

#[test]
fn a_buffer_the_node_holds_no_cell_for_is_listed_by_what_it_was_and_says_why() {
    let script = "echo ready; sleep 30";
    let (opens, state) = keeping("buffers-was", script, Came::Named);
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    let lanes = turned("NEARBY", "lanes Are Woven", "quiet", 30);
    node_says(&mut opened, std::slice::from_ref(&lanes));
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    buffered(&mut opened, &["MIRROR", "NEARBY"]);
    // The node lets the lanes go while the window watches: their
    // row keeps their name, and its end says how long ago.
    let let_go = |opened: &mut Opened| {
        let gone = json!({"gone": ["cell:NEARBY"]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
    };
    let_go(&mut opened);
    runs(&mut opened, "ls");
    let row = row_of(&opened, "NEARBY");
    assert!(row.contains("3    lanes Are Woven"), "{row:?} isn't named");
    assert!(
        row.contains("gone 1 min  NEARBY"),
        "{row:?} doesn't say when"
    );
    opened.window.clock = || NOW + 2 * 3600;
    opened.type_in("j");
    let row = row_of(&opened, "NEARBY");
    assert!(row.contains("gone 2 h  NEARBY"), "{row:?} isn't as of now");
    // A node gone silent says nothing of what cells there are,
    // and one just back may only be yet to hear of its cell.
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    opened.type_in("k");
    let row = row_of(&opened, "NEARBY");
    assert!(row.contains("node silent  NEARBY"), "{row:?} says more");
    node_says(&mut opened, &[]);
    let row = row_of(&opened, "NEARBY");
    assert!(row.contains("node back 1 min  NEARBY"), "{row:?}");
    // Asked for then, it is waited for rather than refused.
    let waits = ["lanes Are Woven isn't up yet", "opens when it is"];
    runs(&mut opened, "b 3");
    notes(&opened, &waits);
    // So it is by a part of what it was called, and Return on
    // its row says the same, and asks the node nothing.
    runs(&mut opened, "b woven");
    notes(&opened, &waits);
    opened.type_in("G");
    let _looked = opened.asked();
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    notes(&opened, &waits);
    assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
    // Once it has been back as long as its links take to form,
    // the cell is gone as it was.
    opened.window.clock = || NOW + 2 * 3600 + 300;
    opened.type_in("j");
    let row = row_of(&opened, "NEARBY");
    assert!(
        row.contains("gone 2 h  NEARBY"),
        "{row:?} waits on the node"
    );
    // Held again, it is a buffer hidden under the name it has
    // now, and gone again its row keeps that name. Up this long
    // after he asked for it, it is said and not opened.
    let renamed = turned("NEARBY", "lanes Are Rewoven", "quiet", 31);
    node_says(&mut opened, &[renamed]);
    notes(&opened, &["lanes Are Rewoven is up", ":b 3 opens it"]);
    let joins = |ask: &String| ask.starts_with("join");
    assert!(!opened.asked().iter().any(joins), "opened under him");
    let row = row_of(&opened, "NEARBY");
    assert!(row.contains("3 #h lanes Are Rewoven"), "{row:?} isn't back");
    assert!(!row.contains("gone"), "{row:?} is said gone still");
    drop(opened);
    // The realm's next window, whose node holds no such cell and
    // which watched nothing go, says what it was and how long
    // ago a window last saw it.
    let opens = Opens {
        last: state.last("home"),
        ..opens_on(script, Came::Named)
    };
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    opened.window.clock = || NOW + 5 * 3600 + 300;
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "ls");
    let row = row_of(&opened, "NEARBY");
    // A row this narrow cuts the name to say both.
    assert!(row.contains("3    lanes Are"), "{row:?} isn't named");
    assert!(row.contains("last seen 3 h  NEARBY"), "{row:?}");
    // What it was called is all he has of it, so a part of that
    // name names it as its number does: to `:b`, which says why
    // it has no cell, to Tab, and to `:bd`, which takes it off.
    let _looked = opened.asked();
    runs(&mut opened, "b rewoven");
    notes(&opened, &["no cell: lanes Are Rewoven", "last seen 3 h"]);
    assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
    opened.type_in(":b rew");
    opened.press(KeyCode::Tab, KeyModifiers::NONE);
    written_and_said(&opened, "b NEARBY", "lanes Are Rewoven \u{b7} 1 of 1");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "bd rewoven");
    notes(&opened, &["buffer 3 deleted"]);
}

#[test]
fn a_buffer_follows_its_session_to_the_address_the_node_holds_it_under_now() {
    let mut opened = among_turns();
    buffered(&mut opened, &["MIRROR", "NEARBY"]);
    let hears = |opened: &mut Opened, said: Value| {
        opened
            .window
            .hear(Told::Node(Heard::Answer(said)))
            .expect("it hears");
    };
    // The lanes' session as the node holds it under another
    // address: a cell goes by its session's letters until its
    // quest names it, and is one cell to him all the while.
    let under = |address: &str| {
        let mut lanes = turned(address, "lanes Are Woven", "quiet", 31);
        lanes["id"] = json!("NEARBY");
        lanes
    };
    // The node lets the old address go and holds the session
    // under a new one: the buffer is that one, under its number,
    // and the cell before the one shown still.
    hears(&mut opened, json!({"gone": ["cell:NEARBY"]}));
    hears(&mut opened, json!({"changed": [under("LANES2")]}));
    runs(&mut opened, "ls");
    let row = row_of(&opened, "lanes Are Woven");
    assert!(row.contains("3 #h lanes Are Woven"), "{row:?} isn't it");
    assert!(row.ends_with("LANES2"), "{row:?} is at the old address");
    assert!(!row.contains("gone"), "{row:?} is said gone");
    // Its number opens it where it is now, the list left.
    runs(&mut opened, "b 3");
    let asked = opened.asked();
    assert_eq!(asked.last().map(String::as_str), Some("join LANES2"));
    opened.hears_joined("LANES2", "echo at LANES2; sleep 30");
    opened.until("at LANES2");
    shows_in_normal(&opened, "LANES2");
    // Named anew while it is the cell shown, the node holding
    // both for a moment: the window is on the same cell under
    // its new address once the old is let go, and joins nothing
    // again, the join it has being the session's.
    hears(&mut opened, json!({"changed": [under("WOVEN3")]}));
    assert_eq!(opened.window.cell.address, "LANES2", "it moved early");
    hears(&mut opened, json!({"gone": ["cell:LANES2"]}));
    assert_eq!(opened.window.cell.address, "WOVEN3");
    assert_eq!(opened.window.buffers.number("WOVEN3"), Some(3));
    assert_eq!(opened.window.buffers.number("LANES2"), None);
    let joins = |ask: &String| ask.starts_with("join");
    assert!(!opened.asked().iter().any(joins), "it was joined again");
    shows_in_normal(&opened, "WOVEN3");
}

#[test]
fn what_he_saw_of_a_cell_and_where_he_was_follow_it_to_its_new_address() {
    let (opens, state) = keeping("follows", "echo ready; sleep 30", Came::Named);
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    let lanes = turned("NEARBY", "lanes Are Woven", "quiet", 30);
    node_says(&mut opened, std::slice::from_ref(&lanes));
    buffered(&mut opened, &["NEARBY"]);
    let join = opened.window.join;
    let hears = |opened: &mut Opened, said: Value| {
        let heard = Told::Node(Heard::Answer(said));
        opened.window.hear(heard).expect("it hears");
    };
    // The lanes take a new address and another turn while he is
    // on the gate: the turn he saw of them is the one seen of
    // the cell they are now, so the later one is news of it.
    let mut renamed = turned("LANES2", "lanes Are Woven", "quiet", 31);
    renamed["id"] = json!("NEARBY");
    hears(&mut opened, json!({"gone": ["cell:NEARBY"]}));
    hears(&mut opened, json!({"changed": [renamed]}));
    let turn = opened.window.order.turns.get("LANES2").cloned();
    let seen = &opened.window.seen;
    assert!(seen.changed("LANES2", turn.as_deref()), "seen of no cell");
    // The gate, where he was last, takes one while the keys are
    // the window's: the realm's next bare portal opens on it as
    // it is called now, and the join that holds his marks and
    // the places he jumped from is the one it was.
    assert_eq!(kept_under(&state).as_deref(), Some("GATE01"));
    let mut gate = says("GATE02", "Gate on a Room", "moving");
    gate["id"] = json!("s1");
    hears(&mut opened, json!({"changed": [gate]}));
    hears(&mut opened, json!({"gone": ["cell:GATE01"]}));
    assert_eq!(opened.window.cell.address, "GATE02");
    assert_eq!(kept_under(&state).as_deref(), Some("GATE02"));
    assert_eq!(opened.window.join, join, "it was joined anew");
}

#[test]
fn a_buffer_asked_for_before_its_cell_is_up_opens_once_the_node_holds_it() {
    let mut opened = among_turns();
    buffered(&mut opened, &["MIRROR", "NEARBY"]);
    let hears = |opened: &mut Opened, heard: Heard| {
        opened.window.hear(Told::Node(heard)).expect("it hears");
    };
    // What a node started again says first: the cells it holds
    // now, and so none of those it has yet to hear of again.
    let holds = |cells: &[&Value]| Heard::Answer(json!({"records": cells}));
    let gate = turned("GATE01", "Gate on a Room", "moving", 10);
    let mirror = says("MIRROR", "The Mirror Builds", "needs-you");
    let lanes = turned("NEARBY", "lanes Are Woven", "quiet", 30);
    // The node is started again under the open window: it hangs
    // up, and answers again holding the gate alone, its other
    // sessions yet to come back to it. A buffer asked for then
    // is waited for, and the node is asked nothing.
    hears(&mut opened, Heard::Silent);
    hears(&mut opened, holds(&[&gate]));
    runs(&mut opened, "b 3");
    let waits = ["lanes Are Woven isn't up yet", "opens when it is"];
    notes(&opened, &waits);
    // The wait stands while the node is silent again and while
    // it holds no more; then it holds the rest, and the lanes
    // open unasked.
    hears(&mut opened, Heard::Silent);
    hears(&mut opened, holds(&[&gate]));
    notes(&opened, &waits);
    assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
    let _ = opened.gathers();
    hears(&mut opened, holds(&[&gate, &mirror, &lanes]));
    asked_for_and_shown(&mut opened, "NEARBY");
    // It came at no key of his then: no look is asked after.
    assert_eq!(opened.gathers(), 0, "a buffer come up asked of a look");
    // One he asks for and then goes from the cell he asked from
    // is said once it's up, and nothing moves under his hands.
    hears(&mut opened, holds(&[&gate, &lanes]));
    runs(&mut opened, "b 2");
    notes(
        &opened,
        &["The Mirror Builds isn't up yet", "opens when it is"],
    );
    runs(&mut opened, "b 1");
    asked_for_and_shown(&mut opened, "GATE01");
    hears(&mut opened, holds(&[&gate, &mirror, &lanes]));
    notes(&opened, &["The Mirror Builds is up", ":b 2 opens it"]);
    assert_eq!(opened.asked(), [""; 0], "it was opened under him");
    // Escape calls a wait off, as it cancels everywhere: up
    // after it, the buffer is opened by nothing but him. The
    // Escape that Shift sends on to the cell is the cell's.
    hears(&mut opened, holds(&[&gate, &lanes]));
    runs(&mut opened, "b 2");
    notes(
        &opened,
        &["The Mirror Builds isn't up yet", "opens when it is"],
    );
    // So is one pressed while the keys are the cell's, which
    // only gives Normal back.
    opened.press(KeyCode::Esc, KeyModifiers::SHIFT);
    opened.type_in("i");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let wanted = opened.window.buffers.wanted();
    assert_eq!(wanted, Some(("MIRROR", "GATE01")), "the cell's Escape");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    hears(&mut opened, holds(&[&gate, &mirror, &lanes]));
    assert_eq!(opened.asked(), [""; 0], "a wait called off opened it");
    // With none of the others up, the next buffer is waited
    // for as one named is.
    hears(&mut opened, holds(&[&gate]));
    opened.type_in("]b");
    notes(
        &opened,
        &["The Mirror Builds isn't up yet", "opens when it is"],
    );
    // Still not up once the node has been back five minutes,
    // it is waited for no more, and the line says why it has no
    // cell; up after that, it is opened by nothing but him.
    opened.window.clock = || NOW + 300;
    hears(&mut opened, holds(&[&gate]));
    notes(&opened, &["no cell: The Mirror Builds", "gone 5 min"]);
    hears(&mut opened, holds(&[&gate, &mirror]));
    notes(&opened, &["no cell: The Mirror Builds", "gone 5 min"]);
    assert_eq!(opened.asked(), [""; 0], "a wait given up opened it");
}

#[test]
fn a_buffer_with_no_cell_says_its_session_ended_apart_from_a_machine_not_reached() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let lanes = says("NEARBY", "lanes Are Woven", "quiet");
    let rooms = says("ROOMS1", "Rooms Link", "quiet");
    node_says(&mut opened, &[lanes.clone(), rooms]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    buffered(&mut opened, &["NEARBY", "ROOMS1"]);
    assert_eq!(opened.states(), 0, "asked while each buffer has its cell");
    // The node lets both go: it's asked what became of them once.
    let gone = json!({"gone": ["cell:NEARBY", "cell:ROOMS1"]});
    let heard = Told::Node(Heard::Answer(gone));
    opened.window.hear(heard).expect("it hears");
    node_says(&mut opened, &[]);
    assert_eq!(opened.states(), 1, "asked once as their cells went");
    // One ended twelve minutes ago; the other's machine hasn't
    // been reached for three, which is no end.
    let since = (NOW - 180) * 1000;
    let says_states = |opened: &mut Opened, states: Option<Value>| {
        let states = states.and_then(|states| states.as_array().cloned());
        let heard = Told::Reach(Answered::States(states));
        opened.window.hear(heard).expect("it hears");
    };
    let states = json!([
        {"key": "session:NEARBY", "kind": "session", "state": "ended",
            "machine": "kestrel", "at": "2026-12-08T11:48:00.000Z"},
        {"key": "session:ROOMS1", "kind": "session", "state": "unreachable",
            "machine": "room-7", "at": "2026-12-08T11:00:00.000Z",
            "presence": {"unreachableSince": since}},
        {"key": "session:GATE01", "kind": "session", "state": "busy"},
    ]);
    says_states(&mut opened, Some(states));
    runs(&mut opened, "ls");
    let row = row_of(&opened, "NEARBY");
    assert!(row.contains("ended 12 min  NEARBY"), "{row:?}");
    let row = row_of(&opened, "ROOMS1");
    assert!(row.contains("not reached 3 min  ROOMS1"), "{row:?}");
    assert_eq!(opened.states(), 0, "asked again within the minute");
    // Its number says which machine, since that says whether
    // it's one he expects away.
    runs(&mut opened, "b 3");
    notes(
        &opened,
        &["no cell: Rooms Link", "not reached 3 min on room-7"],
    );
    runs(&mut opened, "b 2");
    notes(&opened, &["no cell: lanes Are Woven", "ended 12 min"]);
    // A node that didn't say leaves what it last said, and one
    // just back from a silence that says a machine isn't
    // reached is taken at its word.
    says_states(&mut opened, None);
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    runs(&mut opened, "ls");
    assert_eq!(opened.states(), 0, "a silent node was asked");
    node_says(&mut opened, &[]);
    let row = row_of(&opened, "ROOMS1");
    assert!(row.contains("not reached 3 min  ROOMS1"), "{row:?}");
    // He comes to the list a minute on: it's asked again.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.window.clock = || NOW + 60;
    runs(&mut opened, "ls");
    assert_eq!(opened.states(), 1, "what it said is a minute old");
    // The machine is reached and its session lives: its row
    // says what it would had nothing been said of it.
    let lives = json!([{"key": "session:ROOMS1", "state": "idle", "machine": "room-7"}]);
    says_states(&mut opened, Some(lives));
    opened.type_in("j");
    let row = row_of(&opened, "ROOMS1");
    assert!(row.contains("node back 1 min  ROOMS1"), "{row:?}");
    // A cell held again has become nothing.
    node_says(&mut opened, &[lanes]);
    let row = row_of(&opened, "NEARBY");
    assert!(!row.contains("ended"), "{row:?} is said ended still");
}

#[test]
fn a_buffer_whose_session_a_boot_ended_says_whether_the_node_brings_it_back() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let lanes = says("NEARBY", "lanes Are Woven", "quiet");
    let rooms = says("ROOMS1", "Rooms Link", "quiet");
    let mirror = says("MIRROR", "The Mirror Builds", "quiet");
    node_says(&mut opened, &[lanes.clone(), rooms, mirror]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    buffered(&mut opened, &["NEARBY", "ROOMS1", "MIRROR"]);
    // The node holds none of the three, and was never silent
    // under this window: no five minutes are given them.
    let gone = json!({"gone": ["cell:NEARBY", "cell:ROOMS1", "cell:MIRROR"]});
    let heard = Told::Node(Heard::Answer(gone));
    opened.window.hear(heard).expect("it hears");
    node_says(&mut opened, &[]);
    assert_eq!(opened.states(), 1, "asked once as their cells went");
    let says_states = |opened: &mut Opened, returning: [Value; 3]| {
        let ended = |address: &str, returning: &Value| {
            json!({"key": format!("session:{address}"), "kind": "session",
                "state": "ended", "machine": "kestrel",
                "at": "2026-12-08T11:48:00.000Z", "returning": returning})
        };
        let [lanes, rooms, mirror] = &returning;
        let states = vec![
            ended("NEARBY", lanes),
            ended("ROOMS1", rooms),
            ended("MIRROR", mirror),
        ];
        let heard = Told::Reach(Answered::States(Some(states)));
        opened.window.hear(heard).expect("it hears");
    };
    // The node says which it brings back: one waits, one was
    // refused until the machine next boots, one is let go.
    let later = "its start was refused for now, and it is asked again";
    let never = "its start was refused, and it isn't asked again until \
                 this machine restarts";
    let waits = json!({"state": "waits", "was": "h1", "why": later});
    let failed = json!({"state": "failed", "was": "h2", "why": never});
    let steers = "it runs\u{1b}[2J already";
    let let_go = json!({"state": "let-go", "was": "h3", "why": steers});
    says_states(&mut opened, [waits.clone(), failed.clone(), let_go]);
    runs(&mut opened, "ls");
    for row in [
        "waits to start  NEARBY",
        "not brought back  ROOMS1",
        "let go  MIRROR",
    ] {
        assert!(opened.rows().iter().any(|is| is.contains(row)), "{row}");
    }
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The lanes' log and the mirror's are on this machine: one
    // not brought back says how its record is read, and one
    // that's coming says what opens it and no more.
    let folder = crate::wrote::Folder::of("boot-ended-read");
    let wrote = [crate::wrote::typed("e1", "Weave the lanes")];
    for session in ["NEARBY", "MIRROR"] {
        let named = format!("2026-12-09T10-00-00-000Z_{session}.jsonl");
        folder.log(&named, None, &wrote);
    }
    opened.window.logs = Some(folder.0.clone());
    // One that's coming is waited for, with the node's why; one
    // that isn't says so, and is no wait.
    runs(&mut opened, "b 2");
    let coming = ["lanes Are Woven isn't up yet", later];
    notes(&opened, &coming);
    let wanted = Some(("NEARBY", "GATE01"));
    assert_eq!(opened.window.buffers.wanted(), wanted);
    runs(&mut opened, "b 3");
    let refused = format!("not brought back: {never}");
    notes(&opened, &["no cell: Rooms Link", &refused]);
    runs(&mut opened, "b 4");
    let ran = "let go: it runs [2J already";
    let let_go = ["no cell: The Mirror Builds", ran, ":Record 4 reads it"];
    notes(&opened, &let_go);
    assert_eq!(opened.window.buffers.wanted(), wanted, "another's refusal");
    // It's waited for as long as the node says it's coming,
    // past any five minutes, and the node is asked by the
    // minute while it says so.
    opened.states();
    opened.window.clock = || NOW + 360;
    node_says(&mut opened, &[]);
    assert_eq!(opened.window.buffers.wanted(), wanted, "given up");
    notes(&opened, &let_go);
    assert_eq!(opened.states(), 1, "what it says of a return is old");
    // The node gives it up: so does the window, and says why.
    says_states(&mut opened, [failed.clone(), failed.clone(), Value::Null]);
    notes(
        &opened,
        &["no cell: lanes Are Woven", &refused, ":Record 2 reads it"],
    );
    assert_eq!(opened.window.buffers.wanted(), None, "waited for still");
    // Asked of the machine and not here yet, it's coming still;
    // once held it's said by its number, so nothing moves
    // under his hands this long after he asked.
    let asked = json!({"state": "asked", "was": "h1"});
    says_states(&mut opened, [asked, failed, Value::Null]);
    runs(&mut opened, "ls");
    let row = "starting again  NEARBY";
    assert!(opened.rows().iter().any(|is| is.contains(row)), "{row}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "b 2");
    let begun = ["lanes Are Woven isn't up yet", "it is being started again"];
    notes(&opened, &begun);
    opened.asked();
    node_says(&mut opened, &[lanes]);
    notes(&opened, &["lanes Are Woven is up", ":b 2 opens it"]);
    assert_eq!(opened.asked(), [""; 0], "it was opened under him");
    // A silent node's last word is no word on what it does now.
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    runs(&mut opened, "b 3");
    notes(&opened, &["Rooms Link isn't up yet", "opens when it is"]);
}

#[test]
fn from_a_buffer_the_node_let_go_bn_is_the_next_by_number_and_bp_the_one_before() {
    // The node lets the gate go while it is the cell shown: it is
    // the first buffer still, and the others are gone round from
    // its place.
    let let_go = |opened: &mut Opened| {
        buffered(opened, &["MIRROR", "NEARBY", "ROOMS1"]);
        let gone = json!({"gone": ["cell:GATE01"]});
        let heard = Told::Node(Heard::Answer(gone));
        opened.window.hear(heard).expect("it hears");
    };
    let mut opened = among_turns();
    let_go(&mut opened);
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "MIRROR");
    let mut opened = among_turns();
    let_go(&mut opened);
    runs(&mut opened, "bp");
    asked_for_and_shown(&mut opened, "ROOMS1");
}

#[test]
fn a_cell_is_no_buffer_until_he_opens_it_and_is_one_from_then() {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // The lanes come to the node: a cell it holds, and no buffer.
    node_says(&mut opened, &[says("NEARBY", "lanes Are Woven", "quiet")]);
    runs(&mut opened, "bn");
    said_in_normal(&opened, "no other buffer");
    runs(&mut opened, "b nearby");
    said_in_normal(&opened, "E94: No matching buffer for nearby");
    assert_eq!(opened.asked(), [""; 0], "a cell that is no buffer");
    // Opened by the leader's n, the mirror is one, as a cell is
    // whichever key opens it; `:e` opens the lanes as another.
    opened.type_in(" n");
    asked_for_and_shown(&mut opened, "MIRROR");
    runs(&mut opened, "e nearby");
    asked_for_and_shown(&mut opened, "NEARBY");
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "GATE01");
    runs(&mut opened, "bn");
    asked_for_and_shown(&mut opened, "MIRROR");
}
