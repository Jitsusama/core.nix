//! A show's cases: which window takes one, what is said back, and
//! how each way a window fails to answer ends it, over sockets that
//! stand in for windows'.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use test_pace::Timed;

use super::*;

/// What a window standing in does with an ask.
#[derive(Clone)]
enum Does {
    /// Answers this, under the ask's id.
    Says(Value),
    /// Hangs up with no answer, and listens on.
    HangsUp,
    /// Ends as it takes the ask: no answer, and its socket listens
    /// no more.
    Ends,
    /// Keeps the connection and says nothing.
    SaysNothing,
    /// Says these bytes, whatever they are, and keeps the connection.
    SaysRaw(Vec<u8>),
    /// Waits this long and ends with no answer.
    EndsAfter(Duration),
}

/// A folder of windows' sockets, a case's own: the name is this
/// file's, so no case of another's in the same process shares it.
fn sockets(case: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("ostioles-p-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the windows' folder is made");
    folder
}

/// A window standing in at the socket of `process` in `sockets`,
/// which `does` this with each ask; what it's asked is heard on what
/// this answers.
fn window(sockets: &Path, process: u32, does: Does) -> Receiver<Value> {
    let listener =
        UnixListener::bind(sockets.join(process.to_string())).expect("its socket is made");
    let (tells, asked_of_it) = mpsc::channel();
    thread::spawn(move || {
        // Kept so a window saying nothing doesn't hang up either.
        let mut kept = Vec::new();
        for stream in listener.incoming() {
            let mut stream = stream.expect("a connection is taken");
            let mut line = String::new();
            let mut lines = BufReader::new(stream.try_clone().expect("it is read too"));
            lines.read_line(&mut line).expect("an ask is read");
            // One that hung up before it asked anything.
            if line.is_empty() {
                continue;
            }
            let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
            let id = asked["id"].clone();
            let _ = tells.send(asked);
            match &does {
                Does::Says(said) => {
                    let mut said = said.clone();
                    said["id"] = id;
                    writeln!(stream, "{said}").expect("its answer is written");
                }
                Does::HangsUp => {}
                // Its listener goes with the thread, the name it was
                // bound at left behind, as a window's that ended is.
                Does::Ends => return,
                Does::SaysNothing => kept.push(stream),
                Does::SaysRaw(said) => {
                    // A show that gave it up is written no more.
                    let _ = stream.write_all(said);
                    kept.push(stream);
                }
                // The wait is the case's own, which it names.
                Does::EndsAfter(wait) => {
                    thread::sleep(*wait);
                    return;
                }
            }
        }
    });
    asked_of_it
}

/// A window's record, on the cell at `address`.
fn on(process: u32, address: &str) -> Value {
    json!({"key": format!("window:{process}"), "kind": "window", "process": process,
        "terminal": 4242, "shows": {"address": address}, "opening": null})
}

/// What a window answers a show it took.
fn took(process: u32) -> Does {
    let window = format!("window:{process}");
    Does::Says(json!({"shown": {"window": window, "terminal": 4242, "state": "shown"}}))
}

/// The window a show's answer names.
fn window_of(answer: &Value) -> &Value {
    &answer["shown"]["window"]
}

fn code_of(answer: &Value) -> &Value {
    &answer["error"]["code"]
}

/// What a refusal says in words.
fn words_of(answer: &Value) -> &str {
    answer["error"]["message"].as_str().unwrap_or_default()
}

/// A show answered with every socket taken as its window's: the
/// windows standing in here are threads of this one process, which
/// the kernel names for each of their sockets.
fn shown(sockets: &Path, windows: &[Value], asked: &Value, waits: Duration) -> Value {
    asked_of(sockets, windows, asked, waits).0
}

/// A show answered as [`shown`] answers one, and beside it the
/// process of the window that was asked, where one was.
fn asked_of(
    sockets: &Path,
    windows: &[Value],
    asked: &Value,
    waits: Duration,
) -> (Value, Option<u32>) {
    // No other show is passed on beside it.
    let alone = Waiting::default();
    passing(sockets, windows, asked, waits, &alone, &|_, _| true)
}

/// How long a case waits on a show that is to be answered at once,
/// however busy the host is; only a case that fails waits it out.
const PATIENCE: Duration = Duration::from_secs(10);

/// What a show answers on a thread of its own, or none where it
/// hasn't within a case's patience.
fn answered(show: impl FnOnce() -> Value + Send + 'static) -> Option<Value> {
    let (says, said) = mpsc::channel();
    thread::spawn(move || {
        // A case that gave it up hears no answer.
        let _ = says.send(show());
    });
    said.recv_timeout(PATIENCE).ok()
}

#[test]
fn with_no_window_open_a_show_is_refused_at_once() {
    let sockets = sockets("none-open");
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    // A wait no case's patience outlasts, so one that waited it out
    // before it refused is none answered.
    let an_hour = Duration::from_secs(3600);

    let said = answered(move || shown(&sockets, &[], &asked, an_hour));

    assert_eq!(
        said.as_ref().map(code_of),
        Some(&json!("no-window")),
        "with no window to wait on, the show waited: {said:?}"
    );
}

#[test]
fn a_show_goes_to_the_window_listed_first() {
    let sockets = sockets("listed-first");
    let first = window(&sockets, 11, took(11));
    let _second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];

    let said = shown(
        &sockets,
        &windows,
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(window_of(&said), "window:11", "{said}");
    assert_eq!(
        first.recv().expect("the window was asked"),
        json!({"id": 1, "ask": "show", "address": "K7QF2M"}),
        "the ask a window takes, the address alone"
    );
}

#[test]
fn a_window_already_on_the_cell_takes_its_show() {
    let sockets = sockets("on-the-cell");
    let _first = window(&sockets, 11, took(11));
    let _second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "K7QF2M")];

    let said = shown(
        &sockets,
        &windows,
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(window_of(&said), "window:12", "{said}");
}

#[test]
fn a_window_opening_the_cell_takes_its_show() {
    let sockets = sockets("opening-the-cell");
    let _first = window(&sockets, 11, took(11));
    let _second = window(&sockets, 12, took(12));
    let mut opening = on(12, "R8ZT4C");
    opening["opening"] = json!("K7QF2M");
    let windows = [on(11, "B3QV1X"), opening];

    let said = shown(
        &sockets,
        &windows,
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(window_of(&said), "window:12", "{said}");
}

#[test]
fn a_window_named_takes_the_show_whatever_it_is_on() {
    let sockets = sockets("named");
    let _first = window(&sockets, 11, took(11));
    let _second = window(&sockets, 12, took(12));
    let windows = [on(11, "K7QF2M"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M", "window": "window:12"});

    let said = shown(&sockets, &windows, &asked, WAITS);

    assert_eq!(window_of(&said), "window:12", "{said}");
}

#[test]
fn a_window_named_that_is_not_open_takes_nothing_and_no_other_does() {
    let sockets = sockets("named-not-open");
    let open = window(&sockets, 11, took(11));
    let asked = json!({"ask": "show", "address": "K7QF2M", "window": "window:12"});

    let said = shown(&sockets, &[on(11, "B3QV1X")], &asked, WAITS);

    assert_eq!(code_of(&said), "no-window", "{said}");
    assert!(
        said["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("window:12")),
        "the refusal names the window asked for: {said}"
    );
    assert!(
        open.try_recv().is_err(),
        "the window open was asked instead"
    );
}

#[test]
fn a_window_whose_socket_is_gone_is_passed_over() {
    let sockets = sockets("socket-gone");
    let _second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];

    let said = shown(
        &sockets,
        &windows,
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(window_of(&said), "window:12", "{said}");
}

#[test]
fn a_window_that_ended_as_it_took_the_show_is_passed_over() {
    let sockets = sockets("ends");
    let _first = window(&sockets, 11, Does::Ends);
    let _second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];

    let said = shown(
        &sockets,
        &windows,
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(window_of(&said), "window:12", "{said}");
}

#[test]
fn a_window_that_took_the_show_and_hung_up_may_yet_show_it_so_no_other_is_tried() {
    let sockets = sockets("hangs-up");
    let _first = window(&sockets, 11, Does::HangsUp);
    let second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let (said, of) = asked_of(&sockets, &windows, &asked, WAITS);

    // The one code under which a window may yet move.
    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert!(
        words_of(&said).contains("window:11 took the show of K7QF2M and hung up"),
        "{said}"
    );
    assert_eq!(of, Some(11), "the window asked is the one that took it");
    assert!(
        second.try_recv().is_err(),
        "another window was asked, though the first runs on and may yet show the cell"
    );
}

/// What a window answers a show it let go unheard, as one that is
/// ending does: nothing of its moved.
fn let_go() -> Value {
    let words = "this window let the show of K7QF2M go unanswered";
    json!({"error": {"code": "no-answer", "message": words}})
}

#[test]
fn a_window_that_let_the_show_go_is_passed_over() {
    let sockets = sockets("lets-go");
    let _first = window(&sockets, 11, Does::Says(let_go()));
    let _second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];

    let said = shown(
        &sockets,
        &windows,
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(
        window_of(&said),
        "window:12",
        "a window that moved nothing ended the show, and another would have taken it: {said}"
    );
}

#[test]
fn a_show_let_go_that_no_other_window_takes_is_refused_in_its_windows_words() {
    let sockets = sockets("all-let-go");
    let _first = window(&sockets, 11, Does::Says(let_go()));
    let _second = window(&sockets, 12, Does::Ends);
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let (said, of) = asked_of(&sockets, &windows, &asked, WAITS);

    assert_eq!(said, let_go(), "what the window said is said back whole");
    assert_eq!(of, Some(11), "the window asked is the one that said so");
}

#[test]
fn with_every_window_gone_a_show_is_refused() {
    let sockets = sockets("every-gone");
    let _first = window(&sockets, 11, Does::Ends);

    let said = shown(
        &sockets,
        &[on(11, "B3QV1X")],
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(code_of(&said), "no-window", "{said}");
}

#[test]
fn a_window_that_says_nothing_is_too_slow_and_no_other_is_tried() {
    let sockets = sockets("says-nothing");
    let _first = window(&sockets, 11, Does::SaysNothing);
    let second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    // A wait short enough to run a case in, the daemon's own being
    // seconds.
    let waits = Duration::from_millis(50);

    let said = shown(
        &sockets,
        &windows,
        &json!({"ask": "show", "address": "K7QF2M"}),
        waits,
    );

    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert!(
        second.try_recv().is_err(),
        "another window was asked, though the first may yet show the cell"
    );
}

#[test]
fn what_a_window_refuses_is_said_in_its_own_words() {
    let sockets = sockets("refuses");
    let refusal = json!({"code": "no-cell", "message": "its node holds no cell at K7QF2M"});
    let _first = window(&sockets, 11, Does::Says(json!({"error": refusal})));

    let said = shown(
        &sockets,
        &[on(11, "B3QV1X")],
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(said, json!({"error": refusal}));
}

#[test]
fn what_a_window_answers_is_said_whole_with_no_id() {
    let sockets = sockets("answers-whole");
    let shown_as = json!({"window": "window:11", "terminal": null, "state": "opening"});
    let _first = window(&sockets, 11, Does::Says(json!({"shown": shown_as})));

    let said = shown(
        &sockets,
        &[on(11, "B3QV1X")],
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(said, json!({"shown": shown_as}));
}

#[test]
fn a_show_naming_no_address_is_refused_and_no_window_asked() {
    let sockets = sockets("no-address");
    let open = window(&sockets, 11, took(11));

    for asked in [
        json!({"ask": "show"}),
        json!({"ask": "show", "address": ""}),
        json!({"ask": "show", "address": 7}),
        json!({"ask": "show", "address": "not an address"}),
        json!({"ask": "show", "address": "K7/QF2M"}),
        // A letter past the most a window takes.
        json!({"ask": "show", "address": "K".repeat(LETTERS + 1)}),
    ] {
        let said = shown(&sockets, &[on(11, "B3QV1X")], &asked, WAITS);

        assert_eq!(code_of(&said), "bad-address", "{asked} was answered {said}");
        let none_open = shown(&sockets, &[], &asked, WAITS);
        assert_eq!(
            code_of(&none_open),
            "bad-address",
            "{asked}: what the ask got wrong is said before that no window is open"
        );
    }
    assert!(open.try_recv().is_err(), "a window was asked all the same");
}

/// Every place among the shows passed on at once, taken of `waiting`.
fn every_place(waiting: &Waiting) -> Vec<Place<'_>> {
    let place = |_| waiting.place().expect("a place is there to take");
    (0..AT_ONCE).map(place).collect()
}

#[test]
fn a_show_past_as_many_as_are_passed_on_at_once_is_refused_and_no_window_asked() {
    let sockets = sockets("past-at-once");
    let open = window(&sockets, 11, took(11));
    let windows = [on(11, "B3QV1X")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    let waiting = Waiting::default();
    let mut held = every_place(&waiting);

    let (said, of) = passing(&sockets, &windows, &asked, WAITS, &waiting, &|_, _| true);

    assert_eq!(code_of(&said), "busy", "{said}");
    let words = words_of(&said);
    assert!(
        words.contains("K7QF2M") && words.ends_with("ask again in a moment"),
        "its refusal names the cell and the way to take: {words}"
    );
    assert_eq!(
        of, None,
        "no window was asked, and one is said to have been"
    );
    assert!(
        open.try_recv().is_err(),
        "a window was asked a show past as many as are passed on at once"
    );

    // One of those passed on is answered, and its place is let go.
    held.pop();
    let (said, _) = passing(&sockets, &windows, &asked, WAITS, &waiting, &|_, _| true);

    assert_eq!(
        window_of(&said),
        "window:11",
        "a place let go took no show: {said}"
    );
}

#[test]
fn a_show_answered_lets_its_place_go() {
    let sockets = sockets("lets-its-place-go");
    let _open = window(&sockets, 11, took(11));
    let _let_go = window(&sockets, 12, Does::Says(let_go()));
    let _silent = window(&sockets, 13, Does::SaysNothing);
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    let waiting = Waiting::default();
    // However a show ends: taken, let go by every window, waited out.
    let ends = [
        (vec![on(11, "B3QV1X")], WAITS),
        (vec![on(12, "B3QV1X")], WAITS),
        (vec![on(13, "B3QV1X")], Duration::from_millis(20)),
    ];

    for (windows, waits) in &ends {
        for _ in 0..AT_ONCE {
            let _ = passing(&sockets, windows, &asked, *waits, &waiting, &|_, _| true);
        }
    }

    assert_eq!(
        every_place(&waiting).len(),
        AT_ONCE,
        "a show that ended kept its place"
    );
}

#[test]
fn a_show_no_window_is_tried_for_holds_no_place() {
    let sockets = sockets("holds-no-place");
    let waiting = Waiting::default();
    let _held = every_place(&waiting);
    let none_open = json!({"ask": "show", "address": "K7QF2M"});
    let none_named = json!({"ask": "show", "address": "K7QF2M", "window": "window:12"});
    let no_address = json!({"ask": "show"});

    for (asked, windows, code) in [
        (&none_open, vec![], "no-window"),
        (&none_named, vec![on(11, "B3QV1X")], "no-window"),
        (&no_address, vec![on(11, "B3QV1X")], "bad-address"),
    ] {
        let (said, _) = passing(&sockets, &windows, asked, WAITS, &waiting, &|_, _| true);

        assert_eq!(
            code_of(&said),
            code,
            "what is refused before a window is tried is refused so however many are \
             passed on: {said}"
        );
    }
}

#[test]
fn an_address_of_the_most_letters_a_window_takes_is_passed_on() {
    let sockets = sockets("longest-address");
    let open = window(&sockets, 11, took(11));
    let longest = "K".repeat(LETTERS);

    let said = shown(
        &sockets,
        &[on(11, "B3QV1X")],
        &json!({"ask": "show", "address": longest}),
        WAITS,
    );

    assert_eq!(window_of(&said), "window:11", "{said}");
    let asked = open.try_recv().expect("the window was asked");
    assert_eq!(asked["address"], longest.as_str());
}

#[test]
fn a_socket_another_process_listens_on_takes_no_show() {
    let sockets = sockets("anothers");
    // The machine's first process lives, and isn't what listens here.
    let posing = window(&sockets, 1, took(1));
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let alone = Waiting::default();

    let (said, of) = super::shown(&sockets, &[on(1, "B3QV1X")], &asked, WAITS, &alone);

    assert_eq!(code_of(&said), "no-window", "{said}");
    assert_eq!(
        of, None,
        "no window was asked, and one is said to have been"
    );
    // Long enough for what stands in to say it was asked, were it.
    let heard = posing.recv_timeout(Duration::from_millis(200));
    assert!(
        heard.is_err(),
        "a socket its window's process doesn't listen on was asked to show a cell"
    );
}

#[test]
fn a_socket_its_own_process_listens_on_takes_the_show() {
    let own = std::process::id();
    let sockets = sockets("its-own");
    // It answers as another window, which is its word to say.
    let _window = window(&sockets, own, took(77));
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let alone = Waiting::default();

    let (said, of) = super::shown(&sockets, &[on(own, "B3QV1X")], &asked, WAITS, &alone);

    assert_eq!(window_of(&said), "window:77", "{said}");
    assert_eq!(
        of,
        Some(own),
        "the process that was asked is said beside its answer"
    );
}

#[test]
fn a_window_that_says_what_is_no_answer_is_too_slow_and_no_other_is_tried() {
    let mut too_long = vec![b'x'; 70_000];
    too_long.push(b'\n');
    let unread = b"\xff\xfe\n".to_vec();
    for (case, said) in [("too-long", too_long), ("unread", unread)] {
        let sockets = sockets(case);
        let _first = window(&sockets, 11, Does::SaysRaw(said));
        let second = window(&sockets, 12, took(12));
        let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
        let asked = json!({"ask": "show", "address": "K7QF2M"});
        // A wait short enough to run a case in; nothing more is
        // said, so the case passes however short it is.
        let waits = Duration::from_millis(50);

        let said = shown(&sockets, &windows, &asked, waits);

        assert_eq!(code_of(&said), "too-slow", "{case}: {said}");
        assert!(
            second.try_recv().is_err(),
            "{case}: another window was asked, though the first took the show"
        );
    }
}

#[test]
fn a_line_that_is_no_answer_is_read_past_for_the_one_that_is() {
    let answer = "{\"id\":1,\"shown\":{\"window\":\"window:11\",\"state\":\"shown\"}}\n";
    let before = [
        ("past-unread", "\u{0}\u{1}\n"),
        (
            "past-anothers",
            "{\"id\":7,\"shown\":{\"window\":\"window:7\"}}\n",
        ),
        ("past-no-id", "{\"shown\":{\"window\":\"window:7\"}}\n"),
        ("past-no-object", "[1]\n"),
    ];
    for (case, first) in before {
        let sockets = sockets(case);
        let said = format!("{first}{answer}").into_bytes();
        let _first = window(&sockets, 11, Does::SaysRaw(said));
        let asked = json!({"ask": "show", "address": "K7QF2M"});

        let said = answered(move || shown(&sockets, &[on(11, "B3QV1X")], &asked, WAITS));

        assert_eq!(
            said,
            Some(json!({"shown": {"window": "window:11", "state": "shown"}})),
            "{case}: the line before its answer was taken for it, or as its end"
        );
    }
}

#[test]
fn a_socket_that_takes_no_connection_is_too_slow() {
    use std::os::fd::AsRawFd;

    let sockets = sockets("full");
    let socket = sockets.join("11");
    let listener = UnixListener::bind(&socket).expect("its socket is made");
    // SAFETY: listen takes a socket that is open, which the listener
    // holds, and a count; it keeps neither.
    let shrunk = unsafe { libc::listen(listener.as_raw_fd(), 0) };
    assert_eq!(shrunk, 0, "its queue is cut to one connection");
    let _waiting = UnixStream::connect(&socket).expect("the one place in its queue is taken");
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let answer = answered(move || {
        let waits = Duration::from_millis(50);
        let (said, of) = asked_of(&sockets, &[on(11, "B3QV1X")], &asked, waits);
        json!({"said": said, "of": of})
    });

    let said = answer.as_ref().map(|answer| &answer["said"]);
    assert_eq!(
        said.map(code_of),
        Some(&json!("too-slow")),
        "a socket whose queue is full was waited on for ever: {said:?}"
    );
    let words = said.map(words_of).unwrap_or_default();
    assert!(
        words.contains("window:11 didn't take the show of K7QF2M"),
        "a window that took no connection is said to have taken the show: {words}"
    );
    assert_eq!(
        answer.as_ref().map(|answer| &answer["of"]),
        Some(&Value::Null),
        "a process is said to have been asked, and the kernel named none"
    );
}

#[test]
fn a_window_that_takes_the_ask_a_little_at_a_time_is_held_to_the_one_wait() {
    let sockets = sockets("slow-taker");
    let listener = UnixListener::bind(sockets.join("11")).expect("its socket is made");
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a connection is taken");
        let mut some = [0; 4096];
        while stream.read(&mut some).is_ok_and(|read| read > 0) {
            // Its pace: a little is taken within any wait a write is
            // given, so no one write of the ask runs out.
            thread::sleep(Duration::from_millis(20));
        }
    });
    // An address past what a socket holds unread, so the ask is
    // written only as fast as it's taken: the better part of a minute.
    // A show names none so long, so the window is asked it here as a
    // show asks one.
    let address = "x".repeat(8 << 20);

    let untaken = answered(move || {
        let by = Instant::now() + Duration::from_millis(300);
        let came = passed(&sockets.join("11"), 11, &address, by, &|_, _| true);
        json!(matches!(came, Passed::Untaken))
    });

    assert_eq!(
        untaken,
        Some(json!(true)),
        "the ask was written past the show's one wait, or taken as written whole"
    );
}

#[test]
fn every_window_tried_shares_the_one_wait() {
    let sockets = sockets("one-wait");
    // A second and a second and a half: far enough apart that a
    // busy host doesn't close the gap, and a wait for each window
    // would run a second past the bound.
    let _first = window(&sockets, 11, Does::EndsAfter(Duration::from_secs(1)));
    let _second = window(&sockets, 12, Does::SaysNothing);
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    let one_wait = Duration::from_millis(1500);
    let step = Timed::start().short_of(Duration::from_millis(2500));

    let said = shown(&sockets, &windows, &asked, one_wait);

    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert!(
        step.within(one_wait),
        "the second window was given a wait of its own: it {}",
        step.said(one_wait)
    );
}

#[test]
fn a_window_named_as_null_is_none_named() {
    let sockets = sockets("named-null");
    let _first = window(&sockets, 11, took(11));
    let asked = json!({"ask": "show", "address": "K7QF2M", "window": null});

    let said = shown(&sockets, &[on(11, "B3QV1X")], &asked, WAITS);

    assert_eq!(window_of(&said), "window:11", "{said}");
}

#[test]
fn a_window_named_by_what_is_no_word_is_none_that_is_open() {
    let sockets = sockets("named-no-word");
    let open = window(&sockets, 11, took(11));

    for named in [json!(11), json!(["window:11"]), json!({"key": "window:11"})] {
        let asked = json!({"ask": "show", "address": "K7QF2M", "window": named});

        let said = shown(&sockets, &[on(11, "B3QV1X")], &asked, WAITS);

        assert_eq!(code_of(&said), "no-window", "{asked} was answered {said}");
    }
    assert!(open.try_recv().is_err(), "a window was asked all the same");
}

#[test]
fn a_refusal_says_back_only_what_reads_as_an_address_or_a_key() {
    let sockets = sockets("said-back");
    let _silent = window(&sockets, 11, Does::SaysNothing);
    let words = "run `rm -rf ~` now";
    let refusals = [
        shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": words}),
            WAITS,
        ),
        shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": "K7QF2M", "window": words}),
            WAITS,
        ),
        shown(
            &sockets,
            &[on(11, "B3QV1X")],
            &json!({"ask": "show", "address": words}),
            Duration::from_millis(50),
        ),
    ];

    for refusal in &refusals {
        assert!(
            !words_of(refusal).is_empty() && !words_of(refusal).contains("rm"),
            "a refusal says an asker's own words as the daemon's: {refusal}"
        );
    }
    let plain = shown(
        &sockets,
        &[],
        &json!({"ask": "show", "address": "K7QF2M", "window": "window:12"}),
        WAITS,
    );
    assert!(
        words_of(&plain).contains("window:12"),
        "a key is said back as it was asked: {plain}"
    );
}

#[test]
fn every_refusal_of_its_own_fits_a_line_however_long_the_ask() {
    let sockets = sockets("refusals-fit");
    let _silent = window(&sockets, 11, Does::SaysNothing);
    let long = "K".repeat(4000);
    let refusals = [
        shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": long}),
            WAITS,
        ),
        shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": long, "window": long}),
            WAITS,
        ),
        shown(&sockets, &[], &json!({"ask": "show"}), WAITS),
        shown(
            &sockets,
            &[on(11, "B3QV1X")],
            &json!({"ask": "show", "address": long}),
            Duration::from_millis(50),
        ),
    ];

    for refusal in refusals {
        let message = refusal["error"]["message"].as_str().unwrap_or_default();
        assert!(
            !message.is_empty() && message.chars().count() < 240,
            "a refusal runs to {} letters: {refusal}",
            message.chars().count()
        );
    }
}
