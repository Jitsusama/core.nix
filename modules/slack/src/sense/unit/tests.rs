//! A unit of Slack and what is taken from Slack's answer for it, over
//! answers made up here: which units are read, that a conversation's
//! sort is Slack's to say whatever its id's letters, and that only a
//! stamp or a count is taken from what Slack says of a channel or a
//! thread.

use super::*;
use crate::sense::Sorts;
use crate::sense::tests::{lists, unit};

#[test]
fn a_unit_is_a_channel_a_thread_or_what_waits_and_of_this_workspace_alone() {
    let read = |said: &str| wanted(&unit(said), "harbour", "U0123ABCD");
    assert_eq!(
        read("slack/harbour/channels/C0123ABCD"),
        Some(Wanted::Channel {
            channel: "C0123ABCD".to_owned()
        }),
        "a channel by its id"
    );
    assert_eq!(
        read("slack/harbour/channels/C0123ABCD/1796497200.000200"),
        Some(Wanted::Thread {
            channel: "C0123ABCD".to_owned(),
            thread: "1796497200.000200".to_owned()
        }),
        "a thread by its channel and the stamp that opened it"
    );
    assert_eq!(
        read("slack/harbour/mentions/U0123ABCD"),
        Some(Wanted::Mentions),
        "what waits on the one signed in"
    );
    for unread in [
        "slack/quay/channels/C0123ABCD",
        "slack/harbour",
        "slack/harbour/channels",
        "slack/harbour/channels/general",
        "slack/harbour/channels/C0123ABCD/first",
        "slack/harbour/channels/C0123ABCD/1796497200.000200/more",
        "slack/harbour/mentions/U0123ABCD/more",
        "slack/harbour/mentions/U9",
        "slack/harbour/people/U0123ABCD",
        "changes/harbour/channels/C0123ABCD",
    ] {
        assert_eq!(read(unread), None, "{unread} is read by nothing here");
    }
    assert_eq!(
        wanted(&unit("slack/harbour/mentions/U0123ABCD"), "harbour", ""),
        None,
        "a sign-in that names nobody reads what waits on nobody"
    );
    // An id's letters say nothing of what it names, so a unit of a
    // conversation is taken by its shape and judged by its sort.
    for lettered in ["D0123ABCD", "G0123ABCD"] {
        assert_eq!(
            read(&format!("slack/harbour/channels/{lettered}")).map(|wanted| wanted.asks()),
            Some(true),
            "{lettered} is a conversation's unit by its shape, read or not by what Slack \
             says it is"
        );
    }
}

#[test]
fn a_conversation_is_direct_wherever_slack_lists_it_as_one_whatever_its_letters() {
    let listed = lists(&["D1", "G1", "C7"]);
    let mut sorts = Sorts::default();
    for direct in ["D1", "G1", "C7"] {
        assert_eq!(
            sorts.of(direct, &listed),
            Some(Sort::Direct),
            "{direct} is listed as a direct message, one person's or a group's, and a \
             group's may be lettered as a channel is"
        );
    }
    assert_eq!(
        sorts.of("C2", &listed),
        None,
        "one Slack doesn't list as direct is of no sort until Slack says what it is"
    );
    sorts.learn("C2", Sort::Channel);
    assert_eq!(
        sorts.of("C2", &listed),
        Some(Sort::Channel),
        "once Slack said a channel, it is one"
    );
    // Slack's list of direct messages is believed over what it said
    // before: a conversation is direct on either of its words.
    sorts.learn("C7", Sort::Channel);
    assert_eq!(
        sorts.of("C7", &listed),
        Some(Sort::Direct),
        "one listed as a direct message is one, whatever was said of it"
    );
    sorts.keep(|id| id == "C7");
    assert_eq!(
        sorts.of("C2", &listed),
        None,
        "and what was learnt of one nothing names any more is forgotten"
    );
}

#[test]
fn slack_s_answer_says_a_channel_only_where_it_says_no_direct_message() {
    let says = |flags: Value| sort_of(&json!({"ok": true, "channel": flags}));
    assert_eq!(
        says(json!({"id": "C2", "is_channel": true, "name": "planted-words"})),
        Some(Sort::Channel),
        "a public channel"
    );
    assert_eq!(
        says(json!({"id": "G2", "is_group": true, "is_private": true})),
        Some(Sort::Channel),
        "a private one"
    );
    for direct in [
        json!({"id": "D1", "is_im": true, "user": "U7"}),
        json!({"id": "G1", "is_mpim": true, "is_group": true}),
        json!({"id": "C7", "is_mpim": true, "is_channel": true}),
    ] {
        assert_eq!(
            says(direct.clone()),
            Some(Sort::Direct),
            "{direct} is a direct message whatever else it is said to be"
        );
    }
    for unsaid in [
        json!({"id": "C8"}),
        json!({"id": "C8", "is_channel": "true"}),
        json!({"id": "C8", "is_channel": false}),
    ] {
        assert_eq!(
            says(unsaid.clone()),
            None,
            "{unsaid} says no sort, which is read as no channel"
        );
    }
    assert_eq!(sort_of(&json!({"ok": true})), None, "nor an answer of none");
}

#[test]
fn an_id_is_no_longer_than_mycelium_takes_one() {
    assert!(is_id("C0123ABCD"), "as Slack gives one");
    assert!(is_id(&"C".repeat(32)), "thirty-two bytes are an id");
    assert!(
        !is_id(&"C".repeat(33)),
        "thirty-three are not: the check that hands the locked node this reader's \
         longest id says thirty-two of its own, so this is what holds the two alike"
    );
    for odd in ["", "c0123abcd", "C0123-ABCD", "C0123 ABCD", "C0123/ABCD"] {
        assert!(!is_id(odd), "{odd:?} is no id");
    }
}

#[test]
fn a_stamp_is_no_longer_than_mycelium_takes_one() {
    assert!(is_stamp("1796497200.000200"), "as Slack gives one");
    assert!(
        is_stamp(&format!("{}.000200", "1".repeat(23))),
        "thirty bytes are a stamp"
    );
    assert!(
        !is_stamp(&format!("{}.000200", "1".repeat(24))),
        "thirty-one are not, since mycelium would refuse the line; the locked node's \
         check says thirty of its own"
    );
}

#[test]
fn a_channel_s_newest_is_its_stamp_and_never_its_words() {
    let answer = json!({"ok": true, "messages": [
        {"ts": "1796497200.000200", "user": "U7", "text": "planted words"},
        {"ts": "1796497100.000100", "user": "U8", "text": "older words"},
    ]});
    assert_eq!(
        Value::Object(newest(&answer).expect("its newest")),
        json!({"latest": "1796497200.000200"}),
        "the stamp of the first, which is the newest, and nothing else of it"
    );
    for none in [
        json!({"ok": true, "messages": []}),
        json!({"ok": true}),
        json!({"ok": true, "messages": [{"ts": "planted words"}]}),
        json!({"ok": true, "messages": [{"ts": 1_796_497_200}]}),
        json!({"ok": true, "messages": [{"text": "planted words"}]}),
    ] {
        assert_eq!(newest(&none), None, "{none} holds no stamp");
    }
}

#[test]
fn a_thread_says_its_replies_and_its_newest() {
    let answer = json!({"ok": true, "messages": [
        {"ts": "1796497200.000200", "thread_ts": "1796497200.000200",
         "text": "planted words", "reply_count": 3,
         "latest_reply": "1796497900.000700", "reply_users": ["U7", "U8"]},
    ]});
    assert_eq!(
        Value::Object(thread(&answer).expect("the thread")),
        json!({"latest": "1796497900.000700", "replies": 3}),
        "how many answered, and the newest answer's stamp"
    );
    // One nobody has answered yet is its opening message alone.
    let unanswered = json!({"ok": true, "messages": [{"ts": "1796497200.000200"}]});
    assert_eq!(
        Value::Object(thread(&unanswered).expect("the thread")),
        json!({"latest": "1796497200.000200", "replies": 0}),
        "a message nobody answered is a thread of none, as new as itself"
    );
    for none in [
        json!({"ok": true, "messages": []}),
        json!({"ok": true, "messages": [{"ts": "1796497200.000200", "reply_count": "many"}]}),
        json!({"ok": true, "messages": [{"ts": "1796497200.000200", "reply_count": 2,
            "latest_reply": "planted words"}]}),
        json!({"ok": true, "messages": [{"ts": "1796497200.000200",
            "reply_count": 1_000_000_000}]}),
        // A reply, which Slack answers with alone when its stamp is asked.
        json!({"ok": true, "messages": [{"ts": "1796497900.000700",
            "thread_ts": "1796497200.000200"}]}),
    ] {
        assert_eq!(thread(&none), None, "{none} is no thread's count and stamp");
    }
}
