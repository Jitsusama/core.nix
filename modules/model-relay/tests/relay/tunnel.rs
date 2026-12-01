//! The tunnel under the relay's connections reset, as WARP's does to every
//! flow through it when its policy changes: a request lost so before its
//! answer began goes once more, on a connection opened since, and one lost
//! so again goes direct. A connection that falls with no word stays a 502,
//! which `a_connection_that_falls_mid_request_is_a_502_and_no_reset` pins.
//!
//! Its own file because the relay's main tests are past 4,000 lines, and
//! these share nothing with them but the origin.

use std::sync::atomic::Ordering;

use hyper::StatusCode;
use tokio::net::TcpListener;

use super::{CANT_CARRY_WORDS, Origin, Relay, Serves, ask, handed_to, origin_on, request, tls};

/// An origin whose every connection it lets fall ends in a reset.
async fn resetting() -> Origin {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    origin_on(listener, Serves::AllEndingInResets, tls())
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
        said.contains("couldn't be carried again, so pi goes directly"),
        "a request lost as it went again wasn't said as sent direct: {said}"
    );
}
