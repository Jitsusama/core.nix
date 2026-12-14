//! Opening and closing a TV's app as net names, sends, waits on and says
//! it, with no TV reached.

use std::cell::RefCell;

use serde_json::json;

use super::super::super::tests::device;
use super::super::tests::app;
use super::*;

/// Time enough for any made-up TV's answers.
const AMPLE: Duration = Duration::from_secs(60);

/// A TV with three of the apps net knows, none running.
fn apps() -> Vec<App> {
    vec![
        app("3201907018807", "Netflix", false, false),
        app("111299001912", "YouTube", false, false),
        app("3201512006785", "Prime Video", false, false),
    ]
}

#[test]
fn an_act_is_named_by_its_word_in_any_case() {
    for (word, act) in [
        ("open", Some(Act::Open)),
        ("OPEN", Some(Act::Open)),
        ("Close", Some(Act::Close)),
        ("install", None),
        ("", None),
    ] {
        assert_eq!(Act::named(word), act, "{word:?} names another act");
    }
}

#[test]
fn an_app_is_named_by_its_id_or_by_its_name_in_any_case() {
    let apps = apps();
    for (word, want) in [
        ("netflix", Some("3201907018807")),
        ("3201907018807", Some("3201907018807")),
        ("YOUTUBE", Some("111299001912")),
        ("prime  video", Some("3201512006785")),
        (" Prime Video ", Some("3201512006785")),
        ("Netfli", None),
        ("", None),
    ] {
        assert_eq!(
            named(&apps, word).map(|app| app.id.as_str()),
            want,
            "{word:?} names another app"
        );
    }
}

#[test]
fn an_app_opened_is_on_screen_and_one_closed_isnt_running() {
    for (act, running, on_screen, done) in [
        (Act::Open, true, true, true),
        (Act::Open, true, false, false),
        (Act::Open, false, false, false),
        (Act::Close, false, false, true),
        (Act::Close, true, false, false),
        (Act::Close, true, true, false),
    ] {
        let it = app("3201907018807", "Netflix", running, on_screen);
        assert_eq!(
            act.done(&it),
            done,
            "{act:?} on an app running {running} and on screen {on_screen} is said otherwise"
        );
    }
}

#[test]
fn only_a_status_the_tv_gives_or_none_says_it_didnt_take_an_act() {
    assert_eq!(missed_by(Ok(())), Ok(()), "a 2xx isn't the TV taking it");
    assert_eq!(
        missed_by::<()>(Err(ureq::Error::StatusCode(404))),
        Err(Missed::Gone),
        "a 404 isn't the app gone"
    );
    assert_eq!(
        missed_by::<()>(Err(ureq::Error::StatusCode(401))),
        Err(Missed::Refused(401)),
        "a 401 isn't a refusal"
    );
    let unreached = missed_by::<()>(Err(ureq::Error::ConnectionFailed));
    assert!(
        matches!(unreached, Err(Missed::Unreachable(_))),
        "a failed connection isn't the TV unreached: {unreached:?}"
    );
}

#[test]
fn an_app_is_asked_after_until_it_stands_as_asked() {
    let answers = RefCell::new(vec![
        Ok(Some(app("3201907018807", "Netflix", true, true))),
        Ok(Some(app("3201907018807", "Netflix", true, false))),
        Ok(None),
        Err("timed out".to_owned()),
    ]);
    let stood = settled(Act::Open, Instant::now() + AMPLE, Duration::ZERO, || {
        answers.borrow_mut().pop().unwrap_or(Ok(None))
    });
    assert!(stood, "an app that came on screen wasn't said to");
    assert!(
        answers.borrow().is_empty(),
        "the asks stopped before the app came on screen"
    );
}

#[test]
fn an_app_not_standing_as_asked_in_time_is_said_so_after_one_last_ask() {
    let asks = RefCell::new(0);
    let stood = settled(Act::Close, Instant::now(), Duration::ZERO, || {
        *asks.borrow_mut() += 1;
        Ok(Some(app("3201907018807", "Netflix", true, false)))
    });
    assert!(!stood, "an app still running was said closed");
    assert_eq!(
        *asks.borrow(),
        1,
        "an act past its time was asked after again"
    );
}

#[test]
fn each_end_of_an_act_is_said_in_its_own_words() {
    for (act, ended, want) in [
        (
            Act::Open,
            Ended::Already,
            "Netflix is already on screen on Living.\n",
        ),
        (
            Act::Close,
            Ended::Already,
            "Netflix isn't running on Living.\n",
        ),
        (Act::Open, Ended::Settled, "Opened Netflix on Living.\n"),
        (Act::Close, Ended::Settled, "Closed Netflix on Living.\n"),
        (
            Act::Open,
            Ended::Unsettled,
            "Living took it, but Netflix isn't on screen after 10 s.\n",
        ),
        (
            Act::Close,
            Ended::Unsettled,
            "Living took it, but Netflix is still running after 10 s.\n",
        ),
    ] {
        assert_eq!(
            line(act, ended, "Living", "Netflix"),
            want,
            "{act:?} ending {ended:?} is said otherwise"
        );
    }
}

#[test]
fn the_answer_says_which_app_whether_anything_was_sent_and_whether_it_stands() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let netflix = app("3201907018807", "Netflix", true, true);
    for (act, ended, schema, already, stands) in [
        (Act::Open, Ended::Already, "net.opened/1", true, true),
        (Act::Open, Ended::Settled, "net.opened/1", false, true),
        (Act::Close, Ended::Unsettled, "net.closed/1", false, false),
    ] {
        assert_eq!(
            answer(&tv, act, &netflix, ended),
            json!({
                "schema": schema,
                "device": tv.id,
                "app": "3201907018807",
                "name": "Netflix",
                "already": already,
                "settled": stands,
            }),
            "{act:?} ending {ended:?} is answered otherwise"
        );
    }
}

#[test]
fn each_way_an_act_misses_is_said_with_its_exit_and_way_on() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let netflix = app("3201907018807", "Netflix", false, false);
    let apps = "net devices mac:02:00:00:00:00:90 apps";
    let wake = "net devices mac:02:00:00:00:00:90 wake";
    for (missed, exit, why, then) in [
        (
            Missed::Gone,
            Exit::NotFound,
            json!("it said so when asked to open it"),
            json!(apps),
        ),
        (
            Missed::Refused(401),
            Exit::Refused,
            json!("it answered 401"),
            json!(null),
        ),
        (
            Missed::Unreachable("timed out".to_owned()),
            Exit::Unavailable,
            json!("it's asleep or off (timed out)"),
            json!(wake),
        ),
    ] {
        let said = format!("{missed:?}");
        let failure = missed_as(&tv, Act::Open, &netflix, missed).json(false);
        assert_eq!(
            (&failure["exit"], &failure["why"], &failure["try"]),
            (&json!(exit.code()), &why, &then),
            "{said} is said otherwise: {failure}"
        );
    }
}

#[test]
fn an_app_the_tv_doesnt_say_it_has_is_not_found_saying_how_many_went_unanswered() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let looked = "net looks among the apps the TV says it has, by name or id";
    for (unsaid, why) in [
        (0, looked.to_owned()),
        (
            3,
            format!("{looked}, and 3 of those net knows went unanswered"),
        ),
    ] {
        let failure = unnamed(&tv, "Disney", unsaid).json(false);
        assert_eq!(
            (&failure["exit"], &failure["what"], &failure["why"]),
            (
                &json!(Exit::NotFound.code()),
                &json!("Living has no app net calls Disney"),
                &json!(why)
            ),
            "an app unfound with {unsaid} unsaid is said otherwise: {failure}"
        );
    }
}

#[test]
fn an_act_net_doesnt_know_is_refused_before_the_tv_is_asked() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let failure = unknown(&tv, "install").json(false);
    assert_eq!(
        (&failure["exit"], &failure["try"]),
        (
            &json!(Exit::Usage.code()),
            &json!("net devices mac:02:00:00:00:00:90 apps")
        ),
        "an unknown act is refused otherwise: {failure}"
    );
}
