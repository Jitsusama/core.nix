//! A TV's power as net decides it, with no TV reached: what each word
//! comes to, what is refused before anything is asked, what the TV's own
//! page must say before its power key is pressed, what a press is read
//! for after, what a failed press offers, how a standby takes its turn,
//! and what the answer says.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::io;

use super::super::apps::open::mine;
use super::super::tests::device;
use super::super::{kept, refused, remote, unforgotten, unopened_as};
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

/// This machine unable to ask, for `why`.
fn unsent(why: &str) -> Paged {
    Paged::Unsent(why.to_owned())
}

/// A read at home, giving the TV `goes` to stop saying on, read again
/// at once rather than a second on.
fn home(goes: Duration) -> Reading {
    Reading {
        away: false,
        goes,
        apart: Duration::ZERO,
    }
}

/// What `standby` did with the TV's `pages`, said in turn, a press that
/// `fails` or goes, and `goes` for the TV to stop saying on: how it
/// ended, how many pages it asked, and how many presses it made.
fn stood(
    pages: Vec<Paged>,
    fails: Option<Failure>,
    goes: Duration,
) -> (Result<Stood, Failure>, usize, usize) {
    stood_as(home(goes), pages, fails)
}

/// What `standby` did as `reading` says, as `stood` says.
fn stood_as(
    reading: Reading,
    pages: Vec<Paged>,
    fails: Option<Failure>,
) -> (Result<Stood, Failure>, usize, usize) {
    let pages = RefCell::new(VecDeque::from(pages));
    let (asked, presses) = (Cell::new(0), Cell::new(0));
    let ended = standby(
        &living(),
        tv::MAC,
        reading,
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
        (
            "on, then silent twice",
            vec![on(), silent("refused"), silent("refused")],
            3,
        ),
        (
            "silent once, then on",
            vec![silent("timed out"), on(), in_standby()],
            3,
        ),
        ("on twice, then standby", vec![on(), on(), in_standby()], 3),
        (
            "neither, then standby",
            vec![
                on(),
                Paged::Otherwise("it answered 503".to_owned()),
                in_standby(),
            ],
            3,
        ),
        (
            "another box, then silent twice",
            vec![
                on(),
                paged(tv::MAC, "02:00:00:00:00:91"),
                silent("refused"),
                silent("refused"),
            ],
            4,
        ),
        (
            "silent, on, then silent twice",
            vec![on(), silent("refused"), on(), silent("a"), silent("b")],
            5,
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
    let why = failure.why.as_deref().unwrap_or_default();
    assert!(why.starts_with("its page still said on"), "{why}");
    assert!(why.ends_with("look at the TV first"), "{why}");
}

// Only standby or silence twice running says the TV went dark: once it
// took its key, what answers at its address is read for that alone.
#[test]
fn a_read_after_the_key_that_says_neither_on_nor_standby_proves_nothing() {
    for (case, after) in [
        ("a status", Paged::Otherwise("it answered 503".to_owned())),
        ("another box", paged(tv::MAC, "02:00:00:00:00:91")),
        ("no power", paged("\"PowerState\": \"on\",", "")),
        ("one silence", silent("refused")),
        ("this machine unable", unsent("network is down")),
    ] {
        let (ended, asked, presses) = stood(vec![on(), after], None, Duration::ZERO);
        let failure = ended.expect_err(case);
        let why = failure.why.as_deref().unwrap_or_default();
        assert_eq!(
            (failure.exit, asked, presses),
            (Exit::TryAgain, 2, 1),
            "{case}"
        );
        assert!(why.starts_with("its address gave neither"), "{case}: {why}");
    }
}

#[test]
fn standby_away_from_home_is_refused_before_the_tv_is_asked() {
    let reading = Reading {
        away: true,
        ..home(GOES)
    };
    let (ended, asked, presses) = stood_as(reading, vec![], None);
    let failure = ended.expect_err("a standby away from home went");
    assert_eq!(
        (failure.exit, failure.what.as_str(), asked, presses),
        (
            Exit::Unavailable,
            "Living can't be asked whether it's on",
            0,
            0
        )
    );
}

// A page this machine couldn't send says nothing of the TV, so it isn't
// taken as a TV in standby staying quiet.
#[test]
fn standby_this_machine_couldnt_ask_fails_pressing_nothing() {
    let (ended, asked, presses) = stood(vec![unsent("network is down")], None, GOES);
    let failure = ended.expect_err("a standby unsent was said left");
    assert_eq!(
        (failure.exit, failure.what.as_str(), asked, presses),
        (
            Exit::Unavailable,
            "this machine couldn't ask Living whether it's on, so nothing was pressed",
            1,
            0
        )
    );
    let why = failure.why.as_deref().unwrap_or_default();
    assert!(why.starts_with("network is down, which"), "{why}");
    assert_eq!(
        failure.then.as_deref(),
        Some("home devices mac:02:00:00:00:00:90 power standby")
    );
}

#[test]
fn a_page_that_isnt_the_tvs_or_says_no_power_offers_a_way_on() {
    let (ended, _, _) = stood(vec![paged(tv::MAC, "02:00:00:00:00:91")], None, GOES);
    let failure = ended.expect_err("another box's page was taken");
    let why = failure.why.as_deref().unwrap_or_default();
    assert!(why.ends_with("where it gives only its Wi-Fi one"), "{why}");
    assert_eq!(
        failure.then.as_deref(),
        Some("home devices mac:02:00:00:00:00:90 power standby")
    );
    let (ended, _, _) = stood(vec![paged("\"PowerState\": \"on\",", "")], None, GOES);
    let failure = ended.expect_err("a page with no power was taken");
    assert_eq!(
        failure.then.as_deref(),
        Some("home devices mac:02:00:00:00:00:90")
    );
}

#[test]
fn a_press_that_fails_ends_the_standby_with_its_failure_reading_nothing_after() {
    let tv = living();
    let failure = refused(&tv, "power", remote::Why::Refused);
    let (ended, asked, presses) = stood(vec![on()], Some(failure), GOES);
    let failure = ended.expect_err("a failed press was said to go");
    assert_eq!(
        (failure.exit, failure.then.as_deref(), asked, presses),
        (
            Exit::Refused,
            Some("home devices mac:02:00:00:00:00:90 power standby"),
            1,
            1
        )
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
    let failure = retried(&tv, unforgotten(&tv, "power", "read-only"));
    assert_eq!(
        failure.then.as_deref(),
        Some("home devices mac:02:00:00:00:00:90 power standby"),
        "a token unforgotten"
    );
    // Its file is named only where the state folder is known, so only
    // what the try line leaves out is pinned.
    for unopened in [kept::Unopened::Unsealed, kept::Unopened::Unread] {
        let said = format!("{unopened:?}");
        let failure = retried(&tv, unopened_as(&tv, "power", unopened));
        let then = failure.then.unwrap_or_default();
        assert!(
            !then.contains("press power") && !then.contains(" wake"),
            "{said} offered {then}"
        );
    }
}

// The turn is a lock on a file, so it's proven on real files: one held
// past the wait is busy, and waited for once.
#[test]
fn a_turn_held_by_another_is_waited_for_then_busy_and_free_once_let_go() {
    let folder = std::env::temp_dir().join(format!("net-turn-{}", std::process::id()));
    let held = match turn_in(&folder, tv::MAC, Instant::now(), || {}) {
        Turn::Taken(file) => file,
        turn => panic!("a free turn wasn't taken: {turn:?}"),
    };
    let waits = Cell::new(0);
    let turn = turn_in(&folder, tv::MAC, Instant::now() + RETURNED, || {
        waits.set(waits.get() + 1);
    });
    assert!(matches!(turn, Turn::Busy), "a held turn was {turn:?}");
    assert_eq!(waits.get(), 1, "the wait was said other than once");
    let other = turn_in(&folder, "02:00:00:00:00:91", Instant::now(), || {});
    assert!(
        matches!(other, Turn::Taken(_)),
        "another TV's turn was {other:?}"
    );
    drop(held);
    let turn = turn_in(&folder, tv::MAC, Instant::now(), || {
        panic!("a free turn was waited for")
    });
    assert!(matches!(turn, Turn::Taken(_)), "a let-go turn was {turn:?}");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_turn_that_cant_be_had_says_why_rather_than_waiting() {
    let file = std::env::temp_dir().join(format!("net-unturned-{}", std::process::id()));
    std::fs::write(&file, "").expect("the stand-in file wasn't written");
    let turn = turn_in(&file, tv::MAC, Instant::now() + GOES, || {
        panic!("a turn with no folder was waited for")
    });
    assert!(
        matches!(turn, Turn::Untaken(_)),
        "a file as its folder gave {turn:?}"
    );
    let _ = std::fs::remove_file(&file);
}

// Only this machine's own network errors say nothing of the TV: a TV in
// standby times out or goes unreachable as a host, and is still read.
#[test]
fn only_this_machines_own_network_errors_leave_a_page_unsent() {
    let io = |kind| ureq::Error::Io(io::Error::from(kind));
    for kind in [
        io::ErrorKind::NetworkUnreachable,
        io::ErrorKind::NetworkDown,
        io::ErrorKind::AddrNotAvailable,
        io::ErrorKind::PermissionDenied,
    ] {
        assert!(mine(&io(kind)), "{kind:?} was the TV's");
    }
    for kind in [
        io::ErrorKind::HostUnreachable,
        io::ErrorKind::TimedOut,
        io::ErrorKind::ConnectionRefused,
    ] {
        assert!(!mine(&io(kind)), "{kind:?} was this machine's");
    }
    let timeout = ureq::Error::Timeout(ureq::Timeout::Connect);
    assert!(!mine(&timeout), "a connect timeout was this machine's");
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
