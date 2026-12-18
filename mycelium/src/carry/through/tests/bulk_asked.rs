//! A carry's hands asking their machine's node to send a session's
//! scratch parts, and how each fares: what they ask, and what they
//! make of each answer.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::super::{Hands, Through};
use super::places_under;
use crate::wire::{BulkAsked, BulkFared, BulkPart, Request, Response};

/// The hypha the cases carry.
const QUEST: &str = "QEST-20261216-AAAAAA";

/// Hands whose node answers each request as `answers` does, and each
/// request they put to it.
fn hands(
    answers: impl Fn(&Request) -> Result<Response, String> + Send + 'static,
) -> (tempfile::TempDir, Through, Arc<Mutex<Vec<Request>>>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = places_under(dir.path());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&asked);
    let socket = dir.path().join("work.sock");
    let hands = Through::new(socket, places, QUEST, Duration::from_secs(1)).asking(Box::new(
        move |request| {
            heard.lock().expect("unpoisoned").push(request.clone());
            answers(request)
        },
    ));
    (dir, hands, asked)
}

/// A part of 300 bytes, `sent` of them sent, landed with `landed`.
fn part(number: u8, sent: u64, landed: Option<&str>) -> BulkPart {
    BulkPart {
        file: format!("0193-ab.scratch.{number}.tar"),
        bytes: 300,
        sent,
        landed: landed.map(str::to_owned),
        refused: None,
    }
}

#[test]
fn hands_ask_their_node_to_send_a_sessions_parts_and_say_how_many_it_read() {
    let (_dir, mut hands, asked) = hands(|request| match request {
        Request::BulkSend(_) => Ok(Response::BulkFared(BulkFared {
            parts: vec![part(1, 0, None), part(2, 0, None)],
        })),
        other => Err(format!("asked {other:?}")),
    });

    let read = hands.bulk_send(QUEST, "0193-ab", "tern");

    assert_eq!(
        read,
        Ok(2),
        "the node read two parts, which the hands say otherwise"
    );
    let of = BulkAsked {
        quest: QUEST.to_owned(),
        session: "0193-ab".to_owned(),
        to: "tern".to_owned(),
        pass: None,
    };
    assert_eq!(
        *asked.lock().expect("unpoisoned"),
        [Request::BulkSend(of)],
        "the hands asked their node otherwise than to send that session's parts to tern, once"
    );
}

#[test]
fn hands_say_how_each_part_fares_as_their_node_answers_and_its_refusal_in_its_words() {
    let parts = vec![part(1, 300, Some("9f2c")), part(2, 120, None)];
    let answered = parts.clone();
    let (_dir, mut hands, asked) = hands(move |request| match request {
        Request::BulkFared(of) if of.to == "tern" => Ok(Response::BulkFared(BulkFared {
            parts: answered.clone(),
        })),
        Request::BulkFared(_) => Err("skiff's node holds no send of 0193-ab to osprey".to_owned()),
        _ => Ok(Response::Present),
    });

    let fared = hands.bulk_fared(QUEST, "0193-ab", "tern");
    let unheld = hands.bulk_fared(QUEST, "0193-ab", "osprey");
    let unread = hands.bulk_send(QUEST, "0193-ab", "tern");

    assert_eq!(
        fared,
        Ok(parts),
        "the hands say other than each part as the node answered it"
    );
    assert_eq!(
        unheld,
        Err("skiff's node holds no send of 0193-ab to osprey".to_owned()),
        "the node's refusal is said otherwise than in its words"
    );
    let unread = unread.expect_err("an answer that is none to a bulk ask is read as one");
    assert!(
        unread.contains("for a bulk ask") && unread.contains("Present"),
        "what the hands say of an answer that is none to a bulk ask names neither: {unread}"
    );
    let asks = asked.lock().expect("unpoisoned");
    assert!(
        matches!(
            asks[..],
            [
                Request::BulkFared(_),
                Request::BulkFared(_),
                Request::BulkSend(_)
            ]
        ),
        "the hands asked otherwise than how the parts fare twice and a send once: {asks:?}"
    );
}

// A carry asks a send only of a session whose done file names
// parts, and waits for the machine carried to to hold that file
// first, so the hands read it of their own handover and ask the
// node nothing for it.
#[test]
fn hands_read_how_many_parts_a_done_file_here_names_and_ask_their_node_nothing_for_it() {
    let (_dir, mut hands, asked) = hands(|request| Err(format!("asked {request:?}")));
    let handover = hands.handover.clone();
    std::fs::create_dir_all(&handover).expect("a handover");
    let done = |session: &str, scratch: serde_json::Value| {
        let said = serde_json::json!({"session": session, "scratch": scratch});
        std::fs::write(
            handover.join(format!("{session}.done.json")),
            said.to_string(),
        )
        .expect("a done file");
    };
    let part = |number: u8| {
        serde_json::json!({"file": format!("0193-ab.scratch.{number}.tar"), "bytes": 300,
                           "sha256": "9f2c"})
    };
    done("0193-ab", serde_json::json!({"parts": [part(1), part(2)]}));
    done(
        "0193-cd",
        serde_json::json!({"archive": "0193-cd.scratch.tar"}),
    );

    assert_eq!(
        hands.parts_named("0193-ab"),
        2,
        "the done file names two parts, which the hands say otherwise"
    );
    assert_eq!(
        hands.parts_named("0193-cd"),
        0,
        "a done file that names one archive names no part"
    );
    assert_eq!(
        hands.parts_named("0193-ef"),
        0,
        "a session with no done file here names none"
    );
    let asks = asked.lock().expect("unpoisoned");
    assert!(
        asks.is_empty(),
        "the hands asked their node for what their own handover says: {asks:?}"
    );
}
