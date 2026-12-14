//! A TV's apps as net finds, orders and says them, with no TV reached.

use std::collections::HashSet;
use std::sync::Mutex;

use super::super::tests::device;
use super::*;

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
fn each_known_app_is_asked_after_and_those_found_kept_in_order() {
    let ids: Vec<String> = (0..10).map(|n| n.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let asked = Mutex::new(Vec::new());
    let apps = found(&ids, |id| {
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
    let apps = found(&["1", "2", "3"], |id| {
        if id == "2" {
            Err("timed out".to_owned())
        } else {
            Ok(Some(app(id, "An App", false, false)))
        }
    });
    assert_eq!(apps, Err("timed out".to_owned()));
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
