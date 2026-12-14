//! The drawer of a game console away, made ready as its row is: what eero
//! still says of a device off the network, so the row opens on something
//! rather than offering a step that lands on nothing. eero keeps no link,
//! rate or history of one off, so the drawer says only when it was last
//! on, what it is, the node and band it was last on, its addresses and
//! names, when eero first saw it, and its profile.

use ready_rows::time::Form;
use serde_json::{Value, json};

use super::node::{fact, timed};
use super::{DRAWER, joined};
use crate::called;
use crate::model::{DeviceOff, HomeNetwork};
use crate::rows::{Words, node_name};

/// The key a console away's drawer goes by, apart from a device's on, so
/// its glance is its own.
pub fn key(mac: &str) -> String {
    format!("drawer:eero:away:{mac}")
}

/// The drawer of each console `away` lists, as a record beside the rows.
pub fn records<'a>(
    model: &'a HomeNetwork,
    away: impl Iterator<Item = &'a DeviceOff> + 'a,
    words: &'a Words,
) -> impl Iterator<Item = Value> + 'a {
    away.map(move |device| {
        json!({
            "key": key(&device.mac),
            "kind": DRAWER,
            "drawer": drawer(model, device, words),
        })
    })
}

/// A console away's drawer, titled as its row is called. Its eyebrow is
/// the node it was last on and how, "Study · Wi-Fi", its row's side
/// already saying it's away.
fn drawer(model: &HomeNetwork, device: &DeviceOff, words: &Words) -> Value {
    let say = |word| words.say("eero:device", word);
    let on = device
        .node
        .as_deref()
        .and_then(|id| model.nodes.iter().find(|node| node.id == id));
    let how = say(if device.ethernet { "ethernet" } else { "wifi" });
    let title = called::off(device, say("made"));
    let kind = device
        .kind
        .as_deref()
        .map(|kind| kind.replace('_', " ").trim().to_owned());
    let seen = |id, at: Option<&str>| timed(words, id, at?, Form::Moment, "{time}");
    let profile = device
        .profile
        .as_deref()
        .and_then(|id| model.profiles.iter().find(|profile| profile.id == id))
        .and_then(|profile| profile.name.clone())
        .unwrap_or_default();
    let facts: Vec<Value> = [
        seen("eero:device:last-active", device.last_active.as_deref()),
        fact(
            words,
            "eero:device:kind",
            &joined(
                [
                    kind,
                    device.make.clone(),
                    device.model.clone(),
                    device.manufacturer.clone(),
                ]
                .into_iter()
                .flatten(),
            ),
        ),
        fact(
            words,
            "eero:device:node",
            &on.map_or_else(String::new, |node| {
                joined(
                    [Some(node_name(node).to_string()), node.model.clone()]
                        .into_iter()
                        .flatten(),
                )
            }),
        ),
        fact(
            words,
            "eero:device:band",
            device.band.as_deref().unwrap_or(""),
        ),
        fact(words, "eero:device:mac", &device.mac),
        // Left out where it's what the drawer is titled, as a device on's.
        fact(
            words,
            "eero:device:hostname",
            device
                .hostname
                .as_deref()
                .filter(|hostname| *hostname != title)
                .unwrap_or(""),
        ),
        fact(
            words,
            "eero:device:nickname",
            device.nickname.as_deref().unwrap_or(""),
        ),
        seen("eero:device:first-seen", device.first_seen.as_deref()),
        fact(words, "eero:device:profile", &profile),
    ]
    .into_iter()
    .flatten()
    .collect();
    let eyebrow = joined(
        on.map(|node| node_name(node).to_string())
            .into_iter()
            .chain([how.to_owned()]),
    );
    json!({
        "eyebrow": eyebrow,
        "eyebrowNames": on.is_some(),
        "title": title,
        "facts": facts,
    })
}

#[cfg(test)]
#[path = "away_tests.rs"]
mod tests;
