//! The mentions of the person a search finds, a thread's replies among
//! them: only a stamp and an id are taken from a match, none from one
//! in a direct message or said by the person; and the newest found in
//! a channel since the daemon started is told as the newest that waits
//! is, whether or not anything waits.

use super::*;

/// A mention a search found in `channel`, said `after` milliseconds
/// after the daemon of these cases started.
fn mention(channel: &str, stamp: &str, at: u64) -> Mention {
    Mention {
        at,
        stamp: stamp.to_owned(),
        channel: channel.to_owned(),
    }
}

/// What is told of what waits where nothing does and a search found
/// `found`.
fn told(found: Vec<Mention>) -> Option<Value> {
    let mut waits = Waits::since(STARTED);
    waits.mentioned(found);
    waits.fields(&said(Vec::new()), sorted).map(Value::Object)
}

#[test]
fn of_a_search_s_match_only_its_stamp_and_its_conversation_s_id_are_taken() {
    let reply = "https://harbour.example/archives/C3/p1796497900000700\
                 ?thread_ts=1796497200.000200&cid=C3";
    let found = json!({"ok": true, "messages": {"matches": [
        {"ts": "1796497900.000700", "user": "U7", "text": "<@U0> planted words",
         "channel": {"id": "C3", "is_channel": true, "name": "a planted place"},
         "permalink": reply},
        {"ts": "1796497950.000100", "user": "U7", "text": "<@U0> planted words",
         "channel": {"id": "D1", "is_im": true}},
        {"ts": "1796497960.000100", "user": "U7", "text": "<@U0> planted words",
         "channel": {"id": "C7", "is_mpim": true, "is_channel": true}},
        {"ts": "1796497970.000100", "user": "U0", "text": "<@U0> planted words",
         "channel": {"id": "C2", "is_channel": true}},
        {"ts": "planted words", "user": "U7", "channel": {"id": "C2"}},
        {"ts": "1796497980.000100", "user": "U7", "channel": {"id": "a planted place"}},
        {"ts": "1796497990.000100", "user": "U7"},
        {"ts": "1796497100.000100", "bot_id": "B1", "text": "<@U0> planted words",
         "channel": {"id": "C8"}},
    ]}});
    assert_eq!(
        mentions(&found, "U0"),
        [
            mention("C3", "1796497900.000700", 1_796_497_900_000),
            mention("C8", "1796497100.000100", 1_796_497_100_000),
        ],
        "a reply in a thread and a bot's message are taken, each by its stamp and its \
         conversation's id; one Slack flags as a direct message, one person's or a \
         group's, one the person said, and one whose stamp or id isn't of its letters \
         are not"
    );
    assert_eq!(
        mentions(&json!({"ok": true, "messages": {"total": 0}}), "U0"),
        [],
        "an answer that holds no match holds no mention"
    );
}

#[test]
fn slack_is_searched_only_where_a_search_is_due_and_none_rests() {
    let waits = unit("slack/harbour/mentions/U0");
    let mut sense = sense();
    assert!(
        sense.searches(&waits),
        "a daemon's first round that asks Slack searches it"
    );
    sense.search_in = 1;
    assert!(
        !sense.searches(&waits),
        "the round after a search makes none"
    );
    sense.search_in = 0;
    sense.refused.insert(waits.clone(), RESTS_UNREAD);
    assert!(
        !sense.searches(&waits),
        "nor does one while the search rests, Slack having refused it"
    );
    sense.refused.insert(waits.clone(), 0);
    assert!(
        sense.searches(&waits),
        "and once its rest is over it is made again"
    );
}

#[test]
fn a_mention_found_in_a_threads_reply_is_told_as_the_newest_though_nothing_waits() {
    let reply = mention("C3", "1796497900.000700", STARTED + 900_000);
    let mut waits = Waits::since(STARTED);
    waits.mentioned(vec![
        reply.clone(),
        mention("C2", "1796497100.000100", STARTED + 100_000),
    ]);
    assert_eq!(
        waits.fields(&said(Vec::new()), sorted).map(Value::Object),
        Some(json!({"waiting": 0, "latest": "1796497900.000700", "where": "C3"})),
        "the newest found is told by its stamp and its channel's id, and counted as \
         waiting by nothing: no read mark says whether a thread's reply was read"
    );
    waits.mentioned(vec![mention("C2", "1796497100.000100", STARTED + 100_000)]);
    assert_eq!(
        waits.fields(&said(Vec::new()), sorted).map(Value::Object),
        Some(json!({"waiting": 0, "latest": "1796497900.000700", "where": "C3"})),
        "a search that finds only older ones steps the stamp nowhere"
    );
    waits.mentioned(vec![reply]);
    let newer = message("C2", "1796498000.000900", STARTED + 1_000_000);
    assert_eq!(
        waits.fields(&said(vec![newer]), sorted).map(Value::Object),
        Some(json!({"waiting": 1, "latest": "1796498000.000900", "where": "C2"})),
        "and a newer message that waits in a channel is the newest told, as before"
    );
}

#[test]
fn a_mention_found_is_told_only_in_a_channel_and_only_one_said_since_the_start() {
    for shut in ["D1", "G1", "C7", "C8"] {
        assert_eq!(
            told(vec![mention(shut, "1796497900.000700", STARTED + 900_000)]),
            Some(json!({"waiting": 0})),
            "{shut} isn't a channel by what Slack says, so nothing of a mention in it is told"
        );
    }
    assert_eq!(
        told(vec![mention(
            "C2",
            "1796496699.999000",
            STARTED - FOUND_BEFORE - 1
        )]),
        Some(json!({"waiting": 0})),
        "nor of one said long before the daemon started, so one started again steps no \
         cell far back"
    );
    assert_eq!(
        told(vec![mention(
            "C2",
            "1796496700.000000",
            STARTED - FOUND_BEFORE
        )]),
        Some(json!({"waiting": 0, "latest": "1796496700.000000", "where": "C2"})),
        "one said just before it started is told: no count tells of it, and the daemon \
         stopped before this one may never have searched for it"
    );
    assert_eq!(
        told(vec![
            mention("C8", "1796497900.000700", STARTED + 900_000),
            mention("C3", "1796497200.000200", STARTED + 200_000),
        ]),
        Some(json!({"waiting": 0, "latest": "1796497200.000200", "where": "C3"})),
        "and a newer one that is shut hides no channel's beneath it"
    );
}

#[test]
fn slack_is_asked_what_the_newest_mention_found_is_in_as_of_a_message_that_waits() {
    let rests = |id: &str| id == "C9";
    let at = |channel: &str, after: u64| {
        let stamp = format!("17964972{after:02}.000100");
        mention(channel, &stamp, STARTED + after * 1_000)
    };
    let waiting = message("C6", "1796497201.000100", STARTED + 1_000);
    let unsorted = |found: Vec<Mention>| {
        let mut waits = Waits::since(STARTED);
        waits.mentioned(found);
        waits
            .unsorted(&said(vec![waiting.clone()]), sorted, rests)
            .map(str::to_owned)
    };
    assert_eq!(
        unsorted(vec![at("C8", 3), at("C5", 2)]),
        Some("C8".to_owned()),
        "of a message that waits and two mentions found, only the newest is asked of"
    );
    assert_eq!(
        unsorted(vec![at("D1", 3), at("C9", 2)]),
        Some("C6".to_owned()),
        "a mention in a direct message or in a conversation at rest is passed over"
    );
    assert_eq!(
        unsorted(vec![at("C2", 2)]),
        None,
        "beneath a channel's mention nothing is asked of: it is the one told"
    );
    assert_eq!(
        unsorted(vec![mention(
            "C8",
            "1796496699.999000",
            STARTED - FOUND_BEFORE - 1
        )]),
        Some("C6".to_owned()),
        "nor of a mention said long before the daemon started, which is never told"
    );
    let mut waits = Waits::since(STARTED);
    waits.mentioned(vec![at("C8", 3), at("C5", 2)]);
    assert!(
        waits.names("C8") && waits.names("C5") && !waits.names("C6"),
        "what Slack says of a found mention's conversation is kept while it is held"
    );
}
