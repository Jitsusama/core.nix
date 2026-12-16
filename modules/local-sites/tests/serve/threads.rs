//! A server short of threads (../serve.rs runs these): what a page is
//! told where the machine gives the server no thread for its connection,
//! for the follower of its watch or for an ask asked once, with the
//! server serving on and the watch followed once there are threads
//! again; the same of an act, and of a connection on the acting name,
//! whose answer still forbids its framing; and how many asks asked once a
//! socket that takes no connection may keep waiting, each on a thread of
//! its own.

use std::io::{self, Read, Write};
use std::net::TcpStream;

use serde_json::{Value, json};
use tungstenite::{Message, WebSocket};

use super::acts::{act, live_page};
use super::stand_in::{Does, Full};
use super::starts::held_to_a_limit;
use super::{Served, ask, own_page, served, stands, watch};

/// What the server says of a watch, and of an ask asked once, that the
/// machine gave it no thread for, and of an ask past those one daemon
/// may keep waiting, which are `ASKS`.
const UNFOLLOWED: &str = "the sites' server has no thread to follow the daemon on";
const UNASKED: &str = "the sites' server has no thread to ask the daemon on";
const CROWDED: &str = "too many asks already wait on the daemon";
const ASKS: u64 = 16;

/// Sets the most threads the server's account may run, as the server is
/// held to it, to what `to` says, and answers what it was. Held to one,
/// which its account runs more than already, the server is given no
/// thread more until it is set back, while every thread it has runs on.
fn limits(served: &Served, to: Option<&libc::rlimit>) -> libc::rlimit {
    let process = libc::pid_t::try_from(served.child.id()).expect("the server's number");
    let mut was = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    let to = to.map_or(std::ptr::null(), std::ptr::from_ref);
    // SAFETY: `to` is null or a limit that outlives the call and `was` is
    // this frame's own, and prlimit(2) reads the one and writes the other
    // and nothing else.
    let set = unsafe { libc::prlimit(process, libc::RLIMIT_NPROC, to, &raw mut was) };
    assert_eq!(
        set,
        0,
        "the server's limit on threads was neither read nor set: {}",
        io::Error::last_os_error()
    );
    was
}

/// Holds the server to no thread more than it runs, and answers the
/// limit it had, to be given back with `limits`.
fn threadless(served: &Served) -> libc::rlimit {
    let free = limits(served, None);
    let none = libc::rlimit {
        rlim_cur: 1,
        ..free
    };
    limits(served, Some(&none));
    free
}

/// What a GET of `path` is answered, its status line and its body, each
/// empty where the server hung up on it or wasn't there. The request is
/// written whole in one write, since a server with no thread reads a
/// connection once and answers, and what is answered is read whatever
/// the write came to, since such a server may answer before it is asked.
fn fetched(served: &Served, path: &str) -> (String, String) {
    let mut answer = String::new();
    if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", served.port)) {
        let port = served.port;
        let request = format!("GET {path} HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n");
        let _ = stream.write_all(request.as_bytes());
        let _ = stream.read_to_string(&mut answer);
    }
    let (head, body) = answer.split_once("\r\n\r\n").unwrap_or((&answer, ""));
    let status = head.lines().next().unwrap_or_default();
    (status.to_owned(), body.to_owned())
}

/// The next line `page` is told, whatever it holds, or null where the
/// time a page waits brings none or the server hung up on it.
fn next(page: &mut WebSocket<TcpStream>) -> Value {
    loop {
        match page.read() {
            Ok(Message::Text(line)) => {
                return serde_json::from_str(line.as_str()).expect("a JSON line");
            }
            Ok(_) => {}
            Err(_) => return Value::Null,
        }
    }
}

/// A get of a record of `kind` under `id`, which a page asks once.
fn get(page: &mut WebSocket<TcpStream>, id: u64, kind: &str) {
    let key = format!("{kind}:a");
    ask(page, &json!({"id": id, "ask": "get", "keys": [key]}));
}

#[test]
fn a_connection_given_no_thread_is_told_so_and_the_server_serves_on() {
    held_to_a_limit("a connection given no thread");
    let served = served("unthreaded");
    let free = threadless(&served);
    let unthreaded = fetched(&served, "/mycelium/");
    limits(&served, Some(&free));
    assert_eq!(
        (unthreaded.0.as_str(), unthreaded.1.as_str()),
        (
            "HTTP/1.1 503 Service Unavailable",
            "the sites' server has no thread to answer on\n"
        ),
        "a connection the server was given no thread for was answered otherwise, or not at all"
    );
    let again = fetched(&served, "/mycelium/");
    assert_eq!(
        (again.0.as_str(), again.1.as_str()),
        ("HTTP/1.1 200 OK", "<h1>map</h1>"),
        "a server given threads again didn't serve on"
    );
}

#[test]
fn a_connection_given_no_thread_on_the_acting_name_still_forbids_its_framing() {
    held_to_a_limit("a connection on the acting name given no thread");
    let served = served("unthreaded-live");
    let host = format!("{}:{}", super::acting::LIVE, served.port);
    let free = threadless(&served);
    let (status, headers, _) = super::asked(served.port, &host, "GET /kit/theme.css", "");
    limits(&served, Some(&free));
    assert_eq!(status, "HTTP/1.1 503 Service Unavailable");
    assert_eq!(
        super::header(&headers, "content-security-policy"),
        Some("frame-ancestors 'none'"),
        "a connection on the acting name the server had no thread for was answered with \
         its framing unsaid"
    );
}

#[test]
fn a_watch_given_no_thread_is_said_broken_and_followed_once_there_is_one() {
    held_to_a_limit("a watch given no thread");
    let served = served("unfollowed");
    // Admitted before the server is held, so its own thread is made.
    let mut page = own_page(&served, "node");
    let free = threadless(&served);
    watch(&mut page, "session");
    let unfollowed = stands(&mut page);
    limits(&served, Some(&free));
    assert_eq!(
        (&unfollowed["state"], &unfollowed["reason"]),
        (&json!("broken"), &json!(UNFOLLOWED)),
        "a watch the server was given no thread to follow left its page told {unfollowed}"
    );
    assert_eq!(
        stands(&mut page),
        json!({"id": 1, "state": "live"}),
        "a watch given no thread wasn't followed once the server had threads again"
    );
}

#[test]
fn an_ask_given_no_thread_is_told_so_and_the_next_is_answered() {
    held_to_a_limit("an ask given no thread");
    let served = served("unasked");
    // Admitted before the server is held, so its own thread is made.
    let mut page = own_page(&served, "node");
    let free = threadless(&served);
    get(&mut page, 2, "session");
    let unasked = next(&mut page);
    limits(&served, Some(&free));
    assert_eq!(
        unasked,
        json!({"id": 2, "error": {"code": "unavailable", "message": UNASKED}}),
        "an ask the server was given no thread for was answered otherwise, or not at all"
    );
    get(&mut page, 3, "session");
    assert_eq!(
        next(&mut page),
        json!({"id": 3, "records": [{"key": "session:a", "title": "A"}]}),
        "an ask made once the server had threads again"
    );
}

#[test]
fn an_act_given_no_thread_is_told_so_and_the_next_is_sent() {
    held_to_a_limit("an act given no thread");
    let served = served("unacted");
    // Admitted before the server is held, so its own thread is made.
    let mut page = live_page(&served, "acts");
    let free = threadless(&served);
    act(&mut page, 2, "pause", "SKIFF7");
    let unasked = next(&mut page);
    limits(&served, Some(&free));
    assert_eq!(
        unasked,
        json!({"id": 2, "error": {"code": "unavailable", "message": UNASKED}}),
        "an act the server was given no thread for was answered otherwise, or not at all"
    );
    act(&mut page, 3, "pause", "SKIFF7");
    assert_eq!(
        next(&mut page)["acted"]["address"],
        "SKIFF7",
        "an act for the same session, made once the server had threads again"
    );
}

#[test]
fn a_socket_that_takes_no_connection_keeps_only_so_many_asks_waiting() {
    let served = served("crowded");
    let full = Full::at(&served.folder.join("full.sock"));
    let mut page = own_page(&served, "full");
    // Each waits on a thread of its own for a connection the socket
    // doesn't take, so none is answered, and the one past them is at once.
    for id in 1..=ASKS + 1 {
        get(&mut page, id, "machine");
    }
    assert_eq!(
        next(&mut page),
        json!({"id": ASKS + 1, "error": {"code": "unavailable", "message": CROWDED}}),
        "an ask past the {ASKS} a daemon may keep waiting wasn't told so at once"
    );
    // Taken at last: each ask that waited is answered, with nothing the
    // feed shows, and one more may then wait in its turn.
    let _daemon = full.opens(&[Does::Answers]);
    let mut answered: Vec<Value> = (0..ASKS).map(|_| next(&mut page)).collect();
    answered.sort_by_key(|answer| answer["id"].as_u64());
    let owed: Vec<Value> = (1..=ASKS)
        .map(|id| json!({"id": id, "records": []}))
        .collect();
    assert_eq!(
        answered, owed,
        "the asks a socket kept waiting weren't each answered once it took connections"
    );
    get(&mut page, ASKS + 2, "machine");
    assert_eq!(
        next(&mut page),
        json!({"id": ASKS + 2, "records": []}),
        "an ask made once those kept waiting were answered wasn't let through"
    );
}
