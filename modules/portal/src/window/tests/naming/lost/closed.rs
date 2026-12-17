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

/// The word a session says of when the run that closed began, and
/// the one it says of a run begun after it.
const FIRST: &str = "2026-12-17T01:00:00.000Z";
const LATER: &str = "2026-12-17T01:20:00.000Z";

/// Hears the node say how its sessions stand: the gate's alone,
/// saying `began` of its run, or no word of one.
fn node_stands(opened: &mut Opened, began: Option<&str>) {
    let mut gate = json!({"key": "session:GATE01", "state": "idle", "address": "GATE01"});
    if let Some(began) = began {
        gate["presence"] = json!({"began": began});
    }
    hears_stand(opened, Some(vec![gate]));
}

/// Hears the node's answer to how its sessions stand.
fn hears_stand(opened: &mut Opened, sessions: Option<Vec<Value>>) {
    let told = Told::Reach(Answered::States(sessions));
    let ended = opened.window.hear(told).expect("it hears");
    assert_eq!(ended, None, "how the sessions stand ended the window");
}

// Every host running said the closing words of a conversation it
// only stopped, and kept its cell held: the window turned from
// such a session at the minute, where before the words were read it
// joined it a second on. What its session says of when its run
// began tells a session begun again from one that is closed.
#[test]
fn a_session_said_closed_is_asked_for_once_its_session_says_another_run() {
    let (heard, journal, folder) = crate::journal::tests::listening("closed-run");
    let mut opened = alone_and_waiting_after(CLOSED);
    opened.window.journal = journal;
    let at_once = "its run wasn't asked for as its join ended";
    assert_eq!(opened.states(), 1, "{at_once}");
    node_stands(&mut opened, Some(FIRST));
    for second in [1, 2] {
        woken_in(&mut opened, second);
        assert_eq!(opened.asked(), [""; 0], "asked for in the run that closed");
        assert_eq!(opened.states(), 1, "its run wasn't asked for again");
        node_stands(&mut opened, Some(FIRST));
    }
    node_stands(&mut opened, Some(LATER));
    woken_in(&mut opened, 3);
    let another = "a session in another run wasn't asked for";
    assert_eq!(opened.asked(), ["join GATE01"], "{another}");
    assert_eq!(opened.states(), 0, "a wait that asks asked for its run");
    let said = journalled(&heard);
    assert!(
        said.contains(" its join is asked for again after ")
            && said.contains(" s: its session began another run\n"),
        "a session begun again was journalled as {said:?}"
    );
    crate::journal::tests::gone(&folder);
}

// A host from before a presence said when its run began says the
// closing words of a stop too, and nothing tells its runs apart: it
// is asked for a second on, as it was before the words were read.
#[test]
fn a_session_said_closed_whose_host_says_no_run_is_asked_for_as_any() {
    let (heard, journal, folder) = crate::journal::tests::listening("closed-unsaid");
    let mut opened = alone_and_waiting_after(CLOSED);
    opened.window.journal = journal;
    node_stands(&mut opened, None);
    woken_in(&mut opened, 1);
    assert_eq!(opened.asked(), ["join GATE01"], "a host that says no run");
    let said = journalled(&heard);
    assert!(
        said.contains(" s: its session says no run to tell another by\n"),
        "a host that says no run was journalled as {said:?}"
    );
    crate::journal::tests::gone(&folder);
}

// What the node doesn't say is no word of another run: a node that
// gave no list, a list without its session, and a session that says
// no run once it has said one, leave the wait asking for no join.
#[test]
fn a_node_that_says_nothing_of_its_run_leaves_a_closed_wait_unasked() {
    let mut opened = alone_and_waiting_after(CLOSED);
    hears_stand(&mut opened, None);
    woken_in(&mut opened, 1);
    assert_eq!(opened.asked(), [""; 0], "a node that gave no list");
    let other = json!({"key": "session:MIRROR", "presence": {"began": LATER}});
    hears_stand(&mut opened, Some(vec![other]));
    woken_in(&mut opened, 2);
    assert_eq!(opened.asked(), [""; 0], "a list without its session");
    node_stands(&mut opened, Some(FIRST));
    node_stands(&mut opened, None);
    woken_in(&mut opened, 3);
    assert_eq!(opened.asked(), [""; 0], "a run said and then unsaid");
}
