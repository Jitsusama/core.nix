//! An act on the house (../serve.rs runs these): from a page in a browser
//! proven as the person's, each reaches the feed's daemon, standing in
//! for net, as net's own ask and nothing else the page said; an unlock
//! only once marked sure, and then unmarked, since net reads who asks,
//! and once for each proving of its browser in the last minute; net's
//! refusal told in its own code and words; and a line kept of each.
//! A server that proves no browser takes none.

use serde_json::{Value, json};

use super::acting::live_origin;
use super::acts::{hello, live_page};
use super::proving::{proven, proven_long_ago};
use super::stand_in::{NO_DEVICE, NO_DEVICE_SAID};
use super::{ask, served, told};

/// What an unlock from a browser not proven in the last minute is
/// refused in.
const STALE: &str = "an unlock asks this browser proven within the last minute, once: \
     prove it again, then ask it again";

/// The made-up house's thermostat and front door.
const HALL: &str = "mac:02:00:00:00:00:0d";
const DOOR: &str = "mac:02:00:00:00:00:0a";

/// An act on the house under `id`, of `fields` besides its ask and name.
fn home(id: u64, fields: &Value) -> Value {
    let mut asked = json!({"id": id, "ask": "act", "act": "home"});
    for (name, value) in fields.as_object().into_iter().flatten() {
        asked[name.as_str()] = value.clone();
    }
    asked
}

#[test]
fn each_act_on_the_house_reaches_net_as_its_own_ask_and_nothing_more() {
    let (served, mut page) = proven("house", "house");
    assert_eq!(
        hello(&mut page)["acts"],
        json!(["home"]),
        "a proven page wasn't offered the act on the house"
    );
    // Beside what a page says, what would say who asks or ask otherwise,
    // none of which is the page's to say.
    let heat = json!({"do": "set", "device": HALL, "control": "heat", "to": "21.5",
        "from": "joel", "address": "SKIFF7", "steer": {"act": "carry"}, "who": "person"});
    ask(&mut page, &home(2, &heat));
    assert_eq!(
        told(&mut page),
        json!({"id": 2, "acted": {"act": "home", "device": HALL}}),
        "a set net did wasn't told as acted on its device"
    );
    let unsure = json!({"do": "set", "device": DOOR, "control": "bolt", "to": "unlocked"});
    ask(&mut page, &home(3, &unsure));
    let refused = told(&mut page);
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    let why = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("unlocking opens the door"),
        "an unlock unmarked was refused otherwise: {why}"
    );
    let sure = json!({"do": "set", "device": DOOR, "control": "bolt", "to": "unlocked",
        "sure": true});
    ask(&mut page, &home(4, &sure));
    assert_eq!(
        told(&mut page),
        json!({"id": 4, "acted": {"act": "home", "device": DOOR}}),
        "an unlock marked sure wasn't asked"
    );
    ask(&mut page, &home(5, &sure));
    assert_eq!(
        told(&mut page),
        json!({"id": 5, "error": {"code": "unproven", "message": STALE}}),
        "a second unlock was asked on the proving the first spent"
    );
    let lost = json!({"do": "set", "device": NO_DEVICE, "control": "mode", "to": "off"});
    ask(&mut page, &home(6, &lost));
    assert_eq!(
        told(&mut page),
        json!({"id": 6, "error": {"code": "no-device", "message": NO_DEVICE_SAID}}),
        "net's refusal wasn't told in its own code and words"
    );
    assert_eq!(
        served.stand_in.homes(),
        [
            json!({"id": 2, "ask": "home", "do": "set", "device": HALL, "control": "heat",
                "to": "21.5"}),
            json!({"id": 2, "ask": "home", "do": "set", "device": DOOR, "control": "bolt",
                "to": "unlocked"}),
            json!({"id": 2, "ask": "home", "do": "set", "device": NO_DEVICE,
                "control": "mode", "to": "off"}),
        ],
        "net was asked otherwise than its own ask, or asked an unlock unmarked"
    );
    let origin = live_origin(&served);
    assert_eq!(
        served.kept(),
        [
            format!("act: home set heat to 21.5 for {HALL}, asked by a page at {origin}: done"),
            format!("act: home for {DOOR}, asked by a page at {origin}: refused: {why}"),
            format!("act: home set bolt to unlocked for {DOOR}, asked by a page at {origin}: done"),
            format!(
                "act: home set bolt to unlocked for {DOOR}, asked by a page at {origin}: \
                 unproven: {STALE}"
            ),
            format!(
                "act: home set mode to off for {NO_DEVICE}, asked by a page at {origin}: \
                 no-device: {NO_DEVICE_SAID}"
            ),
        ],
        "the server didn't keep a line for each act on the house"
    );
}

#[test]
fn a_browser_holding_the_word_alone_acts_but_unlocks_nothing() {
    // As a browser proven more than a minute ago, or one a session
    // drives that was handed the word's cookie copied, holds it.
    let (served, mut page) = proven_long_ago("house-long-ago", "house");
    let heat = json!({"do": "set", "device": HALL, "control": "heat", "to": "21.5"});
    ask(&mut page, &home(2, &heat));
    assert_eq!(
        told(&mut page),
        json!({"id": 2, "acted": {"act": "home", "device": HALL}}),
        "an act other than an unlock asked a proving of the last minute"
    );
    let sure = json!({"do": "set", "device": DOOR, "control": "bolt", "to": "unlocked",
        "sure": true});
    ask(&mut page, &home(3, &sure));
    assert_eq!(
        told(&mut page),
        json!({"id": 3, "error": {"code": "unproven", "message": STALE}}),
        "an unlock was asked of a browser holding the word's cookie alone"
    );
    assert_eq!(
        served.stand_in.homes(),
        [
            json!({"id": 2, "ask": "home", "do": "set", "device": HALL, "control": "heat",
            "to": "21.5"})
        ],
        "net was asked an unlock no fresh proving stood behind"
    );
}

#[test]
fn a_server_that_proves_no_browser_takes_no_act_on_the_house() {
    let served = served("house-unproven");
    let mut page = live_page(&served, "house");
    assert_eq!(
        hello(&mut page)["acts"],
        json!([]),
        "an act on the house was offered where any process may say the acting origin"
    );
    let heat = json!({"do": "set", "device": HALL, "control": "heat", "to": "21.5"});
    ask(&mut page, &home(2, &heat));
    assert_eq!(
        told(&mut page),
        json!({"id": 2, "error": {"code": "refused", "message": "this feed takes no act"}})
    );
    assert_eq!(
        served.stand_in.homes(),
        [json!(null); 0],
        "an act on the house reached net from a server that proves no browser"
    );
}
