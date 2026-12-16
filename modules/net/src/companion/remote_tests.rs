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
fn an_apple_tv_says_it_sleeps_only_by_its_asleep_state() {
    let state = |n| Opack::map([("state", Opack::Int(n))]);
    let cases = [
        (state(1), Some(true)),
        (state(2), Some(false)),
        (state(3), Some(false)),
        (state(4), Some(false)),
        (state(0), None),
        (state(5), None),
        (Opack::Null, None),
    ];
    for (answer, asleep) in cases {
        assert_eq!(asleep_in(&answer), asleep, "{answer:?}");
    }
}

// A power set presses its key down and up, then asks until the Apple TV
// says it stands as asked: at its second look, at none of six, or never
// where it's too old to answer, which isn't a failure.
#[test]
fn a_power_set_presses_its_key_then_asks_until_the_apple_tv_says_so() {
    let state = |x, n| response(x, Opack::map([("state", Opack::Int(n))]));
    let refused = Opack::map([
        ("_t", Opack::Int(3)),
        ("_x", Opack::Int(3)),
        ("_em", text("No request handler")),
    ]);
    let pressed_then = |answers: Vec<Opack>| {
        let mut told_it = vec![response(1, Opack::map([])), response(2, Opack::map([]))];
        told_it.extend(answers);
        told_it
    };
    let cases = [
        (pressed_then(vec![state(3, 3), state(4, 1)]), true, 2),
        (
            pressed_then((3..9).map(|x| state(x, 3)).collect()),
            false,
            6,
        ),
        (pressed_then(vec![refused]), false, 1),
    ];
    for (told_it, heard, looks) in cases {
        let mut session = session(told(&told_it));
        let stood = pressed(&mut session, 12)
            .and_then(|()| stands(&mut session, true, Duration::ZERO))
            .expect("a power set's session");
        assert_eq!(stood, heard, "heard after {looks} looks");
        let asked = sent(&session);
        let ids: Vec<Option<&str>> = asked
            .iter()
            .map(|m| m.get("_i").and_then(Opack::text))
            .collect();
        let mut want = vec![Some("_hidC"); 2];
        want.extend(std::iter::repeat_n(Some("FetchAttentionState"), looks));
        assert_eq!(ids, want, "its key, then {looks} looks");
        let states: Vec<Option<i64>> = asked[..2]
            .iter()
            .map(|m| {
                m.get("_c")
                    .and_then(|c| c.get("_hBtS"))
                    .and_then(Opack::int)
            })
            .collect();
        assert_eq!(states, [Some(1), Some(2)], "its key down, then up");
        let key = asked[0].get("_c").and_then(|c| c.get("_hidC"));
        assert_eq!(key.and_then(Opack::int), Some(12), "the sleep key");
    }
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
