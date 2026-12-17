//! A session its host says was closed for everyone: it is waited
//! for as any is, and the node is asked for no join of it, which
//! would wake it, until the node has let its cell go and holds it
//! again.

use super::super::super::*;
use super::super::{WAITING, journalled, until_its_join_ends};
use super::{AGAIN, CLOSES, alone_on_a_gate_that_ends_by, lets_go, node_tells, went_with};

/// What a host says last of a conversation closed for everyone, as
/// the join passes it on.
const CLOSED: &str = "mycelium: Conversation closed";

/// What a host says last of one it stopped and holds to resume.
const STOPPED: &str = "mycelium: Conversation stopped, not ended";

/// A window on the gate alone whose join says `last`, ends with 0
/// and is waited for.
fn alone_and_waiting_after(last: &str) -> Opened {
    let ends = format!("echo '{last}'; exit 0");
    let mut opened = alone_on_a_gate_that_ends_by(&ends);
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    notes(&opened, &["Gate on a Room ended", WAITING, CLOSES]);
    opened
}

/// Wakes the window `seconds` from now and holds it not to end.
fn woken_in(opened: &mut Opened, seconds: u64) {
    let at = Instant::now() + Duration::from_secs(seconds);
    assert_eq!(woken_at(opened, at), None, "a wait ended the window");
}

// He quit a session and the window waited a minute for it to begin
// again, asking the node each second for a join of it: the join made
// woke the conversation he had closed, and the line said it began
// again.
#[test]
fn a_session_closed_for_everyone_is_waited_for_and_asked_for_at_no_time() {
    let (heard, journal, folder) = crate::journal::tests::listening("closed");
    let ends = format!("echo '{CLOSED}'; exit 0");
    let mut opened = alone_on_a_gate_that_ends_by(&ends);
    opened.window.journal = journal;
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    notes(&opened, &["Gate on a Room ended", WAITING, CLOSES]);
    let said = journalled(&heard);
    assert!(
        said.contains(" its join ended with 0: closed for everyone, waited for unasked\n"),
        "the wait for a session closed was journalled as {said:?}"
    );
    for second in [1, 2, 30] {
        woken_in(&mut opened, second);
        assert_eq!(opened.asked(), [""; 0], "a session closed was asked for");
    }
    let passed = Instant::now() + Duration::from_secs(60);
    went_with(woken_at(&mut opened, passed).as_ref(), 0);
    assert_eq!(opened.asked(), [""; 0], "its wait's end asked for it");
    crate::journal::tests::gone(&folder);
}

// A host from before the words said them of a conversation it only
// stopped: its node lets the cell go and holds it again as the
// session begins again by itself, and then it is joined as any.
#[test]
fn a_session_said_closed_that_its_node_holds_again_is_asked_for_and_said_begun_again() {
    let mut opened = alone_and_waiting_after(CLOSED);
    woken_in(&mut opened, 1);
    node_tells(&mut opened, lets_go("GATE01"));
    woken_in(&mut opened, 2);
    assert_eq!(opened.asked(), [""; 0], "a cell let go was asked for");
    let gate = turned("GATE01", "Gate on a Room", "moving", 10);
    node_says(&mut opened, &[gate]);
    woken_in(&mut opened, 3);
    assert_eq!(opened.asked(), ["join GATE01"], "a cell held again wasn't");
    opened.hears_joined("GATE01", "echo the gate anew; sleep 30");
    opened.until("the gate anew");
    woken_in(&mut opened, 13);
    notes(&opened, &["Gate on a Room began again"]);
}

// A cell let go and held again between two looks at the wait is
// told by the node's own word of it, not by what a look finds.
#[test]
fn a_cell_let_go_and_held_again_inside_a_second_is_asked_for_at_the_next_look() {
    let mut opened = alone_and_waiting_after(CLOSED);
    woken_in(&mut opened, 1);
    node_tells(&mut opened, lets_go("GATE01"));
    let gate = turned("GATE01", "Gate on a Room", "moving", 10);
    node_says(&mut opened, &[gate]);
    woken_in(&mut opened, 2);
    assert_eq!(opened.asked(), ["join GATE01"], "a cell held again wasn't");
}

// What a host says of a conversation it stopped and holds, and words
// that only hold the closing ones, are asked for a second on as
// before; so is a join that fails saying them, which is a join lost.
#[test]
fn a_session_stopped_or_that_said_more_than_the_closing_words_is_asked_for_as_any() {
    let more = format!("{CLOSED}'; echo 'and one line more");
    let within = format!("the host said {CLOSED}");
    for last in [STOPPED, more.as_str(), within.as_str()] {
        let mut opened = alone_and_waiting_after(last);
        woken_in(&mut opened, 1);
        assert_eq!(opened.asked(), ["join GATE01"], "after {last:?}");
    }
    let fails = format!("echo '{CLOSED}'; exit 1");
    let mut opened = alone_on_a_gate_that_ends_by(&fails);
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    notes(&opened, &["the join to Gate on a Room ended", AGAIN]);
    woken_in(&mut opened, 1);
    assert_eq!(opened.asked(), ["join GATE01"], "a join lost wasn't");
}

// A session that began again and is then closed for everyone inside
// its wait is asked for no more.
#[test]
fn a_join_made_again_that_ends_closed_for_everyone_is_asked_for_no_more() {
    let (heard, journal, folder) = crate::journal::tests::listening("closed-again");
    let mut opened = alone_and_waiting_after("the gate went");
    opened.window.journal = journal;
    woken_in(&mut opened, 1);
    assert_eq!(opened.asked(), ["join GATE01"], "its cell wasn't asked for");
    let again = format!("echo the gate anew; read -r go; echo '{CLOSED}'; exit 0");
    opened.hears_joined("GATE01", &again);
    opened.until("the gate anew");
    opened.window.joined.write(b"\n".to_vec());
    until_its_join_ends(&mut opened);
    let said = journalled(&heard);
    assert!(
        said.contains(" its join was closed for everyone, asked for no more after "),
        "a join made again that ended closed was journalled as {said:?}"
    );
    for second in [2, 3] {
        woken_in(&mut opened, second);
        assert_eq!(opened.asked(), [""; 0], "a session closed was asked for");
    }
    crate::journal::tests::gone(&folder);
}
