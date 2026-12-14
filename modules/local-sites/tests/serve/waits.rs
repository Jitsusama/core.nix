//! A try kept waiting (../serve.rs runs these): what a page is told while
//! no try of its watch has ended, of a daemon that takes the connection
//! and says nothing, and of a socket that takes no connection, as one
//! systemd holds does once its backlog is full, until the try is
//! answered at last.

use std::time::{Duration, Instant};

use serde_json::json;

use super::stand_in::{Does, Full, NOT_READY};
use super::{HUNG_UP, LATER, LONG, OWN, PATIENCE, SOON};
use super::{ask, away, back, now, own_page, reasons, served, stands, told, watch};

/// What the server says of a watch whose daemon holds the connection and
/// says nothing, and of one whose daemon's socket keeps its try from
/// connecting.
const SILENT: &str = "the daemon took the connection and hasn't answered";
const UNTAKEN: &str = "the daemon's socket hasn't taken the connection";

#[test]
fn a_page_is_told_connecting_while_no_try_of_its_watch_has_ended() {
    let served = served("connecting");
    // `waiting`'s socket takes the connection and says nothing, so no try
    // of its watch ends, and its feed gives the daemon the longest a feed
    // may, which no case outlasts: `connecting` is for certain how the
    // watch stands, for the page that opens it and for one that joins it.
    let mut pages = Vec::new();
    for id in [1, 2] {
        let mut page = own_page(&served, "waiting");
        ask(
            &mut page,
            &json!({"id": id, "ask": "watch", "kind": "machine"}),
        );
        assert_eq!(
            told(&mut page),
            json!({"id": id, "state": "connecting"}),
            "page {id} of a watch whose first try hasn't ended was first told otherwise"
        );
        pages.push(page);
    }
}

#[test]
fn a_daemon_that_takes_the_connection_and_says_nothing_is_said_broken() {
    let served = served("mute");
    let mut page = own_page(&served, "patient");
    let longer = page.get_ref().set_read_timeout(Some(2 * PATIENCE));
    longer.expect("a longer wait for a line owed after `LONG`");
    let asked = now();
    watch(&mut page, "machine");
    let silent = stands(&mut page);
    assert_eq!(
        (&silent["state"], &silent["reason"]),
        (&json!("broken"), &json!(SILENT)),
        "a daemon holding its connection unanswered left its page reading `connecting`"
    );
    let since = u128::from(silent["since"].as_u64().unwrap_or_default());
    assert!(
        since >= asked + u128::from(LONG),
        "it was said silent since {since}, sooner than {LONG} ms after {asked}"
    );
}

#[test]
fn a_silent_daemon_is_said_once_until_its_answer_brings_live() {
    let (served, mut page, first) = away("twice", "held");
    let daemon = back(&served, &[Does::Holds, Does::AnswersLate]);
    let silent = stands(&mut page);
    assert!(first["since"].is_u64(), "it broke at no time: {first}");
    assert_eq!(
        (&silent["reason"], &silent["since"]),
        (&json!(SILENT), &first["since"]),
        "a socket come back behind a daemon that says nothing still read {}",
        first["reason"]
    );
    // The first try is hung up on and the second held as silently. A page
    // then watching `mute` is owed its line only after longer than `held`
    // gives a daemon, so whatever the second try told this one came first.
    // What holds the page's line through both is the hold on a reason
    // that changes again inside ten seconds: the hang-up comes that soon
    // after the silence was told, so it is held back, and the second
    // silence is then the reason the page already reads. A hang-up let go
    // of later than that is told, and rightly: later, that is, than ten
    // seconds from the silence, told `SOON` after the try connected.
    daemon.lets_go();
    daemon.has_met(2);
    let mut later = own_page(&served, "mute");
    watch(&mut later, "machine");
    assert_eq!(stands(&mut later)["reason"], SILENT, "mute's page");
    daemon.lets_go();
    assert_eq!(
        told(&mut page),
        json!({"id": 1, "state": "live"}),
        "{}",
        daemon.or_let_go_too_late(
            10_000 + SOON,
            "a hang-up inside ten seconds of the silence told, or the silence after, was told"
        )
    );
}

#[test]
fn a_daemon_that_hung_up_is_not_then_said_silent() {
    let served = served("ended");
    // Back before any page asks, so the watch first breaks on its hang-up,
    // and `held` gives it less than the two seconds to the next try: a
    // clock left running beside the try that ended would say it silent.
    let daemon = back(&served, &[Does::HangsUp, Does::Answers]);
    let mut page = own_page(&served, "held");
    watch(&mut page, "machine");
    let first = stands(&mut page);
    let silent = "a try that ended in a hang-up was said silent once its time had passed";
    assert_eq!(
        reasons(&mut page, &first),
        [json!(HUNG_UP)],
        "{}",
        daemon.or_too_slow(SOON, silent)
    );
}

#[test]
fn a_try_is_said_silent_only_once_its_own_time_has_passed() {
    let served = served("own");
    // Hung up on, then held. The second try connects two seconds after the
    // first ended and has the server's own five from then, so a clock that
    // ran on from the first would say it silent two seconds early.
    let daemon = back(&served, &[Does::HangsUp, Does::Holds]);
    let mut page = own_page(&served, "away");
    let longer = page.get_ref().set_read_timeout(Some(2 * PATIENCE));
    longer.expect("a longer wait for a line owed after seven seconds");
    let asked = Instant::now();
    watch(&mut page, "machine");
    let first = stands(&mut page)["reason"].clone();
    assert_eq!(
        first,
        HUNG_UP,
        "{}",
        daemon.or_too_slow(OWN, "its first break")
    );
    assert_eq!(stands(&mut page)["reason"], SILENT, "its second try");
    assert!(
        asked.elapsed() >= Duration::from_secs(7),
        "a try two seconds after a hang-up was said silent {:?} after the page asked",
        asked.elapsed()
    );
}

#[test]
fn a_silence_just_after_a_change_of_reason_waits_its_turn_to_be_told() {
    let (served, mut page, first) = away("turn", "held");
    let longer = page.get_ref().set_read_timeout(Some(2 * PATIENCE));
    longer.expect("a longer wait for a line owed after ten seconds");
    // Not ready, then silent: the refusal is the outage's first change of
    // reason and told at once, so the silence a second into the next try
    // is held back until the refusal has stood ten seconds, and told then.
    let began = Instant::now();
    let daemon = back(&served, &[Does::Refuses, Does::Holds]);
    let refused = format!("the watch was refused: {NOT_READY}");
    let after = format!("after {first}");
    let told = stands(&mut page)["reason"].clone();
    assert_eq!(told, refused, "{}", daemon.or_too_slow(SOON, &after));
    assert_eq!(
        stands(&mut page)["reason"],
        SILENT,
        "a daemon silent just after its reason changed was never said so"
    );
    assert!(
        began.elapsed() >= Duration::from_secs(10),
        "it was said silent {:?} after its daemon came back, with the refusal just told",
        began.elapsed()
    );
}

#[test]
fn a_daemon_that_answers_inside_its_time_is_never_said_broken() {
    let served = served("prompt");
    let mut page = own_page(&served, "prompt");
    served.stand_in.asked_from_now();
    watch(&mut page, "session");
    assert_eq!(
        stands(&mut page),
        json!({"id": 1, "state": "live"}),
        "{}",
        served
            .stand_in
            .or_too_slow(LATER, "a daemon that answers was first said otherwise")
    );
    // `mute` is given the time `prompt` is, so once its page is told it is
    // silent, the clock beside the answered try has run out too.
    let mut later = own_page(&served, "mute");
    watch(&mut later, "machine");
    assert_eq!(stands(&mut later)["reason"], SILENT, "mute's page");
    served.stand_in.say(json!({"gone": ["session:a"]}));
    assert_eq!(
        stands(&mut page),
        json!({"id": 1, "gone": ["session:a"]}),
        "a daemon that answered inside its time was said broken once it had passed"
    );
}

#[test]
fn a_socket_that_takes_no_connection_is_said_so_until_it_is_taken_and_answers() {
    let served = served("full");
    let full = Full::at(&served.folder.join("full.sock"));
    let mut page = own_page(&served, "full");
    let asked = now();
    watch(&mut page, "machine");
    let untaken = stands(&mut page);
    assert_eq!(
        (&untaken["state"], &untaken["reason"]),
        (&json!("broken"), &json!(UNTAKEN)),
        "a socket taking no connection left its page reading `connecting`"
    );
    let since = u128::from(untaken["since"].as_u64().unwrap_or_default());
    assert!(
        since >= asked + u128::from(SOON),
        "it was said so since {since}, sooner than {SOON} ms after {asked}"
    );
    // Taken at last, by a daemon that holds the watch unanswered: the try
    // is timed anew from its connection, and since the same break. The
    // socket takes nothing before it is opened, so the silence is owed no
    // sooner than the feed's time from then, though the try has by then
    // waited that time out once already.
    let opened = Instant::now();
    let daemon = full.opens(&[Does::AnswersLate]);
    let silent = stands(&mut page);
    assert_eq!(
        (&silent["reason"], &silent["since"]),
        (&json!(SILENT), &untaken["since"]),
        "a connection taken at last by a daemon that says nothing still read {}",
        untaken["reason"]
    );
    assert!(
        opened.elapsed() >= Duration::from_millis(SOON),
        "a try that had waited its time out to connect was said silent {:?} after its socket \
         took it, sooner than the {SOON} ms its feed gives a daemon to answer in",
        opened.elapsed()
    );
    daemon.lets_go();
    assert_eq!(
        told(&mut page),
        json!({"id": 1, "state": "live"}),
        "the answer that came at last to a try kept waiting brought no `live`"
    );
}

#[test]
fn a_socket_is_given_its_feeds_own_time_to_take_the_connection() {
    let served = served("brimming");
    let _full = Full::at(&served.folder.join("full.sock"));
    // `brimming` gives its daemon longer than the server's own five
    // seconds, so a connect held to those is said a second early.
    let mut page = own_page(&served, "brimming");
    let longer = page.get_ref().set_read_timeout(Some(2 * PATIENCE));
    longer.expect("a longer wait for a line owed after `LONG`");
    let asked = now();
    watch(&mut page, "machine");
    let untaken = stands(&mut page);
    assert_eq!(untaken["reason"], UNTAKEN, "a socket taking no connection");
    let since = u128::from(untaken["since"].as_u64().unwrap_or_default());
    assert!(
        since >= asked + u128::from(LONG),
        "a socket was said to take no connection since {since}, sooner than the {LONG} ms \
         its feed gives it after {asked}"
    );
}

#[test]
fn a_socket_come_back_that_takes_no_connection_is_said_so_since_the_first_break() {
    let served = served("refilled");
    let mut page = own_page(&served, "full");
    watch(&mut page, "machine");
    let first = stands(&mut page);
    // Full before it is moved onto its path, so no try of the server's
    // finds it with room for a connection.
    let [beside, socket] = ["beside.sock", "full.sock"].map(|name| served.folder.join(name));
    let full = Full::at(&beside);
    std::fs::rename(&beside, &socket).expect("the full socket is back");
    let untaken = stands(&mut page);
    assert!(first["since"].is_u64(), "it broke at no time: {first}");
    assert_eq!(
        (&untaken["reason"], &untaken["since"]),
        (&json!(UNTAKEN), &first["since"]),
        "a socket come back that takes no connection still read {}",
        first["reason"]
    );
    let daemon = full.opens(&[Does::Answers]);
    assert_eq!(
        told(&mut page),
        json!({"id": 1, "state": "live"}),
        "{}",
        daemon.or_too_slow(
            SOON,
            "a connection taken at last and answered brought no `live`"
        )
    );
}
