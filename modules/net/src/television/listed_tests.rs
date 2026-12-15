//! The tests of how the command lists a TV's apps again while it says
//! nothing of any, as one just woken does for some seconds, and only
//! while what kept it silent may pass.

use std::cell::Cell;

use super::*;

/// A list in which the TV said nothing of any app, for `why`.
fn silent(why: &str) -> Sweep {
    Sweep {
        unsure: vec![("111299001912".to_owned(), why.to_owned())],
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
fn a_tv_still_silent_once_its_time_has_passed_is_said_silent() {
    assert_eq!(
        listed_over(Instant::now(), &[silent("timeout: global"), heard()]),
        (silent("timeout: global"), 1, 0),
        "a TV was listed again past its time"
    );
}
