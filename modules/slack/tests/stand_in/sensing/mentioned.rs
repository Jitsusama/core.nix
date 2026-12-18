//! A mention of the person in a thread's reply, which no conversation's
//! history gives: a search finds it, and a cell sensing what waits on
//! the person is told of it as the newest, by its stamp and its
//! channel's id. One in a direct message, one the person said and one
//! in a conversation Slack won't say the sort of are told to nobody;
//! the search is made every other round; one Slack refuses rests, with
//! what waits told all the same; and one Slack fails at stops the
//! round, as a stop at any unit does, and rests.

use slack_people::sense::RESTS_STOPPED;

use super::*;

/// When the planted reply in a thread was said: after the mention in a
/// channel and before the direct message, as every stamp below is.
const REPLY_AT: &str = "4102444950.000400";

/// The planted Slack, whose search for the person finds, newest first:
/// a mention in `C6`, which Slack won't say the sort of; one the person
/// said themselves; one in a group's direct message lettered as a
/// channel is; one in a person's direct message; a reply in a thread of
/// the channel `C3`, said `REPLY_AT`; and the mention in the channel
/// `C4` that waits unread. Each says the planted words.
fn threaded(line: &str) -> String {
    if !line.contains("search.messages") {
        return planted(line);
    }
    let found = |stamp: &str, user: &str, channel: &str| {
        format!(
            concat!(
                r#"{{"ts": "{stamp}", "user": "{user}", "username": "peregrine","#,
                r#""text": "<@U0> marmalade wombat", "channel": {channel},"#,
                r#""permalink": "https://harbour.example/archives/lantern/p4102444950000400"#,
                r#"?thread_ts=4102444800.000100"}}"#
            ),
            stamp = stamp,
            user = user,
            channel = channel
        )
    };
    let matches = [
        found(
            "4102444990.000100",
            "U7",
            r#"{"id": "C6", "name": "thistle"}"#,
        ),
        found(
            "4102444980.000100",
            "U0",
            r#"{"id": "C3", "is_channel": true, "name": "saltmarsh"}"#,
        ),
        found(
            "4102444970.000100",
            "U7",
            r#"{"id": "C7", "is_mpim": true, "is_channel": true, "name": "lantern"}"#,
        ),
        found(
            "4102444960.000100",
            "U7",
            r#"{"id": "D1", "is_im": true, "name": "U7"}"#,
        ),
        found(
            REPLY_AT,
            "U7",
            r#"{"id": "C3", "is_channel": true, "name": "saltmarsh"}"#,
        ),
        found(
            MENTION_AT,
            "U7",
            r#"{"id": "C4", "is_channel": true, "name": "thistle"}"#,
        ),
    ];
    format!(
        r#"{{"ok": true, "messages": {{"total": 6, "matches": [{}]}}}}"#,
        matches.join(", ")
    )
}

/// The planted Slack, refusing the sign-in a search.
fn unsearched(line: &str) -> String {
    if line.contains("search.messages") {
        r#"{"ok": false, "error": "not_allowed_token_type"}"#.into()
    } else {
        planted(line)
    }
}

/// The planted Slack, failing whenever it is searched.
fn failing_to_search(line: &str) -> String {
    if line.contains("search.messages") {
        "HTTP/1.1 500 Internal Server Error".into()
    } else {
        planted(line)
    }
}

/// How many of the daemon's rounds `heard` holds, and in how many of
/// them Slack was searched.
fn searched(heard: &[Heard]) -> (usize, usize) {
    (
        times(heard, "client.counts"),
        times(heard, "search.messages?"),
    )
}

/// The daemon's rounds in which Slack was searched, each by its place
/// among the rounds `heard` holds, a round opening as Slack is asked
/// what is unread.
fn rounds_searching(heard: &[Heard]) -> Vec<usize> {
    let mut round = 0;
    let mut searching = Vec::new();
    for heard in heard {
        if heard.line.contains("client.counts") {
            round += 1;
        } else if heard.line.contains("search.messages?") {
            searching.push(round);
        }
    }
    searching
}

#[test]
fn a_mention_in_a_threads_reply_is_told_by_its_stamp_and_its_channels_id() {
    let stand_in = StandIn::new(threaded);
    let sensing = Sensing::started("threaded", &stand_in, "slack/harbour/mentions/U0\n");
    let replied = line(
        "slack/harbour/mentions/U0",
        serde_json::json!({"waiting": 2, "latest": REPLY_AT, "where": "C3"}),
    );
    until("the reply in a thread was never told as the newest", || {
        sensing.found().contains(&replied)
    });
    let rounds = sensing.asked("wants");
    until("the daemon made no more rounds", || {
        sensing.asked("wants") >= rounds + 8
    });
    let heard = stand_in.heard();
    assert!(
        heard.iter().any(|heard| {
            heard.line.contains("search.messages?")
                && heard.line.contains("query=%3C%40U0%3E")
                && heard.line.contains("sort=timestamp")
                && heard.line.contains("sort_dir=desc")
        }),
        "Slack is searched for the person's own id as a mention holds it, newest \
         first: {heard:?}"
    );
    let (rounds, searches) = searched(&heard);
    assert!(
        searches >= 2 && searches <= rounds / 2 + 1,
        "and every other round, {searches} times in {rounds} rounds: {heard:?}"
    );
    let found = sensing.found();
    for shut in [
        "4102444990.000100",
        "4102444980.000100",
        "4102444970.000100",
        "4102444960.000100",
        "4102444800.000100",
        "\"C6\"",
        "\"C7\"",
        "\"D1\"",
    ] {
        assert!(
            !found.iter().any(|line| line.contains(shut)),
            "{shut} is of a mention in no channel, of one the person said or of the \
             thread's opening message, and is told to nobody: {found:?}"
        );
    }
    assert_eq!(
        (
            times(&heard, "conversations.info?channel=C3 "),
            times(&heard, "conversations.info?channel=C6 "),
            times(&heard, "conversations.info?channel=C7 "),
        ),
        (1, 1, 0),
        "the reply's conversation is asked what it is once before it is told as a \
         channel's, the one Slack won't say the sort of once, and one Slack flags as \
         a group's direct message never: {heard:?}"
    );
    for (path, held) in files(&sensing.folder) {
        for word in PLANTED {
            assert!(
                !held.to_lowercase().contains(word),
                "{} holds {word}, a word of the planted Slack: {held}",
                path.display()
            );
        }
    }
}

#[test]
fn a_search_slack_refuses_rests_and_what_waits_is_told_all_the_same() {
    let stand_in = StandIn::new(unsearched);
    let wants = "slack/harbour/mentions/U0\nslack/harbour/channels/C3\n";
    let sensing = Sensing::started("unsearched", &stand_in, wants);
    let handed = BTreeSet::from([
        two_wait(),
        line(
            "slack/harbour/channels/C3",
            serde_json::json!({"latest": DIRECT_AT}),
        ),
    ]);
    until("what waits was never handed to the node", || {
        sensing.found() == handed
    });
    until(
        "the refused search was never counted in the journal",
        || {
            sensing.journalled(
                "<5>cells sense 2 units of Slack: 1 Slack wouldn't read or kept failing on",
            ) == 1
        },
    );
    let rounds = sensing.asked("wants");
    until("the daemon made no more rounds", || {
        sensing.asked("wants") >= rounds + 8
    });
    let heard = stand_in.heard();
    assert_eq!(
        times(&heard, "search.messages?"),
        1,
        "a search Slack refuses the sign-in rests as a unit it won't read does: {heard:?}"
    );
    assert_eq!(
        sensing.found(),
        handed,
        "and what waits is told as it was before a search was ever made"
    );
}

#[test]
fn a_search_slack_fails_at_stops_the_round_and_rests() {
    // The rounds nothing is asked for cells after a stop, and some more
    // in which the search still rests.
    let watched = RESTS_STOPPED as usize + 6;
    let stand_in = StandIn::new(failing_to_search);
    let wants = "slack/harbour/mentions/U0\nslack/harbour/channels/C3\n";
    let sensing = Sensing::started("failing-to-search", &stand_in, wants);
    until("Slack's stop at the search was never said", || {
        sensing.journalled("<4>Slack stopped a round of reading for cells") == 1
    });
    // What waits is told once the rest after the stop is over and Slack
    // is asked what the conversation of the newest waiting is.
    until("what waits was never told after the stop", || {
        sensing.found().contains(&two_wait())
    });
    until("the daemon made no more rounds", || {
        let heard = stand_in.heard();
        let stopped = rounds_searching(&heard)
            .first()
            .copied()
            .unwrap_or(usize::MAX);
        times(&heard, "client.counts") > stopped.saturating_add(watched)
    });
    let heard = stand_in.heard();
    let searching = rounds_searching(&heard);
    assert!(
        searching
            .get(1)
            .is_none_or(|again| *again > searching[0] + watched),
        "a search Slack failed at is made no more while it rests, the rounds after \
         the stop's own rest too: searched in rounds {searching:?}"
    );
    assert!(
        states(&sensing).contains("failing"),
        "and the round it stopped says the receptor failing"
    );
    assert!(
        sensing.found().contains(&line(
            "slack/harbour/channels/C3",
            serde_json::json!({"latest": DIRECT_AT}),
        )),
        "what the round read before the stop is handed on: {:?}",
        sensing.found()
    );
}
