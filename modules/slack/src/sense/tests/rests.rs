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
            "{of}: a second stop in one conversation rests every unit of it, so a \
             cell naming a new thread each round keeps one Slack fails on from no rest"
        );
    }
    assert!(
        !at_rest(&sense, "C5"),
        "and no unit of another conversation rests for it"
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
    assert!(
        !sense.sorts.rests("C0"),
        "and no other unit of its conversation rests for the one stop"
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
