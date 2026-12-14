//! A show of a cell, passed to the window that takes it.
//!
//! A program asks the daemon to show a cell by its address, and may name
//! the window to show it in. Unnamed, it goes to a window already on that
//! cell, showing it or opening it, so nothing moves where the cell is up;
//! else to the first listed, which is the one he touched last (held.rs).
//! The window is asked on a connection of its own, at its own socket, the
//! ask it takes there (`show` with the `address` alone), and what it
//! answers is said back whole, its refusal in its own words.
//!
//! The daemon waits on nothing but the window. With none open, or none
//! open as the one named, it refuses at once (`no-window`). A window whose
//! socket can't be reached, or which hangs up with no answer, has ended
//! since it was listed and is passed over for the next. One that takes the
//! ask and says nothing is waited on a little past the five seconds a
//! window itself allows a cell, then refused as `too-slow`, and no other
//! is tried, since that one may yet show it.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::interface::WINDOW;

/// The ask that shows a cell, as the daemon takes it and as a window does.
pub const SHOW: &str = "show";

/// How long a window is waited on: a second past the five it allows a
/// cell itself, so its own refusal is heard before this one is said.
pub const WAITS: Duration = Duration::from_secs(6);

/// The longest answer taken from a window, which is a line of a few
/// hundred bytes; one longer is no answer.
const LONGEST: u64 = 64 * 1024;

/// How much of an address or a window's key a refusal says back, which
/// is past the longest either is, so words asked in its place fill no
/// refusal.
const SAID_BACK: usize = 24;

/// Answers a show `asked` of the daemon: passes it to the window that
/// takes it, of `windows` as they are listed, each at the socket of its
/// process in `sockets`, waited on for `waits`, and says what it said, or
/// refuses. The answer has no id yet.
#[must_use]
pub fn shown(sockets: &Path, windows: &[Value], asked: &Value, waits: Duration) -> Value {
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
    for window in taking(windows, address, named) {
        let Some(process) = process_of(window) else {
            continue;
        };
        match passed(&sockets.join(process), address, waits) {
            Passed::Answered(answer) => return answer,
            Passed::Gone => {}
            Passed::Silent => {
                return refused(
                    "too-slow",
                    &format!(
                        "{} took the show of {} and said nothing for {} s, so the cell may \
                         yet come up in it: list the kind \"window\" to read what it shows, or \
                         ask again",
                        said_back(window["key"].as_str().unwrap_or(WINDOW)),
                        said_back(address),
                        waits.as_secs()
                    ),
                );
            }
        }
    }
    let message = match named {
        Some(named) => format!(
            "no ostiole window is open as {}: list the kind \"window\" and name one of those, \
             or name none and a window on the cell, else the one touched last, takes it",
            said_back(named.as_str().unwrap_or(&named.to_string()))
        ),
        None => format!(
            "no ostiole window is open to show {address} in: open the cell in a window of \
             its own, as `ostiole {address}` does, or ask again once one is open",
            address = said_back(address)
        ),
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
    /// It can't be reached, or hung up with no answer.
    Gone,
    /// It took the ask and said nothing in time.
    Silent,
}

/// Passes a show of `address` to the window at `socket`, waiting `waits`
/// on its answer.
fn passed(socket: &Path, address: &str, waits: Duration) -> Passed {
    let by = Instant::now() + waits;
    let Ok(mut stream) = UnixStream::connect(socket) else {
        return Passed::Gone;
    };
    let ask = json!({"id": 1, "ask": SHOW, "address": address});
    if writeln!(stream, "{ask}").is_err() {
        return Passed::Gone;
    }
    let mut lines = BufReader::new(&stream);
    loop {
        let left = by.saturating_duration_since(Instant::now());
        if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
            return Passed::Silent;
        }
        let mut line = String::new();
        match lines.by_ref().take(LONGEST).read_line(&mut line) {
            Ok(_) if !line.ends_with('\n') => return Passed::Gone,
            Ok(_) => {}
            Err(why) if matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Passed::Silent;
            }
            Err(_) => return Passed::Gone,
        }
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

/// A word of the ask as a refusal says it back: whole, or its start where
/// it is longer than any address or key.
fn said_back(word: &str) -> String {
    if word.chars().count() <= SAID_BACK {
        return word.to_owned();
    }
    let start: String = word.chars().take(SAID_BACK).collect();
    format!("{start}…")
}

/// The name of a window's socket, which its key says: its process's
/// number.
fn process_of(window: &Value) -> Option<&str> {
    window["key"]
        .as_str()?
        .strip_prefix(WINDOW)?
        .strip_prefix(':')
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
