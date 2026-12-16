//! The tests of how the command lists a TV's apps again while it says
//! nothing of any, as one just woken does for some seconds, and only
//! while what kept it silent may pass.

use std::cell::Cell;

use serde_json::json;

use super::super::super::tests::device;
use super::super::{App, OTHERWISE, REFUSED};
use super::*;

/// A list in which the TV said nothing of any app, for `why`.
fn silent(why: &str) -> Sweep {
    Sweep {
        unsure: vec![("111299001912".to_owned(), why.to_owned())],
        ..Sweep::default()
    }
}

/// A list in which the TV said nothing of any app, each id for its reason.
fn silent_for(whys: &[&str]) -> Sweep {
    Sweep {
        unsure: whys
            .iter()
            .enumerate()
            .map(|(at, why)| (format!("11129900{at:04}"), (*why).to_owned()))
            .collect(),
        ..Sweep::default()
    }
}

/// A list in which the TV said it has one app.
fn heard() -> Sweep {
    Sweep {
        apps: vec![App {
            id: "111299001912".to_owned(),
            name: "YouTube".to_owned(),
            running: false,
            on_screen: false,
        }],
        ..Sweep::default()
    }
}

/// What `heard_by` gives over `lists`, said in turn and the last again,
/// until `by`: the list, how many times it listed, and how many it waited.
fn listed_over(by: Instant, lists: &[Sweep]) -> (Sweep, usize, usize) {
    let (listed, waited) = (Cell::new(0), Cell::new(0));
    let sweep = heard_by(
        by,
        || {
            let at = listed.get();
            listed.set(at + 1);
            let one = &lists[at.min(lists.len() - 1)];
            Sweep {
                apps: one.apps.clone(),
                missing: one.missing,
                unsure: one.unsure.clone(),
                unasked: one.unasked.clone(),
            }
        },
        || waited.set(waited.get() + 1),
    );
    (sweep, listed.get(), waited.get())
}

/// A time well past any list a case makes.
fn later() -> Instant {
    Instant::now() + Duration::from_secs(60)
}

#[test]
fn a_tv_silent_just_after_waking_is_listed_again_until_it_says_its_apps() {
    let lists = [
        silent("timeout: global"),
        silent("timeout: global"),
        heard(),
    ];
    assert_eq!(
        listed_over(later(), &lists),
        (heard(), 3, 2),
        "a TV that answered on its third list wasn't listed until it did"
    );
}

#[test]
fn a_tv_that_says_its_apps_at_once_is_listed_once_with_no_wait() {
    assert_eq!(
        listed_over(later(), &[heard()]),
        (heard(), 1, 0),
        "a TV that answered was listed again"
    );
}

#[test]
fn a_tv_that_refuses_or_answers_otherwise_is_listed_once() {
    for why in [format!("{REFUSED}: 403"), OTHERWISE.to_owned()] {
        assert_eq!(
            listed_over(later(), &[silent(&why), heard()]),
            (silent(&why), 1, 0),
            "a TV that said {why:?} was listed again, though it would say the same"
        );
    }
}

#[test]
fn a_status_is_listed_again_only_where_it_may_mean_later() {
    for (status, again) in [
        (400, false),
        (403, false),
        (404, false),
        (408, true),
        (425, true),
        (429, true),
        (500, true),
        (503, true),
    ] {
        let why = format!("{REFUSED}: {status}");
        let lists = [silent(&why), heard()];
        let expected = if again {
            (heard(), 2, 1)
        } else {
            (silent(&why), 1, 0)
        };
        assert_eq!(
            listed_over(later(), &lists),
            expected,
            "a TV that said {status} at its one id was listed again: {again} expected"
        );
    }
}

#[test]
fn a_list_is_judged_by_every_id_s_reason_not_its_first_alone() {
    let refused = format!("{REFUSED}: 403");
    for whys in [
        [refused.as_str(), "timeout: global"],
        ["timeout: global", refused.as_str()],
    ] {
        assert_eq!(
            listed_over(later(), &[silent_for(&whys), heard()]),
            (heard(), 2, 1),
            "a list with a timeout beside a refusal, as {whys:?}, wasn't listed again"
        );
    }
    let forever = [refused.as_str(), OTHERWISE];
    assert_eq!(
        listed_over(later(), &[silent_for(&forever), heard()]),
        (silent_for(&forever), 1, 0),
        "a list refused or answered otherwise at every id was listed again"
    );
}

#[test]
fn a_list_with_ids_left_unasked_is_listed_again() {
    let cut_short = Sweep {
        unasked: vec!["111299001912".to_owned()],
        ..Sweep::default()
    };
    assert_eq!(
        listed_over(later(), &[cut_short, heard()]),
        (heard(), 2, 1),
        "a list cut short before it asked an id wasn't listed again"
    );
}

#[test]
fn a_tv_that_says_it_has_none_of_the_apps_is_listed_once() {
    let none = Sweep {
        missing: 3,
        ..Sweep::default()
    };
    let (sweep, times, waits) = listed_over(later(), &[none, heard()]);
    assert_eq!(
        (sweep.missing, times, waits),
        (3, 1, 0),
        "a TV that said 404 at every id was listed again"
    );
}

// A TV that refuses every id is listed once as `found` really leaves it:
// a few ids refused and the rest unasked, since it stops once each share
// has failed. Those unasked would be refused the same.
#[test]
fn a_tv_refusing_every_id_it_was_asked_is_listed_once() {
    let ids: Vec<String> = (0..40).map(|at| format!("11129900{at:04}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let refused = format!("{REFUSED}: 403");
    let listed = Cell::new(0);
    let sweep = heard_by(
        later(),
        || {
            listed.set(listed.get() + 1);
            found(&ids, later(), |_| Err(refused.clone()))
        },
        || {},
    );
    assert_eq!(
        (
            listed.get(),
            sweep.unasked.is_empty(),
            sweep.silence(LISTED)
        ),
        (1, false, Some(refused)),
        "a TV refusing every id it was asked was listed again, or all were asked"
    );
}

// A list due once the time has passed isn't made: it would ask nothing,
// and say it had no time in place of what the TV last said.
#[test]
fn a_tv_silent_to_its_time_keeps_what_it_last_said_and_no_list_starts_past_it() {
    // Two seconds is the margin for a builder slow to make the first list.
    let by = Instant::now() + Duration::from_secs(2);
    let starts = std::cell::RefCell::new(Vec::new());
    let sweep = heard_by(
        by,
        || {
            starts.borrow_mut().push(Instant::now());
            if Instant::now() >= by {
                return Sweep {
                    unasked: vec!["111299001912".to_owned()],
                    ..Sweep::default()
                };
            }
            silent("timeout: global")
        },
        || std::thread::sleep(Duration::from_millis(400)),
    );
    let starts = starts.into_inner();
    assert_eq!(
        (sweep, starts.len() >= 2, starts.iter().all(|at| *at < by)),
        (silent("timeout: global"), true, true),
        "a TV silent to its time was said otherwise, listed once, or listed past its time"
    );
}

#[test]
fn only_a_tv_whose_page_says_its_on_is_waited_on() {
    let gateway = Stands::Stranger(Some("a gateway".to_owned()));
    let every = [
        (Stands::On, WARMS),
        (Stands::Standby, Duration::ZERO),
        (Stands::Silent("timed out".to_owned()), Duration::ZERO),
        (Stands::Unsent("no route".to_owned()), Duration::ZERO),
        (Stands::Stranger(None), Duration::ZERO),
        (gateway, Duration::ZERO),
        (Stands::Unpowered, Duration::ZERO),
    ];
    let waits: Vec<_> = every.iter().map(|(stands, _)| warms_for(stands)).collect();
    let wanted: Vec<_> = every.iter().map(|(_, warms)| *warms).collect();
    assert_eq!(waits, wanted, "a TV not on was waited on, or one on wasn't");
}

#[test]
fn a_list_stops_asking_at_its_own_time_the_wait_s_end_or_the_first_list_s() {
    let now = Instant::now();
    let (first, by) = (now + LISTED, now + WARMS);
    let late = by
        .checked_sub(Duration::from_secs(1))
        .expect("the wait outlasts a second");
    let mid = now + Duration::from_secs(20);
    let cases = [
        (now, now, first, "a list unwaited had less than its time"),
        (mid, by, mid + LISTED, "a mid-wait list ran long or short"),
        (late, by, by, "a list near the wait's end ran past it"),
    ];
    for (begun, by, wanted, said) in cases {
        assert_eq!(bound(begun, by, first), wanted, "{said}");
    }
}

// A TV silent of its apps fails as its own page said it stands: one on is
// tried again, since a wake would change nothing; one giving another
// hardware address is said as maybe not the TV; one in standby is woken.
#[test]
fn a_tv_silent_of_its_apps_fails_as_its_page_said_it_stands() {
    let tv = device("Living Room", &["television"], &["10.0.0.90"]);
    let (again, gone) = (Exit::TryAgain, Exit::Unavailable);
    let cases = [
        (Stands::On, again, " apps", "says it's on; timeout"),
        (Stands::Standby, gone, " wake", "in standby; timeout"),
        (Stands::Stranger(None), gone, "", "on a cable"),
    ];
    for (stands, exit, then, whys) in cases {
        let said = format!("{stands:?}");
        let failure = unlisted(&tv, stands, "timeout: global").json(false);
        let reason = failure["why"].as_str().unwrap_or_default();
        assert_eq!(
            (&failure["exit"], &failure["try"]),
            (
                &json!(exit.code()),
                &json!(format!("home devices mac:02:00:00:00:00:90{then}"))
            ),
            "a TV that stands {said} failed otherwise or offered otherwise"
        );
        assert!(
            whys.split("; ").all(|why| reason.contains(why)),
            "a TV that stands {said} was given another reason: {reason}"
        );
    }
}

#[test]
fn a_tv_still_silent_once_its_time_has_passed_is_said_silent() {
    assert_eq!(
        listed_over(Instant::now(), &[silent("timeout: global"), heard()]),
        (silent("timeout: global"), 1, 0),
        "a TV was listed again past its time"
    );
}
