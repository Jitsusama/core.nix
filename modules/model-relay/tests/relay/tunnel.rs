//! The tunnel under the relay's connections reset, as WARP's does to every
//! flow through it when its policy changes: a request lost so before its
//! answer began goes once more, on a connection opened since, and one lost
//! so again goes direct. A connection that falls with no word stays a 502,
//! which `a_connection_that_falls_mid_request_is_a_502_and_no_reset` pins.
//! A connection whose pings went unanswered, as over an uplink too full to
//! carry their answers, loses its requests the same way, and they go the
//! same way too.
//!
//! Its own file because the relay's main tests are past 4,000 lines, and
//! these share nothing with them but the origin.

use std::sync::atomic::Ordering;

use http_body_util::BodyExt;
use hyper::StatusCode;
use tokio::net::TcpListener;

use super::{
    CANT_CARRY_WORDS, CONNECT_WITHIN, Drains, LISTENS_WITHIN, LOOK_EVERY, Origin, Relay, Serves,
    ask, draining_origin, handed_to, origin_on, pi_asks, request, tls,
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

/// A request whose connection stopped answering its pings before its
/// answer began goes once more, on a connection opened since, and is
/// answered there, rather than being answered 502: on 2 December an
/// uplink full of copies lost 162 requests in an hour so.
#[tokio::test(flavor = "current_thread")]
async fn a_request_whose_connection_stopped_answering_pings_goes_once_more() {
    let tls = tls();
    let origin = draining_origin(Drains::FirstGoesDeaf, tls.clone()).await;
    let host = origin.address.to_string();
    let mut relay = Relay::start_with(
        &format!("https://{host}"),
        &tls.roots,
        1,
        &["--ping-every", PING_EVERY],
    );

    let got = ask(&relay.socket, request(&host, "/echo", b"hello")).await;
    // Stopped with nothing in hand, it says its last counts as it leaves.
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    let said = relay.said();
    assert_eq!(
        got.status,
        StatusCode::OK,
        "a request lost to an unanswered ping wasn't answered once more: {said}"
    );
    assert!(
        left.is_some()
            && said.contains(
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
    let tls = tls();
    let origin = draining_origin(Drains::EveryGoesDeaf, tls.clone()).await;
    let host = origin.address.to_string();
    let mut relay = Relay::start_with(
        &format!("https://{host}"),
        &tls.roots,
        1,
        &["--ping-every", PING_EVERY],
    );

    let got = ask(&relay.socket, request(&host, "/echo", b"hello")).await;
    // Stopped with nothing in hand, it says its last counts as it leaves.
    relay.stop();
    let left = relay.left_within(LISTENS_WITHIN);

    let said = relay.said();
    assert!(
        left.is_some(),
        "the relay didn't leave once stopped with nothing in hand: {said}"
    );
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
