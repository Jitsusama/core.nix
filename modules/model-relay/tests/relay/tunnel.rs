//! The tunnel under the relay's connections reset, as WARP's does to every
//! flow through it when its policy changes: a request lost so before its
//! answer began goes once more, on a connection opened since, and one lost
//! so again goes direct. A connection that falls with no word stays a 502,
//! which `a_connection_that_falls_mid_request_is_a_502_and_no_reset` pins.
//! A connection whose pings went unanswered, as over an uplink too full to
//! carry their answers, loses its requests the same way, and they go the
//! same way too, as does a request the person waits on whose answer is
//! late to begin.
//!
//! Its own file because the relay's main tests are past 4,000 lines, and
//! these share nothing with them but the origin.

use std::sync::atomic::Ordering;
use std::time::Duration;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::{Request, StatusCode};
use tokio::net::TcpListener;

use super::{
    CANT_CARRY_WORDS, CONNECT_WITHIN, Drains, Got, LISTENS_WITHIN, LOOK_EVERY, Origin, Relay,
    Serves, ask, draining_origin, handed_to, origin, origin_on, pi_asks, request, tls,
};

/// An origin whose every connection it lets fall ends in a reset.
async fn resetting() -> Origin {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    origin_on(listener, Serves::AllEndingInResets, tls())
}

#[tokio::test(flavor = "current_thread")]
async fn requests_lost_together_to_a_reset_share_one_new_connection() {
    let origin = resetting().await;
    let host = origin.address.to_string();
    let relay = Relay::start(&format!("https://{host}"), &origin.roots, 1);

    let (first, second) = tokio::join!(
        ask(&relay.socket, request(&host, "/drop-at-two", b"one")),
        ask(&relay.socket, request(&host, "/drop-at-two", b"two")),
    );

    for (got, sent) in [(first, "one"), (second, "two")] {
        assert_eq!(
            (got.status, got.body.as_slice()),
            (StatusCode::CREATED, sent.as_bytes()),
            "a request lost with another wasn't carried on a new connection"
        );
    }
    assert_eq!(
        origin.connections.load(Ordering::SeqCst),
        2,
        "requests lost together didn't share the one connection opened since"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_request_whose_connection_was_reset_goes_once_more_on_a_new_one() {
    let origin = resetting().await;
    let host = origin.address.to_string();
    let relay = Relay::start(&format!("https://{host}"), &origin.roots, 1);

    let got = ask(&relay.socket, request(&host, "/drop-once", b"hi")).await;

    assert_eq!(
        (got.status, got.body.as_slice()),
        (StatusCode::CREATED, b"hi".as_slice()),
        "a request whose connection was reset wasn't carried on a new one"
    );
    assert_eq!(
        handed_to(&origin, "/drop-once"),
        2,
        "a request whose connection was reset wasn't sent once more, or was sent more"
    );
    assert_eq!(
        origin.connections.load(Ordering::SeqCst),
        2,
        "the request didn't go again on a connection opened for it"
    );
    let said = relay.said();
    assert!(
        said.contains("was reset beneath a request"),
        "the connection's reset went unsaid: {said}"
    );
    assert!(
        !said.contains("the origin reset") && !said.contains("answered 502"),
        "a connection's reset was said as the origin's, or as a 502: {said}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_request_whose_connection_was_reset_never_goes_on_one_opened_before() {
    let origin = resetting().await;
    let host = origin.address.to_string();
    let relay = Relay::start(&format!("https://{host}"), &origin.roots, 2);
    // Both slots' connections kept, the second opened behind the first's,
    // as one answered on the second says.
    let opening = test_pace::Timed::start();
    loop {
        let got = ask(&relay.socket, request(&host, "/echo", b"warm")).await;
        assert_eq!(got.status, StatusCode::CREATED, "a warming request");
        if got.headers["x-origin-connection"] == "1" {
            break;
        }
        assert!(
            opening.within(LISTENS_WITHIN),
            "the second slot's connection never carried a request: it {}",
            opening.said(LISTENS_WITHIN)
        );
        tokio::time::sleep(LOOK_EVERY).await;
    }

    let got = ask(&relay.socket, request(&host, "/drop-once", b"hi")).await;

    assert_eq!(
        got.status,
        StatusCode::CREATED,
        "a request whose connection was reset wasn't carried"
    );
    assert_eq!(
        got.headers["x-origin-connection"], "2",
        "a request whose connection was reset went on one opened before the reset"
    );
    drop(relay.said());
}

/// A pin, not a proof of this change: an answer's body streams outside
/// the loop that sends again, so this fails only once the resend reaches
/// an answer begun, which would send the origin a request it answered.
#[tokio::test(flavor = "current_thread")]
async fn an_answer_begun_when_its_connection_was_reset_is_not_sent_again() {
    let origin = resetting().await;
    let host = origin.address.to_string();
    let relay = Relay::start(&format!("https://{host}"), &origin.roots, 1);

    let (mut pi, _connection) = pi_asks(&relay.socket).await;
    let cut = pi
        .send_request(request(&host, "/cut", b""))
        .await
        .expect("an answer begun");
    assert_eq!(cut.status(), StatusCode::OK, "an answer to be cut off");
    assert!(
        cut.into_body().collect().await.is_err(),
        "an answer whose connection was reset midway came whole"
    );

    assert_eq!(
        handed_to(&origin, "/cut"),
        1,
        "an answer begun was sent again when its connection was reset"
    );
    let said = relay.said();
    assert!(
        !said.contains("was reset beneath a request"),
        "an answer begun was taken for a request lost before it: {said}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_request_whose_connection_was_reset_twice_goes_direct() {
    let origin = resetting().await;
    let host = origin.address.to_string();
    let relay = Relay::start(&format!("https://{host}"), &origin.roots, 1);

    let got = ask(&relay.socket, request(&host, "/drop", b"hi")).await;

    assert_eq!(
        (got.status, got.body.as_slice()),
        (StatusCode::MISDIRECTED_REQUEST, CANT_CARRY_WORDS),
        "a request whose connection was reset twice wasn't sent direct"
    );
    assert_eq!(
        handed_to(&origin, "/drop"),
        2,
        "a request whose connection was reset wasn't sent once more, or was sent more"
    );
    let said = relay.said();
    assert!(
        said.contains(
            "a request sent again from connection 0.0 couldn't be carried again on \
             connection 0.1, so pi goes directly"
        ),
        "a request lost as it went again wasn't said as sent direct, from and on its \
         connections: {said}"
    );
}

/// A dial begun since the loss that fails says the origin is out of reach
/// to every request lost beside the one that began it, so each goes direct
/// on hearing it rather than waiting out a dial of its own.
#[tokio::test(flavor = "current_thread")]
async fn requests_lost_together_go_direct_on_the_one_dial_since_that_failed() {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let origin = origin_on(listener, Serves::TheFirstEndingInResets, tls());
    let host = origin.address.to_string();
    let relay = Relay::start_with(
        &format!("https://{host}"),
        &origin.roots,
        1,
        &["--connect-within", CONNECT_WITHIN],
    );

    let (first, second) = tokio::join!(
        ask(&relay.socket, request(&host, "/drop-at-two", b"one")),
        ask(&relay.socket, request(&host, "/drop-at-two", b"two")),
    );

    for got in [first, second] {
        assert_eq!(
            (got.status, got.body.as_slice()),
            (StatusCode::MISDIRECTED_REQUEST, CANT_CARRY_WORDS),
            "a request lost with another, whose dial since failed, wasn't sent direct"
        );
    }
    assert_eq!(
        origin.connections.load(Ordering::SeqCst),
        2,
        "requests lost together dialled apart after the one dial since failed"
    );
    drop(relay.said());
}

/// How often the relay pings in the test of a ping gone unanswered, so
/// its connection is given up on in three seconds rather than a minute.
const PING_EVERY: &str = "1";

/// Whose socket a request is asked on: pi's, or the lend's.
enum AskedBy {
    Pi,
    TheLend,
}

/// What one request asked `by` pi or the lend through a relay pinging
/// every second, to an origin that `drains` so, got, and all the relay
/// said once stopped and gone, its last counts with it.
async fn asked_once_pinging(drains: Drains, by: AskedBy) -> (Got, String) {
    let tls = tls();
    let origin = draining_origin(drains, tls.clone()).await;
    let host = origin.address.to_string();
    let origin_url = format!("https://{host}");
    let pinging = ["--ping-every", PING_EVERY];
    let (mut relay, socket) = match by {
        AskedBy::Pi => {
            let relay = Relay::start_with(&origin_url, &tls.roots, 1, &pinging);
            let socket = relay.socket.clone();
            (relay, socket)
        }
        AskedBy::TheLend => Relay::start_lending(&origin_url, &tls.roots, 1, &pinging),
    };

    let got = ask(&socket, request(&host, "/echo", b"hello")).await;
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    let said = relay.said();
    assert!(
        left.is_some(),
        "the relay didn't leave once stopped with nothing in hand: {said}"
    );
    (got, said)
}

/// A request whose connection stopped answering its pings before its
/// answer began goes once more, on a connection opened since, and is
/// answered there, rather than being answered 502: on 2 December an
/// uplink full of copies lost 162 requests in an hour so.
#[tokio::test(flavor = "current_thread")]
async fn a_request_whose_connection_stopped_answering_pings_goes_once_more() {
    let (got, said) = asked_once_pinging(Drains::FirstGoesDeaf, AskedBy::Pi).await;

    assert_eq!(
        got.status,
        StatusCode::OK,
        "a request lost to an unanswered ping wasn't answered once more: {said}"
    );
    assert!(
        said.contains(
            "0 failed, 0 of them reset or left out; 1 reset, left out or lost and sent again;"
        ),
        "a request lost to its pings and answered again wasn't counted sent again: {said}"
    );
    assert!(
        said.contains("connection 0.0 stopped answering its pings beneath a request")
            && said.contains(
                "a request lost to its pings on connection 0.0 is sent again on connection 0.1"
            ),
        "a request lost to an unanswered ping wasn't said lost and sent again: {said}"
    );
    assert!(
        !said.contains("answered 502") && !said.contains("the origin reset"),
        "a request lost to an unanswered ping was said as a 502 or the origin's reset: {said}"
    );
}

/// A request lost to its pings, then lost so again, goes direct with the
/// relay's 421, counted failed but not reset, as nothing reset it.
#[tokio::test(flavor = "current_thread")]
async fn a_request_lost_to_its_pings_twice_goes_direct_and_is_no_reset() {
    let (got, said) = asked_once_pinging(Drains::EveryGoesDeaf, AskedBy::Pi).await;

    assert_eq!(
        (got.status, got.body.as_slice()),
        (StatusCode::MISDIRECTED_REQUEST, CANT_CARRY_WORDS),
        "a request lost to its pings twice didn't go direct: {said}"
    );
    assert!(
        said.contains("1 failed, 0 of them reset or left out;")
            && said.contains("a request lost to its pings on connection 0.0 is sent again"),
        "a request lost to its pings twice wasn't counted failed and no reset: {said}"
    );
}

/// A request lost to its pings that no connection will take again goes
/// direct, counted failed but not reset, as nothing reset it.
#[tokio::test(flavor = "current_thread")]
async fn a_request_lost_to_its_pings_with_no_connection_to_take_it_goes_direct_unreset() {
    let (got, said) = asked_once_pinging(Drains::FirstGoesDeafThenNoneOpen, AskedBy::Pi).await;

    assert_eq!(
        (got.status, got.body.as_slice()),
        (StatusCode::MISDIRECTED_REQUEST, CANT_CARRY_WORDS),
        "a request lost to its pings with no connection to take it didn't go direct: {said}"
    );
    assert!(
        said.contains(
            "a request lost to its pings on connection 0.0 couldn't be sent again, as no \
             other connection would take it; pi goes directly"
        ),
        "a request lost to its pings and not sent again wasn't said so: {said}"
    );
    assert!(
        said.contains("1 failed, 0 of them reset or left out;"),
        "a request lost to its pings and not sent again was counted reset: {said}"
    );
}

/// The lend's request lost to its pings, meeting no connection fit to
/// carry it again, is a 502 said as lost to its pings, and no reset.
#[tokio::test(flavor = "current_thread")]
async fn the_lends_request_lost_to_its_pings_with_none_fit_is_a_502_and_no_reset() {
    let (got, said) =
        asked_once_pinging(Drains::FirstGoesDeafThenUntrusted, AskedBy::TheLend).await;

    assert_eq!(
        (got.status, got.body.as_slice()),
        (
            StatusCode::BAD_GATEWAY,
            b"this relay can't carry a request to its origin\n".as_slice()
        ),
        "the lend's request lost to its pings with none fit wasn't a 502: {said}"
    );
    assert!(
        said.contains(
            "the lend's request was lost to its pings and no connection fit to carry it \
             again, so it's answered 502"
        ),
        "the lend's 502 wasn't said as lost to its pings: {said}"
    );
    assert!(
        said.contains("1 failed, 0 of them reset or left out;"),
        "the lend's request lost to its pings was counted reset: {said}"
    );
}

/// A request lost to its pings whose tunnel resets it as it goes again is
/// counted with the resets that failed, as a reset ended it.
#[tokio::test(flavor = "current_thread")]
async fn a_request_lost_to_its_pings_then_reset_by_the_tunnel_counts_as_reset() {
    let (got, said) = asked_once_pinging(Drains::FirstGoesDeafThenResets, AskedBy::Pi).await;

    assert_eq!(
        (got.status, got.body.as_slice()),
        (StatusCode::MISDIRECTED_REQUEST, CANT_CARRY_WORDS),
        "a request lost to its pings, then reset as it went again, didn't go direct: {said}"
    );
    assert!(
        said.contains("1 failed, 1 of them reset or left out;"),
        "a request the tunnel reset as it went again wasn't counted reset: {said}"
    );
}

/// How long a test waits on an answer the relay should never hurry: past
/// the 1.5 s a request the person waits on is given at `PING_EVERY`'s
/// pace.
const PAST_FIRST_WORD: Duration = Duration::from_secs(5);

/// A request pi asks of `origin` at `path`, marked as the person waiting
/// on it when `attended`, as the harness marks a turn Joel typed.
fn asked_as(origin: &Origin, path: &str, attended: bool) -> Request<Full<Bytes>> {
    let mut asked = request(&origin.address.to_string(), path, b"hello");
    if attended {
        asked
            .headers_mut()
            .insert("x-pi-attended", "1".parse().expect("a value"));
    }
    asked
}

/// A request the person waits on whose answer hasn't begun in time goes
/// once more, on a connection opened since, and the first is cancelled,
/// though its connection still answers pings: on 2 December two sessions
/// Joel typed to sat 147 s and 225 s for a first word on a lossy uplink.
/// The mark is the relay's alone, so the origin never sees it.
#[tokio::test(flavor = "current_thread")]
async fn a_request_the_person_waits_on_goes_once_more_when_its_answer_is_late() {
    let origin = origin().await;
    let host = origin.address.to_string();
    let mut relay = Relay::start_with(
        &format!("https://{host}"),
        &origin.roots,
        1,
        &["--ping-every", PING_EVERY],
    );

    let got = tokio::time::timeout(
        LISTENS_WITHIN,
        ask(&relay.socket, asked_as(&origin, "/silent-once", true)),
    )
    .await;
    let step = test_pace::Timed::start();
    while origin.held.now.load(Ordering::SeqCst) > 0 && step.within(LISTENS_WITHIN) {
        tokio::time::sleep(LOOK_EVERY).await;
    }
    let still_held = origin.held.now.load(Ordering::SeqCst);
    let marked = origin
        .handed
        .lock()
        .expect("the origin's record")
        .iter()
        .filter(|handed| {
            handed
                .headers
                .iter()
                .any(|(name, _)| name == "x-pi-attended")
        })
        .count();
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    let said = relay.said();
    let got = got.unwrap_or_else(|_| panic!("a late request wasn't answered once more: {said}"));
    assert_eq!(
        (got.status, got.body.as_slice()),
        (StatusCode::CREATED, b"hello".as_slice()),
        "a request the person waits on, late to begin, wasn't answered once more: {said}"
    );
    assert_eq!(
        handed_to(&origin, "/silent-once"),
        2,
        "a late request didn't go to the origin once more: {said}"
    );
    assert_eq!(
        still_held, 0,
        "the late request's first send wasn't cancelled: {said}"
    );
    assert_eq!(marked, 0, "the origin was handed the person's mark: {said}");
    assert!(
        left.is_some(),
        "the relay didn't leave once stopped: {said}"
    );
    assert!(
        said.contains("connection 0.0 didn't begin the answer to a request pi waits on in time")
            && said.contains(
                "a request unanswered in time on connection 0.0 is sent again on connection 0.1"
            ),
        "a late request's resend wasn't said: {said}"
    );
    assert!(
        said.contains("1 asked, 0 refused, 0 failed")
            && said.contains("; 1 reset, left out or lost and sent again;"),
        "a late request answered once more wasn't counted as sent again: {said}"
    );
}

/// Whether pi was answered within `PAST_FIRST_WORD` asking `path` of an
/// origin silent on it, marked as the person waiting when `attended`, how
/// many times the origin was handed it, and what the relay said.
async fn asked_past_first_word(path: &str, attended: bool) -> (bool, usize, String) {
    let origin = origin().await;
    let host = origin.address.to_string();
    let relay = Relay::start_with(
        &format!("https://{host}"),
        &origin.roots,
        1,
        &["--ping-every", PING_EVERY],
    );

    let got = tokio::time::timeout(
        PAST_FIRST_WORD,
        ask(&relay.socket, asked_as(&origin, path, attended)),
    )
    .await;
    let handed = handed_to(&origin, path);
    (got.is_ok(), handed, relay.said())
}

/// A request nobody marked as waited on is given as long as its answer
/// takes, as an agent's long think is no fault of the path's.
#[tokio::test(flavor = "current_thread")]
async fn a_request_nobody_waits_on_isnt_sent_again_for_a_late_answer() {
    let (answered, handed, said) = asked_past_first_word("/silent-once", false).await;

    assert!(!answered, "a request still unanswered was answered: {said}");
    assert_eq!(handed, 1, "a request nobody waits on went again: {said}");
    assert!(
        !said.contains("in time"),
        "a request nobody waits on was said as late: {said}"
    );
}

/// A request the person waits on goes once more for a late answer, and no
/// more: sent again, it waits on its answer as any other does, or a slow
/// origin would be asked it every 30 s for as long as it took.
#[tokio::test(flavor = "current_thread")]
async fn a_late_request_sent_again_waits_on_its_answer_as_long_as_it_takes() {
    let (answered, handed, said) = asked_past_first_word("/silent-twice", true).await;

    assert!(!answered, "a request still unanswered was answered: {said}");
    assert_eq!(handed, 2, "a late request sent again was cut again: {said}");
}
