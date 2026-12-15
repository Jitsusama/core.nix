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
    let asked = Told::Outside(door::Outside::Show(asked));
    let ended = opened.window.hear(asked).expect("it hears");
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
    let asked = Told::Outside(door::Outside::Show(asked));
    let ended = opened.window.hear(asked);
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
fn what_came_of_an_ask_from_outside_is_journalled_in_a_word_of_four() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    let (heard, journal, folder) = journal::tests::listening("asked-outside");
    opened.window.journal = journal;
    asks_outside(&mut opened, "GATE01");
    asks_outside(&mut opened, "NOPE01");
    // A cell it began to open isn't shown yet, and its socket
    // tells the caller so: the journal says the same, and says
    // it again of an ask that finds the cell opening already.
    asks_outside(&mut opened, "MIRROR");
    asks_outside(&mut opened, "MIRROR");
    // An ask heard late was refused nothing its caller heard of:
    // the caller was told the window didn't answer.
    let long = door::PATIENCE + Duration::from_secs(1);
    let late = Instant::now().checked_sub(long);
    if let Some(since) = late {
        asked_outside_at(&mut opened, "LATE01", since);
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
    assert_eq!(came("MIRROR"), "opening", "a cell it began to open");
    let opening = |entry: &&String| {
        entry.contains("PORTAL_ASKED=MIRROR\n") && entry.contains("PORTAL_ASKED_CAME=opening\n")
    };
    let twice = entries.iter().filter(opening).count();
    assert_eq!(twice, 2, "both asks for the cell opening: {entries:?}");
    if late.is_some() {
        assert_eq!(came("LATE01"), "unanswered", "an ask heard late");
    }
    journal::tests::gone(&folder);
}

#[test]
fn a_cell_the_window_can_t_ask_its_node_for_is_refused_and_not_said_to_be_opening() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    // What asks the node has ended, as it has in a portal that is
    // ending: the window holds the cell and can open none.
    opened.asked = mpsc::channel().1;
    let answered = asks_outside(&mut opened, "MIRROR");
    let cant = "it can no longer ask its node, so it opens no cell at MIRROR";
    let words = format!("{cant}; ask another window or open one");
    let wont = refused(Code::NodeSilent, &words);
    assert_eq!(answered.try_recv(), Ok(wont), "a cell it can't ask for");
    assert_eq!(opened.window.opening, None, "it holds one as opening");
    notes(&opened, &["nothing is left to ask the node"]);
}

#[test]
fn a_silent_node_s_held_cell_is_asked_for_and_a_late_ask_for_none_held_is_late() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    // Heard late, an ask is said so whatever it named: nothing is
    // judged of a cell for a caller that was told nothing came.
    let long = door::PATIENCE + Duration::from_secs(1);
    if let Some(since) = Instant::now().checked_sub(long) {
        let answered = asked_outside_at(&mut opened, "NOPE01", since);
        let late = refused(Code::TooLate, "its window heard too late to answer");
        assert_eq!(answered.try_recv(), Ok(late), "late, for no cell held");
    }
    // A node gone silent is asked all the same for a cell the
    // window holds: the join opens it once the node answers.
    opened.asked();
    let silent = Told::Node(Heard::Silent);
    opened.window.hear(silent).expect("it hears");
    let answered = asks_outside(&mut opened, "MIRROR");
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "a held cell, its node silent");
    assert_eq!(opened.asked(), ["join MIRROR"], "what the node was asked");
}

#[test]
fn an_ask_from_outside_for_the_cell_shown_calls_off_one_an_ask_from_outside_began() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    // Read by the terminal before either ask was answered.
    let before = Instant::now();
    let answered = asks_outside(&mut opened, "MIRROR");
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "a cell it doesn't show");
    assert_eq!(opened.asked(), ["join MIRROR"], "what the node was asked");
    // Asked next for the cell it shows still, it says that one is
    // shown: the mirror's join, answered after, must open nothing.
    let answered = asks_outside(&mut opened, "GATE01");
    let shown = Ok(Ok(Came::Shown));
    assert_eq!(answered.try_recv(), shown, "the cell shown still");
    assert_eq!(opened.window.opening, None, "the mirror opens still");
    notes(&opened, &["shown from outside"]);
    // No key of his called it off, so what he was typing as the
    // two asks moved the window is nobody's to its end: an i among
    // it would give the gate what follows.
    let mode = |opened: &Opened| opened.window.modes.mode.clone();
    opened.pressed_at(KeyCode::Char('i'), before);
    assert_eq!(mode(&opened), Mode::Normal, "an i typed as it was left");
    // Once he could have read the line, i gives the keys as anywhere.
    let later = Instant::now() + Duration::from_secs(60);
    opened.pressed_at(KeyCode::Char('i'), later);
    assert_eq!(mode(&opened), Mode::Cell, "an i typed once he had read it");
    let joins = joins(&opened, "MIRROR", "echo mirror; sleep 30");
    opened.window.hear(joins).expect("it hears");
    let on = &opened.window.cell.address;
    assert_eq!(on, "GATE01", "a join called off was opened");
}

#[test]
fn an_ask_from_outside_for_the_cell_shown_leaves_a_cell_his_own_key_is_opening() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    runs(&mut opened, "e MIRROR");
    assert_eq!(opened.asked(), ["join MIRROR"], "what his command asked");
    // A program asks for the cell shown still: it is shown, and
    // what he asked for himself is no program's to call off.
    let answered = asks_outside(&mut opened, "GATE01");
    let shown = Ok(Ok(Came::Shown));
    assert_eq!(answered.try_recv(), shown, "the cell shown still");
    let his = Some("MIRROR".to_owned());
    assert_eq!(opened.window.opening, his, "the cell he asked for");
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let on = &opened.window.cell.address;
    assert_eq!(on, "MIRROR", "the cell his command opened");
}

#[test]
fn an_ask_from_outside_for_a_session_that_ended_leaves_the_window_its_turn_to_another() {
    // The rooms' session has ended for good, and the window turns
    // to its other buffer, the gate, whose join is yet to answer.
    let mut opened = on_rooms_that_end_with(0);
    super::super::naming::falls_a_fourth_time(&mut opened);
    assert_eq!(opened.asked(), ["join GATE01"], "the turn to the gate");
    // Asked from outside for the rooms, which it shows until the
    // gate comes: the turn is the window's own and goes on, where
    // calling it off would end the window and its buffers with it.
    let answered = asks_outside(&mut opened, "ROOMS1");
    let shown = Ok(Ok(Came::Shown));
    assert_eq!(answered.try_recv(), shown, "the cell shown still");
    let turning = Some("GATE01".to_owned());
    assert_eq!(opened.window.opening, turning, "the buffer it turns to");
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    let on = &opened.window.cell.address;
    assert_eq!(on, "GATE01", "the buffer it turned to");
}

// Two asks from outside inside one join's wait ended the window all
// the same: the first, for another cell, made the turn's open its
// own, and the second then called it off.
#[test]
fn two_asks_from_outside_as_the_window_turns_from_a_session_that_ended_leave_it_open() {
    let mut opened = on_rooms_that_end_with(0);
    super::super::naming::falls_a_fourth_time(&mut opened);
    // A program asks for the gate, the very buffer it turns to: the
    // open stays the turn's, asked of the node once, and is still
    // all that keeps the window.
    let answered = asks_outside(&mut opened, "GATE01");
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "the buffer it turns to");
    assert_eq!(opened.asked(), ["join GATE01"], "the turn's one ask");
    // Asked next for the rooms, shown until the gate comes, it calls
    // nothing off: with no open left the window would end.
    let answered = asks_outside(&mut opened, "ROOMS1");
    let shown = Ok(Ok(Came::Shown));
    assert_eq!(answered.try_recv(), shown, "the cell shown still");
    let turning = Some("GATE01".to_owned());
    assert_eq!(opened.window.opening, turning, "the open that keeps it");
    // Read by the terminal before the gate came.
    let before = Instant::now();
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    let on = &opened.window.cell.address;
    assert_eq!(on, "GATE01", "the buffer it came to");
    // It came by the window's own turn, which no ask took over:
    // what he typed as it came isn't kept from it.
    opened.pressed_at(KeyCode::Char('i'), before);
    let mode = &opened.window.modes.mode;
    assert_eq!(*mode, Mode::Cell, "an i typed as it came");
}

// An ask for a cell that was opening already asked the node for it
// again and made the open its own, so a cell his own command was
// opening came as one no key of his had asked for.
#[test]
fn an_ask_from_outside_for_a_cell_his_own_key_is_opening_asks_nothing_and_leaves_it_his() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    runs(&mut opened, "e MIRROR");
    assert_eq!(opened.asked(), ["join MIRROR"], "what his command asked");
    let his = ["opening The Mirror Builds", "Esc leaves it"];
    notes(&opened, &his);
    // His launcher asks for the same cell, by its address as a
    // shell types one.
    let answered = asks_outside(&mut opened, "mirror");
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "the cell he is opening");
    assert_eq!(opened.asked(), [""; 0], "the node was asked for it again");
    notes(&opened, &his);
    // Read by the terminal before the cell came.
    let before = Instant::now();
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    shows_the_cell(&opened, "MIRROR");
    // His own command went there, so it comes as any cell he
    // opens: the line says nothing of an ask, and what he typed
    // as it came is his.
    let said = opened.window.modes.note.clone().unwrap_or_default();
    let said = said.join(" ");
    assert!(!said.contains("from outside"), "of his own open: {said}");
    opened.pressed_at(KeyCode::Char('i'), before);
    let mode = &opened.window.modes.mode;
    assert_eq!(*mode, Mode::Cell, "an i typed as it came");
}

#[test]
fn a_second_ask_from_outside_for_the_cell_one_is_opening_asks_its_node_nothing_anew() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    let opening = Ok(Ok(Came::Opening));
    let answered = asks_outside(&mut opened, "MIRROR");
    assert_eq!(answered.try_recv(), opening, "a cell it doesn't show");
    assert_eq!(opened.asked(), ["join MIRROR"], "what the first asked");
    let asked = "asked from outside";
    let line = ["opening The Mirror Builds", asked, "Esc leaves it"];
    notes(&opened, &line);
    let answered = asks_outside(&mut opened, "MIRROR");
    assert_eq!(answered.try_recv(), opening, "the cell it is opening");
    assert_eq!(opened.asked(), [""; 0], "the node was asked for it again");
    notes(&opened, &line);
    // It is an ask's open still, and comes as one.
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    shows_the_cell(&opened, "MIRROR");
    notes(&opened, &["shown from outside"]);
}

// An ask's own open goes on in that turn too, to a cell that is
// neither the one shown nor the buffer the window was turning to.
#[test]
fn an_open_an_ask_from_outside_began_as_the_window_turns_goes_on_to_its_own_cell() {
    let mut opened = on_rooms_that_end_with(0);
    super::super::naming::falls_a_fourth_time(&mut opened);
    assert_eq!(opened.asked(), ["join GATE01"], "the turn to the gate");
    let answered = asks_outside(&mut opened, "NEARBY");
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "the lanes, asked for");
    let answered = asks_outside(&mut opened, "ROOMS1");
    let shown = Ok(Ok(Came::Shown));
    assert_eq!(answered.try_recv(), shown, "the cell shown still");
    let kept = Some("NEARBY".to_owned());
    assert_eq!(opened.window.opening, kept, "the open that keeps it");
    let asked = "asked from outside";
    let line = ["opening lanes Are Woven", asked, "Esc closes the window"];
    notes(&opened, &line);
    // The turn's own join answers late, of no cell it opens now.
    let late = joins(&opened, "GATE01", "echo the gate again; sleep 30");
    let ended = opened.window.hear(late).expect("it hears");
    assert_eq!(ended, None, "the turn's late answer ended the window");
    shows_the_cell(&opened, "ROOMS1");
    notes(&opened, &line);
    let joined = joins(&opened, "NEARBY", "echo at the lanes; sleep 30");
    let ended = opened.window.hear(joined).expect("it hears");
    assert_eq!(ended, None, "the cell asked for ended the window");
    let (_, ended) = opened.until("at the lanes");
    assert_eq!(ended, None, "the window ended on the cell asked for");
    shows_the_cell(&opened, "NEARBY");
    // The line says which session ended, as at any turn, and then
    // that a program chose the cell in its place: it is not the
    // buffer the window was turning to.
    let ended = "Rooms Link to Rooms ended";
    let waited = "waited for 3 times in 5 min, no more";
    let chosen = "shown from outside";
    notes(&opened, &[ended, waited, ":bd 2 unlists it", chosen]);
}

// What a cell asks of him is said before who chose it, in no turn
// as in one: the line of a cell that asks keeps the ask alone.
#[test]
fn a_cell_shown_from_outside_that_asks_of_him_says_its_ask_alone() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    opened.gives();
    let mut lanes = says("NEARBY", "lanes Are Woven", "needs-you");
    lanes["asks"] = json!("Shall I land it?");
    node_says(&mut opened, &[lanes]);
    opened.waits(&[]);
    let answered = asks_outside(&mut opened, "NEARBY");
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "the lanes, asked for");
    opened.hears_joined("NEARBY", "echo at NEARBY; sleep 30");
    opened.until("at NEARBY");
    shows_the_cell(&opened, "NEARBY");
    notes(&opened, &["Shall I land it?", "i types to the cell"]);
}

// One ask from outside ended the window in that turn too, where the
// cell it named couldn't be joined: the ask had taken the turn's
// open over, and nothing was left opening once it was refused.
#[test]
fn a_cell_asked_for_from_outside_that_can_t_be_joined_leaves_a_window_its_turn_to_another() {
    let mut opened = on_rooms_that_end_with(0);
    super::super::naming::falls_a_fourth_time(&mut opened);
    assert_eq!(opened.asked(), ["join GATE01"], "the turn to the gate");
    let answered = asks_outside(&mut opened, "NEARBY");
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "the lanes, asked for");
    assert_eq!(opened.asked(), ["join NEARBY"], "what the ask asked");
    // The node holds nothing to join there: the window goes on to
    // the gate, the buffer it was turning to, and says both.
    let refused = refuses(&opened, "NEARBY");
    let ended = opened.window.hear(refused).expect("it hears");
    assert_eq!(ended, None, "a cell refused ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "the turn it goes on with");
    let cant = "NEARBY has nothing to join";
    let closes = "Esc closes the window";
    notes(&opened, &[cant, "opening Gate on a Room", closes]);
    // Read by the terminal before the gate came.
    let before = Instant::now();
    opened.hears_joined("GATE01", "echo the gate again; sleep 30");
    opened.until("the gate again");
    let on = &opened.window.cell.address;
    assert_eq!(on, "GATE01", "the buffer it came to");
    // It came by the window's own turn and no ask: what he typed
    // as it came isn't kept from it, as an ask's cell would be.
    opened.pressed_at(KeyCode::Char('i'), before);
    let mode = &opened.window.modes.mode;
    assert_eq!(*mode, Mode::Cell, "an i typed as it came");
}

#[test]
fn a_window_s_record_says_what_an_ask_from_outside_made_of_it_as_its_caller_is_answered() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 15));
    opened.until("ready");
    let state = State::of("out-rec");
    // Journals nowhere, so the case writes nothing to the journal of the
    // session that runs it, and takes shows it lets drop: the ask below
    // is handed to the window itself, never over the socket.
    let served = crate::served::Served::silent(Some(&state.0), None);
    opened.window.shows.serves(served.taking(drop));
    let (answer, answered) = mpsc::channel();
    let asked = door::Asked {
        address: "MIRROR".to_owned(),
        by: None,
        at: Instant::now(),
        answer,
    };
    // The window's answer alone, with nothing of what follows each
    // thing it hears: a caller that reads the record as it is
    // answered reads what it was just told.
    let asked = door::Outside::Show(asked);
    opened.window.asked_from_outside(&asked);
    let opening = Ok(Ok(Came::Opening));
    assert_eq!(answered.try_recv(), opening, "what its caller is told");
    let named = std::process::id().to_string();
    let socket = state.0.join("portal/windows").join(named);
    let mut caller = daemon_client::Client::connect(&socket);
    let listed = caller.ask(&json!({"id": 7, "ask": "list", "kind": "window"}));
    let opens = &listed["records"][0]["opening"];
    assert_eq!(*opens, "MIRROR", "its record as it answered: {listed}");
}
