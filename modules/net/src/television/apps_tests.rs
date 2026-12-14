//! A TV's apps as net finds, orders and says them, with no TV reached.

use std::collections::HashSet;
use std::sync::Mutex;

use super::super::tests::device;
use super::*;
use crate::sources::samsung::tests as tv;

/// Time enough for any made-up TV's answers.
const AMPLE: Duration = Duration::from_secs(60);

/// An app called `name` with the id `id`, running and on screen as given.
fn app(id: &str, name: &str, running: bool, on_screen: bool) -> App {
    App {
        id: id.to_owned(),
        name: name.to_owned(),
        running,
        on_screen,
    }
}

#[test]
fn every_known_id_is_plain_and_listed_once() {
    let ids: Vec<&str> = known().collect();
    assert!(ids.len() > 100, "only {} ids were read", ids.len());
    assert!(ids.contains(&"3201907018807"), "Netflix isn't known");
    let unplain: Vec<&&str> = ids.iter().filter(|id| !plain_id(id)).collect();
    assert!(unplain.is_empty(), "ids a URL can't carry: {unplain:?}");
    let mut seen = HashSet::new();
    let twice: Vec<&&str> = ids.iter().filter(|id| !seen.insert(**id)).collect();
    assert!(twice.is_empty(), "ids listed twice: {twice:?}");
}

#[test]
fn only_letters_digits_dots_and_underscores_make_an_id() {
    for id in ["3201907018807", "org.tizen.browser", "a_b"] {
        assert!(plain_id(id), "{id} is refused");
    }
    for id in ["", "../etc", "a b", "a?b", "a/b", "ü"] {
        assert!(!plain_id(id), "{id:?} is taken");
    }
}

#[test]
fn an_app_is_read_from_the_tvs_answer_about_it() {
    let said = r#"{"id":"111299001912","name":"YouTube","running":true,"version":"2.1.527","visible":false}"#;
    assert_eq!(
        app_in("111299001912", said),
        Some(app("111299001912", "YouTube", true, false))
    );
    let spaced = r#"{"id":"1","name":"  Tubi -  Free \n Movies ","running":false,"visible":true}"#;
    assert_eq!(
        app_in("1", spaced).map(|app| app.name),
        Some("Tubi - Free Movies".to_owned())
    );
}

#[test]
fn an_answer_not_about_the_app_asked_after_is_no_app() {
    let long = format!(
        r#"{{"id":"1","name":"{}","running":false,"visible":false}}"#,
        "n".repeat(101)
    );
    for said in [
        r#"{"id":"2","name":"Other","running":false,"visible":false}"#,
        r#"{"id":"1","name":"Bell\u0007","running":false,"visible":false}"#,
        r#"{"id":"1","name":"xilfteN\u202e","running":false,"visible":false}"#,
        r#"{"id":"1","name":"Net\u200bflix","running":false,"visible":false}"#,
        r#"{"id":"1","name":"\ufeffNetflix","running":false,"visible":false}"#,
        r#"{"id":"1","name":"  ","running":false,"visible":false}"#,
        r#"{"id":"1","name":"No State"}"#,
        r#"{"code":404,"message":"Not found error.","status":404}"#,
        long.as_str(),
        "<html>",
    ] {
        assert_eq!(app_in("1", said), None, "{said} is read as an app");
    }
}

#[test]
fn only_a_404_says_a_tv_hasnt_an_app_and_any_other_refusal_fails_the_ask() {
    let page = r#"{"id":"1","name":"Netflix","running":true,"visible":true}"#;
    assert_eq!(
        app_answered("1", Ok(Some(page.to_owned()))),
        Ok(Some(app("1", "Netflix", true, true))),
        "an app's page isn't its app"
    );
    assert_eq!(
        app_answered("1", Ok(None)),
        Ok(None),
        "an unread page is an app"
    );
    assert_eq!(
        app_answered("1", Err(ureq::Error::StatusCode(404))),
        Ok(None),
        "a TV without the app fails the ask"
    );
    for status in [401, 403, 500, 503] {
        assert_eq!(
            app_answered("1", Err(ureq::Error::StatusCode(status))),
            Err(format!("it refused to say: {status}")),
            "a TV refusing with {status} is taken for one without the app"
        );
    }
}

#[test]
fn each_known_app_is_asked_after_and_those_found_kept_in_order() {
    let ids: Vec<String> = (0..10).map(|n| n.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let asked = Mutex::new(Vec::new());
    let apps = found(&ids, AMPLE, |id| {
        asked.lock().expect("held").push(id.to_owned());
        Ok(["3", "7"]
            .contains(&id)
            .then(|| app(id, &format!("App {id}"), false, false)))
    });
    let names: Vec<String> = apps
        .expect("an answer")
        .into_iter()
        .map(|app| app.name)
        .collect();
    assert_eq!(names, ["App 3", "App 7"]);
    assert_eq!(
        asked.lock().expect("held").len(),
        10,
        "not every id was asked after"
    );
}

#[test]
fn a_tv_that_doesnt_answer_lists_nothing() {
    let apps = found(&["1", "2", "3"], AMPLE, |id| {
        if id == "2" {
            Err("timed out".to_owned())
        } else {
            Ok(Some(app(id, "An App", false, false)))
        }
    });
    assert_eq!(apps, Err("timed out".to_owned()));
}

#[test]
fn no_ask_starts_once_a_list_has_had_its_time() {
    let asked = Mutex::new(0);
    let apps = found(&["1", "2", "3"], Duration::ZERO, |id| {
        *asked.lock().expect("held") += 1;
        Ok(Some(app(id, "An App", false, false)))
    });
    assert_eq!(
        (apps, *asked.lock().expect("held")),
        (Err("it didn't say its apps within 0 seconds".to_owned()), 0),
        "a list past its time still asked"
    );
}

/// A TV with the apps `a` to `d` installed and `e` not, `b` running
/// behind whichever of them `shown` says is on screen, asked through the
/// look it returns, which writes each id it's asked after to `asked`.
fn screen_of_a_tv<'a>(
    shown: &'a Mutex<&'static str>,
    asked: &'a Mutex<Vec<&'static str>>,
) -> impl Fn(&'static str) -> Result<Option<App>, String> + Sync + 'a {
    move |id| {
        asked.lock().expect("the asks were kept").push(id);
        let on = id == *shown.lock().expect("the screen was kept");
        Ok((id != "e").then(|| app(id, &id.to_uppercase(), on || id == "b", on)))
    }
}

/// The ids `asked` was asked after, in order, emptying it.
fn taken(asked: &Mutex<Vec<&'static str>>) -> Vec<&'static str> {
    let mut ids = std::mem::take(&mut *asked.lock().expect("the asks were kept"));
    ids.sort_unstable();
    ids
}

/// The ids `a` to `d`, the apps the made-up TV has.
fn its_apps() -> Option<Vec<String>> {
    Some(["a", "b", "c", "d"].map(str::to_owned).to_vec())
}

#[test]
fn a_screen_is_asked_of_the_last_looks_apps_first_then_of_the_tvs_own() {
    let ids = ["a", "b", "c", "d", "e"];
    let (shown, asked) = (Mutex::new("c"), Mutex::new(Vec::new()));
    let ask = screen_of_a_tv(&shown, &asked);
    let first = looked(&ids, &Screen::default(), AMPLE, &ask).expect("the TV answered");
    assert_eq!(
        (
            first.on_screen.as_ref().map(|app| app.id.as_str()),
            taken(&asked),
            first.installed.clone()
        ),
        (Some("c"), ids.to_vec(), its_apps()),
        "a first look doesn't ask after every app net knows, keeping those it has"
    );
    assert_eq!(first.running, ["b", "c"], "the apps behind aren't kept");
    let second = looked(&ids, &first, AMPLE, &ask).expect("the TV answered");
    assert_eq!(
        (
            second.on_screen.as_ref().map(|app| app.id.as_str()),
            taken(&asked)
        ),
        (Some("c"), vec!["b", "c"]),
        "a look while the same app is on screen asks more than the last look's apps"
    );
    *shown.lock().expect("the screen was kept") = "d";
    let third = looked(&ids, &second, AMPLE, &ask).expect("the TV answered");
    assert_eq!(
        (
            third.on_screen.as_ref().map(|app| app.id.as_str()),
            taken(&asked),
            third.running.clone()
        ),
        (
            Some("d"),
            vec!["a", "b", "b", "c", "c", "d"],
            vec!["b".to_owned(), "d".to_owned()]
        ),
        "an app new to the screen isn't found by the last look's apps, then the TV's own"
    );
}

#[test]
fn the_app_on_screen_at_the_last_look_is_asked_first_though_it_wasnt_running() {
    let ids = ["a", "b", "c", "d"];
    let (shown, asked) = (Mutex::new("c"), Mutex::new(Vec::new()));
    let last = Screen {
        on_screen: Some(app("c", "C", false, true)),
        running: Vec::new(),
        installed: its_apps(),
    };
    let screen = looked(&ids, &last, AMPLE, screen_of_a_tv(&shown, &asked));
    assert_eq!(
        (
            screen.map(|screen| screen.on_screen.map(|app| app.id)),
            taken(&asked)
        ),
        (Ok(Some("c".to_owned())), vec!["c"]),
        "the last look's app on screen wasn't asked first"
    );
}

#[test]
fn a_screen_showing_no_app_net_knows_shows_none_and_asks_after_the_tvs_own_apps() {
    let ids = ["a", "b", "c", "d", "e"];
    let (shown, asked) = (Mutex::new("an input"), Mutex::new(Vec::new()));
    let ask = screen_of_a_tv(&shown, &asked);
    let first = looked(&ids, &Screen::default(), AMPLE, &ask);
    let want = Screen {
        on_screen: None,
        running: vec!["b".to_owned()],
        installed: its_apps(),
    };
    assert_eq!(
        (first.clone(), taken(&asked)),
        (Ok(want.clone()), ids.to_vec()),
        "a screen on an input is said to show an app"
    );
    let next = looked(&ids, &want, AMPLE, &ask);
    assert_eq!(
        (next, taken(&asked)),
        (Ok(want), vec!["a", "b", "b", "c", "d"]),
        "a minute on an input asks after more than the apps the TV has"
    );
}

#[test]
fn a_tv_that_stops_answering_through_a_look_says_why() {
    let screen = looked(&["a", "b"], &Screen::default(), AMPLE, |_| {
        Err("timed out".to_owned())
    });
    assert_eq!(screen, Err("timed out".to_owned()));
}

/// The contract's TV asked this minute at `address`, giving `reply`.
fn tv_asked(reply: samsung::Reply, address: &str) -> samsung::Asked {
    samsung::Asked {
        mac: tv::MAC.to_owned(),
        reply,
        earlier: None,
        address: Some(address.to_owned()),
        app: None,
    }
}

/// The contract's TV answering on.
fn on() -> samsung::Asked {
    tv_asked(samsung::Reply::Page(tv::answer()), tv::ADDRESS)
}

/// A look that finds Netflix on screen, counting itself in `looks`.
fn netflix(looks: &Mutex<usize>) -> impl Fn(IpAddr, &Screen) -> Result<Screen, String> + '_ {
    move |_: IpAddr, _: &Screen| {
        *looks.lock().expect("held") += 1;
        Ok(Screen {
            on_screen: Some(app("3201907018807", "Netflix", true, true)),
            running: vec!["3201907018807".to_owned()],
            installed: Some(vec!["3201907018807".to_owned()]),
        })
    }
}

#[test]
fn a_tv_on_and_answering_as_itself_has_its_screen_looked_at() {
    let (mut screens, looks) = (Screens::default(), Mutex::new(0));
    let mut tvs = [on()];
    let said = screens.look(&mut tvs, false, netflix(&looks));
    assert_eq!(
        (
            tvs[0].app.as_ref().map(|app| app.name.as_str()),
            *looks.lock().expect("held"),
            said
        ),
        (Some("Netflix"), 1, Vec::<String>::new()),
        "a TV on wasn't looked at"
    );
}

#[test]
fn no_screen_is_looked_at_where_the_tv_may_be_a_strangers_or_asleep() {
    let standby = tv::answer().replace("\"PowerState\": \"on\"", "\"PowerState\": \"standby\"");
    let another = tv::answer().replace(tv::MAC, "02:00:00:00:00:91");
    let cases = [
        ("while away", on(), true),
        (
            "in standby",
            tv_asked(samsung::Reply::Page(standby), tv::ADDRESS),
            false,
        ),
        (
            "answering with another's hardware address",
            tv_asked(samsung::Reply::Page(another), tv::ADDRESS),
            false,
        ),
        (
            "silent",
            tv_asked(samsung::Reply::Silent("timed out".into()), tv::ADDRESS),
            false,
        ),
        (
            "at an IPv6 address",
            tv_asked(samsung::Reply::Page(tv::answer()), "fe80::90"),
            false,
        ),
    ];
    for (how, tv, away) in cases {
        let (mut screens, looks) = (Screens::default(), Mutex::new(0));
        screens.look(&mut [on()], false, netflix(&looks));
        let mut tvs = [tv];
        screens.look(&mut tvs, away, netflix(&looks));
        assert_eq!(
            (
                *looks.lock().expect("held"),
                tvs[0].app.clone(),
                screens.shown.len()
            ),
            (1, None, 0),
            "a TV {how} was looked at, or its last look kept"
        );
    }
}

#[test]
fn the_app_on_a_tvs_screen_reaches_the_record_by_its_id_and_name_and_none_is_left_out() {
    let tv = |app| crate::model::Television {
        power: Some("on".to_owned()),
        answering: true,
        app,
    };
    let shown = ScreenApp {
        id: "3201907018807".to_owned(),
        name: "Netflix".to_owned(),
    };
    let written = |app| serde_json::to_value(tv(app)).expect("a TV writes");
    assert_eq!(
        (written(Some(shown)), written(None)),
        (
            json!({"power": "on", "answering": true,
                   "app": {"id": "3201907018807", "name": "Netflix"}}),
            json!({"power": "on", "answering": true}),
        ),
        "the record's app isn't the shape the eero daemon and the page read"
    );
}

#[test]
fn a_tv_gone_from_eeros_list_is_forgotten() {
    let (mut screens, looks) = (Screens::default(), Mutex::new(0));
    screens.look(&mut [on()], false, netflix(&looks));
    screens.look(&mut [], false, netflix(&looks));
    assert!(screens.shown.is_empty(), "a gone TV's screen is kept");
}

#[test]
fn a_failing_look_says_no_app_keeps_the_last_and_is_said_once() {
    let (mut screens, looks) = (Screens::default(), Mutex::new(0));
    screens.look(&mut [on()], false, netflix(&looks));
    let kept = screens.shown.clone();
    let failing = |why: &'static str| {
        move |_: IpAddr, _: &Screen| -> Result<Screen, String> { Err(why.to_owned()) }
    };
    let mut said = Vec::new();
    for why in ["timed out", "timed out", "it refused to say: 403"] {
        let mut tvs = [on()];
        said.extend(screens.look(&mut tvs, false, failing(why)));
        assert_eq!(
            (tvs[0].app.clone(), &screens.shown),
            (None, &kept),
            "a failing look said an old app, or lost the last look"
        );
    }
    said.extend(screens.look(&mut [on()], false, netflix(&looks)));
    let line = |end: &str| format!("net: the TV {}'s screen {end}", tv::MAC);
    assert_eq!(
        said,
        [
            line("couldn't be looked at: timed out"),
            line("couldn't be looked at: it refused to say: 403"),
            line("is looked at again"),
        ],
        "a failing look isn't said once a cause, and again once it's looked at"
    );
}

#[test]
fn the_app_on_screen_comes_first_then_those_running_then_the_rest_by_name() {
    let mut apps = vec![
        app("1", "prime Video", false, false),
        app("2", "YouTube", true, false),
        app("3", "Netflix", true, true),
        app("4", "Apple TV", false, false),
    ];
    order(&mut apps);
    let names: Vec<&str> = apps.iter().map(|app| app.name.as_str()).collect();
    assert_eq!(names, ["Netflix", "YouTube", "Apple TV", "prime Video"]);
}

#[test]
fn the_view_says_which_app_is_on_screen_and_which_are_running() {
    let tv = device("Living Room", &["television"], &["10.0.0.90"]);
    let apps = [
        app("1", "Netflix", true, true),
        app("2", "YouTube", true, false),
        app("3", "Internet", false, false),
    ];
    let plain = Pen::plain();
    assert_eq!(
        view(&tv, &apps, &plain, Room::Unbounded),
        "Living Room\n\nAPP       NOW\nNetflix   on screen\nYouTube   running\nInternet\n"
    );
    assert_eq!(
        view(&tv, &[], &plain, Room::Unbounded),
        "Living Room\n\nnone of the apps net knows\n"
    );
}

#[test]
fn the_view_keeps_to_any_room_its_names_fit() {
    let tv = device("Living Room", &["television"], &["10.0.0.90"]);
    let apps = [
        app("1", "Tubi - Free Movies ＆ TV", true, true),
        app("2", "Spotify - Music and Podcasts", true, false),
    ];
    for cells in [28, 40, 80] {
        let text = view(&tv, &apps, &Pen::plain(), Room::Cells(cells));
        assert_eq!(
            layout::overrun(&text, Room::Cells(cells)),
            None,
            "at {cells}"
        );
    }
}

#[test]
fn the_answer_names_each_app_and_how_it_stands() {
    let tv = device("Living Room", &["television"], &["10.0.0.90"]);
    assert_eq!(
        answer(&tv, &[app("3201907018807", "Netflix", true, false)]),
        json!({
            "schema": "net.apps/1",
            "device": "mac:02:00:00:00:00:90",
            "apps": [{
                "id": "3201907018807",
                "name": "Netflix",
                "running": true,
                "on_screen": false,
            }],
        })
    );
}

#[test]
fn a_tv_that_didnt_answer_is_offered_its_wake() {
    let tv = device("Living Room", &["television"], &["10.0.0.90"]);
    let failure = unanswered(&tv, "timed out").json(false);
    assert_eq!(failure["exit"], Exit::Unavailable.code());
    assert_eq!(failure["try"], "net devices mac:02:00:00:00:00:90 wake");
}
