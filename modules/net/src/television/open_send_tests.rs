//! An act sent to a TV as net sends it, and what each answer or failure
//! is taken as, through ureq itself on a loopback stand-in where the
//! library decides it.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::*;

/// Netflix's id, as the TV lists it.
const NETFLIX: &str = "3201907018807";

/// How long the stand-in's acts are given to answer: short, so a held
/// answer runs out at once.
const BRIEF: Duration = Duration::from_millis(200);

/// What the stand-in TV does once it has read an act's request.
enum Then {
    /// Answers with this text.
    Answers(String),
    /// Says nothing until the act's connection closes.
    Holds,
    /// Closes the connection, answering nothing.
    Drops,
}

/// A stand-in TV on a loopback port, doing `then` with the one request
/// it takes, and the thread that hands back that request's first line.
fn stand_in(then: Then) -> (u16, JoinHandle<String>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
    let port = listener.local_addr().expect("its address").port();
    let heard = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the act's connection");
        let mut reader = BufReader::new(stream);
        let mut first = String::new();
        reader.read_line(&mut first).expect("its request line");
        let mut line = String::new();
        while reader.read_line(&mut line).is_ok_and(|read| read > 2) {
            line.clear();
        }
        match then {
            Then::Answers(reply) => reader
                .get_mut()
                .write_all(reply.as_bytes())
                .expect("the answer written"),
            Then::Holds => {
                let mut rest = Vec::new();
                // Ends once net gives up on the answer and closes, however
                // the read ends.
                let _ = reader.read_to_end(&mut rest);
            }
            Then::Drops => {}
        }
        first
    });
    (port, heard)
}

/// The app's page on the stand-in at `port`.
fn app_at(port: u16) -> String {
    format!("http://127.0.0.1:{port}/api/v2/applications/{NETFLIX}")
}

#[test]
fn an_open_is_sent_as_a_post_and_a_close_as_a_delete_to_the_apps_page() {
    for (act, method) in [(Act::Open, "POST"), (Act::Close, "DELETE")] {
        let ok = "HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let (port, heard) = stand_in(Then::Answers(ok.to_owned()));
        assert_eq!(
            sent(&sending(BRIEF), &app_at(port), act),
            Ok(()),
            "{act:?} wasn't taken"
        );
        assert_eq!(
            heard.join().expect("the stand-in TV"),
            format!("{method} /api/v2/applications/{NETFLIX} HTTP/1.1\r\n"),
            "{act:?} was sent otherwise"
        );
    }
}

#[test]
fn a_redirect_is_refused_and_never_followed() {
    for status in [302, 307] {
        let elsewhere = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
        elsewhere
            .set_nonblocking(true)
            .expect("a listener that doesn't wait");
        let there = elsewhere.local_addr().expect("its address").port();
        let reply = format!(
            "HTTP/1.1 {status} Moved\r\nLocation: http://127.0.0.1:{there}/\r\n\
             Content-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let (port, heard) = stand_in(Then::Answers(reply));
        assert_eq!(
            sent(&sending(BRIEF), &app_at(port), Act::Open),
            Err(Missed::Refused(status)),
            "a {status} wasn't taken as the TV refusing"
        );
        heard.join().expect("the stand-in TV");
        assert!(
            elsewhere
                .accept()
                .is_err_and(|error| error.kind() == ErrorKind::WouldBlock),
            "a {status} was followed to where it pointed"
        );
    }
}

#[test]
fn a_tv_reached_that_gives_no_status_may_have_taken_the_act() {
    for (case, then) in [
        ("holding its answer", Then::Holds),
        ("dropping the connection", Then::Drops),
    ] {
        let (port, heard) = stand_in(then);
        assert_eq!(
            sent(&sending(BRIEF), &app_at(port), Act::Close),
            Err(Missed::Unanswered),
            "a TV {case} once the act went was said otherwise"
        );
        assert_eq!(
            heard.join().expect("the stand-in TV"),
            format!("DELETE /api/v2/applications/{NETFLIX} HTTP/1.1\r\n"),
            "a TV {case} wasn't sent the act"
        );
    }
}

#[test]
fn a_tv_refusing_the_connection_is_unreached() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
    let port = listener.local_addr().expect("its address").port();
    drop(listener);
    let refused = sent(&sending(BRIEF), &app_at(port), Act::Open);
    assert!(
        matches!(refused, Err(Missed::Unreachable(_))),
        "a refused connection was said as {refused:?}"
    );
}

#[test]
fn only_a_2xx_is_taken_and_only_a_connection_never_made_leaves_the_act_unsent() {
    let answered = |status: u16| {
        Ok(ureq::http::Response::builder()
            .status(status)
            .body(())
            .expect("a response"))
    };
    let io = |kind: ErrorKind| Err(ureq::Error::Io(kind.into()));
    for (case, answer, want) in [
        ("a 200", answered(200), Ok(())),
        ("a 204", answered(204), Ok(())),
        ("a redirect", answered(302), Err(Missed::Refused(302))),
        ("a 404 answered", answered(404), Err(Missed::Gone)),
        (
            "a 404 as an error",
            Err(ureq::Error::StatusCode(404)),
            Err(Missed::Gone),
        ),
        (
            "a 401",
            Err(ureq::Error::StatusCode(401)),
            Err(Missed::Refused(401)),
        ),
        (
            "a wait for the answer run out",
            Err(ureq::Error::Timeout(ureq::Timeout::RecvResponse)),
            Err(Missed::Unanswered),
        ),
        (
            "the whole wait run out",
            Err(ureq::Error::Timeout(ureq::Timeout::Global)),
            Err(Missed::Unanswered),
        ),
        (
            "a send that ran out",
            Err(ureq::Error::Timeout(ureq::Timeout::SendRequest)),
            Err(Missed::Unanswered),
        ),
        (
            "a connection closed once the act went",
            io(ErrorKind::UnexpectedEof),
            Err(Missed::Unanswered),
        ),
        (
            "a connection reset once the act went",
            io(ErrorKind::ConnectionReset),
            Err(Missed::Unanswered),
        ),
    ] {
        assert_eq!(missed_by(answer), want, "{case} is said otherwise");
    }
    for (case, error) in [
        (
            "a connection not made in time",
            ureq::Error::Timeout(ureq::Timeout::Connect),
        ),
        (
            "an address not resolved in time",
            ureq::Error::Timeout(ureq::Timeout::Resolve),
        ),
        ("no host", ureq::Error::HostNotFound),
        ("a connection failed", ureq::Error::ConnectionFailed),
        (
            "a connection refused",
            ureq::Error::Io(ErrorKind::ConnectionRefused.into()),
        ),
        (
            "a host unreachable",
            ureq::Error::Io(ErrorKind::HostUnreachable.into()),
        ),
    ] {
        let said = missed_by::<()>(Err(error));
        assert!(
            matches!(said, Err(Missed::Unreachable(_))),
            "{case} is said as {said:?}"
        );
    }
}
