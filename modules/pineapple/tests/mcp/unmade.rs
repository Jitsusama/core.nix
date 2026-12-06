//! A gateway that isn't there, and what tells a connection never made,
//! so nothing was asked, from one made and then lost, where what was
//! asked may have been done. The gateway's caller says both with the
//! same opening words, and both as not reached while a session opens,
//! so only the cases of the telling itself hold which it was.

use std::io::{self, BufRead, BufReader, ErrorKind, Read};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::Duration;
use std::{fs, thread};

use pineapple::mcp::{Called, Gateway, never_connected};
use serde_json::json;

use super::{scratch, sign_in};

/// How long an idle machine takes, at the most, to refuse a connection
/// to a listener let go.
const LET_GO_WITHIN: Duration = Duration::from_secs(5);

/// An address on this machine nothing answers at for as long as this is
/// kept. It is where a listener stood, which took one connection and was
/// let go: the connection keeps the port, so no fake gateway asking for
/// any port is given it, and nothing listens there. A port only taken
/// and let go is the next listener's to take, and a fake gateway that
/// took it would answer. A port below 1024 keeps this binary's fakes off
/// as well, but not whatever else the machine runs; the connection kept
/// keeps off both. It owns the connection's ends, so the address can't
/// be had with them let go.
struct Unanswered {
    at: SocketAddr,
    /// The connection's ends: the far one is the one at the port, and
    /// the near one is kept with it so the connection stays whole. The
    /// port given is the far end's and never the near one's: a
    /// connection to that one is now and then given the same port to
    /// leave from and reaches itself, 3 times in 300,000 as measured.
    _kept: (TcpStream, TcpStream),
}

impl Unanswered {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let at = listener.local_addr().expect("its address");
        let near = TcpStream::connect(at).expect("a connection to it");
        // Taken from the listener, so the far end is this case's to
        // keep once the listener is let go.
        let (far, _) = listener.accept().expect("the connection taken");
        drop(listener);
        // Let go here, the listener may still stand in a program
        // another case is starting, which holds what this process
        // holds until it is run, and a connection made meanwhile is
        // taken and then reset. Asked at once, the address reset a
        // connection in 54 runs of 150 of this binary; given only once
        // it refuses one, in none of 300.
        let began = test_pace::Timed::start();
        let refused = |tried: io::Result<TcpStream>| {
            tried.err().map(|why| why.kind()) == Some(ErrorKind::ConnectionRefused)
        };
        while !refused(TcpStream::connect(at)) {
            assert!(
                began.within(LET_GO_WITHIN),
                "a listener let go stops taking connections once every program started \
                 beside it is run: {}",
                began.said(LET_GO_WITHIN)
            );
            thread::sleep(Duration::from_millis(1));
        }
        Self {
            at,
            _kept: (near, far),
        }
    }

    /// The address of the gateway that isn't there.
    fn url(&self) -> String {
        format!("http://{}/mcp", self.at)
    }
}

#[test]
fn a_gateway_not_there_is_not_reached() {
    let dir = scratch("unreachable");
    let nobody = Unanswered::new();
    let mut gateway = Gateway::new(&nobody.url(), sign_in(&dir).as_os_str());
    let called = gateway.call("slack_who_am_i", &json!({}));
    // A gateway that answers 502 or 503 as a session opens is said as
    // not reached too, so the reason is held to open as a send that
    // failed does. That tells it from any answer and no further: a
    // connection made and then lost opens so too, and which of the two
    // it was is the next two cases'.
    let unsent = "couldn't reach the gateway: ";
    assert!(
        matches!(&called, Err(Called::NotReached(why)) if why.starts_with(unsent)),
        "a gateway nobody answers for is said as not reached, for a send that failed, \
         so it gave no answer: {called:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_port_nothing_listens_at_is_a_connection_never_made() {
    let nobody = Unanswered::new();
    let error = ureq::post(&nobody.url())
        .send_json(json!({}))
        .expect_err("nothing answers at a port nothing listens at");
    assert!(
        never_connected(&error),
        "a port nothing listens at refuses the connection, so nothing was asked of it: \
         {error:?}"
    );
}

#[test]
fn a_connection_taken_and_let_go_unanswered_isnt_one_never_made() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
    let url = format!("http://{}/mcp", listener.local_addr().expect("its address"));
    let asked = json!({});
    let sent = asked.to_string().len();
    let taken = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the connection taken");
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 0 && line != "\r\n" {
            line.clear();
        }
        // The request is read whole before the connection goes, so it
        // ends as one closed and never as one reset with words unread.
        let mut body = vec![0; sent];
        reader.read_exact(&mut body).is_ok()
    });
    let error = ureq::post(&url)
        .send_json(&asked)
        .expect_err("a connection let go with no answer gives none");
    assert!(
        taken.join().expect("the stand-in ends"),
        "the request was read whole before the connection was let go"
    );
    assert!(
        !never_connected(&error),
        "a connection that was taken was asked something, which may have been done, so it \
         isn't one never made: {error:?}"
    );
}
