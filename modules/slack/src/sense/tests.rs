//! What cells sense of Slack, over answers made up here: which units are
//! read, that only a stamp, a count and ids are taken from what Slack
//! says, and that each round takes up where the last left off.

use super::*;
use crate::messages::{Done, Raised};
use crate::unreads::State as Asked;

fn unit(said: &str) -> Unit {
    Unit::parse(said).expect("a unit")
}

fn message(channel: &str, ts: &str, at: u64) -> Raised {
    Raised {
        key: format!("slack-message:{channel}:{ts}"),
        channel: channel.to_owned(),
        ts: ts.to_owned(),
        place: "the planted place".to_owned(),
        who: "A Planted Person".to_owned(),
        user: "U7".to_owned(),
        named: true,
        mine: false,
        first: "planted words".to_owned(),
        text: "planted words, all of them".to_owned(),
        at,
        link: String::new(),
        links: Vec::new(),
        team: "T1".to_owned(),
        done: None,
    }
}

fn said(messages: Vec<Raised>) -> Said {
    Said {
        state: Asked::Ok,
        conversations: Vec::new(),
        recent: Vec::new(),
        messages,
        marks: Vec::new(),
        seen: Vec::new(),
        whole: true,
    }
}

fn sense() -> Sense {
    Sense::named(
        Some("/run/mycelium".into()),
        Some("work".into()),
        Some("harbour".into()),
    )
    .expect("the declared sense")
}

#[test]
fn a_unit_is_a_channel_a_thread_or_what_waits_and_of_this_workspace_alone() {
    let read = |said: &str| wanted(&unit(said), "harbour");
    assert_eq!(
        read("slack/harbour/channels/C0123ABCD"),
        Some(Wanted::Channel {
            channel: "C0123ABCD".to_owned()
        })
    );
    assert_eq!(
        read("slack/harbour/channels/C0123ABCD/1796497200.000200"),
        Some(Wanted::Thread {
            channel: "C0123ABCD".to_owned(),
            thread: "1796497200.000200".to_owned()
        })
    );
    assert_eq!(
        read("slack/harbour/mentions/U0123ABCD"),
        Some(Wanted::Mentions {
            user: "U0123ABCD".to_owned()
        })
    );
    for unread in [
        "slack/quay/channels/C0123ABCD",
        "slack/harbour",
        "slack/harbour/channels",
        "slack/harbour/channels/general",
        "slack/harbour/channels/C0123ABCD/first",
        "slack/harbour/channels/C0123ABCD/1796497200.000200/more",
        "slack/harbour/mentions/U0123ABCD/more",
        "slack/harbour/people/U0123ABCD",
        "changes/harbour/channels/C0123ABCD",
    ] {
        assert_eq!(read(unread), None, "{unread} is read by nothing here");
    }
}

#[test]
fn a_channel_s_newest_is_its_stamp_and_never_its_words() {
    let answer = json!({"ok": true, "messages": [
        {"ts": "1796497200.000200", "user": "U7", "text": "planted words"},
        {"ts": "1796497100.000100", "user": "U8", "text": "older words"},
    ]});
    assert_eq!(
        Value::Object(newest(&answer).expect("its newest")),
        json!({"latest": "1796497200.000200"})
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
        {"ts": "1796497200.000200", "text": "planted words", "reply_count": 3,
         "latest_reply": "1796497900.000700", "reply_users": ["U7", "U8"]},
    ]});
    assert_eq!(
        Value::Object(thread(&answer).expect("the thread")),
        json!({"latest": "1796497900.000700", "replies": 3})
    );
    // One nobody has answered yet is its opening message alone.
    let unanswered = json!({"ok": true, "messages": [{"ts": "1796497200.000200"}]});
    assert_eq!(
        Value::Object(thread(&unanswered).expect("the thread")),
        json!({"latest": "1796497200.000200", "replies": 0})
    );
    for none in [
        json!({"ok": true, "messages": []}),
        json!({"ok": true, "messages": [{"ts": "1796497200.000200", "reply_count": "many"}]}),
        json!({"ok": true, "messages": [{"ts": "1796497200.000200", "reply_count": 2,
            "latest_reply": "planted words"}]}),
        json!({"ok": true, "messages": [{"ts": "1796497200.000200",
            "reply_count": 1_000_000_000}]}),
    ] {
        assert_eq!(thread(&none), None, "{none} is no thread's count and stamp");
    }
}

#[test]
fn what_waits_is_the_newest_message_still_waiting_of_the_one_signed_in() {
    let read = Done {
        how: crate::messages::READ_IN_SLACK,
        at: "2026-12-05T19:00:00Z".to_owned(),
        millis: 0,
    };
    let round = said(vec![
        message("D1", "1796497200.000200", 1_796_497_200_000),
        message("C2", "1796497900.000700", 1_796_497_900_000),
        Raised {
            done: Some(read),
            ..message("C3", "1796498000.000900", 1_796_498_000_000)
        },
    ]);
    assert_eq!(
        waiting(&round, "U0", "U0").map(Value::Object),
        Some(json!({"latest": "1796497900.000700", "where": "C2"})),
        "the newest still waiting, by its stamp and its conversation's id"
    );
    assert_eq!(
        waiting(&round, "U9", "U0"),
        None,
        "what waits on another is nobody's to read here"
    );
    assert_eq!(waiting(&said(Vec::new()), "U0", "U0"), None);
    let unsound = said(vec![message("a place", "1796497200.000200", 1)]);
    assert_eq!(
        waiting(&unsound, "U0", "U0"),
        None,
        "what isn't an id is never handed on as one"
    );
}

#[test]
fn each_round_takes_up_where_the_last_left_off() {
    let mut sense = sense();
    let read: Vec<(Unit, Wanted)> = (0..10)
        .map(|at| unit(&format!("slack/harbour/channels/C{at}")))
        .chain([unit("slack/harbour/mentions/U0")])
        .map(|unit| {
            let wanted = wanted(&unit, "harbour").expect("a unit read here");
            (unit, wanted)
        })
        .collect();
    let asked = |sense: &Sense| -> Vec<String> {
        sense
            .due(&read)
            .into_iter()
            .map(|(unit, _)| {
                unit.as_str()
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    };
    assert_eq!(
        asked(&sense),
        ["C0", "C1", "C2", "C3", "C4", "C5"],
        "the most a round asks, and never what waits, which costs Slack nothing"
    );
    sense.after = Some(unit("slack/harbour/channels/C5"));
    assert_eq!(
        asked(&sense),
        ["C6", "C7", "C8", "C9", "C0", "C1"],
        "then those after it, and round again from the first"
    );
    sense.after = Some(unit("slack/harbour/channels/C9"));
    assert_eq!(asked(&sense), ["C0", "C1", "C2", "C3", "C4", "C5"]);
    // One no longer wanted is passed over, not waited on.
    sense.after = Some(unit("slack/harbour/channels/C55"));
    assert_eq!(asked(&sense), ["C6", "C7", "C8", "C9", "C0", "C1"]);
}

#[test]
fn a_sense_is_declared_whole_or_not_at_all() {
    let named = |program: &str, realm: &str, workspace: &str| {
        Sense::named(
            Some(program.into()),
            Some(realm.into()),
            Some(workspace.into()),
        )
        .is_some()
    };
    assert!(
        named("/run/mycelium", "work", "harbour"),
        "all three given, each of its letters"
    );
    assert!(!named("mycelium", "work", "harbour"), "by its path alone");
    for (realm, workspace) in [
        ("Work", "harbour"),
        ("work", "Harbour"),
        ("work", "har/bour"),
        ("work", "-harbour"),
        ("work", ""),
    ] {
        assert!(
            !named("/run/mycelium", realm, workspace),
            "{realm:?} and {workspace:?} aren't both words a unit and a realm are named by"
        );
    }
    assert!(
        Sense::named(None, Some("work".into()), Some("harbour".into())).is_none()
            && Sense::named(Some("/run/mycelium".into()), None, Some("harbour".into())).is_none()
            && Sense::named(Some("/run/mycelium".into()), Some("work".into()), None).is_none(),
        "a machine that declares no workspace, realm or mycelium reads for no cell"
    );
}

#[test]
fn how_a_round_goes_is_said_once_for_as_long_as_it_lasts() {
    let mut sense = sense();
    let mut notes = Vec::new();
    sense.tell(&mut notes, "<4>the node said nothing".to_owned());
    sense.tell(&mut notes, "<4>the node said nothing".to_owned());
    sense.tell(&mut notes, "<5>cells sense 1 unit".to_owned());
    sense.tell(&mut notes, "<4>the node said nothing".to_owned());
    assert_eq!(
        String::from_utf8(notes).expect("text"),
        "<4>the node said nothing\n<5>cells sense 1 unit\n<4>the node said nothing\n"
    );
}
