//! The tests of how the command lists a TV's apps again while it says
//! nothing of any, as one just woken does for some seconds, and only
//! while what kept it silent may pass.

use std::cell::Cell;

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

#[test]
fn a_tv_silent_through_several_lists_is_given_up_once_its_time_passes() {
    let by = Instant::now() + Duration::from_millis(30);
    let (listed, waited) = (Cell::new(0), Cell::new(0));
    let sweep = heard_by(
        by,
        || {
            listed.set(listed.get() + 1);
            silent("timeout: global")
        },
        || {
            waited.set(waited.get() + 1);
            std::thread::sleep(Duration::from_millis(5));
        },
    );
    assert_eq!(
        sweep,
        silent("timeout: global"),
        "a TV silent to its time was said otherwise"
    );
    assert!(
        listed.get() >= 2 && waited.get() == listed.get() - 1,
        "a TV silent to its time was listed {} times with {} waits",
        listed.get(),
        waited.get()
    );
    assert!(
        Instant::now() >= by,
        "a TV silent to its time was given up before it"
    );
}

#[test]
fn a_tv_still_silent_once_its_time_has_passed_is_said_silent() {
    assert_eq!(
        listed_over(Instant::now(), &[silent("timeout: global"), heard()]),
        (silent("timeout: global"), 1, 0),
        "a TV was listed again past its time"
    );
}
