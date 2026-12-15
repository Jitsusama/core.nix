//! A join that had run and ended by itself: where no session's end
//! explains it the window stays on its cell and makes the join
//! again, and where one does under a lone window it waits for the
//! session as a window among buffers does.

use super::super::ending::two_builds;
use super::super::*;
use super::{WAITING, its_join_ends, journalled, types_on_with_its_wait_over, until_its_join_ends};

/// What the line says while a join lost is made again.
const AGAIN: &str = "joining it again";

/// What the line says of a lone window's wait, which he may not
/// want to sit out.
const CLOSES: &str = ":q closes";

/// Has the join shown be one that has run a while, as one lost has.
fn ran_a_while(opened: &mut Opened) {
    let long = Instant::now().checked_sub(Duration::from_secs(10));
    opened
        .window
        .rejoins
        .made(long.expect("a clock ten seconds old"));
}

/// A window on the gate alone, whose join has run a while and ends
/// with `code` once it's told to go on.
fn alone_on_a_gate_that_ends_with(code: u8) -> Opened {
    alone_on_a_gate_that_ends_by(&format!("exit {code}"))
}

/// A window on the gate alone, whose join has run a while and ends
/// by what `ends` runs once it's told to go on.
fn alone_on_a_gate_that_ends_by(ends: &str) -> Opened {
    alone_on_a_gate(ends, 60)
}

/// The same in a window this many columns wide.
fn alone_on_a_gate(ends: &str, wide: u16) -> Opened {
    let script = format!("echo ready; read -r go; {ends}");
    let mut opened = opened_in(&script, (wide, 15));
    opened.until("ready");
    let gate = turned("GATE01", "Gate on a Room", "moving", 10);
    node_says(&mut opened, &[gate]);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    ran_a_while(&mut opened);
    opened
}

/// Ends the join shown and holds the window to making it again
/// over the cell called `name`.
fn its_join_is_lost(opened: &mut Opened, name: &str) {
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(opened);
    notes(opened, &[&format!("the join to {name} ended"), AGAIN]);
}

/// Ends the join shown and holds the window to waiting for the
/// session of the cell called `name` to begin again.
fn its_session_ends(opened: &mut Opened, name: &str) {
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(opened);
    notes(opened, &[&format!("{name} ended"), WAITING]);
}

/// The same of a window on the gate alone, whose line says how the
/// window is closed meanwhile.
fn its_lone_session_ends(opened: &mut Opened) {
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(opened);
    notes(opened, &["Gate on a Room ended", WAITING, CLOSES]);
}

/// Hears the node say a thing, which ends no window.
fn node_tells(opened: &mut Opened, heard: Heard) {
    let ended = opened.window.hear(Told::Node(heard)).expect("it hears");
    assert_eq!(ended, None, "what the node said ended the window");
}

/// The node's word that it holds the cell at `address` no more.
fn lets_go(address: &str) -> Heard {
    Heard::Answer(json!({"gone": [format!("cell:{address}")]}))
}

/// Hears the node answer that the machine of the cell at `address`
/// isn't reached, which joins nothing now and may yet.
fn hears_unreached(opened: &mut Opened, address: &str) {
    let cell = cells::at(&opened.window.held, address).expect("it's held");
    let unreached = Failure::new(
        Exit::Unavailable,
        format!("{address}'s machine isn't answering"),
    );
    let told = Told::Reach(Answered::Words(Box::new(cell), Err(unreached)));
    let ended = opened.window.hear(told).expect("it hears");
    assert_eq!(ended, None, "a machine not reached ended the window");
}

/// Holds the window to having ended as a join that ended with
/// `code` ends one.
fn went_with(ended: Option<&Ended>, code: i32) {
    assert!(
        matches!(ended, Some(Ended::Went { code: Some(ended), .. }) if *ended == code),
        "the window didn't end as its join did: {ended:?}"
    );
}

#[test]
fn a_join_that_had_run_and_fails_under_a_lone_buffer_is_made_again_where_it_was() {
    let (heard, journal, folder) = crate::journal::tests::listening("lost");
    let mut opened = alone_on_a_gate_that_ends_with(1);
    opened.window.journal = journal;
    // The keys are the cell's, as they are while he types to it.
    opened.type_in("i");
    assert!(!in_normal(&opened), "i left the keys the window's");
    its_join_is_lost(&mut opened, "Gate on a Room");
    let lost = journalled(&heard);
    assert!(
        lost.starts_with(
            "MESSAGE=over GATE01 (Gate on a Room) its join ended with 1: joining it again\n"
        ) && lost.ends_with("\nPORTAL_REJOINED=ended with 1: joining it again\n"),
        "a join lost was journalled as {lost:?}"
    );
    assert_eq!(opened.asked(), [""; 0], "the node was asked at once");
    // A second on the node is asked how the cell shown is joined.
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a join ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "its cell wasn't asked for");
    opened.hears_joined(
        "GATE01",
        "echo the gate anew; read -r word; echo heard $word; sleep 30",
    );
    opened.until("the gate anew");
    // A join made again that has run less than a join lost has is
    // one that may have joined nothing: nothing is said of it.
    let early = ended + Duration::from_secs(9);
    assert_eq!(woken_at(&mut opened, early), None, "it ended once joined");
    notes(&opened, &["the join to Gate on a Room ended", AGAIN]);
    // The join made again has lasted: nothing else moved under him.
    let lasted = ended + Duration::from_secs(13);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once joined");
    notes(&opened, &["joined Gate on a Room again"]);
    let made = journalled(&heard);
    assert!(
        made.contains(" its join was made again after ")
            && made.contains("\nPORTAL_REJOINED=was made again after "),
        "a join made again was journalled as {made:?}"
    );
    // The seconds are those it took to be made, and not the ten
    // more it was then held to run.
    let took = made.rsplit(" after ").next().unwrap_or_default();
    let took = took.trim_end().strip_suffix(" s").unwrap_or_default();
    assert!(
        took.parse::<u64>().is_ok_and(|took| took < 10),
        "the while a join made again was held to run is journalled as its wait: {made:?}"
    );
    shows_the_cell(&opened, "GATE01");
    types_on_with_its_wait_over(&mut opened);
    crate::journal::tests::gone(&folder);
}

#[test]
fn a_join_that_had_run_and_failed_is_made_again_for_a_minute_before_the_window_ends_by_it() {
    let (heard, journal, folder) = crate::journal::tests::listening("unmade");
    let mut opened = on_rooms_that_end_with(69);
    opened.window.journal = journal;
    ran_a_while(&mut opened);
    its_join_is_lost(&mut opened, "Rooms Link to Rooms");
    shows_the_cell(&opened, "ROOMS1");
    let lost = journalled(&heard);
    assert!(
        lost.contains(" its join ended with 69: joining it again\n"),
        "a join that failed was journalled as {lost:?}"
    );
    // The node is asked of its cell, and of no other buffer; one
    // whose machine isn't reached is asked again a second on.
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a join ended the window");
    assert_eq!(opened.asked(), ["join ROOMS1"], "its cell wasn't asked for");
    hears_unreached(&mut opened, "ROOMS1");
    let asks = woken_at(&mut opened, ended + Duration::from_secs(2));
    assert_eq!(asks, None, "a machine not reached ended the window");
    assert_eq!(opened.asked(), ["join ROOMS1"], "it wasn't asked for again");
    // A join made again that fails is no end of the window.
    opened.hears_joined("ROOMS1", "echo no way there; exit 7");
    until_its_join_ends(&mut opened);
    shows_the_cell(&opened, "ROOMS1");
    notes(&opened, &["the join to Rooms Link to Rooms ended", AGAIN]);
    // The while has passed with no join that lasted: the window
    // ends as the join lost did, and not as the last one tried.
    let passed = Instant::now() + Duration::from_secs(60);
    went_with(woken_at(&mut opened, passed).as_ref(), 69);
    assert_eq!(
        opened.window.cut,
        Some(69),
        "the shell is told the end of a join tried, not of the join lost"
    );
    let never = journalled(&heard);
    assert!(
        never.contains(" its join wasn't made again after ")
            && never.contains("\nPORTAL_REJOINED=wasn't made again after "),
        "a join never made again was journalled as {never:?}"
    );
    crate::journal::tests::gone(&folder);
}

#[test]
fn a_join_being_made_again_is_left_for_another_buffer_as_any_is() {
    let mut opened = on_rooms_that_end_with(1);
    ran_a_while(&mut opened);
    its_join_is_lost(&mut opened, "Rooms Link to Rooms");
    runs(&mut opened, "b 1");
    asked_for_and_shown(&mut opened, "GATE01");
    // What he types there at once is the gate's: the wait he left
    // is none of its, though the window has yet to look at it.
    opened.type_in("ix");
    let said = opened.window.modes.note.clone().unwrap_or_default();
    let unsent = said.first().is_some_and(|first| first == "nothing sent");
    assert!(!unsent, "a key to the cell he went to went nowhere");
    let later = Instant::now() + Duration::from_secs(60);
    let ended = woken_at(&mut opened, later);
    assert_eq!(ended, None, "a wait he left ended the window");
    assert_eq!(opened.asked(), [""; 0], "a cell he left was asked for");
}

#[test]
fn a_join_lost_as_the_node_goes_is_waited_on_until_the_node_holds_its_cell_again() {
    let mut opened = alone_on_a_gate_that_ends_with(1);
    node_tells(&mut opened, Heard::Silent);
    its_join_is_lost(&mut opened, "Gate on a Room");
    // Far past the while, a silent node's cell is waited on still.
    let late = Instant::now() + Duration::from_secs(90);
    let ended = woken_at(&mut opened, late);
    assert_eq!(ended, None, "the wait ran out under a silent node");
    shows_the_cell(&opened, "GATE01");
    // The node answers again and holds no cell of another machine
    // yet: one just back is given the minutes its links take.
    opened.asked();
    node_tells(&mut opened, lets_go("GATE01"));
    let ended = woken_at(&mut opened, late + Duration::from_secs(1));
    assert_eq!(ended, None, "the wait ran out as the node came back");
    assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
    // It holds the cell again: the join is made where it was.
    let gate = says("GATE01", "Gate on a Room", "moving");
    node_says(&mut opened, &[gate]);
    let ended = woken_at(&mut opened, late + Duration::from_secs(2));
    assert_eq!(ended, None, "a cell held again ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "its cell wasn't asked for");
    opened.hears_joined("GATE01", "echo the gate anew; sleep 30");
    opened.until("the gate anew");
    let lasted = late + Duration::from_secs(5);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once joined");
    notes(&opened, &["joined Gate on a Room again"]);
}

#[test]
fn a_join_lost_whose_cell_the_node_holds_no_more_ends_the_window_as_it_did() {
    // A join that failed under a lone buffer: the node answers
    // and lets its cell go, and the window ends within the second.
    let (heard, journal, folder) = crate::journal::tests::listening("let-go");
    let mut opened = alone_on_a_gate_that_ends_with(2);
    opened.window.journal = journal;
    its_join_is_lost(&mut opened, "Gate on a Room");
    node_tells(&mut opened, lets_go("GATE01"));
    let soon = Instant::now() + Duration::from_secs(1);
    went_with(woken_at(&mut opened, soon).as_ref(), 2);
    assert_eq!(opened.asked(), [""; 0], "a cell not held was asked for");
    let (lost, never) = (journalled(&heard), journalled(&heard));
    assert!(
        never.contains(" its join wasn't made again after "),
        "a cell let go was journalled as {never:?}, after {lost:?}"
    );
    crate::journal::tests::gone(&folder);
    // A node back five minutes that still holds no cell of it has
    // had the while its links take.
    let mut opened = alone_on_a_gate_that_ends_with(1);
    node_tells(&mut opened, Heard::Silent);
    its_join_is_lost(&mut opened, "Gate on a Room");
    node_tells(&mut opened, lets_go("GATE01"));
    let soon = Instant::now() + Duration::from_secs(1);
    let ended = woken_at(&mut opened, soon);
    assert_eq!(ended, None, "the wait ran out as the node came back");
    opened.window.clock = || NOW + 300;
    let late = soon + Duration::from_secs(1);
    went_with(woken_at(&mut opened, late).as_ref(), 1);
}

#[test]
fn a_join_killed_by_a_signal_is_a_join_lost_and_journalled_as_killed() {
    let (heard, journal, folder) = crate::journal::tests::listening("killed");
    let mut opened = alone_on_a_gate_that_ends_by("kill -9 $$");
    opened.window.journal = journal;
    its_join_is_lost(&mut opened, "Gate on a Room");
    let lost = journalled(&heard);
    assert!(
        lost.contains(" its join was killed by a signal: joining it again\n"),
        "a join killed was journalled as {lost:?}"
    );
    crate::journal::tests::gone(&folder);
}

#[test]
fn a_session_that_ends_after_a_while_among_buffers_is_waited_for_to_begin_again() {
    let mut opened = on_rooms_that_end_with(0);
    ran_a_while(&mut opened);
    its_session_ends(&mut opened, "Rooms Link to Rooms");
    // A node lets a session's cell go as it ends, and holds it
    // again as it begins: only a join lost ends by a cell let go.
    node_tells(&mut opened, lets_go("ROOMS1"));
    let soon = Instant::now() + Duration::from_secs(1);
    let ended = woken_at(&mut opened, soon);
    assert_eq!(ended, None, "a cell let go ended a session's wait");
    shows_the_cell(&opened, "ROOMS1");
    assert_eq!(opened.asked(), [""; 0], "a cell let go turned it away");
    notes(&opened, &["Rooms Link to Rooms ended", WAITING]);
}

#[test]
fn a_buffer_just_turned_to_whose_join_fails_ends_the_window_however_long_the_last_ran() {
    let mut opened = on_rooms_that_end_with(1);
    ran_a_while(&mut opened);
    runs(&mut opened, "b 1");
    assert_eq!(opened.asked(), ["join GATE01"], "the gate wasn't asked for");
    opened.hears_joined("GATE01", "exit 7");
    let ended = loop {
        let told = opened.told.recv_timeout(PATIENCE);
        let told = told.expect("a join that failed as it started was waited on");
        if let Some(ended) = opened.window.hear(told).expect("it hears") {
            break ended;
        }
    };
    went_with(Some(&ended), 7);
}

#[test]
fn a_session_that_ends_after_a_while_under_a_lone_buffer_is_waited_for_to_begin_again() {
    // A session that takes up newer tools ends and begins again:
    // its node says meanwhile that it ended, as it says of one he
    // quit, and a lone window is no more lost to that than one
    // among buffers.
    let mut opened = alone_on_a_gate_that_ends_with(0);
    its_lone_session_ends(&mut opened);
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a session ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "its cell wasn't asked for");
    opened.hears_refused("GATE01");
    let asks = woken_at(&mut opened, ended + Duration::from_secs(2));
    assert_eq!(asks, None, "a session said ended closed a lone window");
    assert_eq!(opened.asked(), ["join GATE01"], "it wasn't asked for again");
    opened.hears_joined("GATE01", "echo the gate anew; sleep 30");
    opened.until("the gate anew");
    let lasted = Instant::now() + Duration::from_secs(10);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once joined");
    notes(&opened, &["Gate on a Room began again"]);
    shows_the_cell(&opened, "GATE01");
}

#[test]
fn a_session_that_begins_again_under_a_lone_buffer_and_ends_inside_a_while_is_waited_for_still() {
    // Among buffers a session that falls as it starts is waited for
    // again. A lone window has no buffer to make its next end one
    // to wait for, so the join made again is held to run as long
    // as any join it would wait for, and one that ends sooner ends
    // inside the wait that stands.
    let mut opened = alone_on_a_gate_that_ends_with(0);
    its_lone_session_ends(&mut opened);
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a session ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "its cell wasn't asked for");
    opened.hears_joined("GATE01", "echo the gate anew; read -r go; exit 0");
    opened.until("the gate anew");
    let short = ended + Duration::from_secs(5);
    assert_eq!(woken_at(&mut opened, short), None, "it ended once joined");
    notes(&opened, &["Gate on a Room ended", WAITING, CLOSES]);
    // It falls there: the wait it was made in goes on.
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    shows_the_cell(&opened, "GATE01");
    let asks = woken_at(&mut opened, short + Duration::from_secs(1));
    assert_eq!(asks, None, "a session that fell again closed a lone window");
    assert_eq!(opened.asked(), ["join GATE01"], "it wasn't asked for again");
}

#[test]
fn a_window_that_waits_for_its_session_is_not_handed_to_a_newer_portal_meanwhile() {
    // An update installs a newer portal and has sessions take up
    // newer tools together: a window he is away from waits out its
    // session where it is, and is the newer portal's only after.
    let state = State::of("window-renewed-waiting");
    let (bin, updates) = two_builds(&state);
    let mut opened = alone_on_a_gate_that_ends_with(0);
    opened.window.newer = Newer::among(Some(bin.into_os_string()));
    updates();
    let lost = Instant::now().checked_sub(focus::AWAY);
    left_at(&mut opened, lost.expect("a clock five minutes old"));
    its_lone_session_ends(&mut opened);
    opened.window.named = None;
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "a window that waits went to a newer portal");
    assert_eq!(opened.asked(), ["join GATE01"], "its cell wasn't asked for");
    opened.hears_joined("GATE01", "echo the gate anew; sleep 30");
    opened.until("the gate anew");
    let lasted = Instant::now() + Duration::from_secs(10);
    let began = woken_at(&mut opened, lasted);
    assert_eq!(began, None, "it went as its wait ended, unlooked for");
    notes(&opened, &["Gate on a Room began again"]);
    // He is looked for again a minute on, and it goes then.
    opened.window.named = None;
    let renewed = woken_at(&mut opened, lasted + Duration::from_secs(60));
    let standing = Ended::Renewed {
        typing: false,
        front: false,
    };
    assert_eq!(renewed, Some(standing), "it stayed with its wait over");
}

#[test]
fn a_lone_window_that_waits_for_its_session_closes_at_his_word() {
    let mut opened = alone_on_a_gate_that_ends_with(0);
    its_lone_session_ends(&mut opened);
    opened.type_in(":q");
    let ended = opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(ended, Some(Ended::Left), ":q closed no waiting window");
}

#[test]
fn a_lone_window_as_wide_as_his_draws_how_it_closes_under_its_line() {
    // A window of 60 columns sheds the note's last part, so the
    // cases here hold what the line was given; his is 139 wide.
    let mut opened = alone_on_a_gate("exit 0", 139);
    its_lone_session_ends(&mut opened);
    let drawn = "Gate on a Room ended \u{b7} waiting 60 s for it to begin again \u{b7} :q closes";
    assert_eq!(under(&opened), drawn, "the row under the line");
}

#[test]
fn a_lone_wait_under_keys_that_are_the_cell_s_names_the_key_that_takes_them_first() {
    // He quit its session by typing to it, so the keys are the
    // cell's still, and `:q` typed there would go to a join that
    // is gone.
    for (tells, leaves) in [(true, "Esc"), (false, "Ctrl+\\ Ctrl+N")] {
        let mut opened = alone_on_a_gate_that_ends_with(0);
        opened.window.leaves = crate::chords::leaving(tells);
        opened.type_in("i");
        assert!(!in_normal(&opened), "i left the keys the window's");
        opened.window.joined.write(b"\n".to_vec());
        until_its_join_ends(&mut opened);
        let closes = format!("{leaves}, then :q closes");
        notes(&opened, &["Gate on a Room ended", WAITING, &closes]);
    }
    // And those keys close it.
    let mut opened = alone_on_a_gate_that_ends_with(0);
    opened.type_in("i");
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in(":q");
    let ended = opened.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(ended, Some(Ended::Left), "the keys it names closed nothing");
}

// What he types while a session's end or a join lost is waited out
// went to a join that was gone with nothing said: the line says
// that nothing was sent, and then what it says of the wait.
#[test]
fn a_key_typed_while_an_end_is_waited_out_is_said_to_go_nowhere() {
    let mut opened = alone_on_a_gate_that_ends_with(0);
    opened.window.leaves = crate::chords::leaving(true);
    opened.type_in("i");
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    opened.type_in("x");
    let ended = "Gate on a Room ended";
    let closes = "Esc, then :q closes";
    notes(&opened, &["nothing sent", ended, WAITING, closes]);
    assert!(!in_normal(&opened), "a key sent nowhere took the keys");
    // And so over a join lost, which no session's end explains.
    let mut opened = alone_on_a_gate_that_ends_with(1);
    opened.type_in("i");
    its_join_is_lost(&mut opened, "Gate on a Room");
    opened.type_in("x");
    let lost = "the join to Gate on a Room ended";
    notes(&opened, &["nothing sent", lost, AGAIN]);
}

#[test]
fn a_session_that_never_begins_again_under_a_lone_buffer_ends_the_window_after_the_minute() {
    // He ends the session of a lone buffer himself: the node says
    // it ended, which is what it says of one that begins again,
    // and the window ends as its join did once the while is up.
    let mut opened = alone_on_a_gate_that_ends_with(0);
    its_lone_session_ends(&mut opened);
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a session ended the window");
    opened.hears_refused("GATE01");
    let short = woken_at(&mut opened, ended + Duration::from_secs(50));
    assert_eq!(short, None, "the window ended short of the minute");
    notes(&opened, &["Gate on a Room ended", WAITING, CLOSES]);
    let passed = Instant::now() + Duration::from_secs(60);
    went_with(woken_at(&mut opened, passed).as_ref(), 0);
}

#[test]
fn a_session_that_ends_at_once_under_a_lone_buffer_ends_the_window_as_it_did() {
    // A join that ran less than a while joined a session that was
    // over already, or one he quit as he opened it.
    let mut opened = opened_in("echo ready; read -r go; exit 0", (60, 15));
    opened.until("ready");
    let gate = turned("GATE01", "Gate on a Room", "moving", 10);
    node_says(&mut opened, &[gate]);
    // By the test's own word and not by how long it took to get
    // here, the join has run no while at all.
    opened.window.rejoins.made(Instant::now());
    opened.window.joined.write(b"\n".to_vec());
    let ended = loop {
        let told = opened.told.recv_timeout(PATIENCE);
        let told = told.expect("the join shown never ended");
        if let Some(ended) = opened.window.hear(told).expect("it hears") {
            break ended;
        }
    };
    went_with(Some(&ended), 0);
}

#[test]
fn a_join_made_again_that_ends_before_it_has_run_a_while_is_made_once_more() {
    let mut opened = alone_on_a_gate_that_ends_with(1);
    its_join_is_lost(&mut opened, "Gate on a Room");
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a join ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "its cell wasn't asked for");
    opened.hears_joined("GATE01", "echo the gate anew; read -r go; exit 7");
    opened.until("the gate anew");
    // Nine seconds on it has run less than a join lost has, and is
    // not yet said to be joined again.
    let short = ended + Duration::from_secs(9);
    assert_eq!(woken_at(&mut opened, short), None, "it ended once joined");
    notes(&opened, &["the join to Gate on a Room ended", AGAIN]);
    // It ends there: the wait it was made in goes on.
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    shows_the_cell(&opened, "GATE01");
    let asks = woken_at(&mut opened, short + Duration::from_secs(1));
    assert_eq!(asks, None, "a join that ended short ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "it wasn't asked for again");
}

#[test]
fn a_join_lost_and_made_again_or_left_is_no_join_cut_to_say_to_the_shell() {
    // A join made again is whole: his own leaving it later is no
    // way that was cut.
    let mut opened = alone_on_a_gate_that_ends_with(1);
    its_join_is_lost(&mut opened, "Gate on a Room");
    assert_eq!(opened.window.cut, Some(1), "a join lost wasn't cut");
    let asks = woken_at(&mut opened, Instant::now() + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a join ended the window");
    opened.hears_joined("GATE01", "echo the gate anew; sleep 30");
    opened.until("the gate anew");
    assert_eq!(opened.window.cut, None, "a join made again is said cut");
    // Nor is a buffer turned to the cell whose join was.
    let mut opened = on_rooms_that_end_with(1);
    ran_a_while(&mut opened);
    its_join_is_lost(&mut opened, "Rooms Link to Rooms");
    runs(&mut opened, "b 1");
    asked_for_and_shown(&mut opened, "GATE01");
    assert_eq!(opened.window.cut, None, "another buffer is said cut");
}

#[test]
fn a_wait_asks_nothing_while_a_cell_he_asked_for_is_yet_to_open() {
    // The node answers the newest thing asked alone: a wait's ask
    // a second on would take the place of his own.
    let mut opened = on_rooms_that_end_with(1);
    ran_a_while(&mut opened);
    its_join_is_lost(&mut opened, "Rooms Link to Rooms");
    runs(&mut opened, "b 1");
    assert_eq!(opened.asked(), ["join GATE01"], "the gate wasn't asked for");
    let soon = Instant::now() + Duration::from_secs(1);
    assert_eq!(
        woken_at(&mut opened, soon),
        None,
        "the wait ended the window"
    );
    assert_eq!(opened.asked(), [""; 0], "the wait asked over his own ask");
    // Nor does the while running out end the window under his ask.
    let late = Instant::now() + Duration::from_secs(60);
    let ended = woken_at(&mut opened, late);
    assert_eq!(ended, None, "the wait ended the window under his ask");
    opened.hears_joined("GATE01", "echo at the gate; sleep 30");
    opened.until("at the gate");
    shows_the_cell(&opened, "GATE01");
}

#[test]
fn a_node_that_says_nothing_joins_the_cell_of_a_join_lost_is_asked_again() {
    // A node says nothing joins a cell for a record half written,
    // a session not yet held and one that ended alike: none is a
    // word that its session is over for good.
    let mut opened = alone_on_a_gate_that_ends_with(1);
    its_join_is_lost(&mut opened, "Gate on a Room");
    let ended = Instant::now();
    let asks = woken_at(&mut opened, ended + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait for a join ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "its cell wasn't asked for");
    opened.hears_refused("GATE01");
    let asks = woken_at(&mut opened, ended + Duration::from_secs(2));
    assert_eq!(asks, None, "a node's one refusal ended the window");
    assert_eq!(opened.asked(), ["join GATE01"], "it wasn't asked for again");
    // Words that join it come after all.
    opened.hears_joined("GATE01", "echo the gate anew; sleep 30");
    opened.until("the gate anew");
    let lasted = ended + Duration::from_secs(13);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once joined");
    notes(&opened, &["joined Gate on a Room again"]);
}

/// Asks for the cell at `address` a second into its wait and
/// joins it by words that show nothing, as a way to a machine
/// does while nothing there answers it.
fn joined_by_a_way_that_shows_nothing(opened: &mut Opened, address: &str) {
    let asks = woken_at(opened, Instant::now() + Duration::from_secs(1));
    assert_eq!(asks, None, "the wait ended the window");
    let asked = format!("join {address}");
    assert_eq!(opened.asked(), [asked], "its cell wasn't asked for");
    opened.hears_joined(address, "sleep 30");
}

// He was told a session began again that had quit for good: the
// node here still held its cell a second on and gave words for
// it, and the join they made hung on a machine with nothing left
// to join, for as long as he stayed (read in his portal's
// journal, 2026-12-15).
#[test]
fn a_join_made_again_that_shows_nothing_is_no_session_begun_again() {
    let (heard, journal, folder) = crate::journal::tests::listening("silent");
    let mut opened = on_rooms_that_end_with(0);
    opened.window.journal = journal;
    its_join_ends(&mut opened);
    joined_by_a_way_that_shows_nothing(&mut opened, "ROOMS1");
    let lasted = Instant::now() + Duration::from_secs(5);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once joined");
    notes(&opened, &["Rooms Link to Rooms ended", WAITING]);
    assert_eq!(opened.asked(), [""; 0], "it asked over a join it made");
    // The while passes with nothing shown: it never began again.
    let passed = Instant::now() + Duration::from_secs(60);
    assert_eq!(woken_at(&mut opened, passed), None, "it ended the window");
    opened.until("opening Gate on a Room");
    assert_eq!(opened.asked(), ["join GATE01"], "it stayed on a blank join");
    let said: Vec<String> = (0..2).map(|_| journalled(&heard)).collect();
    assert!(
        said[1].contains(" its join didn't begin again after "),
        "a join that showed nothing was journalled as {said:?}"
    );
    crate::journal::tests::gone(&folder);
}

#[test]
fn a_lone_window_whose_join_made_again_shows_nothing_ends_after_the_minute() {
    let mut opened = alone_on_a_gate_that_ends_with(0);
    its_lone_session_ends(&mut opened);
    joined_by_a_way_that_shows_nothing(&mut opened, "GATE01");
    let lasted = Instant::now() + Duration::from_secs(11);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once joined");
    notes(&opened, &["Gate on a Room ended", WAITING, CLOSES]);
    let passed = Instant::now() + Duration::from_secs(60);
    went_with(woken_at(&mut opened, passed).as_ref(), 0);
}

#[test]
fn a_join_lost_and_made_again_that_shows_nothing_is_joined_to_nothing_yet() {
    let mut opened = alone_on_a_gate_that_ends_with(1);
    its_join_is_lost(&mut opened, "Gate on a Room");
    joined_by_a_way_that_shows_nothing(&mut opened, "GATE01");
    let lasted = Instant::now() + Duration::from_secs(13);
    assert_eq!(woken_at(&mut opened, lasted), None, "it ended once joined");
    notes(&opened, &["the join to Gate on a Room ended", AGAIN]);
    // A way that is slow is waited on however long it takes.
    let long = Instant::now() + Duration::from_secs(120);
    assert_eq!(woken_at(&mut opened, long), None, "a slow way ended it");
    notes(&opened, &["the join to Gate on a Room ended", AGAIN]);
    shows_the_cell(&opened, "GATE01");
}
