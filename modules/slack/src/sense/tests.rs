//! What cells sense of Slack, over answers made up here: that a direct
//! message is read for nobody and told of only as one more waiting,
//! that each round takes up where the last left off and rests what
//! Slack won't read, and that each change in how the rounds go is said
//! once. A unit's own cases are beside it (unit/tests.rs), and what is
//! held to the machine's table is in grammar.rs.

mod rests;

use super::*;
use crate::messages::{Done, Raised};
use crate::unreads::State as Asked;

/// When the daemon of these cases started, in the messages' milliseconds.
const STARTED: u64 = 1_796_497_000_000;

pub(super) fn unit(said: &str) -> Unit {
    Unit::parse(said).expect("a unit")
}

pub(super) fn message(channel: &str, ts: &str, at: u64) -> Raised {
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

pub(super) fn said(messages: Vec<Raised>) -> Said {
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

/// Slack's list of the person's conversations that are `direct`.
pub(super) fn lists(direct: &[&str]) -> Listed {
    Listed::new(direct.iter().map(|id| (*id).to_owned()).collect())
}

/// What Slack has said the conversations of what waits here are: `C2`
/// and `C3` channels, `D1` one person's direct message, `G1` a group's,
/// `C7` a group's lettered as a channel is, and `C8` nothing yet.
pub(super) fn sorted(id: &str) -> Option<Sort> {
    match id {
        "C2" | "C3" => Some(Sort::Channel),
        "D1" | "G1" | "C7" => Some(Sort::Direct),
        _ => None,
    }
}

/// `units`, each as a unit read here with what it asks.
fn shaped(units: &[&str]) -> Vec<(Unit, Wanted)> {
    units
        .iter()
        .map(|said| {
            let unit = unit(said);
            let wanted = wanted(&unit, "harbour", "U0").expect("a unit read here");
            (unit, wanted)
        })
        .collect()
}

/// Ten channels and what waits on the person, each as a unit read here.
fn ten_channels() -> Vec<(Unit, Wanted)> {
    let mut units: Vec<String> = (0..10)
        .map(|at| format!("slack/harbour/channels/C{at}"))
        .collect();
    units.push("slack/harbour/mentions/U0".to_owned());
    shaped(&units.iter().map(String::as_str).collect::<Vec<_>>())
}

/// The channels a round asks of while Slack isn't quiet, each by its id.
fn asked(sense: &mut Sense, read: &[(Unit, Wanted)]) -> Vec<String> {
    sense
        .due(read, false)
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
        let read = shaped(&[&format!("slack/harbour/channels/{channel}")]);
        let (unit, wanted) = &read[0];
        if !sense.answered(unit, wanted, short, &mut notes) {
            break;
        }
    }
    String::from_utf8(notes).expect("text")
}

/// Whether the unit of the channel `of`, or of a thread in one, is at
/// rest.
fn at_rest(sense: &Sense, of: &str) -> bool {
    let read = shaped(&[&format!("slack/harbour/channels/{of}")]);
    read.iter().all(|(unit, wanted)| sense.rests(unit, wanted))
}

#[test]
fn a_conversation_slack_says_is_direct_is_read_for_no_cell() {
    let mut sense = sense();
    let wants = shaped(&[
        "slack/harbour/channels/C2",
        "slack/harbour/channels/C7/1796497200.000200",
        "slack/harbour/channels/C8",
        "slack/harbour/channels/D1",
        "slack/harbour/channels/G1",
        "slack/harbour/mentions/U0",
    ]);
    let listed = lists(&["D1", "G1"]);
    let read = sense.read_for_cells(&wants, &listed);
    assert_eq!(
        asked(&mut sense, &read),
        ["C2", "1796497200.000200", "C8"],
        "those Slack lists as direct are asked nothing of; any other is asked what it \
         is in its turn"
    );
    // Slack answers that C7 is a group's direct message.
    sense.sorts.learn("C7", Sort::Direct);
    let (c7, of_c7) = &wants[1];
    assert!(
        sense.answered(c7, of_c7, Some(Short::Direct), &mut Vec::new()),
        "the round goes on past it"
    );
    assert_eq!(
        sense.refused.len(),
        0,
        "and it rests nowhere to be asked again"
    );
    let read = sense.read_for_cells(&wants, &listed);
    assert_eq!(
        read.len(),
        3,
        "once Slack said so it is of no unit read here, whatever its letters"
    );
    let mut later = Vec::new();
    for _ in 0..4 {
        later.extend(asked(&mut sense, &read));
    }
    assert!(
        !later.contains(&"1796497200.000200".to_owned()),
        "nor is it asked of again: {later:?}"
    );
}

#[test]
fn what_waits_says_how_many_wait_now_and_the_newest_that_has_waited_in_a_channel() {
    let (older, newer) = (
        message("C3", "1796497200.000200", STARTED + 200_000),
        message("C2", "1796497900.000700", STARTED + 900_000),
    );
    let done = read(message("C3", "1796498000.000900", STARTED + 1_000_000));
    let mut waits = Waits::since(STARTED);
    assert_eq!(
        waits
            .fields(&said(vec![older.clone(), newer.clone(), done]), sorted)
            .map(Value::Object),
        Some(json!({"waiting": 2, "latest": "1796497900.000700", "where": "C2"})),
        "those still waiting, and the newest of them by its stamp and its channel's id"
    );
    assert_eq!(
        waits
            .fields(&said(vec![older, read(newer)]), sorted)
            .map(Value::Object),
        Some(json!({"waiting": 1, "latest": "1796497900.000700", "where": "C2"})),
        "the newest read lowers the count and moves the stamp nowhere"
    );
    assert_eq!(
        waits.fields(&said(Vec::new()), sorted).map(Value::Object),
        Some(json!({"waiting": 0, "latest": "1796497900.000700", "where": "C2"})),
        "none waiting is said as none, so the wait ending is told"
    );
    assert_eq!(
        Waits::since(STARTED)
            .fields(&said(Vec::new()), sorted)
            .map(Value::Object),
        Some(json!({"waiting": 0})),
        "where none has waited there is no newest to say"
    );
}

#[test]
fn of_a_direct_message_that_waits_a_cell_is_told_only_that_one_more_does() {
    let channel = message("C2", "1796497100.000100", STARTED + 100_000);
    let mut waits = Waits::since(STARTED);
    for direct in ["D1", "G1", "C7", "C8"] {
        let newer = message(direct, "1796497900.000700", STARTED + 900_000);
        assert_eq!(
            Waits::since(STARTED)
                .fields(&said(vec![newer.clone()]), sorted)
                .map(Value::Object),
            Some(json!({"waiting": 1})),
            "{direct} isn't a channel by what Slack says, so it is counted and neither its \
             stamp nor its id is told"
        );
        assert_eq!(
            waits
                .fields(&said(vec![channel.clone(), newer]), sorted)
                .map(Value::Object),
            Some(json!({"waiting": 2, "latest": "1796497100.000100", "where": "C2"})),
            "nor does {direct}, though newer, take the place of a channel's message"
        );
    }
}

#[test]
fn what_waited_before_the_daemon_started_is_counted_and_never_the_newest_told() {
    let before = message("C2", "1796496900.000100", STARTED - 100_000);
    let mut waits = Waits::since(STARTED);
    assert_eq!(
        waits
            .fields(&said(vec![before.clone()]), sorted)
            .map(Value::Object),
        Some(json!({"waiting": 1})),
        "the node keeps the stamp it was last handed, so a daemon started again says \
         none until something is said, and never steps it back to an older message"
    );
    let after = message("C3", "1796497000.000000", STARTED);
    assert_eq!(
        waits
            .fields(&said(vec![before, after]), sorted)
            .map(Value::Object),
        Some(json!({"waiting": 2, "latest": "1796497000.000000", "where": "C3"})),
        "one said from its start on is"
    );
}

#[test]
fn slack_is_asked_what_only_the_newest_message_that_could_be_told_is_in() {
    let rests = |id: &str| id == "C9";
    let unsorted = |waits: &Waits, messages: Vec<Raised>| {
        waits
            .unsorted(&said(messages), sorted, rests)
            .map(str::to_owned)
    };
    let at = |channel: &str, after: u64| {
        let stamp = format!("17964972{after:02}.000100");
        message(channel, &stamp, STARTED + after * 1_000)
    };
    let waits = Waits::since(STARTED);
    assert_eq!(
        unsorted(&waits, vec![at("C8", 1), at("C5", 2), at("C6", 3)]),
        Some("C6".to_owned()),
        "of three Slack has said nothing of, only the newest is asked of"
    );
    assert_eq!(
        unsorted(&waits, vec![at("C8", 1), at("D1", 2), at("C9", 3)]),
        Some("C8".to_owned()),
        "a direct message and a conversation at rest are passed over for the next newest"
    );
    assert_eq!(
        unsorted(&waits, vec![at("C8", 1), at("C2", 2)]),
        None,
        "beneath a channel's nothing is asked of: the channel's is the one told"
    );
    assert_eq!(
        unsorted(&waits, vec![read(at("C8", 1))]),
        None,
        "nor of a message that waits no longer"
    );
    assert_eq!(
        unsorted(
            &waits,
            vec![message("C8", "1796496000.000100", STARTED - 1)]
        ),
        None,
        "nor of one said before the daemon started, which is never told"
    );
    let mut waits = Waits::since(STARTED);
    waits.fields(&said(vec![at("C2", 5)]), sorted);
    assert_eq!(
        unsorted(&waits, vec![at("C8", 4), at("C2", 5)]),
        None,
        "nor of one older than the newest told, which it would never displace"
    );
    assert_eq!(
        unsorted(&waits, vec![at("C2", 5), at("C8", 6)]),
        Some("C8".to_owned()),
        "a newer one is asked of"
    );
}

#[test]
fn what_isnt_of_its_letters_is_passed_over_and_hides_nothing_sound() {
    let round = said(vec![
        message("C3", "1796497200.000200", STARTED + 1),
        message("a place", "1796497900.000700", STARTED + 2),
        message("C2", "planted words", STARTED + 3),
    ]);
    assert_eq!(
        Waits::since(STARTED)
            .fields(&round, |_| Some(Sort::Channel))
            .map(Value::Object),
        Some(json!({"waiting": 1, "latest": "1796497200.000200", "where": "C3"})),
        "a newer message with no id or no stamp is never handed on, nor counted"
    );
}

#[test]
fn what_waits_is_held_back_while_slack_is_read_in_part_but_not_for_good() {
    let partly = Said {
        whole: false,
        ..said(vec![message("C3", "1796497200.000200", STARTED + 1)])
    };
    let mut waits = Waits::since(STARTED);
    for round in 0..HELD_ROUNDS {
        assert_eq!(
            waits.fields(&partly, sorted),
            None,
            "round {round} read in part is held"
        );
    }
    assert!(
        waits.fields(&partly, sorted).is_some(),
        "a conversation read in part for good doesn't hold it for good"
    );
    let mut waits = Waits::since(STARTED);
    assert!(
        waits.fields(&said(Vec::new()), sorted).is_some()
            && waits.fields(&partly, sorted).is_some(),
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
    sense.due(&fewer, false);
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
        sense.due(&read, false);
    }
    let after = asked(&mut sense, &read);
    assert_eq!(
        after,
        ["C3", "C4", "C5", "C6", "C7", "C8"],
        "a unit that stopped two rounds running is passed over, so the rest have their turns"
    );
    assert!(
        at_rest(&sense, "C2"),
        "and it rests as one Slack wouldn't read, so the rounds after ask the others \
         without meeting it"
    );
    assert_eq!(
        answer(&mut sense, &after[..1], None),
        "<5>Slack answers for cells again\n",
        "and that it answers again is said the once"
    );
    // A stop at one unit, an answer, then a stop at it again: not two
    // in a row, so it keeps its turn.
    let mut sense = self::sense();
    let c0 = ["C0".to_owned()];
    answer(&mut sense, &c0, Some(Short::Stop));
    answer(&mut sense, &c0, None);
    answer(&mut sense, &["C1".to_owned()], Some(Short::Stop));
    sense.resting = 0;
    assert_eq!(
        asked(&mut sense, &read)[0],
        "C1",
        "a unit's first stop keeps it its turn"
    );
}

#[test]
fn while_slack_asks_to_be_left_alone_nothing_is_asked_and_no_rest_is_spent() {
    let mut sense = sense();
    let read = ten_channels();
    assert_eq!(
        sense.due(&read, true),
        Vec::new(),
        "a wait Slack asked for while reading for cells is kept"
    );
    assert_eq!(
        asked(&mut sense, &read),
        ["C0", "C1", "C2", "C3", "C4", "C5"],
        "and the round after it is over starts where it would have"
    );
}

#[test]
fn a_fault_of_slack_s_own_stops_the_round_and_rests_no_unit() {
    let short = |error: &str| short(&json!({"ok": false, "error": error}));
    for passing in [
        "ratelimited",
        "internal_error",
        "fatal_error",
        "service_unavailable",
        "request_timeout",
    ] {
        assert_eq!(
            short(passing),
            Some(Short::Stop),
            "{passing} says nothing of the unit asked of"
        );
    }
    for refused in ["invalid_auth", "token_revoked", "not_authed"] {
        assert_eq!(
            short(refused),
            Some(Short::Stop),
            "{refused} refuses the sign-in, so nothing more is asked"
        );
    }
    for unread in [
        "channel_not_found",
        "not_in_channel",
        "thread_not_found",
        "",
    ] {
        assert_eq!(
            short(unread),
            Some(Short::Unread),
            "{unread:?} is of the unit, which rests"
        );
    }
    assert_eq!(
        super::short(&json!({"ok": true, "error": "internal_error"})),
        None,
        "an answer that is ok is short of nothing"
    );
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
        "<4>the sign-in is of another workspace than the one read for cells, so nothing of \
         Slack is read for them\n\
         <5>the sign-in is of the workspace read for cells again\n",
        "each turn said once"
    );
}

#[test]
fn a_machine_naming_no_id_reads_the_first_workspace_signed_in_to_and_no_other() {
    let unnamed = || {
        Sense::named(
            Some("/run/mycelium".into()),
            Some("work".into()),
            Some("harbour".into()),
            None,
        )
        .expect("a sense naming no workspace's id")
    };
    let mut sense = unnamed();
    let mut notes = Vec::new();
    assert!(
        sense.signed_in_here(&account("T2"), &mut notes)
            && sense.signed_in_here(&account("T2"), &mut notes),
        "the workspace first signed in to is read"
    );
    assert!(
        !sense.signed_in_here(&account("T3"), &mut notes),
        "one signed in to after it isn't: its ids would be read as the first's units"
    );
    assert!(
        sense.signed_in_here(&account("T2"), &mut notes),
        "and the first is again"
    );
    let notes = String::from_utf8(notes).expect("text");
    assert_eq!(
        notes
            .matches("<5>cells' senses of Slack are read from")
            .count(),
        1,
        "which workspace is kept is said once: {notes}"
    );
    assert!(
        notes.contains("the workspace signed in to, T2, and from no other until the daemon"),
        "by its id, so the machine can name it: {notes}"
    );
    let mut nameless = unnamed();
    assert!(
        !nameless.signed_in_here(&account(""), &mut Vec::new())
            && !nameless.signed_in_here(&account("the planted team"), &mut Vec::new()),
        "a sign-in that names no workspace's id reads nothing, and keeps none"
    );
    assert!(
        nameless.signed_in_here(&account("T2"), &mut Vec::new()),
        "so the first that names one is the one kept"
    );
}

#[test]
fn the_node_s_refusal_is_said_once_through_rounds_it_comes_and_goes_in() {
    let mut sense = sense();
    let mut notes = Vec::new();
    let refusal = "<4>the node didn't take what its cells sense of Slack: it ended 1";
    for _ in 0..3 {
        sense.refused_by_the_node(&mut notes, refusal, true);
        for _ in 0..FORGETS_AFTER - 1 {
            sense.taken_by_the_node(&mut notes);
        }
    }
    assert_eq!(
        String::from_utf8(notes.clone()).expect("text"),
        format!("{refusal}. {STARTS_AGAIN}\n"),
        "a refusal met again within the rounds it is kept for is said the once, with \
         where to look first"
    );
    sense.refused_by_the_node(&mut notes, "<4>another reason", true);
    for _ in 0..FORGETS_AFTER {
        sense.taken_by_the_node(&mut notes);
    }
    sense.refused_by_the_node(&mut notes, "<4>another reason", true);
    assert_eq!(
        String::from_utf8(notes).expect("text"),
        format!(
            "{refusal}. {STARTS_AGAIN}\n<4>another reason. {STARTS_AGAIN}\n<5>the node says \
             what its cells sense of Slack and takes what is found again\n<4>another \
             reason. {STARTS_AGAIN}\n"
        ),
        "another reason is news, and so is the same one once the node took every round between"
    );
    // A node that didn't say what is wanted was handed nothing: it is
    // down, hung or not there to run, and no table of its is why.
    let mut notes = Vec::new();
    let unsaid = "<4>the node didn't say what its cells sense of Slack: it ended 1";
    sense.refused_by_the_node(&mut notes, unsaid, false);
    assert_eq!(
        String::from_utf8(notes).expect("text"),
        format!("{unsaid}\n"),
        "its own words are said alone, pointing nobody at a table"
    );
}

#[test]
fn a_refusal_whose_counts_turn_with_the_round_is_one_refusal() {
    let mut sense = sense();
    let mut notes = Vec::new();
    // As mycelium words a line it refused: what it took, counted on its
    // output, before its reason.
    let refusal = |moved: u32, same: u32| {
        format!(
            "<4>the node didn't take what its cells sense of Slack: it ended 1: moved \
             {moved}, same {same}, unwanted 0, refused 1: 1 of what was found was refused: \
             slack has no field name"
        )
    };
    sense.refused_by_the_node(&mut notes, &refusal(3, 2), true);
    sense.refused_by_the_node(&mut notes, &refusal(0, 5), true);
    sense.refused_by_the_node(&mut notes, &refusal(12, 0), true);
    assert_eq!(
        String::from_utf8(notes.clone()).expect("text"),
        format!("{}. {STARTS_AGAIN}\n", refusal(3, 2)),
        "said once, with the counts it first came with and where to look first"
    );
    let other = refusal(3, 2).replace("no field name", "no field title");
    sense.refused_by_the_node(&mut notes, &other, true);
    assert!(
        String::from_utf8(notes)
            .expect("text")
            .ends_with(&format!("{other}. {STARTS_AGAIN}\n")),
        "a reason that differs in more than its numbers is news"
    );
}
