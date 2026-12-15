//! A line's cases: which window is passed one, what is said back, and
//! how each way a window fails to answer ends it, over the sockets
//! that stand in for windows' in a show's cases.

use std::sync::mpsc::TryRecvError;

use super::*;
use crate::show::AT_ONCE;
use crate::show::tests::{
    Does, PATIENCE, answered, full, sockets, takes_a_little_at_a_time, window,
};

/// A line a launcher says of a press that brought no cell.
const WORDS: &str = "Reopen brought no cell: its pi ended at once";

/// A window's record, by its process alone.
fn open(process: u32) -> Value {
    json!({"key": format!("window:{process}"), "kind": "window", "process": process})
}

/// A line of [`WORDS`] for the window of `process`.
fn line_for(process: u32) -> Value {
    json!({"ask": "say", "window": format!("window:{process}"), "words": WORDS})
}

/// What a window answers a line it said.
fn says_it(process: u32) -> Does {
    Does::Says(json!({"said": {"window": format!("window:{process}")}}))
}

/// A line answered with every socket taken as its window's, beside the
/// process of the window that was asked, where one was: the windows
/// standing in here are threads of this one process.
fn passed(
    sockets: &Path,
    windows: &[Value],
    asked: &Value,
    waits: Duration,
) -> (Value, Option<u32>) {
    // No other line is passed on beside it.
    let alone = Waiting::default();
    said_where(sockets, windows, asked, waits, &alone, &|_, _| true)
}

fn code_of(answer: &Value) -> &Value {
    &answer["error"]["code"]
}

/// What a refusal says in words.
fn words_of(answer: &Value) -> &str {
    answer["error"]["message"].as_str().unwrap_or_default()
}

#[test]
fn a_line_is_passed_to_the_window_named_as_its_words_alone() {
    let sockets = sockets("say-named");
    let first = window(&sockets, 31, says_it(31));
    let named = window(&sockets, 32, says_it(32));
    let windows = [open(31), open(32)];

    let (said, of) = passed(&sockets, &windows, &line_for(32), WAITS);

    assert_eq!(
        said,
        json!({"said": {"window": "window:32"}}),
        "what the window named answered, whole and with no id"
    );
    assert_eq!(of, Some(32), "the process that was asked");
    assert_eq!(
        named.recv_timeout(PATIENCE).ok(),
        Some(json!({"id": 1, "ask": "say", "words": WORDS})),
        "the ask a window takes at its own socket, and no name of a window in it"
    );
    assert_eq!(
        first.try_recv().err(),
        Some(TryRecvError::Empty),
        "the window listed first was passed a line that named another"
    );
}

#[test]
fn a_line_that_names_no_window_is_refused_at_once_and_none_is_asked() {
    let sockets = sockets("say-unnamed");
    let only = window(&sockets, 33, says_it(33));
    let windows = [open(33)];
    let an_hour = Duration::from_secs(3600);
    let unnamed = [
        json!({"ask": "say", "words": WORDS}),
        json!({"ask": "say", "window": null, "words": WORDS}),
    ];

    for asked in unnamed {
        let waited = {
            let (sockets, windows, asked) = (sockets.clone(), windows.clone(), asked.clone());
            answered(move || passed(&sockets, &windows, &asked, an_hour).0)
        };

        assert_eq!(
            waited.as_ref().map(code_of),
            Some(&json!("no-window")),
            "{asked}: the one window open was chosen for it, or it waited: {waited:?}"
        );
        let said = waited.unwrap_or_default();
        assert!(
            words_of(&said).contains("this one named none"),
            "{asked}: what it got wrong: {said}"
        );
    }
    assert_eq!(
        only.try_recv().err(),
        Some(TryRecvError::Empty),
        "a window was passed a line that named none"
    );
}

#[test]
fn a_line_for_a_window_not_listed_is_refused_and_no_other_is_asked() {
    let sockets = sockets("say-not-open");
    let open_one = window(&sockets, 34, says_it(34));
    // A socket that stands and is listed by nothing: no window's to
    // the daemon, so it is asked nothing whatever answers there.
    let unlisted = window(&sockets, 35, says_it(35));
    let windows = [open(34)];
    let not_listed = [
        (line_for(35), "window:35"),
        (line_for(36), "window:36"),
        (
            json!({"ask": "say", "window": 34, "words": WORDS}),
            "the one named",
        ),
        (
            json!({"ask": "say", "window": "a window of many words, none a key"}),
            "the one named",
        ),
    ];

    for (asked, named) in not_listed {
        let (said, of) = passed(&sockets, &windows, &asked, WAITS);

        assert_eq!(code_of(&said), "no-window", "{asked}: {said}");
        assert!(
            words_of(&said).starts_with(&format!("no ostiole window is open as {named},")),
            "{asked}: what is said back of the window it named: {said}"
        );
        assert_eq!(of, None, "{asked}: no process was asked");
    }
    for (asked_of_it, which) in [(open_one, "the one open"), (unlisted, "the one unlisted")] {
        assert_eq!(
            asked_of_it.try_recv().err(),
            Some(TryRecvError::Empty),
            "{which} was passed a line for a window not listed"
        );
    }
}

#[test]
fn what_a_window_refuses_of_a_line_is_said_in_its_own_words() {
    let sockets = sockets("say-refused");
    let refusals = [
        json!({"error": {"code": "bad-words", "message": "say takes one line"}}),
        json!({"error": {"code": "busy", "message": "this window took six lines"}}),
        // A show let go is passed over for the next window, and a line
        // has no next.
        json!({"error": {"code": "no-answer", "message": "this window let the line go"}}),
        json!({"error": {"code": "unknown-ask", "message": "no ask \"say\" here"}}),
    ];

    for (nth, refusal) in (40u32..).zip(refusals) {
        let _asked = window(&sockets, nth, Does::Says(refusal.clone()));

        let (said, of) = passed(&sockets, &[open(nth)], &line_for(nth), WAITS);

        assert_eq!(said, refusal, "the window's own refusal, whole");
        assert_eq!(of, Some(nth), "the process that refused it");
    }
}

#[test]
fn words_that_are_no_string_are_passed_as_asked_for_the_window_to_refuse() {
    let sockets = sockets("say-no-string");
    let refusal = json!({"error": {"code": "bad-words", "message": "say takes one line"}});
    let asked_of_it = window(&sockets, 45, Does::Says(refusal.clone()));
    let asked = [
        json!({"ask": "say", "window": "window:45"}),
        json!({"ask": "say", "window": "window:45", "words": ["two", "lines"]}),
    ];
    let passed_as = [json!(null), json!(["two", "lines"])];

    for (asked, words) in asked.iter().zip(passed_as) {
        let (said, _) = passed(&sockets, &[open(45)], asked, WAITS);

        assert_eq!(said, refusal, "{asked}: what a row takes is its window's");
        assert_eq!(
            asked_of_it.recv_timeout(PATIENCE).ok(),
            Some(json!({"id": 1, "ask": "say", "words": words})),
            "{asked}: its words as they were asked"
        );
    }
}

#[test]
fn a_window_that_says_nothing_to_a_line_is_too_slow_and_may_yet_say_it() {
    let sockets = sockets("say-silent");
    let _asked = window(&sockets, 46, Does::SaysNothing);
    // A wait short enough to run a case in, and long enough that a
    // host slow to run this thread on still has the line taken in it:
    // one that ran out before then would read as a line not taken.
    let a_second = Duration::from_secs(1);

    let (said, of) = passed(&sockets, &[open(46)], &line_for(46), a_second);

    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert_eq!(
        words_of(&said),
        "window:46 was passed the line and said nothing for 1 s, so the line may yet be said \
         on its row: say it again where a line said twice does no harm",
        "what a line its window may yet say is told"
    );
    assert_eq!(of, Some(46), "the process that was passed it");
}

#[test]
fn a_window_that_hangs_up_on_a_line_is_too_slow_whether_or_not_it_runs_on() {
    let sockets = sockets("say-hung-up");
    let does = [
        (Does::HangsUp, "runs on"),
        (Does::Ends, "ended, its name left"),
        (Does::Leaves, "ended, its name gone"),
    ];

    for (nth, (does, which)) in (50u32..).zip(does) {
        let _asked = window(&sockets, nth, does);

        let (said, of) = passed(&sockets, &[open(nth)], &line_for(nth), WAITS);

        assert_eq!(code_of(&said), "too-slow", "one that {which}: {said}");
        assert_eq!(
            words_of(&said),
            format!(
                "window:{nth} was passed the line and hung up with no answer, so the line may \
                 yet be said on its row: say it again where a line said twice does no harm"
            ),
            "one that {which}"
        );
        assert_eq!(of, Some(nth), "one that {which}: the process passed it");
    }
}

#[test]
fn a_window_whose_socket_is_gone_or_anothers_is_not_open_and_is_asked_nothing() {
    let sockets = sockets("say-gone");
    let anothers = window(&sockets, 56, says_it(56));
    let windows = [open(55), open(56)];

    let (gone, of_gone) = passed(&sockets, &windows, &line_for(55), WAITS);
    let alone = Waiting::default();
    let not_its = |_: &UnixStream, _: u32| false;
    let (posed, of_posed) = said_where(&sockets, &windows, &line_for(56), WAITS, &alone, &not_its);

    for (said, of, which) in [
        (gone, of_gone, "no socket"),
        (posed, of_posed, "a socket another process listens on"),
    ] {
        assert_eq!(code_of(&said), "no-window", "listed with {which}: {said}");
        assert_eq!(of, None, "listed with {which}: no process was asked");
    }
    // The connection made to learn whose socket it is says nothing.
    assert_eq!(
        anothers.recv_timeout(Duration::from_millis(200)).ok(),
        None,
        "a socket another process listens on was passed the line"
    );
}

#[test]
fn a_socket_that_takes_no_connection_is_too_slow_with_nothing_said() {
    let sockets = sockets("say-unreached");
    let _full = full(&sockets, 57);

    let came = answered(move || {
        let a_moment = Duration::from_millis(50);
        let (said, of) = passed(&sockets, &[open(57)], &line_for(57), a_moment);
        json!({"code": code_of(&said), "words": words_of(&said), "of": of})
    });

    assert_eq!(
        came,
        Some(json!({
            "code": "too-slow",
            "words": "window:57 didn't take the line within 0 s, so nothing was said: say it \
                      again, or name another window from a list of the kind \"window\"",
            "of": null,
        })),
        "a socket whose queue is full was waited on for ever, is said to have been passed \
         the line, or has a process named that the kernel named none at"
    );
}

#[test]
fn a_window_that_takes_the_connection_and_not_the_line_is_too_slow_with_nothing_said() {
    let sockets = sockets("say-untaken");
    takes_a_little_at_a_time(&sockets, 59);
    // Words past what a socket holds unread, so the line is written
    // only as fast as it's taken. A row takes none so long, and the
    // daemon reads none, so it passes these as it would any.
    let long = json!({"ask": "say", "window": "window:59", "words": "x".repeat(8 << 20)});

    let came = answered(move || {
        let a_moment = Duration::from_millis(300);
        let (said, of) = passed(&sockets, &[open(59)], &long, a_moment);
        json!({"code": code_of(&said), "words": words_of(&said), "of": of})
    });

    assert_eq!(
        came,
        Some(json!({
            "code": "too-slow",
            "words": "window:59 didn't take the line within 0 s, so nothing was said: say it \
                      again, or name another window from a list of the kind \"window\"",
            "of": 59,
        })),
        "the line was written past its one wait, is said to have been passed whole, or the \
         process that took its connection goes unsaid"
    );
}

#[test]
fn a_line_goes_only_to_a_socket_the_process_it_is_named_for_listens_on() {
    let own = std::process::id();
    let sockets = sockets("say-kernels-word");
    let its_own = window(&sockets, own, says_it(own));
    // The machine's first process lives, and isn't what listens here.
    let posing = window(&sockets, 1, says_it(1));
    let windows = [open(own), open(1)];
    let alone = Waiting::default();

    let (taken, of_taken) = said(&sockets, &windows, &line_for(own), WAITS, &alone);
    let (posed, of_posed) = said(&sockets, &windows, &line_for(1), WAITS, &alone);

    assert_eq!(
        (taken, of_taken),
        (
            json!({"said": {"window": format!("window:{own}")}}),
            Some(own)
        ),
        "a socket its own process listens on wasn't passed the line"
    );
    assert_eq!(
        (code_of(&posed), of_posed),
        (&json!("no-window"), None),
        "a socket another process listens on is taken as its window's: {posed}"
    );
    assert_eq!(
        its_own.try_iter().count(),
        1,
        "the socket its own process listens on was passed the one line"
    );
    // Long enough for what stands in to say it was asked, were it.
    assert!(
        posing.recv_timeout(Duration::from_millis(200)).is_err(),
        "a socket its window's process doesn't listen on was passed a line"
    );
}

#[test]
fn a_line_past_as_many_as_are_passed_on_at_once_is_refused_and_asks_no_window() {
    let sockets = sockets("say-full");
    let asked_of_it = window(&sockets, 58, says_it(58));
    let waiting = Waiting::default();
    let held: Vec<_> = (0..AT_ONCE).map(|_| waiting.place()).collect();
    assert!(
        held.iter().all(Option::is_some),
        "as many places as are passed on at once are there to hold"
    );
    let its = |_: &UnixStream, _: u32| true;

    let (full, of) = said_where(&sockets, &[open(58)], &line_for(58), WAITS, &waiting, &its);
    let (unnamed, _) = said_where(
        &sockets,
        &[open(58)],
        &json!({"ask": "say", "words": WORDS}),
        WAITS,
        &waiting,
        &its,
    );
    drop(held);
    let (after, _) = said_where(&sockets, &[open(58)], &line_for(58), WAITS, &waiting, &its);

    assert_eq!(code_of(&full), "busy", "one past as many: {full}");
    assert_eq!(of, None, "one past as many asked no process");
    assert_eq!(
        code_of(&unnamed),
        "no-window",
        "one with no window to ask is refused as it was, however many wait: {unnamed}"
    );
    assert_eq!(
        after,
        json!({"said": {"window": "window:58"}}),
        "one asked once a place is let go"
    );
    assert_eq!(
        asked_of_it.try_iter().count(),
        1,
        "the window was passed the one line that had a place"
    );
}

#[test]
fn every_refusal_of_the_daemon_s_own_is_short_enough_to_say() {
    let sockets = sockets("say-short");
    let _silent = window(&sockets, 4_194_304, Does::SaysNothing);
    let _hangs_up = window(&sockets, 4_194_303, Does::HangsUp);
    let windows = [open(4_194_304), open(4_194_303)];
    let full = Waiting::default();
    let _held: Vec<_> = (0..AT_ONCE).map(|_| full.place()).collect();
    let its = |_: &UnixStream, _: u32| true;
    let longest_key = format!("window:{}", "9".repeat(17));
    let a_moment = Duration::from_millis(200);

    let refusals = [
        passed(&sockets, &windows, &json!({"ask": "say"}), WAITS).0,
        passed(
            &sockets,
            &windows,
            &json!({"ask": "say", "window": longest_key}),
            WAITS,
        )
        .0,
        said_where(&sockets, &windows, &line_for(4_194_304), WAITS, &full, &its).0,
        passed(&sockets, &windows, &line_for(4_194_304), a_moment).0,
        passed(&sockets, &windows, &line_for(4_194_303), WAITS).0,
    ];

    let codes: Vec<_> = refusals.iter().map(code_of).collect();
    assert_eq!(
        codes,
        ["no-window", "no-window", "busy", "too-slow", "too-slow"],
        "each refusal the daemon words itself"
    );
    for said in &refusals {
        let long = words_of(said).chars().count();
        assert!((1..=240).contains(&long), "{long} letters of words: {said}");
    }
}

/// The daemon's whole wait on a line, as it is asked of it.
const WAITS: Duration = crate::show::WAITS;
