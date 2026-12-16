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

// How many shows are passed on at once.
mod at_once;
// A window that hangs up on a show it took.
mod hung_up;
// What a refusal of the daemon's own says back of the ask.
mod said_back;

/// What a window standing in does with an ask, a line's to say as
/// much as a show's (../say/tests.rs).
#[derive(Clone)]
pub(crate) enum Does {
    /// Answers this, under the ask's id.
    Says(Value),
    /// Hangs up with no answer, and listens on.
    HangsUp,
    /// Ends as it takes the ask, its socket first: no answer, and no
    /// connection taken after.
    Ends,
    /// Ends as it takes the ask and takes its name away first, as a
    /// window that closes in order does: no answer, and no socket.
    Leaves,
    /// Ends as it takes the ask, its socket last: no answer, and one
    /// connection more is taken that nothing answers, as a window
    /// killed outright may leave it.
    Lingers,
    /// Keeps the connection and says nothing.
    SaysNothing,
    /// Says these bytes, whatever they are, and keeps the connection.
    SaysRaw(Vec<u8>),
    /// Waits this long and ends with no answer.
    EndsAfter(Duration),
}

/// A folder of windows' sockets, a case's own: the name is this
/// file's, so no case of another's in the same process shares it.
pub(crate) fn sockets(case: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("ostioles-p-{case}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the windows' folder is made");
    folder
}

/// A socket named for `process` in `sockets` that takes no connection
/// more: its queue holds one, which is made here and never taken. Both
/// ends are given to be kept for as long as it is to stay full.
pub(crate) fn full(sockets: &Path, process: u32) -> (UnixListener, UnixStream) {
    use std::os::fd::AsRawFd;

    let socket = sockets.join(process.to_string());
    let listener = UnixListener::bind(&socket).expect("its socket is made");
    // SAFETY: listen takes a socket that is open, which the listener
    // holds, and a count; it keeps neither.
    let shrunk = unsafe { libc::listen(listener.as_raw_fd(), 0) };
    assert_eq!(shrunk, 0, "its queue is cut to one connection");
    let waiting = UnixStream::connect(&socket).expect("the one place in its queue is taken");
    (listener, waiting)
}

/// A socket named for `process` in `sockets` whose window takes what
/// it is written a little at a time and answers nothing. A little is
/// taken within any wait a write is given, so no one write of an ask
/// runs out, and an ask past what a socket holds unread is written
/// only as fast as it's taken.
pub(crate) fn takes_a_little_at_a_time(sockets: &Path, process: u32) {
    let socket = sockets.join(process.to_string());
    let listener = UnixListener::bind(socket).expect("its socket is made");
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a connection is taken");
        let mut some = [0; 4096];
        while stream.read(&mut some).is_ok_and(|read| read > 0) {
            thread::sleep(Duration::from_millis(20));
        }
    });
}

/// Waits until `listener` has a connection to take, and takes none.
fn connected_to(listener: &UnixListener) {
    use rustix::event::{PollFd, PollFlags, poll};
    use rustix::io::Errno;

    let mut made = [PollFd::new(listener, PollFlags::IN)];
    // Waited on again where a signal cut the wait short.
    while poll(&mut made, None) == Err(Errno::INTR) {}
}

/// A window standing in at the socket of `process` in `sockets`,
/// which `does` this with each ask but a hello; what it's asked is
/// heard on what this answers. It answers a hello, as any window that
/// runs does.
pub(crate) fn window(sockets: &Path, process: u32, does: Does) -> Receiver<Value> {
    let socket = sockets.join(process.to_string());
    let listener = UnixListener::bind(&socket).expect("its socket is made");
    let (tells, asked_of_it) = mpsc::channel();
    thread::spawn(move || {
        // Kept so a window saying nothing doesn't hang up either.
        let mut kept = Vec::new();
        loop {
            let (mut stream, _) = listener.accept().expect("a connection is taken");
            let mut line = String::new();
            let mut lines = BufReader::new(stream.try_clone().expect("it is read too"));
            lines.read_line(&mut line).expect("an ask is read");
            // One that hung up before it asked anything.
            if line.is_empty() {
                continue;
            }
            let asked: Value = serde_json::from_str(&line).expect("an ask is JSON");
            let id = asked["id"].clone();
            if asked["ask"] == "hello" {
                let _ = writeln!(stream, "{}", json!({"id": id, "hello": {}}));
                continue;
            }
            let _ = tells.send(asked);
            match &does {
                Does::Says(said) => {
                    let mut said = said.clone();
                    said["id"] = id;
                    writeln!(stream, "{said}").expect("its answer is written");
                }
                Does::HangsUp => {}
                // Its listener goes and then its connection, so the
                // hang-up is read with nothing listening; the name it
                // was bound at is left behind.
                Does::Ends => {
                    drop(listener);
                    drop((lines, stream));
                    return;
                }
                Does::Leaves => {
                    std::fs::remove_file(&socket).expect("its name is taken away");
                    drop(listener);
                    drop((lines, stream));
                    return;
                }
                // Its connection goes first, and its listener only
                // once one more is made to it: no clock says how long
                // the two are apart, so whoever reads the hang-up
                // finds a socket that takes a connection, however
                // late it looks.
                Does::Lingers => {
                    drop((lines, stream));
                    connected_to(&listener);
                    return;
                }
                Does::SaysNothing => kept.push(stream),
                Does::SaysRaw(said) => {
                    // A show that gave it up is written no more.
                    let _ = stream.write_all(said);
                    kept.push(stream);
                }
                // The wait is the case's own, which it names.
                Does::EndsAfter(wait) => {
                    thread::sleep(*wait);
                    drop(listener);
                    drop((lines, stream));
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

/// A show answered as the daemon passes one on, a socket taken as its
/// window's where `its` says so, and nothing told of a window that
/// took it and ended.
fn passing(
    sockets: &Path,
    windows: &[Value],
    asked: &Value,
    waits: Duration,
    waiting: &Waiting,
    its: &dyn Fn(&UnixStream, u32) -> bool,
) -> (Value, Option<u32>) {
    let untold = Reads {
        its,
        over: &|_, _| {},
        unasked: &|_, _| {},
    };
    super::passing(sockets, windows, asked, waits, waiting, &untold)
}

/// A show answered as [`shown`] answers one, and beside it each window
/// that took it and ended, as the journal would be told of it.
fn ended_in(
    sockets: &Path,
    windows: &[Value],
    its: &dyn Fn(&UnixStream, u32) -> bool,
) -> (Value, Vec<(u32, Ended)>) {
    let told = std::cell::RefCell::new(Vec::new());
    let over = |process, how| told.borrow_mut().push((process, how));
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    let alone = Waiting::default();
    let reads = Reads {
        its,
        over: &over,
        unasked: &|_, _| {},
    };
    let (said, _) = super::passing(sockets, windows, &asked, WAITS, &alone, &reads);
    (said, told.into_inner())
}

/// How long a case waits on a show that is to be answered at once,
/// however busy the host is; only a case that fails waits it out.
pub(crate) const PATIENCE: Duration = Duration::from_secs(10);

/// What a show answers on a thread of its own, or none where it
/// hasn't within a case's patience.
pub(crate) fn answered(show: impl FnOnce() -> Value + Send + 'static) -> Option<Value> {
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
    // One that let it go in words of its own, and one that ended.
    let others = json!({"code": "no-answer", "message": "the second window's words"});
    let second = window(&sockets, 12, Does::Says(json!({"error": others})));
    let _third = window(&sockets, 13, Does::Ends);
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C"), on(13, "B3QV1X")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let (said, of) = asked_of(&sockets, &windows, &asked, WAITS);

    assert_eq!(
        said,
        let_go(),
        "what the first window said is said back whole"
    );
    assert_eq!(of, Some(11), "the window asked is the one that said so");
    assert!(
        second.try_recv().is_ok(),
        "the next window was never asked once the first let the show go"
    );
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
        // Only an ask with no words where the address goes named none:
        // one that said some is told what an address is.
        let said_one = asked["address"]
            .as_str()
            .is_some_and(|said| !said.is_empty());
        assert_eq!(
            words_of(&said).contains("named none"),
            !said_one,
            "{asked} was told {said}"
        );
        // Held to the count itself, so the words move where it does.
        let as_many = format!("at most {LETTERS} letters, figures, - and _");
        assert_eq!(
            words_of(&said).contains(&as_many),
            said_one,
            "{asked} was told {said}"
        );
        let none_open = shown(&sockets, &[], &asked, WAITS);
        assert_eq!(
            code_of(&none_open),
            "bad-address",
            "{asked}: what the ask got wrong is said before that no window is open"
        );
    }
    assert!(open.try_recv().is_err(), "a window was asked all the same");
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
    let windows = [on(1, "B3QV1X")];

    let (over, unasked) = (|_, _| {}, |_, _: &io::Error| {});
    let (said, of) = super::shown(&sockets, &windows, &asked, WAITS, &alone, &over, &unasked);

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
    let windows = [on(own, "B3QV1X")];

    let (over, unasked) = (|_, _| {}, |_, _: &io::Error| {});
    let (said, of) = super::shown(&sockets, &windows, &asked, WAITS, &alone, &over, &unasked);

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
    let sockets = sockets("full");
    let _full = full(&sockets, 11);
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
    takes_a_little_at_a_time(&sockets, 11);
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
    // A second and two and a half: a wait for each window would run
    // a second past the bound, and the first has a second and a half
    // to spare in which to end, however late a busy host wakes it,
    // before the second is left nothing to be asked in.
    let _first = window(&sockets, 11, Does::EndsAfter(Duration::from_secs(1)));
    let second = window(&sockets, 12, Does::SaysNothing);
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    let one_wait = Duration::from_millis(2500);
    let step = Timed::start().short_of(Duration::from_millis(3500));

    let said = shown(&sockets, &windows, &asked, one_wait);

    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert!(
        step.within(one_wait),
        "the second window was given a wait of its own: it {}",
        step.said(one_wait)
    );
    assert!(
        second.try_recv().is_ok(),
        "the second window was never asked in a show that {}: the one wait was the \
         first's alone, or the first ended more than a second and a half late",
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
