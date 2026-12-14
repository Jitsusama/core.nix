//! Opening and closing a TV's app as net names, sends, waits on and says
//! it, with no TV reached.

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener};

use serde_json::json;

use super::super::super::tests::device;
use super::super::tests::app;
use super::*;
use crate::sources::samsung::tests as tv;

/// Time enough for any made-up TV's answers.
const AMPLE: Duration = Duration::from_secs(60);

/// Netflix's id, as the TV lists it.
const NETFLIX: &str = "3201907018807";

/// A TV with three of the apps net knows, none running.
fn apps() -> Vec<App> {
    vec![
        app(NETFLIX, "Netflix", false, false),
        app("111299001912", "YouTube", false, false),
        app("3201512006785", "Prime Video", false, false),
    ]
}

/// A sweep that heard of `apps` alone.
fn sweep_of(apps: Vec<App>) -> Sweep {
    Sweep {
        apps,
        ..Sweep::default()
    }
}

/// `act` on the app Joel calls `app`, of the TV the contract's page is
/// from, at home.
fn asking(act: Act, app: &str) -> Asking<'_> {
    Asking {
        act,
        app,
        mac: tv::MAC,
        away: false,
    }
}

/// What `acted` did with the TV's `page`, its `sweep`, and the answers
/// to the act and to the reads after it: how it ended, what it asked
/// before acting, each act it sent and each app it read after.
struct Acting {
    ended: Result<(App, Ended), Unacted>,
    asked: Vec<&'static str>,
    sends: Vec<(String, Act)>,
    settles: Vec<String>,
}

fn acting(
    asking: &Asking,
    page: Result<String, String>,
    sweep: Sweep,
    send: Result<(), Missed>,
    stood: Stood,
) -> Acting {
    let asked = RefCell::new(Vec::new());
    let mut sends = Vec::new();
    let mut settles = Vec::new();
    let ended = acted(
        asking,
        || {
            asked.borrow_mut().push("page");
            page
        },
        || {
            asked.borrow_mut().push("sweep");
            sweep
        },
        |app, act| {
            sends.push((app.id.clone(), act));
            send
        },
        |id| {
            settles.push(id.to_owned());
            stood
        },
    );
    Acting {
        ended,
        asked: asked.into_inner(),
        sends,
        settles,
    }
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
        ("netflix", vec![NETFLIX]),
        (NETFLIX, vec![NETFLIX]),
        ("YOUTUBE", vec!["111299001912"]),
        ("prime  video", vec!["3201512006785"]),
        (" Prime Video ", vec!["3201512006785"]),
        ("Netfli", vec![]),
        ("../../ws/api", vec![]),
        ("", vec![]),
    ] {
        let named: Vec<&str> = named(&apps, word)
            .into_iter()
            .map(|app| app.id.as_str())
            .collect();
        assert_eq!(named, want, "{word:?} names other apps");
    }
}

#[test]
fn an_app_opened_is_on_screen_and_one_closed_is_neither_running_nor_on_screen() {
    for (act, running, on_screen, done) in [
        (Act::Open, true, true, true),
        (Act::Open, true, false, false),
        (Act::Open, false, false, false),
        (Act::Close, false, false, true),
        (Act::Close, true, false, false),
        (Act::Close, true, true, false),
        (Act::Close, false, true, false),
    ] {
        let it = app(NETFLIX, "Netflix", running, on_screen);
        assert_eq!(
            act.done(&it),
            done,
            "{act:?} on an app running {running} and on screen {on_screen} is said otherwise"
        );
    }
}

#[test]
fn only_a_2xx_is_the_tv_taking_an_act_and_only_a_wait_for_its_answer_may_have() {
    let answered = |status: u16| {
        Ok(ureq::http::Response::builder()
            .status(status)
            .body(())
            .expect("a response"))
    };
    for (case, answer, want) in [
        ("a 200", answered(200), Ok(())),
        ("a 204", answered(204), Ok(())),
        ("a redirect", answered(302), Err(Missed::Refused(302))),
        ("a 404 answered", answered(404), Err(Missed::Gone)),
        (
            "a 404 as an error",
            Err(ureq::Error::StatusCode(404)),
            Err(Missed::Gone),
        ),
        (
            "a 401",
            Err(ureq::Error::StatusCode(401)),
            Err(Missed::Refused(401)),
        ),
        (
            "a wait for the answer run out",
            Err(ureq::Error::Timeout(ureq::Timeout::RecvResponse)),
            Err(Missed::Unanswered),
        ),
        (
            "a connection not made in time",
            Err(ureq::Error::Timeout(ureq::Timeout::Connect)),
            Err(Missed::Unreachable("timeout: connect".to_owned())),
        ),
        (
            "a connection failed",
            Err(ureq::Error::ConnectionFailed),
            Err(Missed::Unreachable("connection failed".to_owned())),
        ),
    ] {
        assert_eq!(missed_by(answer), want, "{case} is said otherwise");
    }
}

#[test]
fn an_open_is_sent_as_a_post_and_a_close_as_a_delete_to_the_apps_page() {
    for (act, method) in [(Act::Open, "POST"), (Act::Close, "DELETE")] {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
        let port = listener.local_addr().expect("its address").port();
        let heard = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the act's connection");
            let mut reader = BufReader::new(stream);
            let mut first = String::new();
            reader.read_line(&mut first).expect("its request line");
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|read| read > 2) {
                line.clear();
            }
            let reply = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            reader
                .get_mut()
                .write_all(reply)
                .expect("the answer written");
            first
        });
        let url = format!("http://127.0.0.1:{port}/api/v2/applications/{NETFLIX}");
        assert_eq!(sent(&sending(), &url, act), Ok(()), "{act:?} wasn't taken");
        assert_eq!(
            heard.join().expect("the stand-in TV"),
            format!("{method} /api/v2/applications/{NETFLIX} HTTP/1.1\r\n"),
            "{act:?} was sent otherwise"
        );
    }
}

#[test]
fn away_from_home_an_act_asks_the_tv_nothing() {
    let away = Asking {
        away: true,
        ..asking(Act::Open, "Netflix")
    };
    let acted = acting(
        &away,
        Ok(tv::answer()),
        sweep_of(apps()),
        Ok(()),
        Stood::Yes,
    );
    assert_eq!(
        (acted.ended, acted.asked, acted.sends),
        (Err(Unacted::Away), vec![], vec![]),
        "an act away from home asked the TV something"
    );
}

#[test]
fn an_act_goes_on_only_where_the_tvs_own_page_gives_its_hardware_address_and_says_on() {
    let other = tv::answer().replace(tv::MAC, "02:00:00:00:00:91");
    let cabled = tv::answer().replace("wifiMac", "wiredMac");
    let standby = tv::answer().replace("\"PowerState\": \"on\"", "\"PowerState\": \"standby\"");
    for (case, page, want) in [
        (
            "a page unanswered",
            Err("timed out".to_owned()),
            Unacted::Silent("timed out".to_owned()),
        ),
        ("another box's page", Ok(other), Unacted::Stranger),
        ("a cabled TV's page", Ok(cabled), Unacted::Stranger),
        ("a page in standby", Ok(standby), Unacted::Standby),
    ] {
        let acted = acting(
            &asking(Act::Open, "Netflix"),
            page,
            sweep_of(apps()),
            Ok(()),
            Stood::Yes,
        );
        assert_eq!(
            (acted.ended, acted.asked, acted.sends),
            (Err(want), vec!["page"], vec![]),
            "{case}: the TV was asked more than its page, or the act ended otherwise"
        );
    }
}

#[test]
fn an_app_the_tv_doesnt_say_it_has_or_says_twice_is_sent_nothing() {
    let unsure = Sweep {
        unsure: vec![("3201606009684".to_owned(), "timed out".to_owned())],
        ..sweep_of(apps())
    };
    let mut twice = apps();
    twice.push(app("3201907018808", "Netflix", false, false));
    for (case, word, sweep, want) in [
        (
            "an app it hasn't",
            "Disney",
            sweep_of(apps()),
            Unacted::Unnamed(0),
        ),
        (
            "a path for a name",
            "../../ws/api",
            sweep_of(apps()),
            Unacted::Unnamed(0),
        ),
        ("an app unanswered", "Disney", unsure, Unacted::Unnamed(1)),
        (
            "a list unanswered",
            "Netflix",
            Sweep {
                unasked: vec![NETFLIX.to_owned()],
                ..Sweep::default()
            },
            Unacted::Silent("it didn't say its apps within 10 seconds".to_owned()),
        ),
        (
            "two apps of the name",
            "netflix",
            sweep_of(twice),
            Unacted::Several(vec![NETFLIX.to_owned(), "3201907018808".to_owned()]),
        ),
    ] {
        let acted = acting(
            &asking(Act::Open, word),
            Ok(tv::answer()),
            sweep,
            Ok(()),
            Stood::Yes,
        );
        assert_eq!(
            (acted.ended, acted.sends),
            (Err(want), vec![]),
            "{case}: an act was sent, or ended otherwise"
        );
    }
}

#[test]
fn an_app_already_as_asked_is_sent_nothing() {
    for (act, running, on_screen) in [(Act::Open, true, true), (Act::Close, false, false)] {
        let it = app(NETFLIX, "Netflix", running, on_screen);
        let acted = acting(
            &asking(act, "Netflix"),
            Ok(tv::answer()),
            sweep_of(vec![it.clone()]),
            Ok(()),
            Stood::Yes,
        );
        assert_eq!(
            (acted.ended, acted.sends, acted.settles),
            (Ok((it, Ended::Already)), vec![], vec![]),
            "{act:?} on an app already so was sent, or ended otherwise"
        );
    }
}

#[test]
fn an_act_is_sent_once_by_the_listed_id_and_settled_on_by_how_the_tv_answers() {
    let running = app("3201606009684", "Disney+", true, true);
    for (case, act, word, send, stood, want) in [
        (
            "an open taken and settled",
            Act::Open,
            "netflix",
            Ok(()),
            Stood::Yes,
            Ok(Ended::Settled),
        ),
        (
            "a close taken and settled",
            Act::Close,
            "disney+",
            Ok(()),
            Stood::Yes,
            Ok(Ended::Settled),
        ),
        (
            "an open taken, the app still not on screen",
            Act::Open,
            "netflix",
            Ok(()),
            Stood::No,
            Ok(Ended::Unsettled {
                taken: true,
                heard: true,
            }),
        ),
        (
            "an open unanswered, then settled",
            Act::Open,
            "netflix",
            Err(Missed::Unanswered),
            Stood::Yes,
            Ok(Ended::Settled),
        ),
        (
            "an open unanswered, then nothing heard",
            Act::Open,
            "netflix",
            Err(Missed::Unanswered),
            Stood::Unheard,
            Ok(Ended::Unsettled {
                taken: false,
                heard: false,
            }),
        ),
        (
            "an open refused",
            Act::Open,
            "netflix",
            Err(Missed::Refused(401)),
            Stood::Yes,
            Err(Unacted::Missed(Missed::Refused(401))),
        ),
    ] {
        let mut listed = apps();
        listed.push(running.clone());
        let acted = acting(
            &asking(act, word),
            Ok(tv::answer()),
            sweep_of(listed),
            send,
            stood,
        );
        let id = if act == Act::Open {
            NETFLIX
        } else {
            "3201606009684"
        };
        let settles = if want.is_err() {
            vec![]
        } else {
            vec![id.to_owned()]
        };
        assert_eq!(
            (
                acted.ended.map(|(_, ended)| ended),
                acted.asked,
                acted.sends,
                acted.settles
            ),
            (
                want,
                vec!["page", "sweep"],
                vec![(id.to_owned(), act)],
                settles
            ),
            "{case}: the act was sent otherwise, or ended otherwise"
        );
    }
}

#[test]
fn an_app_is_asked_after_until_it_stands_as_asked() {
    let answers = RefCell::new(vec![
        Ok(Some(app(NETFLIX, "Netflix", true, true))),
        Ok(Some(app(NETFLIX, "Netflix", true, false))),
        Ok(None),
        Err("timed out".to_owned()),
    ]);
    let stood = settled(Act::Open, Instant::now() + AMPLE, Duration::ZERO, || {
        answers.borrow_mut().pop().unwrap_or(Ok(None))
    });
    assert_eq!(
        stood,
        Stood::Yes,
        "an app that came on screen wasn't said to"
    );
    assert!(
        answers.borrow().is_empty(),
        "the asks stopped before the app came on screen"
    );
}

#[test]
fn an_app_not_standing_as_asked_in_time_is_said_so_after_one_last_ask() {
    for (answer, want) in [
        (Ok(Some(app(NETFLIX, "Netflix", true, false))), Stood::No),
        (Err("timed out".to_owned()), Stood::Unheard),
    ] {
        let asks = RefCell::new(0);
        let stood = settled(Act::Close, Instant::now(), Duration::ZERO, || {
            *asks.borrow_mut() += 1;
            answer.clone()
        });
        assert_eq!(
            (stood, *asks.borrow()),
            (want, 1),
            "an act past its time was said otherwise, or asked after again"
        );
    }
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
fn the_answer_says_which_app_and_whether_anything_was_sent() {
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
            }),
            "{act:?}, already {already}, is answered otherwise"
        );
    }
}

#[test]
fn an_act_not_standing_as_asked_in_time_is_worth_trying_again_saying_what_was_heard() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let netflix = app(NETFLIX, "Netflix", true, false);
    for (act, taken, heard, what) in [
        (
            Act::Open,
            true,
            true,
            "Living took it, but Netflix isn't on screen after 10 s",
        ),
        (
            Act::Close,
            true,
            true,
            "Living took it, but Netflix is still running after 10 s",
        ),
        (
            Act::Open,
            true,
            false,
            "Living took it, then stopped answering",
        ),
        (
            Act::Close,
            false,
            true,
            "Living didn't answer, and Netflix is still running after 10 s",
        ),
        (
            Act::Close,
            false,
            false,
            "Living stopped answering once asked to close Netflix",
        ),
    ] {
        let failure = unsettled(&tv, act, &netflix, taken, heard).json(false);
        assert_eq!(
            (&failure["exit"], &failure["what"]),
            (&json!(Exit::TryAgain.code()), &json!(what)),
            "{act:?} taken {taken} and heard {heard} is said otherwise: {failure}"
        );
    }
}

#[test]
fn each_way_an_act_misses_is_said_with_its_exit_and_way_on() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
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
        let failure = missed_as(&tv, Act::Open, "Netflix", missed).json(false);
        assert_eq!(
            (&failure["exit"], &failure["why"], &failure["try"]),
            (&json!(exit.code()), &why, &then),
            "{said} is said otherwise: {failure}"
        );
    }
}

#[test]
fn what_answers_at_the_tvs_address_unlike_it_or_in_standby_or_naming_two_apps_is_said_so() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let word = "mac:02:00:00:00:00:90";
    for (unacted, exit, what, then) in [
        (
            Unacted::Stranger,
            Exit::Unavailable,
            "what answers at Living's address isn't it",
            format!("net devices {word}"),
        ),
        (
            Unacted::Standby,
            Exit::Unavailable,
            "Living is in standby",
            format!("net devices {word} wake"),
        ),
        (
            Unacted::Several(vec![NETFLIX.to_owned(), "3201907018808".to_owned()]),
            Exit::Usage,
            "Living has 2 apps net calls netflix",
            format!("net devices {word} apps open {NETFLIX}"),
        ),
    ] {
        let said = format!("{unacted:?}");
        let failure = unacted_as(&tv, Act::Open, "netflix", unacted).json(false);
        assert_eq!(
            (&failure["exit"], &failure["what"], &failure["try"]),
            (&json!(exit.code()), &json!(what), &json!(then)),
            "{said} is said otherwise: {failure}"
        );
    }
}

#[test]
fn an_unfound_app_is_not_found_or_worth_trying_again_where_some_went_unanswered() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    let looked = "net looks among the apps the TV says it has, by name or id";
    for (unsaid, exit, why) in [
        (0, Exit::NotFound, looked.to_owned()),
        (
            3,
            Exit::TryAgain,
            format!("{looked}, and 3 of those net knows went unanswered"),
        ),
    ] {
        let failure = unnamed(&tv, "Disney", unsaid).json(false);
        assert_eq!(
            (&failure["exit"], &failure["what"], &failure["why"]),
            (
                &json!(exit.code()),
                &json!("Living has no app net calls Disney"),
                &json!(why)
            ),
            "an app unfound with {unsaid} unsaid is said otherwise: {failure}"
        );
    }
}

#[test]
fn an_act_net_doesnt_know_or_naming_no_app_is_refused_before_the_tv_is_asked() {
    let tv = device("Living", &["television"], &["10.0.0.90"]);
    for (failure, what) in [
        (unknown(&tv, "install"), "net can't install a TV's app"),
        (which(&tv, Act::Close), "close which app?"),
    ] {
        let failure = failure.json(false);
        assert_eq!(
            (&failure["exit"], &failure["what"], &failure["try"]),
            (
                &json!(Exit::Usage.code()),
                &json!(what),
                &json!("net devices mac:02:00:00:00:00:90 apps")
            ),
            "a refusal before asking is said otherwise: {failure}"
        );
    }
}
