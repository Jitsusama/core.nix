//! The sealed session against a scripted Apple TV: what it sends, sealed
//! as pyatv seals it, and what it makes of the frames it reads. The
//! remote's cases (`remote_tests.rs`) script an Apple TV through these.

use std::io::Cursor;

use super::*;

const SOON: Duration = Duration::from_secs(5);

/// The session's keys; the Apple TV writes with what net reads with.
fn keys() -> Keys {
    Keys {
        write: [0x11; 32],
        read: [0x22; 32],
    }
}

/// A frame of `kind` sealed under `key` as the `count`th its way.
fn sealed_frame(key: &[u8; 32], count: u64, kind: u8, plain: &[u8]) -> Vec<u8> {
    let header = link::header(kind, plain.len() + TAG).expect("a header");
    let sealed = pairing::sealed(key, nonce(count), &header, plain).expect("it seals");
    [&header[..], &sealed].concat()
}

/// What the Apple TV sends, each message a map sealed in turn.
pub(crate) fn told(messages: &[Opack]) -> Vec<u8> {
    messages
        .iter()
        .zip(0..)
        .flat_map(|(message, count)| sealed_frame(&keys().read, count, E_OPACK, &message.bytes()))
        .collect()
}

pub(crate) fn response(x: i64, content: Opack) -> Opack {
    Opack::map([
        ("_t", Opack::Int(3)),
        ("_x", Opack::Int(x)),
        ("_c", content),
    ])
}

/// A connection reading what the Apple TV sends and keeping what net
/// writes.
pub(crate) struct Scripted {
    reading: Cursor<Vec<u8>>,
    written: Vec<u8>,
}

impl Read for Scripted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.reading.read(buffer)
    }
}

impl Write for Scripted {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.written.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) fn session(sent: Vec<u8>) -> Session<Scripted> {
    let stream = Scripted {
        reading: Cursor::new(sent),
        written: Vec::new(),
    };
    Session::new(stream, keys(), SOON)
}

/// Each message net sent, opened as the Apple TV opens it.
pub(crate) fn sent(session: &Session<Scripted>) -> Vec<Opack> {
    let mut written = Cursor::new(&session.stream.written);
    (0..)
        .map_while(|count| {
            let (kind, payload) = link::receive(&mut written, SOON).ok()?;
            let header = link::header(kind, payload.len())?;
            assert_eq!(
                kind, E_OPACK,
                "every message goes sealed in an E_OPACK frame"
            );
            let plain = pairing::opened(&keys().write, nonce(count), &header, &payload)
                .expect("it opens under net's key, its nonce its count");
            Opack::read(&plain)
        })
        .collect()
}

#[test]
fn an_ask_answers_its_own_response_past_what_is_told_meanwhile() {
    let event = Opack::map([("_t", Opack::Int(1)), ("_i", Opack::Text("_iMC".into()))]);
    let mut session = session(told(&[
        event,
        response(9, Opack::Text("another's".into())),
        response(1, Opack::Text("its own".into())),
    ]));
    let answer = session.ask(
        "_launchApp",
        Opack::map([("_bundleID", Opack::Text("a.b".into()))]),
    );
    assert_eq!(
        answer.ok(),
        Some(Opack::Text("its own".into())),
        "the answer to _x 1"
    );
    let asked = sent(&session);
    assert_eq!(asked.len(), 1, "one message went");
    let message = &asked[0];
    assert_eq!(
        message.get("_i").and_then(Opack::text),
        Some("_launchApp"),
        "its name"
    );
    assert_eq!(message.get("_t").and_then(Opack::int), Some(2), "a request");
    assert_eq!(
        message.get("_x").and_then(Opack::int),
        Some(1),
        "its number"
    );
    assert_eq!(
        message
            .get("_c")
            .and_then(|c| c.get("_bundleID"))
            .and_then(Opack::text),
        Some("a.b"),
        "what it carries"
    );
}

#[test]
fn each_message_counts_its_nonce_and_its_number_on() {
    let mut session = session(told(&[
        response(1, Opack::Null),
        response(2, Opack::Bool(true)),
    ]));
    let first = session.ask("_ping", Opack::map([]));
    assert_eq!(first.ok(), Some(Opack::Null), "the first");
    let next = session.ask("_ping", Opack::map([]));
    assert_eq!(next.ok(), Some(Opack::Bool(true)), "the next");
    let numbers: Vec<Option<i64>> = sent(&session)
        .iter()
        .map(|message| message.get("_x").and_then(Opack::int))
        .collect();
    assert_eq!(
        numbers,
        [Some(1), Some(2)],
        "each opening at its count, numbered on"
    );
}

#[test]
fn a_refusal_says_the_apple_tvs_own_reason() {
    let refused = Opack::map([
        ("_t", Opack::Int(3)),
        ("_x", Opack::Int(1)),
        ("_em", Opack::Text("No request handler".into())),
    ]);
    let error = session(told(&[refused]))
        .ask("_nope", Opack::map([]))
        .expect_err("refused");
    assert_eq!(refusal(&error), Some("No request handler"), "{error}");
}

#[test]
fn what_wont_open_or_never_answers_is_refused_by_its_kind() {
    let forged = sealed_frame(&[0x33; 32], 0, E_OPACK, &response(1, Opack::Null).bytes());
    let chatter = Opack::map([("_t", Opack::Int(1))]);
    let cases = [
        (
            forged,
            io::ErrorKind::InvalidData,
            "a frame under another key",
        ),
        (
            told(&std::iter::repeat_n(chatter, PASSED).collect::<Vec<_>>()),
            io::ErrorKind::TimedOut,
            "only chatter",
        ),
        (
            Vec::new(),
            io::ErrorKind::UnexpectedEof,
            "a connection closed",
        ),
    ];
    for (sent, kind, why) in cases {
        let error = session(sent).ask("_ping", Opack::map([])).expect_err(why);
        assert_eq!(error.kind(), kind, "{why}: {error}");
        assert_eq!(refusal(&error), None, "{why} is no refusal");
    }
}

#[test]
fn a_frame_with_nothing_in_it_carries_no_tag() {
    let mut sent = vec![E_OPACK, 0, 0, 0];
    sent.extend(told(&[response(1, Opack::Bool(true))]));
    let answer = session(sent).ask("_ping", Opack::map([]));
    assert_eq!(
        answer.ok(),
        Some(Opack::Bool(true)),
        "the empty frame is passed whole"
    );
}
