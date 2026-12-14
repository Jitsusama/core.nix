//! The drawer of a game console away, held to what eero lists of the
//! contract's Steam Deck off the network (home-network.json), in the
//! launcher's words, its times left for the shell to word.

use super::*;
use crate::rows::tests::{model, words};
use crate::time;

fn deck(model: &HomeNetwork) -> &DeviceOff {
    model
        .devices_off
        .iter()
        .find(|device| device.kind.as_deref() == Some("game_console"))
        .expect("the contract has a console away")
}

fn said(drawer: &Value) -> Vec<(String, String)> {
    drawer["facts"]
        .as_array()
        .expect("the facts are a list")
        .iter()
        .map(|fact| {
            let said = match fact["as"].as_str() {
                Some(form) => format!("<{form}>"),
                None => fact["said"].as_str().unwrap_or("").to_owned(),
            };
            (fact["name"].as_str().unwrap_or("").to_owned(), said)
        })
        .collect()
}

#[test]
fn a_console_away_opens_on_when_it_was_last_on_what_it_is_and_where() {
    let model = model();
    let drawn = drawer(&model, deck(&model), &words());
    assert_eq!(
        (&drawn["eyebrow"], &drawn["eyebrowNames"], &drawn["title"]),
        (
            &json!("Study · Wi-Fi"),
            &json!(true),
            &json!("game console 2")
        ),
        "it isn't titled as its row, under the node it was last on and how"
    );
    let pairs = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter()
            .map(|(name, said)| ((*name).to_owned(), (*said).to_owned()))
            .collect()
    };
    assert_eq!(
        said(&drawn),
        pairs(&[
            ("Last Active", "<moment>"),
            (
                "Kind",
                "game console · Valve · Steam Deck · AzureWave Technology Inc."
            ),
            ("Node", "Study · eero Pro 6"),
            ("Band", "5 GHz"),
            ("Hardware Address", "02:00:00:00:00:18"),
            ("First Seen", "<moment>"),
        ]),
        "it says otherwise than eero lists it off, or says its title again as its host name"
    );
    let at = |at: &str| time::to_unix(at).map(|seconds| seconds * 1000);
    assert_eq!(
        (
            drawn["facts"][0]["at"].as_i64(),
            drawn["facts"][5]["at"].as_i64()
        ),
        (
            at("2026-11-07T21:38:27.775Z"),
            at("2026-11-04T01:15:35.789Z")
        ),
        "its times aren't eero's last active and first seen"
    );
}

#[test]
fn a_console_away_says_a_host_name_other_than_its_title() {
    let mut model = model();
    for off in &mut model.devices_off {
        off.hostname = Some("steamdeck".into());
    }
    let drawn = drawer(&model, deck(&model), &words());
    assert!(
        said(&drawn).contains(&("Hostname".to_owned(), "steamdeck".to_owned())),
        "a host name not its title is left out: {:?}",
        said(&drawn)
    );
}

#[test]
fn a_console_away_from_a_node_gone_or_with_nothing_more_says_only_what_it_has() {
    let mut model = model();
    let at = model
        .devices_off
        .iter()
        .position(|device| device.kind.as_deref() == Some("game_console"))
        .expect("the contract has a console away");
    let off = &mut model.devices_off[at];
    off.node = Some("gone".into());
    off.ethernet = true;
    (off.last_active, off.first_seen, off.band) = (Some("not a time".into()), None, None);
    (off.make, off.model, off.manufacturer, off.hostname) = (None, None, None, None);
    let drawn = drawer(&model, &model.devices_off[at], &words());
    assert_eq!(
        (&drawn["eyebrow"], &drawn["eyebrowNames"]),
        (&json!("Ethernet"), &json!(false)),
        "a node eero doesn't list is named"
    );
    let names: Vec<String> = said(&drawn).into_iter().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        ["Kind", "Hardware Address"],
        "a time eero gives unreadably, or a figure it doesn't give, is said"
    );
}
