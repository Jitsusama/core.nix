//! How a look spends its asks while the app the last look saw is still on
//! the TV's screen, with no TV reached: the asks a cut-short sweep left,
//! made in what's left of each look, and what an answer to one says.

use std::sync::Mutex;

use super::screen_tests::{AMPLE, answered_all, owned};
use super::tests::{app, its_apps, taken};
use super::*;

/// A TV woken straight into `c`, its first sweep cut short, at its last
/// look: owning to `a` and `c`, and holding `b` and `d` to ask again.
fn watched_holding_b_and_d() -> Screen {
    Screen {
        showing: Some(app("c", "C", true, true)),
        running: vec!["c".to_owned()],
        installed: Some(its_apps()),
        has: owned(&["a", "c"]),
        since_swept: 3,
        owned: true,
    }
}

// The held asks are made in what's left of each look on the same app, or
// Home would list only the few apps that answered in time for the whole
// of the viewing. One the TV then says it hasn't leaves its own.
#[test]
fn a_tv_watched_on_one_app_makes_the_asks_a_cut_short_sweep_left() {
    let ids = ["a", "b", "c", "d", "e"];
    let asked = Mutex::new(Vec::new());
    let watched = looked(&ids, &watched_holding_b_and_d(), AMPLE, |id| {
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

// A held ask that fails on the same app is no answer that the TV hasn't
// the app: it stays held, unlisted, and is made again at the next look.
#[test]
fn a_held_ask_that_fails_while_one_app_is_watched_stays_held() {
    let ids = ["a", "b", "c", "d", "e"];
    let (asked, b_fails) = (Mutex::new(Vec::new()), AtomicBool::new(true));
    let ask = |id: &'static str| -> Result<Option<App>, String> {
        asked.lock().expect("the asks were kept").push(id);
        if id == "b" && b_fails.load(Ordering::Relaxed) {
            return Err("timed out".to_owned());
        }
        let on = id == "c";
        Ok((id != "d").then(|| app(id, &id.to_uppercase(), on, on)))
    };
    let failed = looked(&ids, &watched_holding_b_and_d(), AMPLE, ask).expect("answered");
    assert_eq!(
        (taken(&asked), failed.installed.clone(), failed.has.clone()),
        (
            vec!["b", "c", "d"],
            Some(owned(&["a", "b", "c"])),
            owned(&["a", "c"])
        ),
        "a held ask that failed on the same app was dropped, or listed as an app"
    );
    b_fails.store(false, Ordering::Relaxed);
    let again = looked(&ids, &failed, AMPLE, ask).expect("the TV answered");
    assert_eq!(
        (taken(&asked), again.has),
        (vec!["b", "c"], owned(&["a", "b", "c"])),
        "a held ask that failed wasn't made again at the next look"
    );
}

// The held asks are made only in what's left of the look: once the first
// round has taken it, they wait for the next look, held as they were.
#[test]
fn the_held_asks_on_the_same_app_wait_once_the_look_has_no_time_left() {
    let asked = Mutex::new(Vec::new());
    // The ask after the app on screen answers only once the bound has
    // passed. Two seconds is the margin for a builder slow to start it.
    let within = Duration::from_secs(2);
    let by = Instant::now() + within;
    let last = watched_holding_b_and_d();
    let screen = looked_by(&["a", "b", "c", "d", "e"], &last, by, within, |id| {
        asked.lock().expect("the asks were kept").push(id);
        thread::sleep(by.saturating_duration_since(Instant::now()) + Duration::from_millis(1));
        Ok(Some(app(id, &id.to_uppercase(), id == "c", id == "c")))
    })
    .expect("the TV answered");
    assert_eq!(
        (taken(&asked), screen.installed, screen.has),
        (vec!["c"], last.installed.clone(), last.has.clone()),
        "a held ask past the look's bound was made, dropped or listed as an app"
    );
}

// The TV has just said which app is on screen, so held asks it refuses
// are each its own refusal: four at the head of the held round don't stop
// the asks behind them, as four failures from a silent TV would.
#[test]
fn held_asks_the_tv_refuses_on_the_same_app_dont_stop_those_behind_them() {
    let ids = ["w", "x", "y", "z", "b", "c"];
    let asked = Mutex::new(Vec::new());
    let last = Screen {
        installed: Some(owned(&ids)),
        has: owned(&["c"]),
        ..watched_holding_b_and_d()
    };
    let screen = looked(&ids, &last, AMPLE, |id| {
        asked.lock().expect("the asks were kept").push(id);
        if "wxyz".contains(id) {
            return Err(format!("{REFUSED}: 500"));
        }
        Ok(Some(app(id, &id.to_uppercase(), id == "c", id == "c")))
    })
    .expect("the TV answered");
    assert_eq!(
        (taken(&asked), screen.has),
        (vec!["b", "c", "w", "x", "y", "z"], owned(&["b", "c"])),
        "held asks the TV refused stopped the round before the one behind them"
    );
}

// An app running behind the one watched at the last look, that the TV now
// says it hasn't, leaves both its own and its apps at once.
#[test]
fn an_app_running_a_look_ago_that_the_tv_now_hasnt_leaves_while_another_is_watched() {
    let asked = Mutex::new(Vec::new());
    let last = Screen {
        running: vec!["b".to_owned(), "c".to_owned()],
        ..answered_all(3, Some("c"))
    };
    let screen = looked(&["a", "b", "c", "d", "e"], &last, AMPLE, |id| {
        asked.lock().expect("the asks were kept").push(id);
        Ok((id != "b").then(|| app(id, &id.to_uppercase(), id == "c", id == "c")))
    })
    .expect("the TV answered");
    assert_eq!(
        (taken(&asked), screen.installed, screen.has),
        (
            vec!["b", "c"],
            Some(owned(&["a", "c", "d"])),
            owned(&["a", "c", "d"])
        ),
        "an app the TV said it hasn't stayed listed while another was watched"
    );
}

// An app one wrong answer dropped while another was watched is asked after
// again at the hour's look, which sweeps whole whatever is on screen, and
// is back among the TV's apps the look it answers.
#[test]
fn an_app_dropped_while_another_is_watched_is_back_at_the_hours_look() {
    let ids = ["a", "b", "c", "d", "e"];
    let (asked, wrong) = (Mutex::new(Vec::new()), AtomicBool::new(true));
    let ask = |id: &'static str| -> Result<Option<App>, String> {
        asked.lock().expect("the asks were kept").push(id);
        let said_none = id == "e" || (id == "b" && wrong.load(Ordering::Relaxed));
        Ok((!said_none).then(|| app(id, &id.to_uppercase(), id != "a", id == "c")))
    };
    let last = Screen {
        running: owned(&["b", "c"]),
        ..answered_all(RESWEEP - 2, Some("c"))
    };
    let dropped = looked(&ids, &last, AMPLE, ask).expect("the TV answered");
    assert_eq!(
        (
            taken(&asked),
            dropped.installed.clone(),
            dropped.has.clone()
        ),
        (
            vec!["b", "c"],
            Some(owned(&["a", "c", "d"])),
            owned(&["a", "c", "d"])
        ),
        "an app the TV said it hasn't while another was watched stayed listed"
    );
    wrong.store(false, Ordering::Relaxed);
    let hour = looked(&ids, &dropped, AMPLE, ask).expect("the TV answered");
    assert_eq!(
        (taken(&asked), hour.installed, hour.has, hour.since_swept),
        (ids.to_vec(), Some(its_apps()), its_apps(), 0),
        "the hour's look on a watched app didn't ask after every app net knows, or \
         didn't bring back the app dropped before it"
    );
}

// An app the TV answered before, that the hour's look runs out of time to
// ask after, stays among its apps: an ask not made says nothing of it,
// on an input as while an app is watched.
#[test]
fn an_app_the_hours_look_leaves_unasked_stays_among_the_tvs_apps() {
    for showing in [None, Some(app("a", "A", true, true))] {
        let on = showing.is_some();
        let last = Screen {
            showing,
            ..answered_all(RESWEEP - 1, Some("a"))
        };
        let asked = Mutex::new(Vec::new());
        // The app running answers only once the bound has passed, so no
        // other ask starts. Two seconds is the margin for a builder slow
        // to start it.
        let within = Duration::from_secs(2);
        let by = Instant::now() + within;
        let screen = looked_by(&["a", "b", "c", "d", "e"], &last, by, within, |id| {
            asked.lock().expect("the asks were kept").push(id);
            thread::sleep(by.saturating_duration_since(Instant::now()) + Duration::from_millis(1));
            Ok(Some(app(id, &id.to_uppercase(), true, on)))
        })
        .expect("the TV answered");
        assert_eq!(
            (taken(&asked), screen.has),
            (vec!["a"], its_apps()),
            "an app the hour's look didn't reach left the TV's apps (on screen: {on})"
        );
    }
}
