//! The remote's own reading: its keys, the apps an Apple TV lists, and
//! a session begun as Apple's Remote begins one, against a scripted
//! Apple TV (`session_tests.rs`).

use ring::rand::SystemRandom;

use super::*;
use crate::companion::session::tests::{response, sent, session, told};

fn text(said: &str) -> Opack {
    Opack::Text(said.to_owned())
}

#[test]
fn each_word_presses_the_key_its_apple_tv_has() {
    let cases = [
        ("up", Some(1)),
        ("OK", Some(6)),
        ("back", Some(5)),
        ("home", Some(7)),
        ("Volume-Down", Some(9)),
        ("play", Some(14)),
        ("pause", Some(14)),
        ("sleep", Some(12)),
        ("wake", Some(13)),
        ("power", None),
        ("mute", None),
        ("source", None),
    ];
    for (word, pressed) in cases {
        assert_eq!(code(word), pressed, "{word}");
    }
}

#[test]
fn the_apps_it_lists_are_said_by_name_and_found_by_name_or_id() {
    let answer = Opack::Map(vec![
        (text("com.netflix.Netflix"), text("Netflix")),
        (text("com.apple.TVMusic"), text("Music")),
        (text("com.apple.Arcade"), Opack::Int(1)),
        (text("com.google.ios.youtube"), text("YouTube")),
    ]);
    let apps = apps_in(&answer);
    let names: Vec<&str> = apps.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(
        names,
        ["Music", "Netflix", "YouTube"],
        "in name order, a nameless one passed"
    );
    let found = |word| named(&apps, word).map(|(id, _)| id.as_str());
    assert_eq!(
        found("youtube"),
        Some("com.google.ios.youtube"),
        "a name in any case"
    );
    assert_eq!(
        found("com.apple.TVMusic"),
        Some("com.apple.TVMusic"),
        "a bundle id"
    );
    assert_eq!(
        found("com.apple.tvmusic"),
        None,
        "a bundle id only as it's written"
    );
    assert_eq!(found("Arcade"), None, "an app it gave no name");
    assert!(
        apps_in(&Opack::Null).is_empty(),
        "an answer that's no map lists nothing"
    );
}

#[test]
fn a_session_begins_as_apples_remote_begins_one_past_an_older_refusal() {
    let refused = Opack::map([
        ("_t", Opack::Int(3)),
        ("_x", Opack::Int(3)),
        ("_em", text("No request handler")),
    ]);
    let mut session = session(told(&[
        response(1, Opack::map([])),
        response(2, Opack::map([("_sid", Opack::Int(7))])),
        refused,
    ]));
    let controller = Controller::new(&SystemRandom::new()).expect("a controller");
    begun(&mut session, &controller, &SystemRandom::new()).expect("begun past the refusal");
    let asked = sent(&session);
    let ids: Vec<Option<&str>> = asked
        .iter()
        .map(|m| m.get("_i").and_then(Opack::text))
        .collect();
    assert_eq!(
        ids,
        [
            Some("_systemInfo"),
            Some("_sessionStart"),
            Some("TVRCSessionStart")
        ],
        "in pyatv's order"
    );
    let info = asked[0].get("_c").expect("what it says of itself");
    assert_eq!(
        info.get("_idsID").and_then(Opack::data),
        Some(controller.id.as_bytes()),
        "its pairing's own id"
    );
    let service = asked[1]
        .get("_c")
        .and_then(|c| c.get("_srvT"))
        .and_then(Opack::text);
    assert_eq!(service, Some(SERVICE), "the remote's service");
}

#[test]
fn an_apple_tvs_apps_are_never_said_running_or_on_screen() {
    let device = crate::television::tests::device("Lounge", &["receiver"], &["10.0.0.33"]);
    let apps = [("com.netflix.Netflix".to_owned(), "Netflix".to_owned())];
    let answer = apps_answer(&device, &apps);
    assert_eq!(answer["schema"], "net.apps/1", "{answer}");
    assert!(answer["apps"][0]["running"].is_null(), "{answer}");
    assert!(answer["apps"][0]["on_screen"].is_null(), "{answer}");
}
