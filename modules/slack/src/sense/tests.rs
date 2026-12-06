//! What cells sense of Slack, over answers made up here: which units are
//! read, that only stamps, counts and ids are taken from what Slack
//! says, that each round takes up where the last left off and rests
//! what Slack won't read, and that each change in how the rounds go is
//! said once.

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

/// `message`, read in Slack.
fn read(message: Raised) -> Raised {
    Raised {
        done: Some(Done {
            how: crate::messages::READ_IN_SLACK,
            at: "2026-12-05T19:00:00Z".to_owned(),
            millis: 0,
        }),
        ..message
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
        Some("T1".into()),
    )
    .expect("the declared sense")
}

fn account(team: &str) -> Account {
    Account {
        token: "a token".to_owned(),
        cookie: "a cookie".to_owned(),
        team: team.to_owned(),
        user: "U0".to_owned(),
    }
}

/// Ten channels and what waits on the person, each as a unit read here.
fn ten_channels() -> Vec<(Unit, Wanted)> {
    (0..10)
        .map(|at| unit(&format!("slack/harbour/channels/C{at}")))
        .chain([unit("slack/harbour/mentions/U0")])
        .map(|unit| {
            let wanted = wanted(&unit, "harbour", "U0").expect("a unit read here");
            (unit, wanted)
        })
        .collect()
}

/// The channels a round asks of, each by its id.
fn asked(sense: &mut Sense, read: &[(Unit, Wanted)]) -> Vec<String> {
    sense
        .due(read)
        .into_iter()
        .map(|(unit, _)| {
            unit.as_str()
                .rsplit('/')
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// Takes that Slack answered of each of `channels`, `short` of what it
/// gave, and answers what was said of it.
fn answer(sense: &mut Sense, channels: &[String], short: Option<Short>) -> String {
    let mut notes = Vec::new();
    for channel in channels {
        let unit = unit(&format!("slack/harbour/channels/{channel}"));
        if !sense.answered(&unit, short, &mut notes) {
            break;
        }
    }
    String::from_utf8(notes).expect("text")
}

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
        "slack/harbour/channels/D0123ABCD",
        "slack/harbour/channels/D0123ABCD/1796497200.000200",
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
        "thirty-one are not, since mycelium would refuse the line"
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

#[test]
fn what_waits_says_how_many_wait_now_and_the_newest_that_has_waited() {
    let (older, newer) = (
        message("D1", "1796497200.000200", 1_796_497_200_000),
        message("C2", "1796497900.000700", 1_796_497_900_000),
    );
    let done = read(message("C3", "1796498000.000900", 1_796_498_000_000));
    let mut waits = Waits::default();
    assert_eq!(
        waits
            .fields(&said(vec![older.clone(), newer.clone(), done]))
            .map(Value::Object),
        Some(json!({"waiting": 2, "latest": "1796497900.000700", "where": "C2"})),
        "those still waiting, and the newest of them by its stamp and its conversation's id"
    );
    assert_eq!(
        waits
            .fields(&said(vec![older, read(newer)]))
            .map(Value::Object),
        Some(json!({"waiting": 1, "latest": "1796497900.000700", "where": "C2"})),
        "the newest read lowers the count and moves the stamp nowhere"
    );
    assert_eq!(
        waits.fields(&said(Vec::new())).map(Value::Object),
        Some(json!({"waiting": 0, "latest": "1796497900.000700", "where": "C2"})),
        "none waiting is said as none, so the wait ending is told"
    );
    assert_eq!(
        Waits::default()
            .fields(&said(Vec::new()))
            .map(Value::Object),
        Some(json!({"waiting": 0})),
        "where none has waited there is no newest to say"
    );
}

#[test]
fn what_isnt_of_its_letters_is_passed_over_and_hides_nothing_sound() {
    let round = said(vec![
        message("D1", "1796497200.000200", 1),
        message("a place", "1796497900.000700", 2),
        message("C2", "planted words", 3),
    ]);
    assert_eq!(
        Waits::default().fields(&round).map(Value::Object),
        Some(json!({"waiting": 1, "latest": "1796497200.000200", "where": "D1"})),
        "a newer message with no id or no stamp is never handed on, nor counted"
    );
}

#[test]
fn what_waits_is_held_back_while_slack_is_read_in_part_but_not_for_good() {
    let partly = Said {
        whole: false,
        ..said(vec![message("D1", "1796497200.000200", 1)])
    };
    let mut waits = Waits::default();
    for round in 0..HELD_ROUNDS {
        assert_eq!(
            waits.fields(&partly),
            None,
            "round {round} read in part is held"
        );
    }
    assert!(
        waits.fields(&partly).is_some(),
        "a conversation read in part for good doesn't hold it for good"
    );
    let mut waits = Waits::default();
    assert!(
        waits.fields(&said(Vec::new())).is_some() && waits.fields(&partly).is_some(),
        "and once a round was handed on, none is held again"
    );
}

#[test]
fn each_round_takes_up_after_the_unit_slack_last_answered_of() {
    let mut sense = sense();
    let read = ten_channels();
    let first = asked(&mut sense, &read);
    assert_eq!(
        first,
        ["C0", "C1", "C2", "C3", "C4", "C5"],
        "the most a round asks, and never what waits, which costs Slack nothing"
    );
    answer(&mut sense, &first, None);
    let second = asked(&mut sense, &read);
    assert_eq!(
        second,
        ["C6", "C7", "C8", "C9", "C0", "C1"],
        "then those after the last answered, and round again from the first"
    );
    answer(&mut sense, &second[..4], None);
    assert_eq!(
        asked(&mut sense, &read),
        ["C0", "C1", "C2", "C3", "C4", "C5"],
        "a round answered as far as the last unit starts over"
    );
    // One no longer wanted is passed over, not waited on.
    sense.after = Some(unit("slack/harbour/channels/C55"));
    assert_eq!(
        asked(&mut sense, &read),
        ["C6", "C7", "C8", "C9", "C0", "C1"],
        "what was answered last needn't be wanted any longer"
    );
}

#[test]
fn a_unit_slack_wont_read_rests_and_takes_no_turn_from_the_rest() {
    let mut sense = sense();
    let read = ten_channels();
    let first = asked(&mut sense, &read);
    answer(&mut sense, &first[..1], Some(Short::Unread));
    answer(&mut sense, &first[1..], None);
    assert_eq!(
        sense.refused.len(),
        1,
        "the one Slack wouldn't read is kept"
    );
    for round in 0..RESTS_UNREAD {
        let due = asked(&mut sense, &read);
        assert!(
            !due.contains(&"C0".to_owned()),
            "round {round}: a unit at rest is asked of nothing"
        );
        answer(&mut sense, &due, None);
    }
    let mut due = Vec::new();
    for _ in 0..2 {
        due.extend(asked(&mut sense, &read));
        answer(&mut sense, &due, None);
    }
    assert!(
        due.contains(&"C0".to_owned()),
        "its rest over, it is asked again in its turn: {due:?}"
    );
    assert_eq!(sense.refused.len(), 0, "and read, it is refused no longer");
    answer(&mut sense, &["C3".to_owned()], Some(Short::Unread));
    let fewer: Vec<(Unit, Wanted)> = read
        .iter()
        .filter(|(unit, _)| !unit.as_str().ends_with("/C3"))
        .cloned()
        .collect();
    sense.due(&fewer);
    assert_eq!(
        sense.refused.len(),
        0,
        "a unit no longer wanted is forgotten"
    );
}

#[test]
fn a_stop_ends_the_round_rests_the_asking_and_keeps_the_unit_its_turn() {
    let mut sense = sense();
    let read = ten_channels();
    let first = asked(&mut sense, &read);
    answer(&mut sense, &first[..2], None);
    let stopped = answer(&mut sense, &first[2..], Some(Short::Stop));
    assert_eq!(
        stopped.matches('\n').count(),
        1,
        "the stop is said, and nothing after it was asked: {stopped}"
    );
    assert!(
        stopped.starts_with("<4>Slack stopped a round of reading for cells"),
        "it says what happened: {stopped}"
    );
    for round in 0..RESTS_STOPPED {
        assert_eq!(
            asked(&mut sense, &read),
            Vec::<String>::new(),
            "round {round} after a stop asks nothing"
        );
    }
    let next = asked(&mut sense, &read);
    assert_eq!(
        next,
        ["C2", "C3", "C4", "C5", "C6", "C7"],
        "the unit Slack stopped at is the first asked once the rest is over"
    );
    assert_eq!(
        answer(&mut sense, &next[..1], Some(Short::Stop)),
        "",
        "a stop that lasts isn't said again"
    );
    for _ in 0..RESTS_STOPPED {
        sense.due(&read);
    }
    assert_eq!(
        answer(&mut sense, &next[..1], None),
        "<5>Slack answers for cells again\n",
        "and that it answers again is said the once"
    );
}

#[test]
fn the_rounds_are_said_in_counts_that_dont_turn_with_which_units_were_asked() {
    for (wanted, unread, refused, line) in [
        (
            0,
            0,
            0,
            "<5>cells sense no unit of Slack, so it is asked nothing for them",
        ),
        (
            1,
            0,
            0,
            "<5>cells sense 1 unit of Slack, read for the node as they change",
        ),
        (
            5,
            2,
            0,
            "<5>cells sense 5 units of Slack: 2 of no unit read here, the rest read for the \
             node as they change",
        ),
        (
            5,
            1,
            2,
            "<5>cells sense 5 units of Slack: 1 of no unit read here, 2 Slack wouldn't read \
             with this sign-in, the rest read for the node as they change",
        ),
    ] {
        let round = Round {
            wanted,
            unread,
            refused,
        };
        assert_eq!(
            round.line(),
            line,
            "{wanted} wanted, {unread} unread here and {refused} Slack refused"
        );
    }
}

#[test]
fn a_sense_is_declared_whole_or_not_at_all() {
    let named = |program: &str, realm: &str, workspace: &str| {
        Sense::named(
            Some(program.into()),
            Some(realm.into()),
            Some(workspace.into()),
            None,
        )
        .is_some()
    };
    assert!(
        named("/run/mycelium", "work", "harbour"),
        "all three given, each of its letters"
    );
    assert!(!named("mycelium", "work", "harbour"), "by its path alone");
    let long = "h".repeat(33);
    for (realm, workspace) in [
        ("Work", "harbour"),
        ("work", "Harbour"),
        ("work", "har/bour"),
        ("work", "-harbour"),
        ("work", "7harbour"),
        ("work", long.as_str()),
        ("work", ""),
    ] {
        assert!(
            !named("/run/mycelium", realm, workspace),
            "{realm:?} and {workspace:?} aren't both words a unit and a realm are named by"
        );
    }
    assert!(
        Sense::named(None, Some("work".into()), Some("harbour".into()), None).is_none()
            && Sense::named(
                Some("/run/mycelium".into()),
                None,
                Some("harbour".into()),
                None
            )
            .is_none()
            && Sense::named(
                Some("/run/mycelium".into()),
                Some("work".into()),
                None,
                None
            )
            .is_none(),
        "a machine that declares no workspace, realm or mycelium reads for no cell"
    );
    assert!(
        Sense::named(
            Some("/run/mycelium".into()),
            Some("work".into()),
            Some("harbour".into()),
            Some("the planted team".into()),
        )
        .is_none(),
        "a workspace's id that is no id declares nothing, rather than a sense of any workspace"
    );
}

#[test]
fn a_sign_in_of_another_workspace_reads_nothing_and_is_said_once_each_way() {
    let mut sense = sense();
    let mut notes = Vec::new();
    assert!(
        sense.signed_in_here(&account("T1"), &mut notes),
        "the workspace the machine names is read"
    );
    assert!(
        !sense.signed_in_here(&account("T2"), &mut notes)
            && !sense.signed_in_here(&account("T2"), &mut notes),
        "another isn't, for as long as it is signed in to"
    );
    assert!(
        sense.signed_in_here(&account("T1"), &mut notes),
        "and the named one is again"
    );
    assert_eq!(
        String::from_utf8(notes).expect("text"),
        "<4>the sign-in is of another workspace than the one the machine names, so nothing \
         of Slack is read for cells\n\
         <5>the sign-in is of the workspace the machine names again\n",
        "each turn said once"
    );
    let mut unnamed = Sense::named(
        Some("/run/mycelium".into()),
        Some("work".into()),
        Some("harbour".into()),
        None,
    )
    .expect("a sense naming no workspace's id");
    assert!(
        unnamed.signed_in_here(&account("T2"), &mut Vec::new()),
        "a machine that names no id reads whichever workspace is signed in to"
    );
}

#[test]
fn the_node_s_refusal_is_said_once_through_rounds_it_comes_and_goes_in() {
    let mut sense = sense();
    let mut notes = Vec::new();
    let refusal = "<4>the node didn't take what its cells sense of Slack: it ended 1";
    for _ in 0..3 {
        sense.refused_by_the_node(&mut notes, refusal.to_owned());
        for _ in 0..FORGETS_AFTER - 1 {
            sense.taken_by_the_node(&mut notes);
        }
    }
    assert_eq!(
        String::from_utf8(notes.clone()).expect("text"),
        format!("{refusal}\n"),
        "a refusal met again within the rounds it is kept for is said the once"
    );
    sense.refused_by_the_node(&mut notes, "<4>another reason".to_owned());
    for _ in 0..FORGETS_AFTER {
        sense.taken_by_the_node(&mut notes);
    }
    sense.refused_by_the_node(&mut notes, "<4>another reason".to_owned());
    assert_eq!(
        String::from_utf8(notes).expect("text"),
        format!(
            "{refusal}\n<4>another reason\n<5>the node says what its cells sense of Slack \
             and takes what is found again\n<4>another reason\n"
        ),
        "another reason is news, and so is the same one once the node took every round between"
    );
}
