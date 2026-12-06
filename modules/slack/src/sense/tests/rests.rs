//! The rests of what Slack won't read or say the sort of, as the rounds
//! meet them: that each ends, what counts as at rest, and what a stop
//! does to one that rested before.

use super::*;

/// Puts the conversation `id` to rest as one Slack can't find.
fn unsorted(sense: &mut Sense, id: &str) {
    let said = json!({"ok": false, "error": "channel_not_found"});
    assert_eq!(sense.sorts.took(id, Some(&said)), Err(Short::Unread));
}

#[test]
fn a_unit_whose_conversation_rested_is_asked_again_once_the_rest_is_over() {
    let mut sense = sense();
    let read = ten_channels();
    unsorted(&mut sense, "C3");
    for round in 0..RESTS_UNSAID {
        let due = asked(&mut sense, &read);
        assert!(
            !due.contains(&"C3".to_owned()),
            "round {round}: a unit whose conversation rests is asked of nothing"
        );
        answer(&mut sense, &due, None);
    }
    let mut due = Vec::new();
    for _ in 0..2 {
        let next = asked(&mut sense, &read);
        answer(&mut sense, &next, None);
        due.extend(next);
    }
    assert!(
        due.contains(&"C3".to_owned()),
        "the rest over, it is asked again in its turn: {due:?}"
    );
}

#[test]
fn a_unit_named_while_its_conversation_rests_is_at_rest_though_slack_refused_it_nothing() {
    let mut sense = sense();
    unsorted(&mut sense, "C6");
    // Wanted only now, an hour into the rest, so Slack was never asked
    // of this unit and refused it nothing.
    let read = shaped(&[
        "slack/harbour/channels/C2",
        "slack/harbour/channels/C6/1796497200.000200",
    ]);
    let ((channel, of_channel), (thread, of_thread)) = (&read[0], &read[1]);
    assert!(
        !sense.refused.contains_key(thread),
        "Slack refused it nothing"
    );
    assert!(
        sense.rests(thread, of_thread),
        "it is counted at rest, as one nothing is read of, and never as read"
    );
    assert!(
        !sense.rests(channel, of_channel),
        "and a unit of another conversation isn't"
    );
    assert_eq!(
        asked(&mut sense, &read),
        ["C2"],
        "nor is it asked of while the rest lasts"
    );
}

#[test]
fn a_rest_outlasts_the_rounds_nothing_names_its_unit_and_is_then_forgotten() {
    let mut sense = sense();
    let read = ten_channels();
    let others = shaped(&["slack/harbour/channels/C9"]);
    let c0 = unit("slack/harbour/channels/C0");
    answer(&mut sense, &["C0".to_owned()], Some(Short::Unread));
    // Its cell drops it for one round and names it again in the next.
    let due = asked(&mut sense, &others);
    answer(&mut sense, &due, None);
    for round in 1..RESTS_UNREAD {
        let due = asked(&mut sense, &read);
        assert!(
            !due.contains(&"C0".to_owned()),
            "round {round}: a unit dropped and named again is still at the rest Slack's \
             answer of it began, so dropping it buys no sooner asking"
        );
        answer(&mut sense, &due, None);
    }
    let mut due = Vec::new();
    for _ in 0..2 {
        let next = asked(&mut sense, &read);
        answer(&mut sense, &next, None);
        due.extend(next);
    }
    assert!(
        due.contains(&"C0".to_owned()),
        "the rest over, it is asked again in its turn: {due:?}"
    );
    // Refused once more, and named by nothing from here on.
    answer(&mut sense, &["C0".to_owned()], Some(Short::Unread));
    for _ in 0..RESTS_UNREAD {
        asked(&mut sense, &others);
    }
    assert_eq!(
        sense.refused.get(&c0),
        Some(&0),
        "the rounds that ask count its rest off though nothing names it"
    );
    asked(&mut sense, &others);
    assert!(
        !sense.refused.contains_key(&c0),
        "and its rest over, a unit nothing names is forgotten, so no more rests are \
         held than units lately asked of"
    );
}

#[test]
fn another_unit_s_answer_unsays_no_stop_at_a_unit() {
    let mut sense = sense();
    let read = ten_channels();
    let due = asked(&mut sense, &read);
    answer(&mut sense, &due[..1], None);
    answer(&mut sense, &due[1..2], Some(Short::Stop));
    // The round that next asks meets another unit before the one it
    // stopped at, as where one's rest ends between the two, and Slack
    // answers of that one.
    answer(&mut sense, &due[2..3], None);
    answer(&mut sense, &due[1..2], Some(Short::Stop));
    assert!(
        at_rest(&sense, &due[1]),
        "two stops at one unit rest it whatever Slack answered of another between, so \
         a cell naming a new unit each round keeps none from its rest"
    );
}

#[test]
fn a_stop_at_another_unit_between_two_at_one_forgets_neither() {
    let mut sense = sense();
    let read = ten_channels();
    let due = asked(&mut sense, &read);
    answer(&mut sense, &due[1..2], Some(Short::Stop));
    // The round that next asks meets another unit before the one it
    // stopped at, one a cell just named or whose rest just ended, and
    // Slack stops at that one too.
    answer(&mut sense, &due[..1], Some(Short::Stop));
    answer(&mut sense, &due[1..2], Some(Short::Stop));
    assert!(
        at_rest(&sense, &due[1]),
        "the second stop at one unit rests it though Slack stopped at another between"
    );
    assert!(
        !at_rest(&sense, &due[0]),
        "and the one stop at the other rests nothing"
    );
    answer(&mut sense, &due[..1], Some(Short::Stop));
    assert!(
        at_rest(&sense, &due[0]),
        "whose own second stop finds its first still held"
    );
}

#[test]
fn a_stop_that_rests_a_unit_again_forgets_no_stop_at_another() {
    let mut sense = sense();
    // One that rested before, its rest over, so its first stop rests it.
    sense.refused.insert(unit("slack/harbour/channels/C0"), 0);
    let (c0, c1) = (["C0".to_owned()], ["C1".to_owned()]);
    answer(&mut sense, &c1, Some(Short::Stop));
    answer(&mut sense, &c0, Some(Short::Stop));
    assert_eq!(
        sense.refused.get(&unit("slack/harbour/channels/C0")),
        Some(&RESTS_UNREAD),
        "the one that rested before rests again at its first stop"
    );
    answer(&mut sense, &c1, Some(Short::Stop));
    assert!(
        at_rest(&sense, "C1"),
        "and the stop held at the other is its first still, so its second rests it"
    );
}

#[test]
fn a_stop_at_a_unit_is_held_by_its_age_and_no_longer() {
    let others = shaped(&["slack/harbour/channels/C2"]);
    let c1 = ["C1".to_owned()];
    // The asking rounds that go by between two stops at one unit, its
    // cell having dropped it after the first and named it again for
    // the second.
    let stopped_twice = |between: u32| {
        let mut sense = sense();
        answer(&mut sense, &c1, Some(Short::Stop));
        sense.resting = 0;
        for _ in 0..between {
            sense.due(&others, false);
        }
        answer(&mut sense, &c1, Some(Short::Stop));
        sense
    };
    assert!(
        at_rest(&stopped_twice(sorts::STOP_HELD - 1), "C1"),
        "a second stop fewer than {} asking rounds after the first rests the unit",
        sorts::STOP_HELD
    );
    assert!(
        !at_rest(&stopped_twice(sorts::STOP_HELD), "C1"),
        "a stop {} asking rounds old is forgotten, so two faults that far apart are \
         two and the second rests nothing",
        sorts::STOP_HELD
    );
}

#[test]
fn stops_at_two_units_of_one_conversation_rest_every_unit_of_it() {
    let mut sense = sense();
    let threads = [
        "C4/1796497200.000100".to_owned(),
        "C4/1796497200.000200".to_owned(),
    ];
    answer(&mut sense, &threads[..1], Some(Short::Stop));
    assert!(
        !at_rest(&sense, "C4"),
        "one stop at a thread rests nothing of its conversation"
    );
    answer(&mut sense, &threads[1..], Some(Short::Stop));
    for of in [
        "C4",
        "C4/1796497200.000100",
        "C4/1796497200.000200",
        "C4/1796497200.000300",
    ] {
        assert!(
            at_rest(&sense, of),
            "{of}: a stop at a second unit of one conversation, the first held yet, \
             rests every unit of it, so a cell naming a new thread each round stops \
             no round after round"
        );
    }
    assert!(
        !at_rest(&sense, "C5"),
        "and no unit of another conversation rests for it"
    );
}

#[test]
fn a_sort_said_again_between_two_stops_at_a_unit_unsays_neither() {
    let mut sense = sense();
    let thread = ["C4/1796497200.000100".to_owned()];
    answer(&mut sense, &thread, Some(Short::Stop));
    // Its cell drops the unit for a round, so what its conversation is
    // is forgotten, and names it again: Slack is asked the sort first
    // and says it, then stops at the unit.
    sense.sorts.keep(|_| false);
    let channel = json!({"ok": true, "channel": {"id": "C4", "is_channel": true}});
    assert_eq!(sense.sorts.took("C4", Some(&channel)), Ok(Sort::Channel));
    answer(&mut sense, &thread, Some(Short::Stop));
    assert!(
        at_rest(&sense, &thread[0]),
        "Slack saying what a conversation is says nothing of what a unit of it holds, \
         so a unit dropped and named again between its two stops rests at the second"
    );
}

#[test]
fn a_sibling_s_answer_unsays_no_stop_at_a_unit() {
    let failing = ["C4/1796497200.000200".to_owned()];
    let sibling = ["C4/1796497200.000100".to_owned()];
    for between in [None, Some(Short::Unread)] {
        let mut sense = sense();
        answer(&mut sense, &failing, Some(Short::Stop));
        // A thread of the same channel a cell just named, sorted before
        // the one the round stopped at, so it is asked first.
        answer(&mut sense, &sibling, between);
        answer(&mut sense, &failing, Some(Short::Stop));
        assert!(
            at_rest(&sense, &failing[0]),
            "{between:?}: only an answer of the unit stopped at unsays its stop, so a \
             cell naming another thread of its channel each round, one Slack reads or \
             one it can't find, keeps it from no rest"
        );
    }
}

#[test]
fn two_stops_at_one_unit_rest_it_and_no_other_unit_of_its_conversation() {
    let mut sense = sense();
    let failing = "C4/1796497200.000100";
    let others = [
        "C4/1796497200.000200".to_owned(),
        "C5".to_owned(),
        "C4".to_owned(),
    ];
    let mut wants = vec![format!("slack/harbour/channels/{failing}")];
    wants.extend(
        others
            .iter()
            .map(|of| format!("slack/harbour/channels/{of}")),
    );
    let read = shaped(&wants.iter().map(String::as_str).collect::<Vec<_>>());
    for _ in 0..2 {
        answer(&mut sense, &[failing.to_owned()], Some(Short::Stop));
    }
    assert!(
        at_rest(&sense, failing) && others.iter().all(|of| !at_rest(&sense, of)),
        "a stop says nothing of which unit is at fault, but two at one unit say enough \
         of that one: it rests, and its channel and the channel's other threads don't"
    );
    for round in 0..RESTS_STOPPED {
        assert_eq!(
            asked(&mut sense, &read),
            Vec::<String>::new(),
            "round {round} after the stop asks nothing"
        );
    }
    for round in 0..RESTS_UNREAD {
        assert_eq!(
            asked(&mut sense, &read),
            ["1796497200.000200", "C5", "C4"],
            "round {round}: the others are read in their turns while it rests"
        );
        assert!(
            at_rest(&sense, failing),
            "round {round}: and it is counted at rest in every round it isn't asked of, \
             the one its rest ends in too, so the count said doesn't turn"
        );
        answer(&mut sense, &others, None);
    }
    assert_eq!(
        asked(&mut sense, &read).first().map(String::as_str),
        Some("1796497200.000100"),
        "its rest over, it is asked again in its turn"
    );
    answer(&mut sense, &[failing.to_owned()], Some(Short::Stop));
    assert_eq!(
        sense.refused.get(&unit(&wants[0])),
        Some(&RESTS_UNREAD),
        "and Slack stopping at it again, it rests again at that one stop"
    );
    assert!(
        others.iter().all(|of| !at_rest(&sense, of)),
        "alone, so a thread Slack never stops failing on keeps its channel's other \
         units from no turn but one round's"
    );
}

#[test]
fn a_unit_s_own_answer_unsays_the_stop_at_it() {
    let mut sense = sense();
    let read = ten_channels();
    let due = asked(&mut sense, &read);
    answer(&mut sense, &due[..1], Some(Short::Stop));
    answer(&mut sense, &due[..1], None);
    answer(&mut sense, &due[..1], Some(Short::Stop));
    assert!(
        !at_rest(&sense, &due[0]),
        "Slack answered of the unit between its two stops, so they weren't running and \
         the second is a first, which rests nothing"
    );
}

#[test]
fn a_unit_that_rested_rests_again_at_its_first_stop() {
    let mut sense = sense();
    let read = ten_channels();
    let first = asked(&mut sense, &read);
    answer(&mut sense, &first[..1], Some(Short::Unread));
    answer(&mut sense, &first[1..], None);
    for _ in 0..RESTS_UNREAD {
        let due = asked(&mut sense, &read);
        answer(&mut sense, &due, None);
    }
    // Its rest over, it is asked again in its turn, and Slack stops.
    let mut due = asked(&mut sense, &read);
    if !due.contains(&"C0".to_owned()) {
        answer(&mut sense, &due, None);
        due = asked(&mut sense, &read);
    }
    let at = due.iter().position(|channel| channel == "C0");
    let at = at.expect("its rest over, it is asked again");
    answer(&mut sense, &due[..at], None);
    answer(&mut sense, &due[at..=at], Some(Short::Stop));
    assert_eq!(
        sense.refused.get(&unit("slack/harbour/channels/C0")),
        Some(&RESTS_UNREAD),
        "one stop rests a unit that rested before, so it doesn't stop the round after too"
    );
    let thread = ["C0/1796497200.000100".to_owned()];
    answer(&mut sense, &thread, Some(Short::Stop));
    assert!(
        !at_rest(&sense, &thread[0]),
        "and its one stop is held against no other unit of its conversation: a thread \
         of it Slack stops at next stops as a first, and rests nothing"
    );
    for round in 0..RESTS_STOPPED {
        assert_eq!(
            asked(&mut sense, &read),
            Vec::<String>::new(),
            "round {round} after the stop asks nothing"
        );
    }
    assert_eq!(
        asked(&mut sense, &read).first().map(String::as_str),
        Some("C1"),
        "and the asking takes up after it, the others having their turns"
    );
}

/// Takes that the asking stopped at the unit of `of`, with nothing
/// said here of what its conversation is: where Slack hasn't said it,
/// the stop was at the asking of that.
fn stops_at(sense: &mut Sense, of: &str) {
    let read = shaped(&[&format!("slack/harbour/channels/{of}")]);
    let (unit, wanted) = &read[0];
    sense.answered(unit, wanted, Some(Short::Stop), &mut Vec::new());
}

#[test]
fn a_stop_at_the_sort_of_one_that_rested_rests_it_though_its_asker_rested_too() {
    let mut sense = sense();
    let (channel, thread) = ("C4", "C4/1796497200.000100");
    let read = shaped(&[
        "slack/harbour/channels/C4",
        "slack/harbour/channels/C4/1796497200.000100",
    ]);
    // Its own unit rested before, for what it holds, its rest over.
    sense.refused.insert(read[0].0.clone(), 0);
    // Slack keeps faulting when asked what C4 is, asked for that unit.
    for _ in 0..2 {
        stops_at(&mut sense, channel);
    }
    assert!(
        at_rest(&sense, thread),
        "two stops at the asking of what a conversation is rest every unit of it"
    );
    sense.resting = 0;
    for _ in 0..=RESTS_UNREAD {
        sense.due(&read, false);
    }
    assert!(!sense.sorts.rests(channel), "that rest runs out");
    stops_at(&mut sense, channel);
    assert!(
        sense.sorts.rests(channel),
        "its rest over, one stop at the asking of what it is rests the conversation \
         again, though the unit it was asked for rested before: that unit's own rest \
         is for a stop at what it holds, and this was at none"
    );
    sense.resting = 0;
    assert_eq!(
        asked(&mut sense, &read),
        Vec::<String>::new(),
        "so the round after asks nothing of it, its thread neither"
    );
}

#[test]
fn a_unit_asked_for_as_its_conversation_came_to_rest_holds_no_rest_of_its_own() {
    let mut sense = sense();
    let thread = "C4/1796497200.000100";
    let read = shaped(&["slack/harbour/channels/C4/1796497200.000100"]);
    // Slack twice faults when asked what C4 is, asked for its thread.
    for _ in 0..2 {
        stops_at(&mut sense, thread);
    }
    assert!(
        at_rest(&sense, thread) && !sense.refused.contains_key(&read[0].0),
        "two stops at the asking of what a conversation is rest its units with it and \
         none for itself: Slack stopped at what none of them holds"
    );
    sense.resting = 0;
    for _ in 0..=RESTS_UNREAD {
        sense.due(&read, false);
    }
    // The rest over, Slack says what C4 is, and faults on the thread.
    let channel = json!({"ok": true, "channel": {"id": "C4", "is_channel": true}});
    assert_eq!(sense.sorts.took("C4", Some(&channel)), Ok(Sort::Channel));
    stops_at(&mut sense, thread);
    assert!(
        !at_rest(&sense, thread),
        "so its first stop at what it holds is held and rests nothing, as any unit's \
         first: it never rested for a stop of its own"
    );
    stops_at(&mut sense, thread);
    assert!(at_rest(&sense, thread), "and its second rests it");
}

#[test]
fn a_stop_that_rests_a_unit_again_forgets_no_stop_at_its_sibling() {
    let mut sense = sense();
    // The channel's own unit rested before, its rest over.
    sense.refused.insert(unit("slack/harbour/channels/C4"), 0);
    let (channel, thread) = (["C4".to_owned()], ["C4/1796497200.000100".to_owned()]);
    answer(&mut sense, &thread, Some(Short::Stop));
    answer(&mut sense, &channel, Some(Short::Stop));
    answer(&mut sense, &thread, Some(Short::Stop));
    assert!(
        at_rest(&sense, &thread[0]),
        "the stop held at a thread is its first still once its channel's own unit, \
         which rested before, rests again at one stop: the thread's second rests it"
    );
    assert!(
        !at_rest(&sense, "C4/1796497200.000300"),
        "and it alone, the channel's other threads keeping their turns"
    );
}

#[test]
fn a_stop_at_a_unit_slack_read_since_another_s_stop_rests_nothing() {
    let mut sense = sense();
    let dropped = ["C4/1796497200.000200".to_owned()];
    let channel = ["C4".to_owned()];
    answer(&mut sense, &dropped, Some(Short::Stop));
    // Its cell drops the thread, so nothing can answer of it, and the
    // channel's own unit is read.
    answer(&mut sense, &channel, None);
    answer(&mut sense, &channel, Some(Short::Stop));
    assert!(
        !at_rest(&sense, "C4") && !at_rest(&sense, "C4/1796497200.000300"),
        "Slack read the unit since the stop at another, so the conversation answers: \
         one stop at it is its own first, and rests nothing"
    );
    answer(&mut sense, &channel, Some(Short::Stop));
    assert!(
        at_rest(&sense, "C4") && !at_rest(&sense, "C4/1796497200.000300"),
        "and it is held as that, so its second rests the unit, and it alone"
    );
}

#[test]
fn units_rested_with_their_conversation_are_counted_at_rest_to_its_last_round() {
    let mut sense = sense();
    let of = ["C4", "C4/1796497200.000100", "C4/1796497200.000200"];
    let read = shaped(&[
        "slack/harbour/channels/C4",
        "slack/harbour/channels/C4/1796497200.000100",
        "slack/harbour/channels/C4/1796497200.000200",
        "slack/harbour/channels/C5",
    ]);
    answer(&mut sense, &[of[1].to_owned()], Some(Short::Stop));
    answer(&mut sense, &[of[2].to_owned()], Some(Short::Stop));
    sense.resting = 0;
    for round in 0..RESTS_UNREAD {
        assert_eq!(
            asked(&mut sense, &read),
            ["C5"],
            "round {round}: nothing of the conversation is asked while it rests"
        );
        for of in of {
            assert!(
                at_rest(&sense, of),
                "round {round}: {of} is counted at rest in every round it isn't asked \
                 of, the one the rest ends in too, so the count said doesn't turn"
            );
        }
        answer(&mut sense, &["C5".to_owned()], None);
    }
    assert_eq!(
        asked(&mut sense, &read),
        ["C4", "1796497200.000100", "1796497200.000200", "C5"],
        "the rest over, each is asked again in its turn"
    );
}

#[test]
fn a_thread_named_once_another_rested_alone_rests_its_conversation() {
    let mut sense = sense();
    let threads = [
        "C4/1796497200.000100".to_owned(),
        "C4/1796497200.000200".to_owned(),
    ];
    for _ in 0..2 {
        answer(&mut sense, &threads[..1], Some(Short::Stop));
    }
    assert!(
        at_rest(&sense, &threads[0]) && !at_rest(&sense, "C4"),
        "two stops at one thread rest it alone"
    );
    // Its cell names the next only now, sorted after the one at rest.
    answer(&mut sense, &threads[1..], Some(Short::Stop));
    for of in ["C4", "C4/1796497200.000200", "C4/1796497200.000300"] {
        assert!(
            at_rest(&sense, of),
            "{of}: the stop that rested a unit alone is held yet against its \
             conversation, so one at a unit Slack hasn't read since rests every unit \
             of it, and a cell naming its next thread once the last has rested stops \
             no round after round"
        );
    }
    assert!(
        !at_rest(&sense, "C5"),
        "and no unit of another conversation rests for it"
    );
}
