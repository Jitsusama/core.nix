//! What net says of an act on a TV's app once it has ended: the line and
//! the answer of one done, the wait's last word, and each failure's
//! exit, words and way on.

use serde_json::json;

use super::super::super::tests::device;
use super::super::tests::app;
use super::*;

/// Netflix's id, as the TV lists it.
const NETFLIX: &str = "3201907018807";

/// An act's end with Netflix not standing as asked: with what failed in
/// place of the TV's answer, where none came, and whether it was heard
/// from after.
fn unsettled_with(unanswered: Option<&str>, heard: bool) -> (App, Ended) {
    let ended = Ended::Unsettled {
        unanswered: unanswered.map(str::to_owned),
        heard,
    };
    (app(NETFLIX, "Netflix", true, false), ended)
}

#[test]
fn each_act_that_stands_as_asked_is_said_in_its_own_words() {
    for (act, already, want) in [
        (Act::Open, true, "Netflix is already on screen on Living.\n"),
        (Act::Close, true, "Netflix isn't running on Living.\n"),
        (Act::Open, false, "Opened Netflix on Living.\n"),
        (Act::Close, false, "Closed Netflix on Living.\n"),
    ] {
        assert_eq!(
            line(act, already, "Living", "Netflix"),
            want,
            "{act:?}, already {already}, is said otherwise"
        );
    }
}

#[test]
fn the_answer_says_which_app_whether_anything_was_sent_and_that_it_stands() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let netflix = app(NETFLIX, "Netflix", true, true);
    for (act, already, schema) in [
        (Act::Open, true, "net.opened/1"),
        (Act::Open, false, "net.opened/1"),
        (Act::Close, false, "net.closed/1"),
    ] {
        assert_eq!(
            answer(&tv, act, &netflix, already),
            json!({
                "schema": schema,
                "device": tv.id,
                "app": NETFLIX,
                "name": "Netflix",
                "already": already,
                "settled": true,
            }),
            "{act:?}, already {already}, is answered otherwise"
        );
    }
}

#[test]
fn only_an_app_standing_as_asked_ends_an_act_as_done() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let netflix = || app(NETFLIX, "Netflix", true, true);
    for (case, acted, want) in [
        (
            "already",
            Ok((netflix(), Ended::Already)),
            Ok("Netflix is already on screen on Living.\n"),
        ),
        (
            "settled",
            Ok((netflix(), Ended::Settled)),
            Ok("Opened Netflix on Living.\n"),
        ),
        (
            "taken and heard",
            Ok(unsettled_with(None, true)),
            Err(Exit::TryAgain),
        ),
        (
            "taken, unheard",
            Ok(unsettled_with(None, false)),
            Err(Exit::TryAgain),
        ),
        (
            "unanswered, heard",
            Ok(unsettled_with(Some("timed out"), true)),
            Err(Exit::TryAgain),
        ),
        (
            "unanswered and unheard",
            Ok(unsettled_with(Some("timed out"), false)),
            Err(Exit::TryAgain),
        ),
        ("unnamed", Err(Unacted::Unnamed(0)), Err(Exit::NotFound)),
        ("in standby", Err(Unacted::Standby), Err(Exit::Unavailable)),
    ] {
        let ended = ended_as(&tv, Act::Open, "netflix", acted)
            .map(|(_, _, words)| words)
            .map_err(|failure| failure.json(false)["exit"].clone());
        assert_eq!(
            ended,
            want.map(str::to_owned).map_err(|exit| json!(exit.code())),
            "an act {case} is ended otherwise"
        );
    }
}

#[test]
fn the_wait_ends_by_what_is_known_and_never_gainsays_the_failure_under_it() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let netflix = || app(NETFLIX, "Netflix", true, false);
    for (act, acted, want) in [
        (
            Act::Open,
            Ok((netflix(), Ended::Settled)),
            Ok("Living took it"),
        ),
        (
            Act::Open,
            Ok(unsettled_with(None, true)),
            Err("Netflix isn't on screen yet"),
        ),
        (
            Act::Close,
            Ok(unsettled_with(Some("timed out"), true)),
            Err("Netflix is still running"),
        ),
        (
            Act::Close,
            Ok(unsettled_with(None, false)),
            Err("Living stopped answering"),
        ),
        (
            Act::Open,
            Ok(unsettled_with(Some("timed out"), false)),
            Err("Living stopped answering"),
        ),
        (
            Act::Open,
            Err(Unacted::Missed("Netflix".to_owned(), Missed::Gone)),
            Err("Living didn't open it"),
        ),
    ] {
        assert_eq!(
            wait_end(&tv, act, &acted),
            want.map(str::to_owned).map_err(str::to_owned),
            "{act:?} ending {acted:?} ends its wait otherwise"
        );
    }
}

#[test]
fn an_act_not_standing_as_asked_in_time_is_worth_trying_again_saying_what_was_heard() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let netflix = app(NETFLIX, "Netflix", true, false);
    let slow = "net read Netflix's page for 10 s, and an app may be slow to start";
    let none = "net read Netflix's page for 10 s, and the TV answered none";
    let reset = "connection reset";
    for (act, unanswered, heard, what, why) in [
        (
            Act::Open,
            None,
            true,
            "Living took it, but Netflix isn't on screen after 10 s",
            slow.to_owned(),
        ),
        (
            Act::Close,
            None,
            true,
            "Living took it, but Netflix is still running after 10 s",
            slow.to_owned(),
        ),
        (
            Act::Open,
            None,
            false,
            "Living took it, then stopped answering",
            none.to_owned(),
        ),
        (
            Act::Close,
            Some(reset),
            true,
            "Living didn't answer, and Netflix is still running after 10 s",
            format!("the act met {reset}; {slow}"),
        ),
        (
            Act::Close,
            Some(reset),
            false,
            "Living stopped answering once asked to close Netflix",
            format!("the act met {reset}; {none}"),
        ),
    ] {
        let failure = unsettled(&tv, act, &netflix, unanswered, heard).json(false);
        assert_eq!(
            (&failure["exit"], &failure["what"], &failure["why"]),
            (&json!(Exit::TryAgain.code()), &json!(what), &json!(why)),
            "{act:?} unanswered by {unanswered:?} and heard {heard} is said otherwise: {failure}"
        );
    }
}

#[test]
fn each_way_an_act_misses_is_said_by_the_apps_own_name_with_its_exit_and_way_on() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let apps = "home devices mac:02:00:00:00:00:90 apps";
    let wake = "home devices mac:02:00:00:00:00:90 wake";
    for (missed, exit, what, why, then) in [
        (
            Missed::Gone,
            Exit::NotFound,
            "Living no longer has Netflix",
            "it said so when asked to open it",
            json!(apps),
        ),
        (
            Missed::Refused(401),
            Exit::Refused,
            "Living refused to open Netflix",
            "it answered 401",
            json!(null),
        ),
        (
            Missed::Unreachable("connection refused".to_owned()),
            Exit::Unavailable,
            "Living didn't answer",
            "it's asleep or off (connection refused)",
            json!(wake),
        ),
    ] {
        let said = format!("{missed:?}");
        let unacted = Unacted::Missed("Netflix".to_owned(), missed);
        let failure = unacted_as(&tv, Act::Open, NETFLIX, unacted).json(false);
        assert_eq!(
            (
                &failure["exit"],
                &failure["what"],
                &failure["why"],
                &failure["try"]
            ),
            (&json!(exit.code()), &json!(what), &json!(why), &then),
            "{said}, typed by its id, is said otherwise: {failure}"
        );
    }
}

#[test]
fn what_answers_at_the_tvs_address_unlike_it_or_not_on_or_naming_two_apps_is_said_so() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let word = "mac:02:00:00:00:00:90";
    for (unacted, exit, what, why, then) in [
        (
            Unacted::Stranger(None),
            Exit::Unavailable,
            "what answers at Living's address isn't it",
            "it doesn't give the hardware address eero lists the TV by, so it may be another box \
             given that address; a TV on a cable gives only its Wi-Fi one",
            format!("home devices {word}"),
        ),
        (
            Unacted::Stranger(Some("it answered 404".to_owned())),
            Exit::Unavailable,
            "what answers at Living's address isn't it",
            "it answered 404 where a TV gives its page, so it may be another box",
            format!("home devices {word}"),
        ),
        (
            Unacted::Standby,
            Exit::Unavailable,
            "Living is in standby",
            "its page says so, and a TV in standby can't close an app",
            format!("home devices {word} wake"),
        ),
        (
            Unacted::Unpowered,
            Exit::Unavailable,
            "Living doesn't say it's on",
            "its page gives no power of on, and net acts only on a TV that says it's on",
            format!("home devices {word}"),
        ),
        (
            Unacted::Several(vec![NETFLIX.to_owned(), "3201907018808".to_owned()]),
            Exit::Usage,
            "Living has 2 apps net calls netflix",
            "their ids are 3201907018807, 3201907018808",
            format!("home devices {word} apps close {NETFLIX}"),
        ),
        (
            Unacted::Unsure("Netflix".to_owned(), 1),
            Exit::TryAgain,
            "net can't tell yet whether Netflix is running on Living",
            "Living says it isn't by one of its ids, and net didn't learn either way of 1 more \
             of them",
            format!("home devices {word} apps"),
        ),
        (
            Unacted::Unsaid,
            Exit::Usage,
            "close which app?",
            "an app is named by its name or its id, as the list says them",
            format!("home devices {word} apps"),
        ),
    ] {
        let said = format!("{unacted:?}");
        let failure = unacted_as(&tv, Act::Close, "netflix", unacted).json(false);
        assert_eq!(
            (
                &failure["exit"],
                &failure["what"],
                &failure["why"],
                &failure["try"]
            ),
            (&json!(exit.code()), &json!(what), &json!(why), &json!(then)),
            "{said} is said otherwise: {failure}"
        );
    }
}

// A TV whose page said on but that said nothing of the apps an act asked
// is told what its list would tell: try again, as one just woken can take
// a minute, never a wake, which would change nothing; and refused, with
// nothing to try, where it refused each app for good.
#[test]
fn an_act_on_a_tv_on_but_quiet_of_its_apps_is_said_as_its_list_would_say_it() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let apps = "home devices mac:02:00:00:00:00:90 apps";
    for (refused, exit, what, then) in [
        (
            false,
            Exit::TryAgain,
            "Living said none of its apps",
            json!(apps),
        ),
        (
            true,
            Exit::Refused,
            "Living won't say its apps",
            json!(null),
        ),
    ] {
        let unacted = Unacted::Quiet("it refused to say: 403".to_owned(), refused);
        let failure = unacted_as(&tv, Act::Open, NETFLIX, unacted).json(false);
        assert_eq!(
            (&failure["exit"], &failure["what"], &failure["try"]),
            (&json!(exit.code()), &json!(what), &then),
            "a TV quiet of its apps, refused for good {refused}, is said otherwise: {failure}"
        );
    }
}

#[test]
fn an_unfound_app_is_not_found_or_worth_trying_again_where_its_ids_went_unsaid() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let looked = "net looks among the apps the TV says it has, by name or id";
    for (unsure, exit, why) in [
        (0, Exit::NotFound, looked.to_owned()),
        (
            2,
            Exit::TryAgain,
            format!("{looked}, and net didn't learn either way of 2 of the ids it may be"),
        ),
    ] {
        let failure = unnamed(&tv, "Disney", unsure).json(false);
        assert_eq!(
            (&failure["exit"], &failure["what"], &failure["why"]),
            (
                &json!(exit.code()),
                &json!("Living has no app net calls Disney"),
                &json!(why)
            ),
            "an app unfound with {unsure} unsure is said otherwise: {failure}"
        );
    }
}

#[test]
fn an_act_net_doesnt_know_is_refused_before_the_tv_is_asked() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let failure = unknown(&tv, "install").json(false);
    assert_eq!(
        (&failure["exit"], &failure["what"], &failure["try"]),
        (
            &json!(Exit::Usage.code()),
            &json!("net can't install a TV's app"),
            &json!("home devices mac:02:00:00:00:00:90 apps")
        ),
        "an act net doesn't know is said otherwise: {failure}"
    );
}
