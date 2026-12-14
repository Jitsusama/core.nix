//! How a look at a TV's screen spends its asks and its time, with no TV
//! reached.

use std::sync::Mutex;

use super::tests::{app, its_apps, screen_of_a_tv, taken};
use super::*;

/// Time enough for any made-up TV's answers.
const AMPLE: Duration = Duration::from_secs(60);

#[test]
fn an_apps_page_saying_another_app_or_an_unsayable_name_is_no_app() {
    // The TV gives the same page at each ask, so it says no app of the
    // id asked rather than an ask to make again.
    for page in [
        r#"{"id":"2","name":"Other","running":false,"visible":false}"#,
        r#"{"id":"1","name":"xilfteN\u202e","running":false,"visible":false}"#,
        r#"{"id":"1","name":"No State"}"#,
    ] {
        assert_eq!(
            app_answered("1", Ok(page.to_owned())),
            Ok(None),
            "{page} is said as an ask to make again"
        );
    }
}

#[test]
fn a_tv_answering_no_ask_stops_being_asked_once_each_share_has_failed() {
    let ids: Vec<String> = (0..80).map(|n| n.to_string()).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let asked = Mutex::new(0);
    let sweep = found(&ids, Instant::now() + Duration::from_secs(60), |_| {
        *asked.lock().expect("held") += 1;
        thread::sleep(Duration::from_millis(100));
        Err("timed out".to_owned())
    });
    let asked = *asked.lock().expect("held");
    assert!(
        asked < ids.len() && !sweep.unasked.is_empty(),
        "a silent TV was asked after all {asked} apps, waiting out each"
    );
    assert_eq!(sweep.silence(LISTED), Some("timed out".to_owned()));
}

#[test]
fn an_ask_that_breaks_leaves_its_shares_apps_unsaid() {
    let ids = ["1", "2", "3", "4", "5", "6", "7", "8"];
    let sweep = found(&ids, Instant::now() + Duration::from_secs(60), |id| {
        assert_ne!(id, "3", "the ask broke, as the test means it to");
        Ok(Some(app(id, "An App", false, false)))
    });
    let broke = |id: &str| (id.to_owned(), "an ask broke off".to_owned());
    assert_eq!(
        (sweep.apps.len(), sweep.unsure),
        (6, vec![broke("3"), broke("4")]),
        "a share whose ask broke wasn't said as unsaid"
    );
}

#[test]
fn a_look_whose_time_has_gone_says_its_whole_bound() {
    let last = Screen {
        showing: Some(app("a", "A", true, true)),
        ..Screen::default()
    };
    let screen = looked_by(&["a", "b"], &last, Instant::now(), LOOKED, |id| {
        Ok(Some(app(id, "An App", false, false)))
    });
    assert_eq!(
        screen,
        Err("it didn't say its apps within 5 seconds".to_owned()),
        "a look past its time said a time other than its bound"
    );
}

#[test]
fn a_first_round_that_takes_the_time_keeps_the_tvs_apps_for_the_next_look() {
    let asked = Mutex::new(Vec::new());
    let last = Screen {
        showing: Some(app("a", "A", true, true)),
        running: vec!["a".to_owned()],
        installed: Some(vec!["a".to_owned(), "b".to_owned(), "c".to_owned()]),
        since_swept: 0,
    };
    let screen = looked(&["a", "b", "c"], &last, Duration::from_millis(500), |id| {
        asked.lock().expect("held").push(id);
        thread::sleep(Duration::from_millis(800));
        Ok(Some(app(id, "An App", true, false)))
    });
    assert_eq!(
        (
            screen.map(|screen| (screen.showing, screen.installed)),
            taken(&asked)
        ),
        (Ok((None, last.installed.clone())), vec!["a"]),
        "a look whose first round took its time failed, asked on, or forgot apps"
    );
}

#[test]
fn the_tvs_own_apps_are_asked_until_the_resweep_look_asks_every_one() {
    let ids = ["a", "b", "c", "d", "e"];
    let (shown, asked) = (Mutex::new("an input"), Mutex::new(Vec::new()));
    let ask = screen_of_a_tv(&shown, &asked);
    let last = Screen {
        running: vec!["b".to_owned()],
        installed: Some(its_apps()),
        since_swept: RESWEEP - 2,
        ..Screen::default()
    };
    let narrow = looked(&ids, &last, AMPLE, &ask).expect("the TV answered");
    assert_eq!(
        (narrow.since_swept, taken(&asked)),
        (RESWEEP - 1, vec!["a", "b", "c", "d"]),
        "a look short of the resweep asked after every app net knows"
    );
    let swept = looked(&ids, &narrow, AMPLE, &ask).expect("the TV answered");
    assert_eq!(
        (swept.since_swept, taken(&asked)),
        (0, ids.to_vec()),
        "the resweep look asked only the apps the TV has"
    );
}

#[test]
fn a_tv_that_said_it_has_no_app_is_swept_again() {
    let ids = ["a", "b", "c", "d", "e"];
    let (shown, asked) = (Mutex::new("an input"), Mutex::new(Vec::new()));
    let last = Screen {
        installed: Some(Vec::new()),
        ..Screen::default()
    };
    let screen = looked(&ids, &last, AMPLE, screen_of_a_tv(&shown, &asked));
    assert_eq!(
        (screen.map(|screen| screen.installed), taken(&asked)),
        (Ok(Some(its_apps())), ids.to_vec()),
        "a TV that owned to no app wasn't asked after every app net knows"
    );
}
