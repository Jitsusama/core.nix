//! How a look at a TV's screen spends its asks and its time, with no TV
//! reached.

use std::sync::Mutex;

use super::tests::{app, its_apps, on, screen_of_a_tv, taken};
use super::*;

/// Time enough for any made-up TV's answers.
const AMPLE: Duration = Duration::from_secs(60);

/// The ids `names`, as a screen holds them.
fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn an_apps_page_saying_another_app_or_an_unsayable_name_is_no_app() {
    // The TV gives the same page at each ask, so it says no app of the
    // id asked rather than an ask to make again.
    for page in [
        r#"{"id":"2","name":"Other","running":false,"visible":false}"#,
        r#"{"id":"1","name":"xilfteN\u202e","running":false,"visible":false}"#,
        r#"{"id":"1","name":"  ","running":true,"visible":true}"#,
    ] {
        assert_eq!(
            app_answered("1", Ok(page.to_owned())),
            Ok(None),
            "{page} is said as an ask to make again"
        );
    }
}

#[test]
fn a_round_asks_on_unless_every_share_failed_with_nothing_answered() {
    let ids = ["a", "b"];
    for (answered, failed, asks) in [(true, 4, 2), (false, 3, 2), (false, 4, 0)] {
        let hearing = Hearing {
            answered: AtomicBool::new(answered),
            failed: AtomicUsize::new(failed),
            shares: 4,
        };
        let asked = Mutex::new(0);
        let ask = |id: &'static str| -> Result<Option<App>, String> {
            *asked.lock().expect("held") += 1;
            Ok(Some(app(id, "An App", false, false)))
        };
        let sweep = asked_in_turn(&ids, Instant::now() + AMPLE, &hearing, &ask);
        assert_eq!(
            (*asked.lock().expect("held"), sweep.unasked.len()),
            (asks, ids.len() - asks),
            "answered {answered}, {failed} of 4 shares failed, asked otherwise"
        );
    }
}

#[test]
fn an_app_on_screen_whose_first_ask_failed_is_asked_again_in_the_same_look() {
    let (asked, a_failed) = (Mutex::new(Vec::new()), Mutex::new(false));
    let last = Screen {
        showing: Some(app("a", "A", true, true)),
        running: vec!["a".to_owned(), "b".to_owned()],
        installed: Some(its_apps()),
        owned: true,
        ..Screen::default()
    };
    let screen = looked(&["a", "b", "c", "d"], &last, AMPLE, |id| {
        asked.lock().expect("held").push(id);
        if id == "a" && !std::mem::replace(&mut *a_failed.lock().expect("held"), true) {
            return Err("an ask broke off".to_owned());
        }
        Ok(Some(app(
            id,
            &id.to_uppercase(),
            id == "a" || id == "b",
            id == "a",
        )))
    });
    assert_eq!(
        (
            screen.map(|screen| screen.showing.map(|app| app.id)),
            taken(&asked)
        ),
        (Ok(Some("a".to_owned())), vec!["a", "a", "b", "c", "d"]),
        "an app on screen whose ask was dropped read as an input for the minute"
    );
}

#[test]
fn an_app_that_fails_beside_others_answering_stays_among_the_tvs_own() {
    let asked = Mutex::new(Vec::new());
    let last = Screen {
        installed: Some(its_apps()),
        has: its_apps(),
        owned: true,
        ..Screen::default()
    };
    let screen = looked(&["a", "b", "c", "d"], &last, AMPLE, |id| {
        asked.lock().expect("held").push(id);
        if id == "a" {
            return Err("timed out".to_owned());
        }
        Ok(Some(app(id, &id.to_uppercase(), false, false)))
    });
    // `a` answered as an app at the look before, so it's still the TV's.
    assert_eq!(
        (
            screen.map(|screen| (screen.installed, screen.has)),
            taken(&asked)
        ),
        (Ok((Some(its_apps()), its_apps())), vec!["a", "b", "c", "d"]),
        "one app failing among answers failed the look or dropped the app"
    );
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
    // Each share takes every fourth id, so the one that broke at 3 held 7.
    assert_eq!(
        (sweep.apps.len(), sweep.unsure),
        (6, vec![broke("3"), broke("7")]),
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
        owned: true,
        ..Screen::default()
    };
    // The first ask starts well within the bound and answers only once
    // it has passed, so the second round finds no time left. Two
    // seconds is the margin for a builder slow to start that first
    // ask: one starved past it leaves `a` unasked and fails here.
    let within = Duration::from_secs(2);
    let by = Instant::now() + within;
    let screen = looked_by(&["a", "b", "c"], &last, by, within, |id| {
        asked.lock().expect("held").push(id);
        let left = by.saturating_duration_since(Instant::now());
        thread::sleep(left + Duration::from_millis(1));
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

#[test]
fn a_doubling_sweep_starts_the_hour_over_only_where_it_finds_apps() {
    let ids = ["a", "b", "c", "d", "e"];
    let last = Screen {
        installed: Some(Vec::new()),
        since_swept: 3,
        ..Screen::default()
    };
    let (shown, asked) = (Mutex::new("an input"), Mutex::new(Vec::new()));
    let found = looked(&ids, &last, AMPLE, screen_of_a_tv(&shown, &asked));
    // Only `a` answers with no app; the rest leave asks to make again.
    let unsure = looked(&ids, &last, AMPLE, |id| match id {
        "a" => Ok(None),
        _ => Err("an ask broke off".to_owned()),
    })
    .expect("an answer came");
    // The next look's asks, made again, each say the TV hasn't it: no
    // app it owned to went, so the hour runs on.
    let answered = looked(&ids, &unsure, AMPLE, |_| Ok(None));
    assert_eq!(
        (
            found.map(|screen| screen.since_swept),
            unsure.since_swept,
            answered.map(|screen| (screen.installed, screen.since_swept))
        ),
        (Ok(0), 4, Ok((Some(Vec::new()), 5))),
        "a doubling sweep that found apps didn't start the hour, or one that found none did, \
         or its asks answered at the next look did"
    );
    assert_eq!(
        unsure.installed,
        Some(["b", "c", "d", "e"].map(str::to_owned).into()),
        "a doubling sweep's failed asks weren't held to make again"
    );
}

#[test]
fn a_doubling_look_that_finds_an_app_holds_what_it_didnt_hear_in_the_tvs_order() {
    // Held `h` is asked first and found; `a` is found too, `b` fails
    // and `c` is said not to be there, so `b` is held, in the TV's
    // order, and is asked again at the next look.
    let ids = ["a", "b", "c", "h"];
    let asked = Mutex::new(Vec::new());
    let ask = |id: &'static str| -> Result<Option<App>, String> {
        asked.lock().expect("held").push(id);
        match id {
            "b" => Err("timed out".to_owned()),
            "c" => Ok(None),
            _ => Ok(Some(app(id, "An App", false, false))),
        }
    };
    let last = Screen {
        installed: Some(vec!["h".to_owned()]),
        ..Screen::default()
    };
    let found = looked(&ids, &last, AMPLE, ask).expect("the TV answered");
    taken(&asked);
    let next = looked(&ids, &found, AMPLE, ask).expect("the TV answered");
    assert_eq!(
        (found.installed.clone(), found.since_swept, taken(&asked)),
        (
            Some(["a", "b", "h"].map(str::to_owned).into()),
            1,
            vec!["a", "b", "h"]
        ),
        "a doubling look that found apps dropped a failed ask, held them out of the TV's \
         order, started the hour though one went unheard, or didn't ask it again"
    );
    assert!(
        found.owned && next.owned,
        "a TV owning to apps wasn't taken to, so its next look swept every app"
    );
    // `b` only timed out, at each look, so it's held to ask again and
    // never said to be an app the TV has.
    assert_eq!(
        (found.has, next.has),
        (
            ["a", "h"].map(str::to_owned).into(),
            ["a", "h"].map(str::to_owned).into()
        ),
        "an ask held to make again was said to be an app the TV has"
    );
}

#[test]
fn a_doubling_look_that_finds_no_app_still_holds_a_failed_ask() {
    // Held `h` and `a` are said not to be there and `b` fails: `b` is
    // held to ask again, though the TV didn't hold it before.
    let ids = ["a", "b", "h"];
    let ask = |id: &'static str| -> Result<Option<App>, String> {
        match id {
            "b" => Err("timed out".to_owned()),
            _ => Ok(None),
        }
    };
    let last = Screen {
        installed: Some(vec!["h".to_owned()]),
        ..Screen::default()
    };
    let found = looked(&ids, &last, AMPLE, ask).expect("the TV answered");
    assert_eq!(
        (found.installed, found.since_swept),
        (Some(vec!["b".to_owned()]), 1),
        "a doubling look finding no app dropped its failed ask, or started the hour"
    );
}

/// The looks, of `looks` from `last`, at which a TV saying it hasn't
/// any app asked after was asked anything.
fn sweeps_of_a_tv_with_none(last: Screen, looks: u32) -> Vec<u32> {
    let ids = ["a", "b", "c", "d", "e"];
    let asked = Mutex::new(Vec::new());
    let none = |id: &'static str| -> Result<Option<App>, String> {
        asked.lock().expect("held").push(id);
        Ok(None)
    };
    let (mut last, mut sweeps) = (last, Vec::new());
    for look in 1..=looks {
        last = looked(&ids, &last, AMPLE, none).expect("nothing failed");
        if !taken(&asked).is_empty() {
            sweeps.push(look);
        }
    }
    sweeps
}

#[test]
fn a_tv_that_keeps_saying_it_has_no_app_is_swept_at_gaps_that_double_each_hour() {
    let last = Screen {
        installed: Some(Vec::new()),
        ..Screen::default()
    };
    assert_eq!(
        sweeps_of_a_tv_with_none(last, 125),
        [
            1, 2, 4, 8, 16, 32, 60, 61, 62, 64, 68, 76, 92, 120, 121, 122, 124
        ],
        "a TV owning to no app wasn't swept at gaps that double, starting over hourly"
    );
}

#[test]
fn a_tv_whose_own_apps_all_go_is_swept_from_the_next_look() {
    let last = Screen {
        installed: Some(its_apps()),
        since_swept: 40,
        owned: true,
        ..Screen::default()
    };
    assert_eq!(
        sweeps_of_a_tv_with_none(last, 5),
        [1, 2, 3, 5],
        "a TV that stopped owning to its apps mid-hour waited out the old count"
    );
}

#[test]
fn a_tv_owning_apps_owns_them_through_asks_left_to_make_again() {
    let ids = ["a", "b", "c", "d", "e"];
    let (shown, asked) = (Mutex::new("a"), Mutex::new(Vec::new()));
    let last = Screen {
        installed: Some(its_apps()),
        since_swept: 39,
        ..Screen::default()
    };
    // Watched on `a`, the look owns to the TV's apps itself.
    let watched =
        looked(&ids, &last, AMPLE, screen_of_a_tv(&shown, &asked)).expect("the TV answered");
    // Then its apps go, but `a`'s ask breaks off at each round, so `a` is
    // left to ask again; then `a` goes too.
    let going = looked(&ids, &watched, AMPLE, |id| match id {
        "a" => Err("an ask broke off".to_owned()),
        _ => Ok(None),
    })
    .expect("an answer came");
    let gone = looked(&ids, &going, AMPLE, |_| Ok(None)).expect("an answer came");
    assert_eq!(
        (
            (watched.owned, watched.since_swept),
            (going.owned, going.installed.clone()),
            (gone.installed, gone.since_swept)
        ),
        (
            (true, 40),
            (true, Some(vec!["a".to_owned()])),
            (Some(Vec::new()), 0)
        ),
        "a TV watched on an app stopped owning to its apps as they went a look at a time, \
         so their going waited out the old count"
    );
    // Each app it answered once leaves its list once the TV says it hasn't it, and `a`, whose
    // ask broke off, stays until then.
    assert_eq!(
        [watched.has, going.has, gone.has],
        [owned(&["a", "b", "c", "d"]), owned(&["a"]), Vec::new()],
        "an app the TV said it hasn't stayed among those it answered as apps"
    );
}

// A TV woken straight into an app, its first sweep cut short, has asks held to make again
// while that app holds its screen: they're made in what's left of each look, or Home would
// list only the few apps that answered in time for the whole of the viewing. One the TV
// then says it hasn't leaves its own.
#[test]
fn a_tv_watched_on_one_app_makes_the_asks_a_cut_short_sweep_left() {
    let ids = ["a", "b", "c", "d", "e"];
    let asked = Mutex::new(Vec::new());
    let last = Screen {
        showing: Some(app("c", "C", true, true)),
        running: vec!["c".to_owned()],
        installed: Some(its_apps()),
        has: vec!["a".to_owned(), "c".to_owned()],
        since_swept: 3,
        owned: true,
    };
    let watched = looked(&ids, &last, AMPLE, |id| {
        asked.lock().expect("the asks were kept").push(id);
        let on = id == "c";
        Ok((id != "d").then(|| app(id, &id.to_uppercase(), on, on)))
    })
    .expect("the TV answered");
    assert_eq!(
        (
            taken(&asked),
            watched.showing.as_ref().map(|app| app.id.as_str()),
            watched.installed.clone(),
            watched.has.clone(),
            watched.since_swept
        ),
        (
            vec!["b", "c", "d"],
            Some("c"),
            Some(owned(&["a", "b", "c"])),
            owned(&["a", "b", "c"]),
            4
        ),
        "a look on the same app left the asks held, or kept an app the TV said it hasn't"
    );
    let again = looked(&ids, &watched, AMPLE, |id| {
        asked.lock().expect("the asks were kept").push(id);
        Ok(Some(app(id, &id.to_uppercase(), id == "c", id == "c")))
    })
    .expect("the TV answered");
    assert_eq!(
        (taken(&asked), again.has),
        (vec!["c"], owned(&["a", "b", "c"])),
        "with no ask held, a look on the same app asked more than its own"
    );
}

#[test]
fn a_tv_whose_leftover_asks_keep_failing_is_swept_at_doubling_gaps_and_the_hour() {
    // A sweep just after a wake heard no app, and left `x` unsaid; `x`
    // then fails at every ask, while the TV answers every other.
    let ids = ["a", "b", "x", "d", "e"];
    let asked = Mutex::new(Vec::new());
    let ask = |id: &'static str| -> Result<Option<App>, String> {
        asked.lock().expect("held").push(id);
        if id == "x" {
            return Err("it refused to say: 500".to_owned());
        }
        Ok(None)
    };
    let mut screens = Screens::default();
    screens.look(&mut [on()], false, |_, _| {
        Ok(Screen {
            installed: Some(vec!["x".to_owned()]),
            ..Screen::default()
        })
    });
    let mut swept = Vec::new();
    for minute in 1..=RESWEEP {
        screens.look(&mut [on()], false, |_, last| looked(&ids, last, AMPLE, ask));
        if taken(&asked).len() == ids.len() {
            swept.push(minute);
        }
    }
    assert_eq!(
        swept,
        [1, 2, 4, 8, 16, 32, RESWEEP],
        "a TV asked only after a leftover that keeps failing wasn't swept whole at the \
         doubling gaps and the hour"
    );
}

#[test]
fn a_look_failing_whole_at_a_doubling_spends_none_of_its_sweeps() {
    // As above, but the TV is silent the whole of minute 4, a doubling:
    // that look fails, and the next minute sweeps whole rather than
    // waiting for 8.
    let ids = ["a", "b", "x", "d", "e"];
    let asked = Mutex::new(Vec::new());
    let silent = AtomicBool::new(false);
    let ask = |id: &'static str| -> Result<Option<App>, String> {
        asked.lock().expect("held").push(id);
        if id == "x" || silent.load(Ordering::Relaxed) {
            return Err("timed out".to_owned());
        }
        Ok(None)
    };
    let mut screens = Screens::default();
    screens.look(&mut [on()], false, |_, _| {
        Ok(Screen {
            installed: Some(vec!["x".to_owned()]),
            ..Screen::default()
        })
    });
    let mut swept = Vec::new();
    for minute in 1..=RESWEEP + 3 {
        // How many asks a silent minute starts depends on which share
        // fails first, so it's held to what follows it, not counted.
        let silent_now = (4..=6).contains(&minute);
        silent.store(silent_now, Ordering::Relaxed);
        screens.look(&mut [on()], false, |_, last| looked(&ids, last, AMPLE, ask));
        if taken(&asked).len() == ids.len() && !silent_now {
            swept.push(minute);
        }
    }
    // Three silent minutes at a doubling neither spend that sweep nor move
    // the count, so the next minute sweeps whole and the doublings run on
    // from there.
    assert_eq!(
        swept,
        [1, 2, 7, 11, 19, 35, RESWEEP + 3],
        "looks failing whole at a doubling spent that sweep"
    );
}

#[test]
fn a_slow_tv_carries_a_cut_short_sweep_on_at_the_next_doubling() {
    // A TV so slow each share starts one ask before the bound: the first
    // sweep reaches a to d and holds e to l, each doubling sweep after
    // asks what's held first, and those it said it hasn't aren't held
    // again, so three looks ask every app once. The third finds `k`, so
    // the TV is awake: what it left unasked is held, as it may have said
    // it hasn't them just as it woke, and the hour doesn't start.
    let ids = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
    let asked = Mutex::new(Vec::new());
    // Each ask answers only once the look's bound has passed. Two seconds
    // is the margin for a builder slow to start a share's first ask: one
    // starved past it leaves that share's id unasked and fails here.
    let within = Duration::from_secs(2);
    let bound = Mutex::new(Instant::now());
    let ask = |id: &'static str| -> Result<Option<App>, String> {
        asked.lock().expect("held").push(id);
        let by = *bound.lock().expect("held");
        thread::sleep(by.saturating_duration_since(Instant::now()) + Duration::from_millis(1));
        Ok((id == "k").then(|| app(id, "K", false, false)))
    };
    let look = |last: &Screen| {
        let by = Instant::now() + within;
        *bound.lock().expect("held") = by;
        looked_by(&ids, last, by, within, ask).expect("the TV answered")
    };
    let first = look(&Screen::default());
    let first_asked = taken(&asked);
    let second = look(&first);
    let second_asked = taken(&asked);
    let third = look(&second);
    assert_eq!(
        [first_asked, second_asked, taken(&asked)],
        [
            ["a", "b", "c", "d"],
            ["e", "f", "g", "h"],
            ["i", "j", "k", "l"]
        ],
        "a doubling sweep didn't ask what no look had reached first"
    );
    let held = |screen: &Screen| screen.installed.clone().unwrap_or_default();
    let awake = ["a", "b", "c", "d", "e", "f", "g", "h", "k"];
    assert_eq!(
        (held(&second), held(&third), third.since_swept, third.owned),
        (
            ["i", "j", "k", "l"].map(str::to_owned).into(),
            awake.map(str::to_owned).into(),
            2,
            true
        ),
        "apps the TV said it hasn't were held while it found none, those left unasked once \
         it found one weren't, or that look started the hour"
    );
    assert_eq!(
        [first.has, second.has, third.has],
        [Vec::new(), Vec::new(), vec!["k".to_owned()]],
        "an ask held to make again was listed as an app"
    );
}

#[test]
fn an_id_asked_again_is_said_by_its_second_answer_alone() {
    let a_failed = Mutex::new(false);
    let last = Screen {
        running: vec!["a".to_owned()],
        installed: Some(its_apps()),
        ..Screen::default()
    };
    let screen = looked(&["a", "b"], &last, AMPLE, |id| {
        if id == "a" && !std::mem::replace(&mut *a_failed.lock().expect("held"), true) {
            return Err("an ask broke off".to_owned());
        }
        Ok((id == "b").then(|| app(id, "B", false, false)))
    });
    assert_eq!(
        screen.map(|screen| screen.installed),
        Ok(Some(vec!["b".to_owned()])),
        "an app the second round heard the TV hasn't was kept as unsaid"
    );
}

#[test]
fn one_answer_among_failures_keeps_every_share_asking() {
    let asked = Mutex::new(Vec::new());
    let ask = |id: &'static str| -> Result<Option<App>, String> {
        asked.lock().expect("held").push(id);
        if id.ends_with('1') {
            return Err("timed out".to_owned());
        }
        Ok(Some(app(id, "An App", false, false)))
    };
    // Driven share by share on one hearing, each share's first ask
    // failing and its second answering.
    let hearing = Hearing {
        answered: AtomicBool::new(false),
        failed: AtomicUsize::new(0),
        shares: 4,
    };
    let by = Instant::now() + AMPLE;
    let shares = [["a1", "a2"], ["b1", "b2"], ["c1", "c2"], ["d1", "d2"]];
    for share in &shares {
        asked_in_turn(share, by, &hearing, &ask);
    }
    assert_eq!(
        taken(&asked).len(),
        8,
        "a TV answering between failures was taken for a silent one"
    );
    // A share failing at every ask counts once, so the others still ask.
    let lone = Hearing {
        answered: AtomicBool::new(false),
        failed: AtomicUsize::new(0),
        shares: 4,
    };
    asked_in_turn(&["e1", "f1", "g1", "h1", "i1"], by, &lone, &ask);
    assert_eq!(
        taken(&asked).len(),
        5,
        "one share's failures were counted as every share's"
    );
}

/// A TV that answered `a` to `d` as its apps, at `since` looks since its
/// hourly one, its screen on `showing` if any.
fn answered_all(since: u32, showing: Option<&str>) -> Screen {
    Screen {
        showing: showing.map(|id| app(id, &id.to_uppercase(), true, true)),
        running: showing.map(str::to_owned).into_iter().collect(),
        installed: Some(its_apps()),
        has: its_apps(),
        since_swept: since,
        owned: true,
    }
}

// An app the TV refuses with a 403 it may give at each ask, as for one it
// no longer has, leaves the list at once; one met with a 500, which may
// mean later, stays. Both stay among those it may have, asked again, so
// the refused one is back the look it answers.
#[test]
fn an_app_refused_for_good_leaves_the_list_until_it_answers_again() {
    let ids = ["a", "b", "c", "d", "e"];
    let refusing = Mutex::new(true);
    let ask = |id: &str| match id {
        "b" if *refusing.lock().expect("held") => Err(format!("{REFUSED}: 403")),
        "c" => Err(format!("{REFUSED}: 500")),
        _ => Ok(Some(app(id, &id.to_uppercase(), false, false))),
    };
    let refused = looked(&ids, &answered_all(1, None), AMPLE, ask).expect("the TV answered");
    assert_eq!(
        (refused.installed.clone(), refused.has.clone()),
        (Some(its_apps()), owned(&["a", "c", "d"])),
        "an app refused for good stayed listed, or one put off left, or either wasn't kept"
    );
    *refusing.lock().expect("held") = false;
    let back = looked(&ids, &refused, AMPLE, ask).expect("the TV answered");
    assert_eq!(
        back.has,
        its_apps(),
        "an app refused once didn't come back when it answered"
    );
}

// An app the TV answered once and fails on at every ask after is listed
// until the hourly look, which asks each and lists only those it answers:
// on an input, and while an app holds the screen, whose looks between
// ask only that app.
#[test]
fn an_app_failing_at_every_ask_leaves_the_list_at_the_hourly_look() {
    let ids = ["a", "b", "c", "d", "e"];
    let asked = Mutex::new(Vec::new());
    let ask = |id: &'static str| {
        asked.lock().expect("held").push(id);
        match id {
            "c" => Err(format!("{REFUSED}: 500")),
            "e" => Ok(None),
            _ => Ok(Some(app(id, &id.to_uppercase(), id == "a", id == "a"))),
        }
    };
    let mut has = Vec::new();
    for since in [RESWEEP - 2, RESWEEP - 1] {
        let input = looked(&ids, &answered_all(since, None), AMPLE, ask).expect("answered");
        let watched = looked(&ids, &answered_all(since, Some("a")), AMPLE, ask);
        let watched = watched.expect("the TV answered");
        has.push((input.has, watched.has, taken(&asked)));
    }
    let (kept, every) = (owned(&["a", "b", "d"]), "a a b b c c d d e".split(' '));
    assert_eq!(
        has,
        [
            (its_apps(), its_apps(), vec!["a", "a", "b", "c", "d"]),
            (kept.clone(), kept, every.collect::<Vec<_>>())
        ],
        "an app failing at every ask outlived the hourly look, or left before it, or a \
         watched look between asked more than its app"
    );
}
