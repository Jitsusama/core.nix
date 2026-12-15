//! A TV's power as net decides it, with no TV reached: what each word
//! comes to, what is refused before anything is asked, what the TV's own
//! page must say before its power key is pressed, what a press is read
//! for after, what a failed press offers, and what the answer says.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

use super::super::tests::device;
use super::super::{refused, remote};
use super::*;
use crate::sources::samsung::tests as tv;

/// The contract's TV, a television on the record.
fn living() -> Device {
    device("Living", &["television"], &[tv::ADDRESS])
}

/// The contract's TV's page, with `from` said as `to`.
fn paged(from: &str, to: &str) -> Paged {
    Paged::Page(tv::answer().replace(from, to))
}

/// The contract's TV's page, on and itself.
fn on() -> Paged {
    Paged::Page(tv::answer())
}

/// The contract's TV's page, saying it's in standby.
fn in_standby() -> Paged {
    paged("\"PowerState\": \"on\"", "\"PowerState\": \"standby\"")
}

/// No answer, for `why`.
fn silent(why: &str) -> Paged {
    Paged::Silent(why.to_owned())
}

/// What `standby` did with the TV's `pages`, said in turn, a press that
/// `fails` or goes, and `goes` for the TV to stop saying on: how it
/// ended, how many pages it asked, and how many presses it made.
fn stood(
    pages: Vec<Paged>,
    fails: Option<Failure>,
    goes: Duration,
) -> (Result<Stood, Failure>, usize, usize) {
    let pages = RefCell::new(VecDeque::from(pages));
    let (asked, presses) = (Cell::new(0), Cell::new(0));
    let ended = standby(
        &living(),
        tv::MAC,
        || {
            asked.set(asked.get() + 1);
            pages
                .borrow_mut()
                .pop_front()
                .expect("the TV was asked more pages than it said")
        },
        || {
            presses.set(presses.get() + 1);
            fails.map_or(Ok(()), Err)
        },
        goes,
    );
    (ended, asked.get(), presses.get())
}

#[test]
fn a_power_is_on_or_standby_and_nothing_else() {
    assert_eq!(Power::named("on"), Some(Power::On));
    assert_eq!(Power::named("standby"), Some(Power::Standby));
    for word in ["off", "On", "toggle", ""] {
        assert_eq!(Power::named(word), None, "{word:?} was taken as a power");
    }
    let failure = unknown(&living(), "off");
    assert_eq!(
        (failure.exit, failure.what.as_str(), failure.then.as_deref()),
        (
            Exit::Usage,
            "a TV's power is on or standby, not off",
            Some("home devices mac:02:00:00:00:00:90 power standby"),
        )
    );
}

#[test]
fn a_device_that_isnt_a_tv_is_refused_before_anything_is_asked_of_it() {
    let hall = device("Hall", &["client"], &["10.0.0.9"]);
    for to in ["standby", "on"] {
        let failure = asked(&hall, to, |_| false).expect_err("a thermostat's power was set");
        assert_eq!(
            (failure.exit, failure.what.as_str()),
            (Exit::Usage, "Hall isn't a TV net has heard from"),
            "{to}"
        );
    }
    let failure = asked(&hall, "off", |_| panic!("off asked after a TV")).expect_err("off went");
    assert_eq!(failure.exit, Exit::Usage, "a word that isn't a power");
    let set = living();
    let (power, mac) = asked(&set, "standby", |_| false).expect("the TV was refused");
    assert_eq!((power, mac), (Power::Standby, tv::MAC));
}

#[test]
fn standby_presses_once_where_the_tvs_own_page_says_on_and_reads_until_it_stops() {
    for (case, pages, asks) in [
        ("on, then standby", vec![on(), in_standby()], 2),
        ("on, then silent", vec![on(), silent("refused")], 2),
        (
            "silent once, then on",
            vec![silent("timed out"), on(), silent("refused")],
            3,
        ),
        (
            "on twice, then silent",
            vec![on(), on(), silent("refused")],
            3,
        ),
    ] {
        let (ended, asked, presses) = stood(pages, None, GOES);
        assert_eq!(
            (ended.ok(), asked, presses),
            (Some(Stood::Pressed), asks, 1),
            "{case}"
        );
    }
}

#[test]
fn standby_presses_nothing_where_the_page_says_standby_or_nothing_answers_and_says_which() {
    let (ended, asked, presses) = stood(vec![in_standby()], None, GOES);
    assert_eq!(
        (ended.ok(), asked, presses),
        (Some(Stood::Left { heard: true }), 1, 0)
    );
    let (ended, asked, presses) = stood(vec![silent("timed out"), silent("again")], None, GOES);
    assert_eq!(
        (ended.ok(), asked, presses),
        (Some(Stood::Left { heard: false }), 2, 0),
        "a TV unanswering twice was pressed, or asked a third time"
    );
}

#[test]
fn standby_fails_pressing_nothing_where_the_page_isnt_the_tvs_or_says_no_power() {
    for (case, page, said) in [
        (
            "another box's page",
            paged(tv::MAC, "02:00:00:00:00:91"),
            "what answers at Living's address isn't it, so nothing was pressed",
        ),
        (
            "a status, not a page",
            Paged::Otherwise("it answered 404".to_owned()),
            "what answers at Living's address isn't it, so nothing was pressed",
        ),
        (
            "a page saying no power",
            paged("\"PowerState\": \"on\",", ""),
            "Living doesn't say whether it's on, so nothing was pressed",
        ),
    ] {
        let (ended, asked, presses) = stood(vec![page], None, GOES);
        let failure = ended.expect_err(case);
        assert_eq!(
            (failure.exit, failure.what.as_str(), asked, presses),
            (Exit::Unavailable, said, 1, 0),
            "{case}"
        );
    }
}

#[test]
fn a_tv_still_saying_on_after_its_key_is_pressed_no_more_and_asked_again_as_standby() {
    let (ended, _, presses) = stood(vec![on(), on()], None, Duration::ZERO);
    let failure = ended.expect_err("a TV still on was said gone to standby");
    assert_eq!(
        (failure.exit, failure.then.as_deref(), presses),
        (
            Exit::TryAgain,
            Some("home devices mac:02:00:00:00:00:90 power standby"),
            1
        )
    );
}

#[test]
fn a_press_that_fails_ends_the_standby_with_its_failure_reading_nothing_after() {
    let failure = Failure::new(Exit::Refused, "Living didn't allow this machine");
    let (ended, asked, presses) = stood(vec![on()], Some(failure), GOES);
    assert_eq!(
        (ended.map_err(|failure| failure.exit), asked, presses),
        (Err(Exit::Refused), 1, 1)
    );
}

#[test]
fn a_failed_press_offers_standby_again_never_the_bare_key_or_a_wake() {
    let tv = living();
    for why in [
        remote::Why::Unreachable("timed out".into()),
        remote::Why::Refused,
        remote::Why::Forgotten,
        remote::Why::Unanswered,
        remote::Why::Broke("reset".into()),
    ] {
        let said = format!("{why:?}");
        let failure = retried(&tv, refused(&tv, "power", why));
        assert_eq!(
            failure.then.as_deref(),
            Some("home devices mac:02:00:00:00:00:90 power standby"),
            "{said}"
        );
    }
    let failure = retried(&tv, refused(&tv, "power", remote::Why::NotTheTv));
    assert_eq!(
        failure.then, None,
        "a pin that failed was offered a way past it"
    );
}

// The daemon serves a TV as answering on `heard` alone, so each way a
// power set ends is pinned here: a wake is heard only where the TV's own
// page then said on, a press always, as it went over a connection the TV
// answered, and a standby that sent nothing only where its page said so.
#[test]
fn a_power_set_is_heard_only_where_the_tv_itself_answered() {
    let tv = living();
    let set = |sent, heard, line: &str| Set {
        sent,
        heard,
        line: line.to_owned(),
    };
    for (came, wanted) in [
        (
            Came::Woke { heard: true },
            set(true, true, "Living is awake.\n"),
        ),
        (
            Came::Woke { heard: false },
            set(
                true,
                false,
                "Sent Living its wake; eero gives it no address, so net can't hear it wake.\n",
            ),
        ),
        (
            Came::Unaddressed,
            set(
                false,
                false,
                "eero gives Living no address now, so it isn't on the network to be on; \
                 nothing was pressed.\n",
            ),
        ),
        (
            Came::Stood(Stood::Pressed),
            set(true, true, "Living went to standby.\n"),
        ),
        (
            Came::Stood(Stood::Left { heard: true }),
            set(
                false,
                true,
                "Living says it's in standby; nothing was pressed.\n",
            ),
        ),
        (
            Came::Stood(Stood::Left { heard: false }),
            set(
                false,
                false,
                "Living didn't answer, as a TV in standby doesn't; nothing was pressed.\n",
            ),
        ),
    ] {
        assert_eq!(came.answered(&tv), wanted, "{came:?} was said otherwise");
    }
}

#[test]
fn the_answer_says_the_device_its_power_and_whether_anything_was_sent_and_heard() {
    let tv = living();
    for (to, sent, heard) in [("on", true, false), ("standby", false, true)] {
        assert_eq!(
            powered_answer(&tv, to, sent, heard),
            json!({
                "schema": "net.powered/1",
                "device": "mac:02:00:00:00:00:90",
                "power": to,
                "sent": sent,
                "heard": heard,
            })
        );
    }
}
