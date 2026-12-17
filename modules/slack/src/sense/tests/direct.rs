//! What a cell sensing a direct message is told in place of a reading:
//! the unit's `sort`, `direct`, so it learns why nothing more of it
//! comes; and of a channel, a thread in one, a conversation Slack
//! hasn't said the sort of or what waits, nothing of the kind.

use super::*;

/// What a round tells of each of `wants` that is of a direct message,
/// by its unit, with every field it is told.
fn told(sense: &Sense, wants: &[(Unit, Wanted)], listed: &Listed) -> Vec<(String, Value)> {
    sense
        .direct(wants, listed)
        .into_iter()
        .map(|(unit, fields)| (unit.as_str().to_owned(), Value::Object(fields)))
        .collect()
}

#[test]
fn a_unit_of_a_conversation_slack_says_is_direct_is_told_as_direct_and_no_other_is() {
    let mut sense = sense();
    let wants = shaped(&[
        "slack/harbour/channels/C2",
        "slack/harbour/channels/C7/1796497200.000200",
        "slack/harbour/channels/C8",
        "slack/harbour/channels/D1",
        "slack/harbour/mentions/U0",
    ]);
    let listed = lists(&["D1"]);
    let direct = json!({"sort": "direct"});
    assert_eq!(
        told(&sense, &wants, &listed),
        [("slack/harbour/channels/D1".to_owned(), direct.clone())],
        "one Slack lists as direct is told so with nothing asked of Slack, and one whose \
         sort Slack hasn't said is told nothing"
    );
    // Slack answers that C7 is a group's direct message and C8 a channel.
    sense.sorts.learn("C7", Sort::Direct);
    sense.sorts.learn("C8", Sort::Channel);
    assert_eq!(
        told(&sense, &wants, &listed),
        [
            (
                "slack/harbour/channels/C7/1796497200.000200".to_owned(),
                direct.clone()
            ),
            ("slack/harbour/channels/D1".to_owned(), direct),
        ],
        "a thread of one Slack answered is direct is told so too, whatever its letters, \
         and a channel and what waits never are"
    );
}
