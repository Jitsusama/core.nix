//! The TV's own page asked, and an act sent to it, as net does both, and
//! what each answer or failure is taken as, through ureq itself on a
//! loopback stand-in where the library decides it.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::*;
use crate::sources::samsung::tests as tv;

/// Netflix's id, as the TV lists it.
const NETFLIX: &str = "3201907018807";

/// How long the stand-in is given where its answer is meant to run out:
/// short, so a held answer runs out at once. One meant to answer is
/// given `SENDING`, ended as soon as the answer comes, so a loaded
/// builder's stalls don't run it out.
const BRIEF: Duration = Duration::from_millis(200);

/// What the stand-in TV does once it has read a request.
enum Then {
    /// Answers with this text.
    Answers(String),
    /// Says nothing until the connection closes.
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
        let (stream, _) = listener.accept().expect("the connection");
        let mut reader = BufReader::new(stream);
        let mut first = String::new();
        reader.read_line(&mut first).expect("its request line");
        let mut line = String::new();
        while reader.read_line(&mut line).is_ok_and(|read| read > 2) {
            line.clear();
        }
        match then {
            Then::Answers(reply) => {
                // Net may close before reading it all, as from an answer
                // longer than a page, so a write cut short is no failure.
                let _ = reader.get_mut().write_all(reply.as_bytes());
            }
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

/// A listener nothing is sent to, and its port, which a redirect points
/// at: it says whether anything came.
fn elsewhere() -> (TcpListener, u16) {
    let elsewhere = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("a port");
    elsewhere
        .set_nonblocking(true)
        .expect("a listener that doesn't wait");
    let there = elsewhere.local_addr().expect("its address").port();
    (elsewhere, there)
}

/// Whether nothing came to `elsewhere`.
fn unvisited(elsewhere: &TcpListener) -> bool {
    elsewhere
        .accept()
        .is_err_and(|error| error.kind() == ErrorKind::WouldBlock)
}

#[test]
fn only_a_200_is_the_tvs_page_and_a_redirect_with_one_is_never_followed() {
    let (away, there) = elsewhere();
    let body = tv::answer();
    for (case, status, want) in [
        ("a 200", "200 OK", Paged::Page(body.clone())),
        (
            "a 206",
            "206 Partial Content",
            Paged::Otherwise("it answered 206".to_owned()),
        ),
        (
            "a redirect",
            "302 Found",
            Paged::Otherwise("it answered 302".to_owned()),
        ),
        (
            "a 404",
            "404 Not Found",
            Paged::Otherwise("it answered 404".to_owned()),
        ),
    ] {
        let reply = format!(
            "HTTP/1.1 {status}\r\nLocation: http://127.0.0.1:{there}/\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let (port, heard) = stand_in(Then::Answers(reply));
        let url = format!("http://127.0.0.1:{port}/api/v2/");
        assert_eq!(
            page(&paging(SENDING), &url),
            want,
            "{case} giving the TV's page was taken otherwise"
        );
        heard.join().expect("the stand-in TV");
    }
    assert!(
        unvisited(&away),
        "a redirect was followed to where it pointed"
    );
}

#[test]
fn a_page_held_is_unanswered_and_one_longer_than_a_tvs_is_not_its() {
    let longer = "a".repeat(usize::try_from(samsung::LONGEST).expect("a length") + 1);
    let long = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{longer}",
        longer.len()
    );
    let (port, heard) = stand_in(Then::Holds);
    let held = page(&paging(BRIEF), &format!("http://127.0.0.1:{port}/api/v2/"));
    heard.join().expect("the stand-in TV");
    let (port, heard) = stand_in(Then::Answers(long));
    let past = page(
        &paging(SENDING),
        &format!("http://127.0.0.1:{port}/api/v2/"),
    );
    heard.join().expect("the stand-in TV");
    assert!(
        matches!(held, Paged::Silent(_)),
        "a page held was taken as {held:?}"
    );
    assert_eq!(
        past,
        Paged::Otherwise("it said more than a TV's page does".to_owned()),
        "a page longer than a TV's was taken otherwise"
    );
}

#[test]
fn an_open_is_sent_as_a_post_and_a_close_as_a_delete_to_the_apps_page() {
    for (act, method) in [(Act::Open, "POST"), (Act::Close, "DELETE")] {
        let ok = "HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let (port, heard) = stand_in(Then::Answers(ok.to_owned()));
        assert_eq!(
            sent(&sending(SENDING), &app_at(port), act),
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
        let (away, there) = elsewhere();
        let reply = format!(
            "HTTP/1.1 {status} Moved\r\nLocation: http://127.0.0.1:{there}/\r\n\
             Content-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let (port, heard) = stand_in(Then::Answers(reply));
        assert_eq!(
            sent(&sending(SENDING), &app_at(port), Act::Open),
            Err(Missed::Refused(status)),
            "a {status} wasn't taken as the TV refusing"
        );
        heard.join().expect("the stand-in TV");
        assert!(
            unvisited(&away),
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
        let unanswered = sent(&sending(BRIEF), &app_at(port), Act::Close);
        assert!(
            matches!(unanswered, Err(Missed::Unanswered(_))),
            "a TV {case} once the act went was said as {unanswered:?}"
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
    // Port 0 is one nothing can listen on, so the kernel refuses it every
    // time, where a port freed here could be taken by a stand-in beside.
    let refused = sent(&sending(BRIEF), &app_at(0), Act::Open);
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
    ] {
        assert_eq!(missed_by(answer), want, "{case} is said otherwise");
    }
    let io = |kind: ErrorKind| ureq::Error::Io(kind.into());
    for (case, error, unsent) in [
        (
            "a wait for the answer run out",
            ureq::Error::Timeout(ureq::Timeout::RecvResponse),
            false,
        ),
        (
            "the whole wait run out",
            ureq::Error::Timeout(ureq::Timeout::Global),
            false,
        ),
        (
            "a send that ran out",
            ureq::Error::Timeout(ureq::Timeout::SendRequest),
            false,
        ),
        (
            "a connection closed once the act went",
            io(ErrorKind::UnexpectedEof),
            false,
        ),
        (
            "a connection reset once the act went",
            io(ErrorKind::ConnectionReset),
            false,
        ),
        (
            "a connection not made in time",
            ureq::Error::Timeout(ureq::Timeout::Connect),
            true,
        ),
        (
            "an address not resolved in time",
            ureq::Error::Timeout(ureq::Timeout::Resolve),
            true,
        ),
        ("no host", ureq::Error::HostNotFound, true),
        ("a connection failed", ureq::Error::ConnectionFailed, true),
        (
            "a connection refused",
            io(ErrorKind::ConnectionRefused),
            true,
        ),
        ("a host unreachable", io(ErrorKind::HostUnreachable), true),
        (
            "a network unreachable",
            io(ErrorKind::NetworkUnreachable),
            true,
        ),
        ("no network", io(ErrorKind::NetworkDown), true),
        (
            "no address to send from",
            io(ErrorKind::AddrNotAvailable),
            true,
        ),
        (
            "a connection this machine forbids",
            io(ErrorKind::PermissionDenied),
            true,
        ),
    ] {
        let why = error.to_string();
        let want = if unsent {
            Missed::Unreachable(why)
        } else {
            Missed::Unanswered(why)
        };
        assert_eq!(
            missed_by::<()>(Err(error)),
            Err(want),
            "{case} is said otherwise"
        );
    }
}
