//! A show of a cell, passed to the window that takes it.
//!
//! A program asks the daemon to show a cell by its address, and may name
//! the window to show it in. Unnamed, it goes to a window already on that
//! cell, showing it or opening it, so nothing moves where the cell is up;
//! else to the first listed, which is the one he touched last (held.rs).
//! The window is asked on a connection of its own, at its own socket, the
//! ask it takes there (`show` with the `address` alone), and what it
//! answers is said back whole, its refusal in its own words. A socket is
//! asked only where the process that listens on it is the one its
//! window's key names (socket.rs), as it is followed only there: a
//! record is held from a watch that ended long since, and its name may
//! be another's by now. Whoever takes the show is otherwise unjudged.
//!
//! The daemon waits on nothing but the window. With none open, or none
//! open as the one named, it refuses at once (`no-window`). A window whose
//! socket can't be reached, or which hangs up with no answer, has ended
//! since it was listed and is passed over for the next. One that takes the
//! ask and says nothing, or nothing that is an answer, is waited on a
//! little past the five seconds a window itself allows a cell, then
//! refused as `too-slow`, and no other is tried, since that one may yet
//! show it. That wait is the whole show's, however many windows it
//! tries, and bounds the connecting and the asking as it does the
//! answer, so a socket that takes no connection ends it the same way.
//!
//! A show is asked by a process that waits on its own connection for
//! the answer. One that hangs up first has its show passed on all the
//! same, and reads what came of it in the window's record.
//!
//! What a refusal of the daemon's own says back of the ask is only what
//! reads as an address or a key, so no words asked in their place are
//! said as the daemon's.

use std::io::{self, BufReader, ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::interface::WINDOW;
use crate::socket::{self, Line};

/// The ask that shows a cell, as the daemon takes it and as a window does.
pub const SHOW: &str = "show";

/// How long a show waits on the windows it tries: a second past the
/// five a window allows a cell itself, so its own refusal is heard
/// before this one is said.
pub const WAITS: Duration = Duration::from_secs(6);

/// How much of an address or a window's key a refusal says back, which
/// is past the longest either is.
const SAID_BACK: usize = 24;

/// Answers a show `asked` of the daemon: passes it to the window that
/// takes it, of `windows` as they are listed, each at the socket of its
/// process in `sockets`, waited on for `waits`, and says what it said, or
/// refuses. The answer has no id yet.
#[must_use]
pub fn shown(sockets: &Path, windows: &[Value], asked: &Value, waits: Duration) -> Value {
    let its = |stream: &UnixStream, process: u32| socket::other_end(stream) == Some(process);
    passing(sockets, windows, asked, waits, &its)
}

/// Answers a show as [`shown`] does, a window's socket taken as that
/// window's where `its` says so of the connection made to it and the
/// process its key names.
fn passing(
    sockets: &Path,
    windows: &[Value],
    asked: &Value,
    waits: Duration,
    its: &dyn Fn(&UnixStream, u32) -> bool,
) -> Value {
    let Some(address) = asked["address"]
        .as_str()
        .filter(|address| !address.is_empty())
    else {
        return refused(
            "bad-address",
            "a show names the cell to show by its address, as {\"ask\":\"show\",\
             \"address\":\"K7QF2M\"}, and this one named none: ask again with the cell's address",
        );
    };
    let named = asked.get("window").filter(|named| !named.is_null());
    let by = Instant::now() + waits;
    for window in taking(windows, address, named) {
        let Some(process) = process_of(window) else {
            continue;
        };
        let key = window["key"].as_str().and_then(said_back);
        let (key, cell) = (key.unwrap_or(WINDOW), said_back(address));
        let cell = cell.unwrap_or("the cell asked for");
        let message = match passed(
            &sockets.join(process.to_string()),
            process,
            address,
            by,
            its,
        ) {
            Passed::Answered(answer) => return answer,
            Passed::Gone => continue,
            Passed::Silent => format!(
                "{key} took the show of {cell} and said nothing for {} s, so the cell may \
                 yet come up in it: list the kind \"window\" to read what it shows, or \
                 ask again",
                waits.as_secs()
            ),
            Passed::Untaken => format!(
                "{key} didn't take the show of {cell} within {} s, so nothing was shown: \
                 ask again, or name another window from a list of the kind \"window\"",
                waits.as_secs()
            ),
        };
        return refused("too-slow", &message);
    }
    let message = match (named, said_back(address)) {
        (Some(named), _) => format!(
            "no ostiole window is open as {}: list the kind \"window\" and name one of those, \
             or name none and a window on the cell, else the one touched last, takes it",
            named
                .as_str()
                .and_then(said_back)
                .unwrap_or("the one named")
        ),
        (None, Some(address)) => format!(
            "no ostiole window is open to show {address} in: open the cell in a window of \
             its own, as `ostiole {address}` does, or ask again once one is open"
        ),
        (None, None) => "no ostiole window is open to show that cell in: open the cell in \
             a window of its own, as `ostiole` and its address does, or ask again once one is \
             open"
            .to_owned(),
    };
    refused("no-window", &message)
}

/// The windows a show of `address` is tried on, the first to take it
/// first: the one `named` alone where one is, else those on the cell and
/// then the rest, each as listed.
fn taking<'a>(windows: &'a [Value], address: &str, named: Option<&Value>) -> Vec<&'a Value> {
    if let Some(named) = named {
        let is_named = |window: &&Value| &window["key"] == named;
        return windows.iter().filter(is_named).collect();
    }
    let on =
        |window: &&Value| window["shows"]["address"] == address || window["opening"] == address;
    let (mut first, rest): (Vec<&Value>, Vec<&Value>) = windows.iter().partition(on);
    first.extend(rest);
    first
}

/// What came of passing a show to one window.
enum Passed {
    /// What it answered, its id taken off.
    Answered(Value),
    /// It can't be reached, is another process's socket, or hung up
    /// with no answer.
    Gone,
    /// It took the ask and said nothing that answers it in time.
    Silent,
    /// It took no connection, or not the ask, in time.
    Untaken,
}

/// Whether `why` is a wait that ran out, as the kernel says one.
fn ran_out(why: &io::Error) -> bool {
    matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
}

/// Passes a show of `address` to the window of `process` at `socket`,
/// where `its` takes the socket as that window's, its answer to have
/// come by `by`.
fn passed(
    socket: &Path,
    process: u32,
    address: &str,
    by: Instant,
    its: &dyn Fn(&UnixStream, u32) -> bool,
) -> Passed {
    let left = by.saturating_duration_since(Instant::now());
    let mut stream = match socket::reached(socket, left) {
        Ok(stream) => stream,
        Err(why) if ran_out(&why) => return Passed::Untaken,
        Err(_) => return Passed::Gone,
    };
    if !its(&stream, process) {
        return Passed::Gone;
    }
    let ask = json!({"id": 1, "ask": SHOW, "address": address});
    match writeln!(stream, "{ask}") {
        Ok(()) => {}
        Err(why) if ran_out(&why) => return Passed::Untaken,
        Err(_) => return Passed::Gone,
    }
    let mut lines = BufReader::new(&stream);
    loop {
        let line = match socket::line(&mut lines, Some(by)) {
            Line::Said(line) => line,
            Line::Ended => return Passed::Gone,
            Line::Silent => return Passed::Silent,
            // What is no answer is passed over for one: its window took
            // the ask all the same.
            Line::TooLong | Line::Unread => continue,
        };
        // A line under another id is none of this ask's, and is passed
        // over for its answer.
        if let Ok(Value::Object(mut answer)) = serde_json::from_str(&line)
            && answer.remove("id") == Some(json!(1))
        {
            return Passed::Answered(Value::Object(answer));
        }
    }
}

/// A refusal in the interface's shape, with no id yet.
pub(crate) fn refused(code: &str, message: &str) -> Value {
    json!({"error": {"code": code, "message": message}})
}

/// A word of the ask as a refusal says it back, or none where it
/// doesn't read as an address or a key: letters, digits and the marks
/// a key is written with, no longer than either is.
fn said_back(word: &str) -> Option<&str> {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || ":-_.".contains(letter);
    let reads = !word.is_empty() && word.len() <= SAID_BACK && word.chars().all(plain);
    reads.then_some(word)
}

/// The process a window's key names, which is the name of its socket.
fn process_of(window: &Value) -> Option<u32> {
    let named = window["key"]
        .as_str()?
        .strip_prefix(WINDOW)?
        .strip_prefix(':')?;
    crate::folder::process_of(named)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;

    use super::*;

    /// What a window standing in does with an ask.
    #[derive(Clone)]
    enum Does {
        /// Answers this, under the ask's id.
        Says(Value),
        /// Hangs up with no answer.
        HangsUp,
        /// Keeps the connection and says nothing.
        SaysNothing,
        /// Says these bytes, whatever they are, and keeps the connection.
        SaysRaw(Vec<u8>),
        /// Waits this long and hangs up with no answer.
        HangsUpAfter(Duration),
    }

    /// A folder of windows' sockets, a case's own.
    fn sockets(case: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("ostioles-{case}-{}", std::process::id()));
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
                    Does::SaysNothing => kept.push(stream),
                    Does::SaysRaw(said) => {
                        // A show that gave it up is written no more.
                        let _ = stream.write_all(said);
                        kept.push(stream);
                    }
                    // The wait is the case's own, which it names.
                    Does::HangsUpAfter(wait) => thread::sleep(*wait),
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
        passing(sockets, windows, asked, waits, &|_, _| true)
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

        let said = shown(
            &sockets,
            &[],
            &json!({"ask": "show", "address": "K7QF2M"}),
            WAITS,
        );

        assert_eq!(code_of(&said), "no-window", "{said}");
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
    fn a_window_that_hangs_up_unanswered_is_passed_over() {
        let sockets = sockets("hangs-up");
        let _first = window(&sockets, 11, Does::HangsUp);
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
    fn with_every_window_gone_a_show_is_refused() {
        let sockets = sockets("every-gone");
        let _first = window(&sockets, 11, Does::HangsUp);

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
        ] {
            let said = shown(&sockets, &[on(11, "B3QV1X")], &asked, WAITS);

            assert_eq!(code_of(&said), "bad-address", "{asked} was answered {said}");
        }
        assert!(open.try_recv().is_err(), "a window was asked all the same");
    }

    #[test]
    fn a_socket_another_process_listens_on_takes_no_show() {
        let sockets = sockets("anothers");
        // The machine's first process lives, and isn't what listens here.
        let posing = window(&sockets, 1, took(1));
        let asked = json!({"ask": "show", "address": "K7QF2M"});

        let said = super::shown(&sockets, &[on(1, "B3QV1X")], &asked, WAITS);

        assert_eq!(code_of(&said), "no-window", "{said}");
        assert!(
            posing.try_recv().is_err(),
            "a socket its window's process doesn't listen on was asked to show a cell"
        );
    }

    #[test]
    fn a_socket_its_own_process_listens_on_takes_the_show() {
        let own = std::process::id();
        let sockets = sockets("its-own");
        let _window = window(&sockets, own, took(own));
        let asked = json!({"ask": "show", "address": "K7QF2M"});

        let said = super::shown(&sockets, &[on(own, "B3QV1X")], &asked, WAITS);

        assert_eq!(window_of(&said), &json!(format!("window:{own}")), "{said}");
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

        let said = answered(move || {
            let waits = Duration::from_millis(50);
            shown(&sockets, &[on(11, "B3QV1X")], &asked, waits)
        });

        assert_eq!(
            said.as_ref().map(code_of),
            Some(&json!("too-slow")),
            "a socket whose queue is full was waited on for ever: {said:?}"
        );
    }

    #[test]
    fn every_window_tried_shares_the_one_wait() {
        let sockets = sockets("one-wait");
        // A second and a second and a half: far enough apart that a
        // busy host doesn't close the gap, and a wait for each window
        // would run a second past the bound.
        let _first = window(&sockets, 11, Does::HangsUpAfter(Duration::from_secs(1)));
        let _second = window(&sockets, 12, Does::SaysNothing);
        let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
        let asked = json!({"ask": "show", "address": "K7QF2M"});
        let began = Instant::now();

        let said = shown(&sockets, &windows, &asked, Duration::from_millis(1500));

        assert_eq!(code_of(&said), "too-slow", "{said}");
        assert!(
            began.elapsed() < Duration::from_millis(2200),
            "the second window was given a wait of its own: {} ms in all",
            began.elapsed().as_millis()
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
}
