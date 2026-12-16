//! A TV's apps as net finds, orders and says them, with no TV reached.
//! Long because those three share one made-up TV and its helpers, which
//! `screen_tests.rs` borrows too; how a look spends its asks is there.

use std::collections::HashSet;
use std::io;
use std::sync::Mutex;

use serde_json::json;
use terminal_kit::layout::{self, Room};
use terminal_kit::{Exit, Pen};

use super::super::tests::device;
use super::super::unanswered;
use super::*;
use crate::sources::samsung::tests as tv;

/// Time enough for any made-up TV's answers.
const AMPLE: Duration = Duration::from_secs(60);

/// An app called `name` with the id `id`, running and on screen as given.
pub(super) fn app(id: &str, name: &str, running: bool, on_screen: bool) -> App {
    App {
        id: id.to_owned(),
        name: name.to_owned(),
        running,
        on_screen,
    }
}

/// The app the TV's answer `text` about `id` says, where `page` reads it
/// as a whole app's page of it.
pub(super) fn app_in(id: &str, text: &str) -> Option<App> {
    let said: Value = serde_json::from_str(text).ok()?;
    match page(id, &said) {
        Page::App(app) => Some(app),
        Page::NotIt | Page::Otherwise => None,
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
fn an_id_is_taken_only_where_the_house_page_takes_it_too() {
    // The one list the page's case reads too, so the two rules can't drift.
    let ids: std::collections::HashMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../../home-site/tests/app-ids.json")).expect("ids");
    for (side, taken) in [("taken", true), ("refused", false)] {
        for id in &ids[side] {
            assert_eq!(plain_id(id), taken, "{id:?} should be {side}");
        }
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
        r#"{"id":"1","name":"No State"}"#,
        r#"{"code":404,"message":"Not found error.","status":404}"#,
        long.as_str(),
        "<html>",
    ] {
        assert_eq!(app_in("1", said), None, "{said} is read as an app");
    }
}

#[test]
fn only_a_404_or_another_apps_page_says_a_tv_hasnt_an_app_and_the_rest_fail_the_ask() {
    let page = r#"{"id":"1","name":"Netflix","running":true,"visible":true}"#;
    assert_eq!(
        app_answered("1", Ok(page.to_owned())),
        Ok(Some(app("1", "Netflix", true, true))),
        "an app's page isn't its app"
    );
    assert_eq!(
        app_answered("1", Err(ureq::Error::StatusCode(404))),
        Ok(None),
        "a TV without the app fails the ask"
    );
    // A redirect, which the agent doesn't follow, comes as its page; the
    // rest are JSON but no whole app's page, the TV's own description
    // and its 404 body among them.
    for page in [
        "<html>",
        "",
        "{}",
        "[]",
        r#"{"id":1,"name":"Netflix","running":true,"visible":true}"#,
        r#"{"code":404,"message":"Not found error.","status":404}"#,
        r#"{"id":"1","name":"No State"}"#,
        r#"{"id":"1","name":"Netflix","running":"yes","visible":true}"#,
        r#"{"id":"1","running":true,"visible":true}"#,
        r#"{"id":"1","name":null,"running":true,"visible":true}"#,
        r#"{"id":"1","name":"Netflix","running":true}"#,
        r#"{"id":"uuid:0f","name":"Den TV","type":"Samsung SmartTV"}"#,
    ] {
        assert_eq!(
            app_answered("1", Ok(page.to_owned())),
            Err("it answered otherwise than a TV does".to_owned()),
            "a page that isn't the app's, {page:?}, is taken for no app"
        );
    }
    for status in [401, 403, 500, 503] {
        assert_eq!(
            app_answered("1", Err(ureq::Error::StatusCode(status))),
            Err(format!("it refused to say: {status}")),
            "a TV refusing with {status} is taken for one without the app"
        );
    }
    let cut_short = ureq::Error::Io(io::Error::from(io::ErrorKind::ConnectionReset));
    for unread in [ureq::Error::BodyExceedsLimit(LONGEST), cut_short] {
        let why = unread.to_string();
        assert_eq!(
            app_answered("1", Err(unread)),
            Err(why),
            "a page that wasn't read whole is taken for no app"
        );
    }
}

#[test]
fn each_known_app_is_asked_after_and_those_found_kept_in_order() {
    let ids: Vec<String> = (0..10).map(|n| n.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let asked = Mutex::new(Vec::new());
    let sweep = found(&ids, Instant::now() + AMPLE, |id| {
        asked.lock().expect("held").push(id.to_owned());
        // In two shares, the first holding 4 and the second 1, so they're
        // found 4 first and only the sort puts them back in order.
        Ok(["1", "4"]
            .contains(&id)
            .then(|| app(id, &format!("App {id}"), false, false)))
    });
    let names: Vec<&str> = sweep.apps.iter().map(|app| app.name.as_str()).collect();
    assert_eq!(
        (names, sweep.missing),
        (vec!["App 1", "App 4"], 8),
        "the apps found aren't in order, or the rest aren't missing"
    );
    assert_eq!(
        asked.lock().expect("held").len(),
        10,
        "not every id was asked after"
    );
}

/// An ask after `id` that the TV answers with an app, but for `2`, which
/// it doesn't answer.
fn all_but_two(id: &str) -> Result<Option<App>, String> {
    if id == "2" {
        Err("timed out".to_owned())
    } else {
        Ok(Some(app(id, "An App", false, false)))
    }
}

#[test]
fn an_ask_unanswered_leaves_its_app_unsaid_beside_those_found() {
    let sweep = found(&["1", "2", "3"], Instant::now() + AMPLE, all_but_two);
    assert_eq!(
        (
            sweep.apps.len(),
            sweep.unsaid().collect::<Vec<_>>(),
            sweep.silence(LISTED)
        ),
        (2, vec!["2"], None),
        "one app unanswered among others fails the list, or is taken for missing"
    );
    let silent = found(&["2", "2"], Instant::now() + AMPLE, all_but_two);
    assert_eq!(
        silent.silence(LISTED),
        Some("timed out".to_owned()),
        "a TV that answered nothing isn't said as not answering"
    );
}

#[test]
fn no_ask_starts_once_a_list_has_had_its_time_and_the_time_said_is_its_bound() {
    let asked = Mutex::new(0);
    let sweep = found(&["1", "2", "3"], Instant::now(), |id| {
        *asked.lock().expect("held") += 1;
        Ok(Some(app(id, "An App", false, false)))
    });
    assert_eq!(
        (
            sweep.unasked.len(),
            *asked.lock().expect("held"),
            sweep.silence(LOOKED)
        ),
        (
            3,
            0,
            Some("it didn't say its apps within 5 seconds".to_owned())
        ),
        "a list past its time still asked, or said a time other than its bound"
    );
}

#[test]
fn a_looks_rounds_of_asks_share_one_bound() {
    let ids = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let asked = Mutex::new(0);
    let slow = |_: &str| -> Result<Option<App>, String> {
        *asked.lock().expect("held") += 1;
        thread::sleep(Duration::from_millis(100));
        Ok(None)
    };
    // Its first round asks after the app on screen last, then the second
    // after its own: past its time, neither may ask.
    let last = Screen {
        showing: Some(app("a", "A", true, true)),
        running: vec!["a".to_owned()],
        installed: Some(ids.map(str::to_owned).to_vec()),
        owned: true,
        ..Screen::default()
    };
    assert_eq!(
        (
            looked(&ids, &last, Duration::ZERO, slow),
            *asked.lock().expect("held")
        ),
        (Err("it didn't say its apps within 0 seconds".to_owned()), 0),
        "a look past its time still asked"
    );
    // A first look whose asks run past its time keeps what it didn't
    // reach among the TV's apps, so the next look asks after them. Each
    // ask outlasts the bound, so only the first of each share starts; on
    // a machine too busy to start one in time, the look reached nothing
    // and says so.
    let slower = |_: &str| -> Result<Option<App>, String> {
        *asked.lock().expect("held") += 1;
        thread::sleep(Duration::from_millis(400));
        Ok(None)
    };
    let first = looked(&ids, &Screen::default(), Duration::from_millis(250), slower);
    let reached = *asked.lock().expect("held");
    assert!(reached <= AT_ONCE, "{reached} asks started past the time");
    let installed = first.map(|first| first.installed.as_ref().map(Vec::len));
    let want = if reached == 0 {
        Err("it didn't say its apps within 0 seconds".to_owned())
    } else {
        Ok(Some(ids.len() - reached))
    };
    assert_eq!(
        installed, want,
        "the apps a cut-short look didn't reach aren't asked again"
    );
}

/// A TV with the apps `a` to `d` installed and `e` not, `b` running
/// behind whichever of them `shown` says is on screen, asked through the
/// look it returns, which writes each id it's asked after to `asked`.
pub(super) fn screen_of_a_tv<'a>(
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
pub(super) fn taken(asked: &Mutex<Vec<&'static str>>) -> Vec<&'static str> {
    let mut ids = std::mem::take(&mut *asked.lock().expect("the asks were kept"));
    ids.sort_unstable();
    ids
}

/// The ids `a` to `d`, the apps the made-up TV has.
pub(super) fn its_apps() -> Vec<String> {
    ["a", "b", "c", "d"].map(str::to_owned).to_vec()
}

#[test]
fn a_screen_is_asked_of_the_last_looks_apps_first_then_of_the_tvs_own() {
    let ids = ["a", "b", "c", "d", "e"];
    let (shown, asked) = (Mutex::new("c"), Mutex::new(Vec::new()));
    let ask = screen_of_a_tv(&shown, &asked);
    let first = looked(&ids, &Screen::default(), AMPLE, &ask).expect("the TV answered");
    assert_eq!(
        (
            first.showing.as_ref().map(|app| app.id.as_str()),
            taken(&asked),
            first.installed.clone(),
            first.since_swept
        ),
        (Some("c"), ids.to_vec(), Some(its_apps()), 0),
        "a first look doesn't ask after every app net knows, keeping those it has"
    );
    assert_eq!(first.running, ["b", "c"], "the apps behind aren't kept");
    let second = looked(&ids, &first, AMPLE, &ask).expect("the TV answered");
    assert_eq!(
        (
            second.showing.as_ref().map(|app| app.id.as_str()),
            taken(&asked)
        ),
        (Some("c"), vec!["b", "c"]),
        "a look while the same app is on screen asks more than the last look's apps"
    );
    // The apps it doesn't ask, `a` and `d`, it answered as apps at the look before.
    assert_eq!(
        second.has,
        its_apps(),
        "a look while the same app is on screen lost what the last look answered"
    );
    *shown.lock().expect("the screen was kept") = "d";
    let third = looked(&ids, &second, AMPLE, &ask).expect("the TV answered");
    assert_eq!(
        (
            third.showing.as_ref().map(|app| app.id.as_str()),
            taken(&asked),
            third.running.clone()
        ),
        (
            Some("d"),
            vec!["a", "b", "c", "d"],
            vec!["b".to_owned(), "d".to_owned()]
        ),
        "an app new to the screen isn't found by the last look's apps, then the TV's others"
    );
}

#[test]
fn the_app_on_screen_at_the_last_look_is_asked_first_though_it_wasnt_running() {
    let ids = ["a", "b", "c", "d"];
    let (shown, asked) = (Mutex::new("c"), Mutex::new(Vec::new()));
    let last = Screen {
        showing: Some(app("c", "C", false, true)),
        installed: Some(its_apps()),
        // Each answered as an app, so no ask is held to make again.
        has: its_apps(),
        owned: true,
        ..Screen::default()
    };
    let screen = looked(&ids, &last, AMPLE, screen_of_a_tv(&shown, &asked));
    assert_eq!(
        (
            screen.map(|screen| screen.showing.map(|app| app.id)),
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
        running: vec!["b".to_owned()],
        installed: Some(its_apps()),
        has: its_apps(),
        owned: true,
        ..Screen::default()
    };
    assert_eq!(
        (first.clone(), taken(&asked)),
        (Ok(want.clone()), ids.to_vec()),
        "a screen on an input is said to show an app"
    );
    let next = looked(&ids, &want, AMPLE, &ask);
    assert_eq!(
        (next, taken(&asked)),
        (
            Ok(Screen {
                since_swept: 1,
                ..want
            }),
            vec!["a", "b", "c", "d"]
        ),
        "a minute on an input asks after more than the apps the TV has, or one twice"
    );
}

#[test]
fn every_app_is_asked_after_again_once_the_tvs_own_have_stood_an_hour() {
    let ids = ["a", "b", "c", "d", "e"];
    let (shown, asked) = (Mutex::new("an input"), Mutex::new(Vec::new()));
    // The TV owned to one app just after it woke.
    let last = Screen {
        installed: Some(vec!["a".to_owned()]),
        since_swept: RESWEEP,
        ..Screen::default()
    };
    let screen = looked(&ids, &last, AMPLE, screen_of_a_tv(&shown, &asked));
    assert_eq!(
        (
            screen.map(|screen| (screen.installed, screen.since_swept)),
            taken(&asked)
        ),
        (Ok((Some(its_apps()), 0)), ids.to_vec()),
        "an hour's look doesn't ask after every app net knows again"
    );
}

#[test]
fn an_app_unsaid_at_the_first_look_is_asked_again_and_found() {
    let ids = ["a", "b", "c", "d", "e"];
    let (shown, asked) = (Mutex::new("an input"), Mutex::new(Vec::new()));
    let tv = screen_of_a_tv(&shown, &asked);
    let slow_c = |id: &'static str| {
        if id == "c" {
            Err("it broke off".to_owned())
        } else {
            tv(id)
        }
    };
    let first = looked(&ids, &Screen::default(), AMPLE, slow_c).expect("the TV answered");
    assert_eq!(
        first.installed,
        Some(its_apps()),
        "an app net didn't learn either way of is taken for one the TV hasn't"
    );
    *shown.lock().expect("the screen was kept") = "c";
    let next = looked(&ids, &first, AMPLE, &tv).expect("the TV answered");
    assert_eq!(
        next.showing.map(|app| app.id),
        Some("c".to_owned()),
        "an app unsaid at the first look isn't found on screen after"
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
        apps: Vec::new(),
    }
}

/// The contract's TV answering on.
pub(super) fn on() -> samsung::Asked {
    tv_asked(samsung::Reply::Page(tv::answer()), tv::ADDRESS)
}

/// A look that finds Netflix on screen, counting itself in `looks`.
fn netflix(looks: &Mutex<usize>) -> impl Fn(IpAddr, &Screen) -> Result<Screen, String> + '_ {
    move |_: IpAddr, _: &Screen| {
        *looks.lock().expect("held") += 1;
        Ok(Screen {
            showing: Some(app("3201907018807", "Netflix", true, true)),
            running: vec!["3201907018807".to_owned()],
            installed: Some(vec!["3201907018807".to_owned()]),
            has: vec!["3201907018807".to_owned()],
            owned: true,
            ..Screen::default()
        })
    }
}

#[test]
fn each_look_starts_from_the_last_that_answered() {
    let lasts = Mutex::new(Vec::new());
    let screen = |showing: &str| Screen {
        showing: Some(app(showing, showing, true, true)),
        ..Screen::default()
    };
    let mut screens = Screens::default();
    for answer in [Ok("a"), Ok("b"), Err("timed out"), Ok("c")] {
        screens.look(&mut [on()], false, |address: IpAddr, last: &Screen| {
            let showing = last.showing.as_ref().map(|app| app.id.clone());
            lasts.lock().expect("held").push((address, showing));
            answer.map(screen).map_err(str::to_owned)
        });
    }
    let home: IpAddr = tv::ADDRESS.parse().expect("an address");
    let shown = |id: &str| (home, Some(id.to_owned()));
    assert_eq!(
        *lasts.lock().expect("held"),
        [(home, None), shown("a"), shown("b"), shown("b")],
        "a look doesn't start from the last that answered, or asks elsewhere"
    );
}

#[test]
fn a_tv_that_fails_again_after_it_slept_is_said_again() {
    let mut screens = Screens::default();
    let failing = |_: IpAddr, _: &Screen| -> Result<Screen, String> { Err("timed out".to_owned()) };
    let asleep = tv_asked(samsung::Reply::Silent("timed out".into()), tv::ADDRESS);
    let mut said = screens.look(&mut [on()], false, failing);
    said.extend(screens.look(&mut [asleep], false, failing));
    said.extend(screens.look(&mut [on()], false, failing));
    let line = format!(
        "net: the TV {}'s screen couldn't be looked at: timed out",
        tv::MAC
    );
    assert_eq!(
        said,
        [line.clone(), line],
        "a TV failing as before once it's back isn't said again"
    );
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
    let names: Vec<&str> = tvs[0].apps.iter().map(|app| app.name.as_str()).collect();
    assert_eq!(names, ["Netflix"], "its apps weren't named");
}

#[test]
fn a_tvs_apps_are_those_its_look_answered_as_apps_and_not_its_asks_held() {
    let (mut screens, mut tvs) = (Screens::default(), [on()]);
    // Netflix's ask is held to make again; YouTube answered as an app.
    let ids = ["3201907018807", "111299001912"].map(str::to_owned);
    let held = Screen {
        installed: Some(ids.to_vec()),
        has: ids[1..].to_vec(),
        ..Screen::default()
    };
    screens.look(&mut tvs, false, |_, _| Ok(held.clone()));
    let names: Vec<&str> = tvs[0].apps.iter().map(|app| app.name.as_str()).collect();
    assert_eq!(names, ["YouTube"], "an unheard ask was named");
}

#[test]
fn an_apps_name_is_the_one_apps_txt_gives_and_an_unnamed_id_is_left_out() {
    let ids = ["111299001912", "99", "11101200001"].map(str::to_owned);
    let said: Vec<_> = named(&ids)
        .into_iter()
        .map(|app| (app.id, app.name))
        .collect();
    let pair = |id: &str, name: &str| (id.to_owned(), name.to_owned());
    assert_eq!(
        said,
        [
            pair("111299001912", "YouTube"),
            pair("11101200001", "Netflix")
        ],
        "apps weren't named from apps.txt in order, or an unnamed id was kept"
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
                tvs[0].apps.is_empty(),
                screens.shown.len()
            ),
            (1, None, true, 0),
            "a TV {how} was looked at, or kept its last look or that look's apps"
        );
    }
}

#[test]
fn the_app_on_a_tvs_screen_reaches_the_record_by_its_id_and_name_and_none_is_left_out() {
    let tv = |app| crate::model::Television {
        power: Some("on".to_owned()),
        answering: true,
        app,
        apps: Vec::new(),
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
fn a_failing_look_says_no_app_on_screen_keeps_its_apps_and_the_last_and_is_said_once() {
    let (mut screens, looks) = (Screens::default(), Mutex::new(0));
    screens.look(&mut [on()], false, netflix(&looks));
    let kept = screens.shown.clone();
    let failing = |why: &'static str| {
        move |_: IpAddr, _: &Screen| -> Result<Screen, String> { Err(why.to_owned()) }
    };
    let mut said = Vec::new();
    for (failed, why) in (1..).zip(["timed out", "timed out", "it refused to say: 403"]) {
        let mut tvs = [on()];
        said.extend(screens.look(&mut tvs, false, failing(why)));
        // The failed look counts toward the hourly sweep, and is all
        // that changes of the last; the TV still has the apps it found.
        let mut counted = kept.clone();
        for last in counted.values_mut() {
            last.since_swept += failed;
        }
        let names: Vec<&str> = tvs[0].apps.iter().map(|app| app.name.as_str()).collect();
        assert_eq!(
            (tvs[0].app.clone(), names, &screens.shown),
            (None, vec!["Netflix"], &counted),
            "a failing look said an old app, lost its apps or the last, or wasn't counted"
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

// A failing look keeps only the apps the last look answered as apps, not
// its asks held to make again, and only through five looks, whatever
// reason each gives, and none from the sixth on; a look that answers
// again starts the count afresh.
#[test]
fn a_failing_look_keeps_the_apps_answered_and_those_only_a_few_looks() {
    let mut screens = Screens::default();
    // Netflix's ask is held to make again; YouTube answered as an app.
    let ids = ["3201907018807", "111299001912"].map(str::to_owned);
    let held = Screen {
        installed: Some(ids.to_vec()),
        has: ids[1..].to_vec(),
        owned: true,
        ..Screen::default()
    };
    let mut apps = |answer: Result<(), &str>| {
        let mut tvs = [on()];
        let look = |_: IpAddr, _: &Screen| answer.map(|()| held.clone()).map_err(str::to_owned);
        screens.look(&mut tvs, false, look);
        let names: Vec<String> = tvs[0].apps.iter().map(|app| app.name.clone()).collect();
        names.join(" ")
    };
    let (mut said, mut wanted) = (vec![apps(Ok(()))], vec!["YouTube"]);
    let reasons = ["timed out", "it refused to say: 403"];
    for why in reasons.into_iter().cycle().take(5) {
        said.push(apps(Err(why)));
        wanted.push("YouTube");
    }
    said.extend([
        apps(Err("timed out")),
        apps(Err("it refused to say: 500")),
        apps(Ok(())),
        apps(Err("timed out")),
    ]);
    wanted.extend(["", "", "YouTube", "YouTube"]);
    assert_eq!(
        said, wanted,
        "a failing look named a held ask, kept the apps past five looks or a changed \
         reason, or a look answering didn't start the count afresh"
    );
}

// The look that drops a TV's apps says so once, and forgets which it
// answered, so the next look to answer asks after each again rather than
// serving the list Home has just said isn't known.
#[test]
fn the_look_that_drops_a_tvs_apps_says_so_once_and_forgets_what_they_answered() {
    let (mut screens, looks) = (Screens::default(), Mutex::new(0));
    screens.look(&mut [on()], false, netflix(&looks));
    let failing = |_: IpAddr, _: &Screen| -> Result<Screen, String> { Err("timed out".to_owned()) };
    let said: Vec<String> = (0..7)
        .flat_map(|_| screens.look(&mut [on()], false, failing))
        .collect();
    let line = |end: &str| format!("net: the TV {}'s {end}", tv::MAC);
    assert_eq!(
        said,
        [
            line("screen couldn't be looked at: timed out"),
            line("apps aren't known after 5 failed looks in a row, until a look answers"),
        ],
        "the drop wasn't said, or was said more than once"
    );
    assert!(
        !screens.shown.is_empty() && screens.shown.values().all(|screen| screen.has.is_empty()),
        "the dropped apps were still held as answered: {:?}",
        screens.shown
    );
}

#[test]
fn a_failed_look_at_a_tv_owning_to_no_app_spends_none_of_its_sweeps_but_leftovers_count() {
    // Saying it has none, its count is when it's next swept; holding
    // only a cut-short sweep's asks to make again, its count is when
    // every app is asked again, which failing asks mustn't put off,
    // save a look at a doubling, which would spend that sweep.
    let leftover = || vec!["a".to_owned()];
    for (installed, since, count) in [(Vec::new(), 3, 3), (leftover(), 3, 3), (leftover(), 4, 5)] {
        let mut screens = Screens::default();
        let none = |_: IpAddr, _: &Screen| -> Result<Screen, String> {
            Ok(Screen {
                installed: Some(installed.clone()),
                since_swept: since,
                ..Screen::default()
            })
        };
        screens.look(&mut [on()], false, none);
        let failing =
            |_: IpAddr, _: &Screen| -> Result<Screen, String> { Err("timed out".to_owned()) };
        screens.look(&mut [on()], false, failing);
        // Counted at 3, the look at 4 would be spent, and the TV not
        // swept again until 8.
        assert_eq!(
            screens
                .shown
                .values()
                .map(|last| last.since_swept)
                .collect::<Vec<_>>(),
            [count],
            "a failed look at a TV holding {installed:?} at {since} was counted otherwise"
        );
    }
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
        view(&tv, &apps, 0, &plain, Room::Unbounded),
        "Living Room\n\nAPP       NOW\nNetflix   on screen\nYouTube   running\nInternet\n"
    );
    assert_eq!(
        view(&tv, &[], 0, &plain, Room::Unbounded),
        "Living Room\n\nnone of the apps net knows\n"
    );
    assert_eq!(
        view(&tv, &apps[..1], 2, &plain, Room::Unbounded),
        "Living Room\n\nAPP      NOW\nNetflix  on screen\n\n\
         net didn't learn either way of 2 of the ids it knows\n",
        "the ids net didn't learn either way of aren't told apart from those the TV hasn't"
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
        let text = view(&tv, &apps, 0, &Pen::plain(), Room::Cells(cells));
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
        answer(&tv, &[app("3201907018807", "Netflix", true, false)], 3),
        json!({
            "schema": "net.apps/1",
            "device": "mac:02:00:00:00:00:90",
            "apps": [{
                "id": "3201907018807",
                "name": "Netflix",
                "running": true,
                "on_screen": false,
            }],
            "unsaid": 3,
        })
    );
}

#[test]
fn a_tv_that_didnt_answer_is_offered_its_wake() {
    let tv = device("Living Room", &["television"], &["10.0.0.90"]);
    let failure = unanswered(&tv, "timed out").json(false);
    assert_eq!(failure["exit"], Exit::Unavailable.code());
    assert_eq!(failure["try"], "home devices mac:02:00:00:00:00:90 wake");
}
