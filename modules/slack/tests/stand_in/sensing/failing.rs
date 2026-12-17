//! What keeps Slack from being read for cells, and that each is said
//! once and shows on the receptor as failing: Slack stopping a round or
//! asking to be left alone, Slack reading none of what is wanted, a
//! sign-in of another workspace than the machine names or one Slack
//! refuses, and a node that won't say what is wanted or take what was
//! found.

use slack_people::sense::{RESTS_STOPPED, RESTS_UNREAD};

use super::*;

/// The rounds nothing is asked for cells after a stop, and those a
/// unit or a conversation rests once Slack twice stopped at it.
const STOPPED: usize = RESTS_STOPPED as usize;
const UNREAD: usize = RESTS_UNREAD as usize;

/// Whether each of the daemon's rounds `heard` holds whole asked Slack
/// something whose line holds `what`. A round opens as Slack is asked
/// what is unread, and the last heard may be going on yet, so it is
/// left out. What a case counts over these is cut by the rounds
/// themselves, so a daemon that ran on while the case's thread was
/// held is judged no differently.
fn rounds_asking(heard: &[Heard], what: &str) -> Vec<bool> {
    let mut rounds: Vec<bool> = Vec::new();
    for heard in heard {
        if heard.line.contains("client.counts") {
            rounds.push(false);
        } else if heard.line.contains(what)
            && let Some(round) = rounds.last_mut()
        {
            *round = true;
        }
    }
    rounds.pop();
    rounds
}

/// The rounds of `asking` that asked, each by its place.
fn places(asking: &[bool]) -> Vec<usize> {
    let asked = asking.iter().enumerate().filter(|(_, asked)| **asked);
    asked.map(|(at, _)| at).collect()
}

/// How the receptor was said to stand, each saying in its order.
fn states_in_order(sensing: &Sensing) -> Vec<String> {
    let asked = sensing.kept("asked");
    let mut words = asked.lines();
    let mut states = Vec::new();
    while let Some(word) = words.next() {
        if word == "--state" {
            states.extend(words.next().map(str::to_owned));
        }
    }
    states
}

/// Each time mycelium was run to say what is wanted of Slack or to
/// take what was found, in the order it was run: whether it was
/// handed what was found.
fn handings(sensing: &Sensing) -> Vec<bool> {
    let asked = sensing.kept("asked");
    let run = |act: &str| format!("--realm\nwork\nreceptors\n{act}\nslack\n");
    let (wants, found) = (run("wants"), run("found"));
    let asks = asked.match_indices(&wants).map(|(at, _)| (at, false));
    let hands = asked.match_indices(&found).map(|(at, _)| (at, true));
    let mut runs: Vec<(usize, bool)> = asks.chain(hands).collect();
    runs.sort_unstable();
    runs.into_iter().map(|(_, handed)| handed).collect()
}

/// Whether, from the first round that handed the node anything, each
/// round handed it what it held: no asking of what is wanted follows
/// another with no handing between. A round asks and then hands, and
/// the last asking's round may be going on yet, so that one is left
/// out. It is told by the order mycelium was run in and by no count,
/// so a daemon that ran on while the case's thread was held is judged
/// no differently.
fn each_round_handed(handings: &[bool]) -> bool {
    let Some(first) = handings.iter().position(|handed| *handed) else {
        return false;
    };
    let whole = handings.len() - usize::from(handings.last() == Some(&false));
    handings[first..whole]
        .windows(2)
        .all(|pair| pair[0] || pair[1])
}

/// How often `journal` says that Slack stopped a round.
fn stops_said(journal: &str) -> usize {
    journal
        .matches("<4>Slack stopped a round of reading for cells")
        .count()
}

/// Whether the journal says a stop of Slack's, then that it answers
/// again, then a stop, and so on, a stop first: so each stop is said
/// once until Slack answers, however many rounds stopped.
fn stops_are_said_once_each(journal: &str) -> bool {
    let said = journal.lines().filter_map(|line| {
        if line.contains("<4>Slack stopped a round of reading for cells") {
            Some(true)
        } else if line.contains("<5>Slack answers for cells again") {
            Some(false)
        } else {
            None
        }
    });
    let said: Vec<bool> = said.collect();
    said.first() == Some(&true) && said.windows(2).all(|pair| pair[0] != pair[1])
}

/// The rounds `heard`, whether each asked Slack of the channel it
/// faults on.
fn faulted(heard: &[Heard]) -> Vec<bool> {
    rounds_asking(heard, "channel=C1&limit=1 ")
}

/// Waits out Slack's first stop at the channel it faults on, then the
/// rest after it and the second stop, then `watched` rounds more, each
/// stretch on its own.
fn stopped_twice_and_on(stand_in: &StandIn, watched: usize) {
    until("Slack was never asked of the channel it faults on", || {
        !places(&faulted(&stand_in.heard())).is_empty()
    });
    until("Slack was never asked again after its rest", || {
        places(&faulted(&stand_in.heard())).len() >= 2
    });
    until("the daemon made no more rounds", || {
        let faulted = faulted(&stand_in.heard());
        faulted.len() > places(&faulted)[1] + watched
    });
}

#[test]
fn once_slack_stops_a_round_what_was_read_is_handed_on_and_it_is_left_alone() {
    let stand_in = StandIn::new(faulting);
    let wants = "slack/harbour/channels/C1\n\
                 slack/harbour/channels/C2\n\
                 slack/harbour/channels/C3\n\
                 slack/harbour/mentions/U0\n";
    let sensing = Sensing::started("stops", &stand_in, wants);
    // Each claim is judged over the rounds heard whole, cut by the
    // stops themselves, or by the order things were said in, never by
    // how far the daemon had run at one moment: it makes a round every
    // twentieth of a second however long this thread is held. The ten
    // rounds the asking rests after its second stop are waited out,
    // and eight more.
    let watched = STOPPED + 8;
    stopped_twice_and_on(&stand_in, watched);
    // The journal is read before what Slack heard, so every stop it
    // says was at an ask heard.
    let journal = sensing.kept("journal");
    let heard = stand_in.heard();
    let asking = rounds_asking(&heard, "limit=1 ");
    let (first, second) = (places(&faulted(&heard))[0], places(&faulted(&heard))[1]);
    assert_eq!(
        second - first,
        STOPPED + 1,
        "one fault of Slack's own is no word on the unit, which rests nowhere: it is \
         asked again in the first round that asks, ten rounds on: {heard:?}"
    );
    assert_eq!(
        places(&asking)
            .iter()
            .filter(|at| (first + 1..second).contains(at))
            .count(),
        0,
        "after a stop Slack is asked nothing for cells for ten rounds: {heard:?}"
    );
    let others = |what: &str| places(&rounds_asking(&heard, what));
    let (two, three) = (others("channel=C2&limit=1 "), others("channel=C3&limit=1 "));
    assert!(
        two.iter().chain(&three).all(|at| *at > second + STOPPED),
        "a round Slack stopped asks it nothing more, so the channels after the one \
         it faults on are first asked of once its second stop's rest is over: \
         {heard:?}"
    );
    let handings = handings(&sensing);
    assert!(
        each_round_handed(&handings),
        "what a round held before its stop is still handed to the node, as what \
         waits is in each round, those stopped and those at rest: each asking of \
         what is wanted is followed by a handing: {handings:?}"
    );
    assert!(
        sensing.found().contains(&line(
            "slack/harbour/mentions/U0",
            serde_json::json!({"waiting": 0})
        )),
        "and it is what waits on the person: {:?}",
        sensing.found()
    );
    assert!(
        stops_are_said_once_each(&journal),
        "a stop is said once until Slack answers: {journal}"
    );
    let faults = times(&heard, "channel=C1&limit=1 ");
    assert!(
        (1..faults).contains(&stops_said(&journal)),
        "and Slack answered nothing between its first two stops, so they are said in \
         one line: fewer lines than the {faults} stops heard: {journal}"
    );
    let through = second + STOPPED + 1 - first;
    let said = states_in_order(&sensing);
    assert!(
        said.len() >= through && said[..through].iter().all(|state| state == "failing"),
        "from Slack's first stop through the rest after its second, the receptor says \
         itself failing each round, those at rest too, before it ever says it reads: \
         the first {through} of {said:?}"
    );
    // The unit that stopped two rounds running is passed over, so the
    // channels after it have their turns.
    until(
        "one unit Slack answers badly kept the rest from their turns",
        || sensing.found().len() == 3,
    );
    // And it rests as one Slack won't read does, so the rounds after
    // read the others without meeting it, and the receptor reads again.
    let after = second + 1..=second + watched;
    assert!(
        two.iter().filter(|at| after.contains(at)).count() >= 6,
        "one unit Slack keeps faulting on held the others to a read each time its \
         rest ended: {heard:?}"
    );
    assert_eq!(
        places(&faulted(&heard))
            .iter()
            .filter(|at| after.contains(at))
            .count(),
        0,
        "passed over, it is asked nothing of while it rests: {heard:?}"
    );
    until("the receptor never said it reads again", || {
        states(&sensing).contains("reading")
    });
    assert_eq!(
        sensing.journalled("1 Slack wouldn't read or kept failing on"),
        1,
        "and it is counted as one Slack kept failing on, said once: {}",
        sensing.kept("journal")
    );
}

#[test]
fn slack_giving_no_answer_of_a_unit_stops_the_round_and_rests_no_unit() {
    let stand_in = StandIn::new(planted);
    // A channel whose history Slack fails to give, saying nothing of
    // why, and one it gives.
    let wants = "slack/harbour/channels/C2\n\
                 slack/harbour/channels/C3\n";
    let sensing = Sensing::started("unanswered", &stand_in, wants);
    // Judged over the rounds heard whole and the order of what was
    // said, as the case above is.
    let failed = |heard: &[Heard]| rounds_asking(heard, "channel=C2&limit=1 ");
    until("Slack was never asked of the channel it fails on", || {
        !places(&failed(&stand_in.heard())).is_empty()
    });
    // The round of the second stop heard whole, so what it said is in
    // the journal, which is read before what Slack heard.
    until("Slack was never asked of it again after its rest", || {
        places(&failed(&stand_in.heard())).len() >= 2
    });
    let journal = sensing.kept("journal");
    let heard = stand_in.heard();
    let stops = places(&failed(&heard));
    assert!(
        stops_are_said_once_each(&journal),
        "no answer is a stop, said as one: {journal}"
    );
    let faults = times(&heard, "channel=C2&limit=1 ");
    assert!(
        (1..faults).contains(&stops_said(&journal)),
        "and with no answer of Slack's between the two, both are said in one line: \
         fewer lines than the {faults} stops heard: {journal}"
    );
    assert_eq!(
        stops[1] - stops[0],
        STOPPED + 1,
        "and no word on the unit, which rests nowhere: it is asked of again in the \
         first round that asks, ten rounds on: {heard:?}"
    );
    let other = places(&rounds_asking(&heard, "channel=C3&limit=1 "));
    assert!(
        other.iter().all(|at| *at > stops[1]),
        "the round it stopped asks Slack nothing more, nor the next it stops: \
         {heard:?}"
    );
}

/// `quiet`, but answering a fault of its own whenever it is asked of
/// the second channel.
fn faulting_at_the_second(line: &str) -> String {
    if line.contains("conversations.history?channel=C2&") {
        r#"{"ok": false, "error": "internal_error"}"#.into()
    } else {
        quiet(line)
    }
}

#[test]
fn what_slack_gave_before_it_stopped_a_round_is_handed_on_in_that_round() {
    let stand_in = StandIn::new(faulting_at_the_second);
    // One Slack reads, asked first, and the one it faults on.
    let wants = "slack/harbour/channels/C1\n\
                 slack/harbour/channels/C2\n";
    let sensing = Sensing::started("held", &stand_in, wants);
    until("the node was never handed anything", || {
        !sensing.found().is_empty()
    });
    // Judged by the order mycelium was run in, so by no moment: the
    // round that stops is the first, and what waits on nobody here is
    // handed by no round at rest.
    let handings = handings(&sensing);
    assert!(
        handings.starts_with(&[false, true]),
        "the round Slack stopped hands the node what it read before the stop, so \
         the first asking of what is wanted is followed by a handing: {handings:?}"
    );
    let found = sensing.kept("found");
    let first: serde_json::Value =
        serde_json::from_str(found.lines().next().unwrap_or_default()).expect("a JSON line");
    assert_eq!(
        first.to_string(),
        line(
            "slack/harbour/channels/C1",
            serde_json::json!({"latest": "1796497200.000200"})
        ),
        "and it is what Slack gave of the channel asked before the one it faults on"
    );
    assert!(
        times(&stand_in.heard(), "channel=C2&limit=1 ") > 0,
        "Slack having been asked of the channel it faults on: {:?}",
        stand_in.heard()
    );
}

/// The planted Slack, but answering a fault of its own whenever it is
/// asked what the channel the mention waits in, `C4`, is.
fn unsortable(line: &str) -> String {
    if line.contains("conversations.info?channel=C4") {
        r#"{"ok": false, "error": "internal_error"}"#.into()
    } else {
        planted(line)
    }
}

#[test]
fn a_conversation_slack_twice_faults_on_sorting_rests_and_the_units_are_read_on() {
    let stand_in = StandIn::new(unsortable);
    let wants = "slack/harbour/channels/C3\n\
                 slack/harbour/mentions/U0\n";
    let sensing = Sensing::started("unsortable", &stand_in, wants);
    // The daemon asks what the conversation is for the person's own list
    // too, each round, so what is asked for cells is told by its stops:
    // a round that stops read the channel first, and the ten after it
    // read nothing for cells.
    let read = |heard: &[Heard]| rounds_asking(heard, "channel=C3&limit=1 ");
    let stops = |read: &[bool]| -> Vec<usize> {
        let stopped = |at: &usize| read[*at] && read.get(at + 1) == Some(&false);
        (0..read.len()).filter(stopped).collect()
    };
    // Each stretch is waited out on its own: the third stop is some
    // forty rounds after the first.
    for (stop, never) in [
        "Slack never stopped a round",
        "Slack never stopped a second round",
        "Slack never stopped a third round",
    ]
    .into_iter()
    .enumerate()
    {
        until(never, || stops(&read(&stand_in.heard())).len() > stop);
    }
    until("the daemon made no more rounds", || {
        let read = read(&stand_in.heard());
        read.len() > stops(&read)[2] + STOPPED + 8
    });
    let heard = stand_in.heard();
    let read = read(&heard);
    let stopped = stops(&read);
    assert_eq!(
        stopped[1] - stopped[0],
        STOPPED + 1,
        "what Slack is asked the conversation is stops a round, and the next that \
         asks: {read:?}"
    );
    // The second stop running at the one conversation rests it. What
    // waits asks of its conversation in the round the rest's count
    // reaches nothing, after the units, so that round is the twentieth
    // and the stop thirty on; a unit naming it would be asked in the
    // round after.
    assert_eq!(
        stopped[2] - stopped[1],
        STOPPED + UNREAD,
        "a conversation Slack faulted on twice running, asked what it is, is asked \
         nothing of for cells while it rests, so no round stops at it and the units \
         are read each round: {read:?}"
    );
    // And its rest over, the one stop rests it again.
    let on = stopped[2] + STOPPED + 1..=stopped[2] + STOPPED + 8;
    assert!(
        on.clone().all(|at| read[at]),
        "once it has rested, a single stop rests it again, so each of its rests costs \
         the units one stopped round and not two: rounds {on:?} of {read:?}"
    );
    let said = "<4>Slack stopped the asking again at the conversation C4, so every unit";
    assert!(
        sensing.journalled(said) >= 2,
        "each stop that rests the conversation says it by its id, the second and the \
         one after its rest: {}",
        sensing.kept("journal")
    );
    let found = sensing.found();
    assert!(
        !found.iter().any(|line| line.contains("\"C4\"")),
        "and a message waiting in it is told by no place while Slack hasn't said it \
         is a channel: {found:?}"
    );
    until("the receptor never said it reads again", || {
        states(&sensing).contains("reading")
    });
}

#[test]
fn a_daemon_whose_every_unit_slack_wont_read_says_itself_failing() {
    let stand_in = StandIn::new(planted);
    // A channel the sign-in can't read, and a thread of it.
    let wants = "slack/harbour/channels/C9\n\
                 slack/harbour/channels/C9/1796490000.000100\n\
                 slack/quay/channels/C2\n";
    let sensing = Sensing::started("unread", &stand_in, wants);
    until("the round was never said in the journal", || {
        sensing.journalled("<4>cells sense 3 units of Slack, none read for the node") > 0
    });
    let said = sensing.asked("say");
    until("the receptor was never said", || {
        sensing.asked("say") >= said + 3
    });
    assert_eq!(
        sensing.journalled(
            "<4>cells sense 3 units of Slack, none read for the node: 1 of no unit read \
             here, 2 Slack wouldn't read or kept failing on"
        ),
        1,
        "that nothing wanted is read is said once, with why: {}",
        sensing.kept("journal")
    );
    assert_eq!(
        states(&sensing),
        BTreeSet::from(["failing".to_owned()]),
        "a daemon that reads nothing a cell wants never says it reads, so the cell's \
         wait shows on the node's networks"
    );
    assert_eq!(sensing.asked("found"), 0, "and nothing is handed on");
}

#[test]
fn a_wait_slack_asks_for_while_reading_for_cells_leaves_the_persons_unreads_read() {
    let stand_in = StandIn::new(limiting);
    let wants = "slack/harbour/channels/C1\n\
                 slack/harbour/channels/C2\n\
                 slack/harbour/channels/C3\n\
                 slack/harbour/mentions/U0\n";
    let sensing = Sensing::started("limited", &stand_in, wants);
    until("Slack was never asked of the first channel", || {
        times(&stand_in.heard(), "channel=C1&limit=1 ") > 0
    });
    let limited = times(&stand_in.heard(), "client.counts");
    // More rounds than the rest after a stop lasts, so the asking would
    // have started again were the wait not kept.
    until(
        "the person's unreads weren't read on once Slack asked to be left alone for cells",
        || times(&stand_in.heard(), "client.counts") >= limited + 25,
    );
    let heard = stand_in.heard();
    assert_eq!(
        (
            times(&heard, "channel=C1&limit=1 "),
            times(&heard, "channel=C2&limit=1 "),
            times(&heard, "channel=C3&limit=1 ")
        ),
        (1, 0, 0),
        "asked to be left alone, Slack is asked nothing more for cells until the wait \
         it named is over: {heard:?}"
    );
    assert_eq!(
        sensing.found(),
        BTreeSet::from([line(
            "slack/harbour/mentions/U0",
            serde_json::json!({"waiting": 0})
        )]),
        "what waits, which costs Slack nothing, is still handed to the node"
    );
    assert_eq!(
        sensing.journalled("<4>Slack stopped a round of reading for cells"),
        1,
        "the stop is said once: {}",
        sensing.kept("journal")
    );
    assert_eq!(
        states(&sensing),
        BTreeSet::from(["failing".to_owned()]),
        "and the receptor says itself failing while cells' units go unread"
    );
}

#[test]
fn a_sign_in_of_another_workspace_than_the_machine_names_reads_nothing_for_cells() {
    let stand_in = StandIn::new(planted);
    let odd = Odd {
        team: Some("T9"),
        ..Odd::default()
    };
    let sensing = Sensing::odd("foreign", &stand_in, WANTS, odd);
    until("the receptor was never said", || sensing.asked("say") >= 4);
    assert_eq!(
        (sensing.asked("wants"), sensing.asked("found")),
        (0, 0),
        "the node is asked nothing and handed nothing under another workspace's word"
    );
    let heard = stand_in.heard();
    assert!(
        !heard
            .iter()
            .any(|heard| heard.line.contains("limit=1 ") || heard.line.contains("replies")),
        "nor is Slack asked anything for a cell with that sign-in: {heard:?}"
    );
    assert_eq!(
        sensing.journalled("<4>the sign-in is of another workspace than the one read for cells"),
        1,
        "which is said once: {}",
        sensing.kept("journal")
    );
    assert_eq!(
        states(&sensing),
        BTreeSet::from(["failing".to_owned()]),
        "and the receptor says itself failing, though the person's unreads were read"
    );
    // The id the sign-in is of, named, reads as the plain cases do.
    let named = StandIn::new(planted);
    let odd = Odd {
        team: Some("T1"),
        ..Odd::default()
    };
    let sensing = Sensing::odd("named", &named, WANTS, odd);
    until("the workspace the machine names was never read", || {
        sensing.found() == handed()
    });
}

#[test]
fn while_slack_refuses_the_sign_in_the_node_is_asked_nothing() {
    let stand_in = StandIn::new(|_| r#"{"ok": false, "error": "invalid_auth"}"#.into());
    let sensing = Sensing::started("refused", &stand_in, WANTS);
    until("the receptor was never said while signed out", || {
        sensing.asked("say") >= 3
    });
    assert_eq!(
        (sensing.asked("wants"), sensing.asked("found")),
        (0, 0),
        "with no sign-in Slack takes, nothing can be read, so nothing is asked"
    );
    let heard = stand_in.heard();
    assert!(
        !heard
            .iter()
            .any(|heard| heard.line.contains("limit=1 ") || heard.line.contains("replies")),
        "nor is Slack asked anything for a cell: {heard:?}"
    );
}

#[test]
fn a_node_that_wont_say_what_is_wanted_is_said_once_and_slack_is_left_alone() {
    let stand_in = StandIn::new(planted);
    let odd = Odd {
        fails: Some("wants"),
        ..Odd::default()
    };
    let sensing = Sensing::odd("unasked", &stand_in, WANTS, odd);
    until("the node was never asked what its cells want", || {
        sensing.asked("wants") >= 5
    });
    assert_eq!(
        sensing.journalled(
            "<4>the node didn't say what its cells sense of Slack: it ended 1: no node answers"
        ),
        1,
        "the node's own reason is said, once: {}",
        sensing.kept("journal")
    );
    assert_eq!(
        sensing.journalled("must start again"),
        0,
        "and nobody is pointed at a table: a node that says nothing is down, not stale: {}",
        sensing.kept("journal")
    );
    let heard = stand_in.heard();
    assert_eq!(
        (times(&heard, "limit=1 "), sensing.asked("found")),
        (0, 0),
        "what nobody is known to want is neither read nor handed on: {heard:?}"
    );
    until("the receptor was never said", || sensing.asked("say") >= 3);
    assert_eq!(
        states(&sensing),
        BTreeSet::from(["failing".to_owned()]),
        "a daemon whose node won't say what is wanted says itself failing"
    );
}

#[test]
fn a_node_that_wont_take_what_was_found_is_said_once() {
    let stand_in = StandIn::new(planted);
    let odd = Odd {
        fails: Some("found"),
        ..Odd::default()
    };
    let sensing = Sensing::odd("untaken", &stand_in, WANTS, odd);
    until("the node was never handed what was found", || {
        sensing.asked("found") >= 5
    });
    assert_eq!(
        sensing.journalled("<4>the node didn't take what its cells sense of Slack: it ended 1"),
        1,
        "the node's own reason is said once, though what it counts turns each round: {}",
        sensing.kept("journal")
    );
    assert!(
        sensing.journalled(", same 0, unwanted 0, refused 1: no node answers") == 1,
        "with what it counted and why: {}",
        sensing.kept("journal")
    );
    assert_eq!(
        sensing.journalled("where that table changed since, the node must start again"),
        1,
        "and with where to look first, once: {}",
        sensing.kept("journal")
    );
    assert_eq!(
        sensing.journalled("<5>cells sense"),
        0,
        "a round the node didn't take isn't said to have gone well: {}",
        sensing.kept("journal")
    );
    until("the receptor was never said", || sensing.asked("say") >= 3);
    assert_eq!(
        states(&sensing),
        BTreeSet::from(["failing".to_owned()]),
        "a daemon whose node won't take what was found says itself failing"
    );
}

#[test]
fn once_a_cell_has_wanted_a_unit_the_idle_line_says_nothing_of_the_node() {
    let stand_in = StandIn::new(planted);
    let sensing = Sensing::started("idle-after", &stand_in, "");
    let (idle, hint) = (
        "<5>cells sense no unit of Slack",
        "opens none until its next start",
    );
    until("the daemon never said its cells sense nothing", || {
        sensing.journalled(idle) == 1
    });
    assert_eq!(
        sensing.journalled(hint),
        1,
        "while no cell has wanted a unit since the daemon started, a node that opens \
         none may be why, so where to look is said: {}",
        sensing.kept("journal")
    );
    let wants = sensing.folder.join("wants");
    std::fs::write(&wants, "slack/harbour/channels/C3\n").unwrap();
    until("the daemon never said a cell wants a unit", || {
        sensing.journalled("<5>cells sense 1 unit of Slack") == 1
    });
    std::fs::write(&wants, "").unwrap();
    until(
        "the daemon never said its cells sense nothing again",
        || sensing.journalled(idle) == 2,
    );
    assert_eq!(
        sensing.journalled(hint),
        1,
        "a node that said a unit is wanted opens them, so cells wanting none again \
         points nobody at its table: {}",
        sensing.kept("journal")
    );
}

#[test]
fn a_unit_of_another_word_for_the_workspace_leaves_the_idle_line_pointing_at_the_node() {
    let stand_in = StandIn::new(planted);
    let sensing = Sensing::started("idle-foreign", &stand_in, "");
    let (idle, hint) = (
        "<5>cells sense no unit of Slack",
        "opens none until its next start",
    );
    until("the daemon never said its cells sense nothing", || {
        sensing.journalled(idle) == 1
    });
    // A node started under the machine's earlier word for the workspace
    // opens that word's units still, and a cell wants one.
    let wants = sensing.folder.join("wants");
    std::fs::write(&wants, "slack/quay/channels/C3\n").unwrap();
    until(
        "the daemon never said a cell wants a unit it reads none of",
        || sensing.journalled("none read for the node: 1 of no unit read here") == 1,
    );
    std::fs::write(&wants, "").unwrap();
    until(
        "the daemon never said its cells sense nothing again",
        || sensing.journalled(idle) == 2,
    );
    assert_eq!(
        sensing.journalled(hint),
        2,
        "a unit of a word this daemon reads nothing of shows only that the node opens \
         some unit of Slack, as one started before the machine's word changed does, so \
         the idle line still says where to look: {}",
        sensing.kept("journal")
    );
}
