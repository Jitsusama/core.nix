//! What each saying of Slack's makes. How a watch is told it, only what
//! changed and what went, is daemon-serve's, and its own cases prove it.

use super::*;
use crate::messages::{Done, Mark, Raised};
use crate::unreads::{Kind, Seen};

/// The one account's key.
const ACCOUNT: &str = "slack-account:slack";

fn one(id: &str, kind: Kind, count: u64, at: &str) -> Conversation {
    Conversation {
        id: id.to_owned(),
        name: "Ada".to_owned(),
        kind,
        count,
        link: format!("slack://channel?team=T1&id={id}"),
        at: at.to_owned(),
    }
}

fn ok(conversations: Vec<Conversation>, recent: Vec<Conversation>) -> Said {
    Said {
        state: State::Ok,
        conversations,
        recent,
        messages: Vec::new(),
        marks: Vec::new(),
        seen: Vec::new(),
        whole: false,
    }
}

fn message(channel: &str, ts: &str, done: Option<Done>) -> Raised {
    Raised {
        key: search::key(channel, ts),
        channel: channel.to_owned(),
        ts: ts.to_owned(),
        place: "Ada".to_owned(),
        who: "Ada".to_owned(),
        user: "U7".to_owned(),
        named: true,
        mine: false,
        first: "hi".to_owned(),
        text: "hi".to_owned(),
        at: 1_730_300_001_000,
        link: "https://ada.slack.com/archives/D1/p1730300001000100".to_owned(),
        links: Vec::new(),
        team: "T1".to_owned(),
        done,
    }
}

/// Each record a saying made, by its key.
fn by_key(made: Vec<Value>) -> BTreeMap<String, Value> {
    made.into_iter()
        .map(|record| {
            (
                record["key"].as_str().unwrap_or_default().to_owned(),
                record,
            )
        })
        .collect()
}

/// The keys whose records one saying changed or made from the one
/// before, as a watch of every key would be told them.
fn changed(was: &BTreeMap<String, Value>, now: &BTreeMap<String, Value>) -> Vec<String> {
    now.iter()
        .filter(|(key, record)| was.get(*key) != Some(record))
        .map(|(key, _)| key.clone())
        .collect()
}

#[test]
fn a_message_wanting_joel_is_still_said_while_slack_doesnt_answer() {
    let mut said = ok(vec![one("D1", Kind::Dm, 1, "1")], vec![]);
    said.messages = vec![message("D1", "1730300001.000100", None)];
    said.state = State::Unreachable;
    let keys: Vec<String> = records(Some(&said))
        .into_iter()
        .map(|(key, _)| key)
        .collect();
    assert_eq!(
        keys,
        ["slack-message:D1:1730300001.000100", ACCOUNT],
        "only the message and the account while Slack is out of reach"
    );
}

#[test]
fn the_account_says_the_messages_are_whole_only_once_they_are() {
    let mut said = ok(vec![], vec![]);
    let account = |said: Option<&Said>| records(said).pop().unwrap().1["slack-account"].clone();
    assert_eq!(
        account(Some(&said)),
        json!({"standing": "ok"}),
        "said whole before they were"
    );
    said.whole = true;
    assert_eq!(
        account(Some(&said)),
        json!({"standing": "ok", "messages": "whole"}),
        "not said whole once they were"
    );
    assert_eq!(
        account(None),
        json!({"standing": "none"}),
        "no sign-in not said"
    );
}

#[test]
fn a_message_wanting_joel_is_a_record_and_its_being_read_a_change_to_it() {
    let mut held = Held::default();
    let mut said = ok(vec![one("D1", Kind::Dm, 1, "1730300001.000100")], vec![]);
    said.messages = vec![message("D1", "1730300001.000100", None)];
    said.marks = vec![Mark {
        channel: "D1".to_owned(),
        read: "1730300000.000100".to_owned(),
        at: "2024-10-30T14:53:20Z".to_owned(),
    }];
    let first = by_key(held.heard(Some(&said), 10));
    let key = "slack-message:D1:1730300001.000100";
    assert_eq!(
        first[key]["slack-message"]["done"],
        Value::Null,
        "a message wanting him said done"
    );
    let done = Done {
        how: "readInSlack",
        at: "2024-10-31T18:40:00Z".to_owned(),
        millis: 1_730_400_000_000,
    };
    said.conversations.clear();
    said.messages = vec![message("D1", "1730300001.000100", Some(done))];
    said.marks[0].read = "1730300001.000100".to_owned();
    let second = by_key(held.heard(Some(&said), 20));
    // Read in Slack, the message and its mark change, and neither goes.
    assert_eq!(
        changed(&first, &second),
        [key, "slack-read:D1"],
        "what reading it in Slack changed"
    );
    assert!(second.contains_key(key), "a message read in Slack went");
    assert_eq!(
        second[key]["slack-message"]["done"],
        json!({"how": "readInSlack", "at": "2024-10-31T18:40:00Z"}),
        "read in Slack, not said done"
    );
}

#[test]
fn each_unread_each_read_last_and_the_account_is_a_record_in_slacks_order() {
    let said = ok(
        vec![
            one("D1", Kind::Dm, 2, "1730300000.000100"),
            one("C3", Kind::Unread, 0, "1730100000.000100"),
        ],
        vec![one("C1", Kind::Channel, 0, "1730700000.000100")],
    );
    let made: Vec<Value> = records(Some(&said)).into_iter().map(|(_, r)| r).collect();
    assert_eq!(
        made,
        [
            json!({"key": "slack-unread:D1", "kind": "slack-unread", "slack-unread": {
                "id": "D1", "name": "Ada", "kind": "dm", "count": 2,
                "link": "slack://channel?team=T1&id=D1", "latest": "1730300000.000100"}}),
            json!({"key": "slack-unread:C3", "kind": "slack-unread", "slack-unread": {
                "id": "C3", "name": "Ada", "kind": "unread", "count": 0,
                "link": "slack://channel?team=T1&id=C3", "latest": "1730100000.000100"}}),
            json!({"key": "slack-recent:C1", "kind": "slack-recent", "slack-recent": {
                "id": "C1", "name": "Ada", "kind": "channel",
                "link": "slack://channel?team=T1&id=C1", "read": "1730700000.000100"}}),
            json!({"key": "slack-account:slack", "kind": "slack-account",
                   "slack-account": {"standing": "ok"}}),
        ],
        "the records Slack's answer makes"
    );
}

#[test]
fn each_conversations_read_mark_is_a_record_while_slack_answers() {
    let mut said = ok(vec![], vec![]);
    said.seen = vec![Seen {
        id: "C5".to_owned(),
        name: "#cistern".to_owned(),
        read: "1730300000.000100".to_owned(),
    }];
    let made: Vec<Value> = records(Some(&said)).into_iter().map(|(_, r)| r).collect();
    assert_eq!(
        made[0],
        json!({"key": "slack-seen:C5", "kind": "slack-seen", "slack-seen": {
            "id": "C5", "name": "#cistern", "read": "1730300000.000100"}}),
        "a conversation's read mark is said by its name"
    );
    said.state = State::Unreachable;
    let keys: Vec<String> = records(Some(&said)).into_iter().map(|(k, _)| k).collect();
    assert_eq!(keys, [ACCOUNT], "no mark outlives Slack answering");
}

#[test]
fn only_the_account_is_held_while_slack_doesnt_answer_or_nobody_signed_in() {
    let mut said = ok(vec![one("D1", Kind::Dm, 2, "")], vec![]);
    said.state = State::Unreachable;
    let keys = |made: Vec<(String, Value)>| {
        made.into_iter()
            .map(|(_, record)| record)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        keys(records(Some(&said))),
        [json!({"key": ACCOUNT, "kind": "slack-account",
                "slack-account": {"standing": "unreachable"}})],
        "more than the account while Slack is out of reach"
    );
    assert_eq!(
        keys(records(None)),
        [json!({"key": ACCOUNT, "kind": "slack-account",
                "slack-account": {"standing": "none"}})],
        "more than the account with nobody signed in"
    );
}

#[test]
fn a_record_is_heard_when_it_changes_not_each_time_slack_is_asked() {
    let mut held = Held::default();
    let first = ok(
        vec![one("D1", Kind::Dm, 1, "1"), one("D2", Kind::Dm, 1, "1")],
        vec![],
    );
    held.heard(Some(&first), 10);
    let second = ok(
        vec![one("D1", Kind::Dm, 2, "2"), one("D2", Kind::Dm, 1, "1")],
        vec![],
    );
    let made = by_key(held.heard(Some(&second), 20));
    let heard = |key: &str| made[key]["heard"].as_u64();
    assert_eq!(
        (
            heard("slack-unread:D1"),
            heard("slack-unread:D2"),
            heard(ACCOUNT)
        ),
        (Some(20), Some(10), Some(10)),
        "when each was heard"
    );
}

#[test]
fn how_slack_stands_is_its_word_and_why() {
    let said = ok(vec![], vec![]);
    let stands = |said: Option<&Said>| Stands::of(said).sources();
    assert_eq!(
        stands(Some(&said)),
        json!({"slack": {"state": "answering", "reason": ""}}),
        "Slack answering"
    );
    assert_eq!(
        stands(None),
        json!({"slack": {"state": "signed-out", "reason": ""}}),
        "nobody signed in"
    );
    let out = Said {
        state: State::Unreachable,
        ..said
    };
    assert_eq!(
        stands(Some(&out)),
        json!({"slack": {"state": "refused", "reason": "Slack couldn't be reached"}}),
        "Slack out of reach"
    );
}

#[test]
fn rows_are_made_by_their_place_once_words_are_given() {
    let mut held = Held::default();
    let said = ok(
        vec![one("D1", Kind::Dm, 2, "1")],
        vec![one("C1", Kind::Channel, 0, "1")],
    );
    let rows = |made: &BTreeMap<String, Value>| -> Vec<String> {
        made.keys()
            .filter(|key| key.starts_with("row:"))
            .cloned()
            .collect()
    };
    let without = by_key(held.heard(Some(&said), 10));
    assert!(rows(&without).is_empty(), "rows made without words");
    held.words = Some(Words {
        glyph: "chat".to_owned(),
        count: "{count} to read".to_owned(),
        ..Words::default()
    });
    let with = by_key(held.heard(Some(&said), 20));
    assert_eq!(
        rows(&with),
        ["row:slack-recent:C1", "row:slack-unread:D1"],
        "each conversation's row, keyed by its place"
    );
    assert_eq!(
        with["row:slack-unread:D1"]["row"]["side"],
        json!([{"said": "2 to read"}]),
        "an unread row's count"
    );
    let again = by_key(held.heard(Some(&said), 30));
    assert_eq!(
        changed(&with, &again),
        Vec::<String>::new(),
        "a row unchanged was said again"
    );
}

#[test]
fn a_conversation_coming_first_is_the_one_row_changed() {
    let mut held = Held {
        words: Some(Words::default()),
        ..Held::default()
    };
    let first = vec![one("D1", Kind::Dm, 1, "1"), one("C1", Kind::Unread, 1, "1")];
    let was = by_key(held.heard(Some(&ok(first.clone(), vec![])), 10));
    let mut now = first;
    now.insert(0, one("D2", Kind::Dm, 1, "2"));
    let made = by_key(held.heard(Some(&ok(now, vec![])), 20));
    let rows: Vec<(String, Value)> = changed(&was, &made)
        .into_iter()
        .filter(|key| key.starts_with("row:"))
        .map(|key| (key.clone(), made[&key]["row"]["order"].clone()))
        .collect();
    assert_eq!(
        rows,
        [("row:slack-unread:D2".to_owned(), json!(0))],
        "the rows below it were said again"
    );
}

#[test]
fn a_messages_row_and_its_drawer_are_said_while_slack_is_out_of_reach() {
    let mut held = Held {
        words: Some(Words::default()),
        ..Held::default()
    };
    let mut said = ok(vec![], vec![]);
    said.messages = vec![message("D1", "1730300001.000100", None)];
    // Said through Slack out of reach too, as the message is.
    said.state = State::Unreachable;
    let made = by_key(held.heard(Some(&said), 10));
    let shown: Vec<&String> = made
        .keys()
        .filter(|key| key.starts_with("row:") || key.starts_with("drawer:"))
        .collect();
    assert_eq!(
        shown,
        [
            "drawer:slack-messages:D1:1730300001.000100",
            "row:slack-messages:D1:1730300001.000100"
        ],
        "a message's row and drawer"
    );
    assert_eq!(
        made["drawer:slack-messages:D1:1730300001.000100"]["drawer"]["body"], "hi",
        "the drawer says the message"
    );
}

#[test]
fn a_channel_is_found_by_its_name_and_never_a_person_of_that_name() {
    let held = |key: &str, id: &str, name: &str| {
        let record = json!({"kind": "slack-recent", "slack-recent": {"id": id, "name": name}});
        (key.to_owned(), record)
    };
    // The person's sorts first, as it would be found first.
    let records = BTreeMap::from([
        held("slack-recent:D1", "D1", "deploys"),
        held("slack-seen:C1", "C1", "#deploys"),
    ]);
    let found = channel_named(&records, "deploys");
    assert_eq!(found.as_deref(), Some("C1"), "a person answered for it");
    assert_eq!(channel_named(&records, "other"), None, "one not held");
}

#[test]
fn whether_a_notice_was_a_post_says_nobody_signed_in_before_a_channel_unknown() {
    let asking = Asking {
        credentials: std::env::temp_dir().join("slack-posted-no-such-credentials"),
        origin: String::new(),
        ..Asking::default()
    };
    let said = asking.posted(&json!({"ask": "posted", "channel": "quiet", "words": "hi"}));
    assert_eq!(said["error"]["code"], "signed-out", "{said}");
    // What he set in Slack is asked of nobody then either.
    let set = asking
        .answer(&json!({"ask": "addressed"}))
        .expect("its own");
    assert_eq!(set["error"]["code"], "signed-out", "{set}");
}

#[test]
fn his_groups_are_asked_for_an_hour_after_a_read_and_a_minute_after_a_try() {
    let start = Instant::now();
    let after = |secs: u64| start + Duration::from_secs(secs);
    let never = Groups::default();
    assert!(never.due(start), "never asked for, and not due");
    // A try that failed in a way that may pass is made again a minute
    // on; a read, or a refusal that lasts, stands the hour.
    let tried = Groups {
        tried: Some(start),
        ..Groups::default()
    };
    let due = [tried.due(after(59)), tried.due(after(60))];
    assert_eq!(due, [false, true], "a try that failed");
    let read = Groups {
        read: Some(start),
        tried: Some(start),
        ..Groups::default()
    };
    let due = [read.due(after(3599)), read.due(after(3600))];
    assert_eq!(due, [false, true], "a read");
    // An hour past a read, a try that fails is still a minute's wait.
    let stale = Groups {
        read: Some(start),
        tried: Some(after(3600)),
        ..Groups::default()
    };
    let due = [stale.due(after(3630)), stale.due(after(3660))];
    assert_eq!(due, [false, true], "a failed try past the hour");
}

#[test]
fn groups_that_cant_be_read_stand_as_last_read_and_only_a_refusal_stands_the_hour() {
    let start = Instant::now();
    let after = |secs: u64| start + Duration::from_secs(secs);
    let refused = |word: &str| Err(Refused::Unreachable(format!("Slack refused: {word}")));
    let mut groups = Groups::default();
    assert_eq!(
        groups.heard(start, Ok(vec!["S1".to_owned()])),
        None,
        "a read"
    );
    // A fault that may pass, an hour on, keeps what was read and is
    // tried again in a minute; the journal hears why once.
    let said = groups.heard(after(3600), refused("fatal_error"));
    assert!(
        said.is_some_and(|why| why.contains("fatal_error")),
        "unsaid"
    );
    assert_eq!(groups.ids, ["S1"], "those last read");
    let due = [groups.due(after(3659)), groups.due(after(3660))];
    assert_eq!(due, [false, true], "a passing fault stood the hour");
    let again = groups.heard(after(3660), refused("fatal_error"));
    assert_eq!(again, None, "the same reason said twice");
    // A refusal to list them to this sign-in is said, as another
    // reason, and stands the hour; a read after it says nothing.
    let said = groups.heard(after(3720), refused("missing_scope"));
    assert!(
        said.is_some_and(|why| why.contains("missing_scope")),
        "unsaid"
    );
    let due = [groups.due(after(7319)), groups.due(after(7320))];
    assert_eq!(due, [false, true], "a refusal asked again within the hour");
    assert_eq!(groups.heard(after(7320), Ok(Vec::new())), None, "a read");
    assert_eq!(groups.ids, Vec::<String>::new(), "none he's in now");
}

#[test]
fn how_a_channel_is_set_is_journalled_once_and_again_only_as_it_changes() {
    let mut kept = Kept::default();
    let mut news = |what: &str, line: &str| kept.news(what, line.to_owned());
    assert_eq!(news("C1", "loud").as_deref(), Some("loud"), "the first");
    assert_eq!(news("C1", "loud"), None, "said again unchanged");
    assert_eq!(news("C2", "loud").as_deref(), Some("loud"), "another's");
    assert_eq!(news("C1", "hushed").as_deref(), Some("hushed"), "a change");
    assert_eq!(news("C1", "loud").as_deref(), Some("loud"), "changed back");
}

#[test]
fn what_was_kept_of_one_sign_in_is_dropped_for_anothers() {
    let asking = Asking::default();
    let account = |team: &str, user: &str| Account {
        token: String::new(),
        cookie: String::new(),
        team: team.to_owned(),
        user: user.to_owned(),
    };
    let ada = account("T1", "U1");
    {
        let mut kept = asking.kept(&ada);
        kept.named
            .insert("C1".to_owned(), Some("deploys".to_owned()));
        kept.groups.ids = vec!["S1".to_owned()];
        let global = json!({"global": {"global_desktop": "nothing"}}).to_string();
        let prefs = json!({"ok": true, "prefs": {"all_notifications_prefs": global}});
        kept.every = settings::every(&prefs).ok();
        kept.news("C1", "loud".to_owned());
    }
    let held = |account: &Account| {
        let kept = asking.kept(account);
        let set = (kept.every.is_some(), kept.said.len());
        (kept.named.len(), kept.groups.ids.len(), set)
    };
    assert_eq!(held(&ada), (1, 1, (true, 1)), "his own, asked again");
    // Another person in the workspace, or him in another workspace, is
    // told nothing of those channels and groups, nor of what he set.
    let none = (0, 0, (false, 0));
    assert_eq!(held(&account("T1", "U2")), none, "another person's");
    assert_eq!(held(&account("T2", "U1")), none, "another workspace's");
}
