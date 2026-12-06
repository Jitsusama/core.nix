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
    assert_eq!(sense.stopped_at, None, "and no stop is counted against it");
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
