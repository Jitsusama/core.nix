//! The Home Network's rows in the launcher, made ready here so the shell
//! only draws them: the internet first, then each node with the devices
//! on it under it and the game consoles last on it that are away, then
//! the profiles. Each is worded from the launcher's
//! vocabulary (words.rs reads it) as the shell hands it over, so eero
//! says no word of its own, and each is the ready-row form every daemon
//! serves (QEST-20261023-Y2YBTS attachments/speed/ready-rows.md), sent
//! whole only when something it draws changes (listeners.rs).
//!
//! A figure eero doesn't give is said by nothing here rather than guessed,
//! and the day of the last speed test travels as a time, so no row changes
//! as the clock does.

use ready_rows::numbers::Numbers;
use ready_rows::order::by_name;
use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::called;
use crate::drawers;
use crate::model::{BackhaulKind, CloudState, Device, DeviceOff, HomeNetwork, Node, Profile};
use crate::net;
use crate::net::told;
use crate::time::to_unix;
pub use crate::words::Words;
pub(crate) use crate::words::fill;

/// The launcher's place the Home Network's rows are in.
pub const PLACE: &str = "eero";

/// What the internet holds to be done, each a thing of the launcher's
/// words: a speed test, and conferencing and gaming's switch, whose act
/// is turning it on or off.
pub(crate) const SPEED_TEST: &str = "verb:eero:speedtest";
pub(crate) const SQM: &str = "eero:sqm";
const SQM_ON: &str = "verb:eero:sqm-on";
const SQM_OFF: &str = "verb:eero:sqm-off";

/// Seeing the whole home network as a map, a page of its own in the
/// browser drawn from net's record (modules/net) rather than a drawer
/// here, since a map wants the room (VKCF3Z's ruling, 2026-11-14).
pub(crate) const MAP: &str = "verb:eero:map";

/// Opening the map on one device, an act inside each device's row, as
/// the speed test is inside the internet's: first in its step in, before
/// its figures.
pub(crate) const DEVICE_ON_MAP: &str = "verb:eero:device:map";

/// The map of the network: its page, and the worst of what net finds
/// worth a look (modules/net), in net's words, while there is any, and
/// whether net has gone quiet: its record stood unwritten so long that
/// what it found is no longer drawn.
pub struct Map<'a> {
    pub page: &'a str,
    pub worst: Option<&'a str>,
    pub quiet: bool,
}

/// How the items a row's side or note gives way whole are joined, where
/// one item holds several.
pub(crate) const DOT: &str = " \u{b7} ";

/// The theme's mark for each kind of device eero names, by eero's word;
/// any other wears Wi-Fi's or Ethernet's, as how it's on the network is
/// all that's known of it.
const MARKS: &[(&str, &str)] = &[
    ("phone", "phone"),
    ("laptop_computer", "computer"),
    ("unknown_computer", "computer"),
    ("computer", "computer"),
    ("desktop_computer", "computer"),
    ("audio", "speaker"),
    ("speaker", "speaker"),
    (GAME_CONSOLE, "gamepad"),
];

/// eero's word for a game console's kind.
const GAME_CONSOLE: &str = "game_console";

/// The name a Steam Deck gives itself, before any suffix it's given,
/// which marks it a game console where an eero not knowing the Deck
/// calls it generic.
const STEAM_DECK: &str = "steamdeck";

/// The kinds eero gives a device it doesn't know, where the name a
/// device gives itself may say what it is.
const UNKNOWN: [&str; 2] = ["generic", "unknown_computer"];

/// Whether a device is a game console, by eero's kind, or by its own name
/// where eero gives it no kind it knows, an empty one among them: a host
/// name is the device's own choice, so it never outranks a kind eero knows.
fn a_game_console(kind: Option<&str>, hostname: Option<&str>) -> bool {
    let kind = kind.filter(|kind| !kind.is_empty());
    let named = hostname
        .and_then(|name| name.get(..STEAM_DECK.len()))
        .is_some_and(|start| start.eq_ignore_ascii_case(STEAM_DECK));
    kind == Some(GAME_CONSOLE) || (named && kind.is_none_or(|kind| UNKNOWN.contains(&kind)))
}

/// The game consoles off the network, as eero lists them, the last on
/// first; a device listed both on and off between two of eero's reads is
/// on, so isn't among them.
pub(crate) fn consoles_away(model: &HomeNetwork) -> impl Iterator<Item = &DeviceOff> {
    model
        .devices_off
        .iter()
        .filter(|device| a_game_console(device.kind.as_deref(), device.hostname.as_deref()))
        .filter(|device| !model.devices.iter().any(|now| now.mac == device.mac))
}

/// The bands eero names a backhaul's radio by, each said as the node's
/// own radios name it: 5.8 GHz is the upper 5 GHz radio, 5.2 GHz the
/// lower. Any other is said by `ghz`.
const RADIOS: [&str; 5] = ["2.4GHz", "5.2GHz", "5.8GHz", "5GHz", "6GHz"];

/// Items as a row's side or note serves them, those saying nothing left
/// out.
fn items(said: impl IntoIterator<Item = Value>) -> Vec<Value> {
    said.into_iter()
        .filter(|item| item.get("said").is_none_or(|said| said != ""))
        .collect()
}

fn item(said: impl Into<String>) -> Value {
    json!({"said": said.into()})
}

pub fn key(id: &str) -> String {
    format!("row:{PLACE}:{id}")
}

/// Every row, in the order the place lists them, each without its
/// `order`, which ready-rows' `Kept` gives it; the map of the network
/// first, where the daemon is given the map's page.
pub fn rows(
    model: &HomeNetwork,
    words: &Words,
    numbers: &Numbers,
    map: Option<&Map>,
    net: &net::Said,
) -> Vec<Value> {
    let model = &*net.named(model);
    let mut rows: Vec<Value> = map.map(|map| map_row(map, words)).into_iter().collect();
    let page = map.map(|map| map.page);
    rows.push(internet_row(model, words, numbers));
    rows.extend(acts_inside(model, words));
    for (node, devices) in grouped(model) {
        if let Some(node) = node {
            rows.push(node_row(node, words));
        }
        for device in devices {
            let told = told::row(net.of(&device.mac), words, numbers);
            rows.push(device_row(
                device,
                &model.profiles,
                told.as_ref(),
                words,
                numbers,
            ));
            rows.extend(page.map(|page| on_the_map(device, page, words)));
        }
        if let Some(node) = node {
            rows.extend(away(model, Some(node), words));
        }
    }
    rows.extend(away(model, None, words));
    for profile in &model.profiles {
        rows.push(profile_row(model, profile, words));
    }
    rows
}

/// What a node is called: where it stands, as eero names it.
pub(crate) fn node_name(node: &Node) -> &str {
    node.location
        .as_deref()
        .or(node.model.as_deref())
        .unwrap_or(&node.id)
}

/// The nodes as the place lists them: the gateway node first, then each
/// node after the one it hangs from, as the backhaul runs, siblings by
/// location, and any whose upstream eero didn't name last.
fn nodes_in_order(nodes: &[Node]) -> Vec<&Node> {
    fn under<'a>(node: &'a Node, nodes: &'a [Node], listed: &mut Vec<&'a Node>) {
        listed.push(node);
        let mut below: Vec<&Node> = nodes
            .iter()
            .filter(|other| {
                !listed.iter().any(|one| one.id == other.id)
                    && other.backhaul.upstream.is_some()
                    && other.backhaul.upstream == node.location
            })
            .collect();
        below.sort_by(|one, other| by_name(node_name(one), node_name(other)));
        for other in below {
            if !listed.iter().any(|one| one.id == other.id) {
                under(other, nodes, listed);
            }
        }
    }
    let mut sorted: Vec<&Node> = nodes.iter().collect();
    sorted.sort_by(|one, other| by_name(node_name(one), node_name(other)));
    let mut listed = Vec::new();
    for node in sorted.iter().filter(|node| node.gateway) {
        if !listed.iter().any(|one: &&Node| one.id == node.id) {
            under(node, nodes, &mut listed);
        }
    }
    for node in &sorted {
        if !listed.iter().any(|one| one.id == node.id) {
            under(node, nodes, &mut listed);
        }
    }
    listed
}

/// Each node in that order with its devices, as eero orders them (by
/// node, the strongest signal first) but for this machine, first under
/// its node, and the devices on no node eero listed, as one group with no
/// node, last.
fn grouped(model: &HomeNetwork) -> Vec<(Option<&Node>, Vec<&Device>)> {
    let nodes = nodes_in_order(&model.nodes);
    let devices: Vec<&Device> = model
        .devices
        .iter()
        .filter(|device| device.this_machine)
        .chain(model.devices.iter().filter(|device| !device.this_machine))
        .collect();
    let on = |node: &Node| {
        devices
            .iter()
            .copied()
            .filter(|device| device.node.as_deref() == Some(node.id.as_str()))
            .collect()
    };
    let mut groups: Vec<(Option<&Node>, Vec<&Device>)> =
        nodes.iter().map(|node| (Some(*node), on(node))).collect();
    let astray: Vec<&Device> = devices
        .iter()
        .copied()
        .filter(|device| {
            !nodes
                .iter()
                .any(|node| device.node.as_deref() == Some(node.id.as_str()))
        })
        .collect();
    if !astray.is_empty() {
        groups.push((None, astray));
    }
    groups
}

/// The internet's row, the place's head: how it stands then the last
/// speed test's down at its side, and after its name the test's up and
/// its day, how it's optimized, its outages, the nodes by state and how
/// many devices are on now. While eero isn't answering, its side says that
/// alone, as the figures are its last.
fn internet_row(model: &HomeNetwork, words: &Words, numbers: &Numbers) -> Value {
    let internet = &model.internet;
    let test = &internet.speed_test;
    let answering = model.cloud.state == CloudState::Answering;
    let state = state_said(model, words);
    let down = words.each_way(test.down_mbps, None, numbers);
    // The side's figure is the last speed test's, not the speed now, so
    // it says so (VKCF3Z, 2026-11-12).
    let tested = if down.is_empty() {
        String::new()
    } else {
        fill(words.say("eero:internet", "tested"), &[("speed", &down)])
    };
    let up = words.each_way(None, test.up_mbps, numbers);
    let day = test
        .at
        .as_deref()
        .and_then(to_unix)
        .filter(|_| !(up.is_empty() && down.is_empty()))
        .map(|seconds| time::at(seconds * 1000, Form::On));
    let mesh = internet.mesh.as_deref().unwrap_or("");
    let mesh = if mesh.is_empty() || mesh == "connected" {
        String::new()
    } else {
        fill(words.say("eero:internet", "mesh"), &[("state", mesh)])
    };
    let provider = if internet.isp_up == Some(false) {
        words.say("eero:internet", "providerDown")
    } else {
        ""
    };
    let sqm = match internet.sqm {
        Some(true) => words.say("eero:internet", "sqmOn"),
        Some(false) => words.say("eero:internet", "sqmOff"),
        None => "",
    };
    let outages = outages_said(model, words);
    let on_now = match model.devices.len() {
        0 => String::new(),
        count => fill(
            words.say("eero:internet", "onNow"),
            &[("devices", &words.devices(count))],
        ),
    };
    let mut note = vec![item(mesh), item(provider), item(up)];
    note.extend(day);
    note.extend([
        item(sqm),
        item(outages),
        item(nodes_said(model, words)),
        item(on_now),
    ]);
    json!({
        "key": key("internet"), "thing": "eero:internet", "place": PLACE, "kind": "internet",
        "name": words.internet, "glyph": words.glyph("eero:internet"), "hue": "machine",
        "depth": 0, "drawer": drawers::INTERNET_KEY,
        "side": items([item(state), item(if answering { tested } else { String::new() })]),
        "note": items(note),
    })
}

/// What can be done to the home network, rows a step into the internet:
/// run a speed test, and conferencing and gaming's switch while eero says
/// how it stands. Each act is asked of this daemon (acts.rs), which
/// answers once eero has done it, so a refusal is said in eero's words.
/// Each says what it becomes, the speed test testing and the switch
/// turned, so the shell draws it so at once and takes it back if eero
/// refuses (launcher/ReadyRows.qml's asked).
fn acts_inside(model: &HomeNetwork, words: &Words) -> Vec<Value> {
    let mut test = speed_test_row(model.internet.testing_since.is_some(), words);
    test["acts"] = json!([{
        "key": SPEED_TEST,
        "ask": {"ask": "act", "act": "speedtest"},
        "becomes": speed_test_row(true, words),
    }]);
    let mut rows = vec![test];
    if let Some(on) = model.internet.sqm {
        let mut switch = switch_row(on, words);
        switch["acts"] = json!([{
            "key": if on { SQM_OFF } else { SQM_ON },
            "ask": {"ask": "act", "act": "sqm", "on": !on},
            "becomes": switch_row(!on, words),
        }]);
        rows.push(switch);
    }
    rows
}

/// The map of the network, whose Return opens its page in the browser,
/// as any link opens. While net finds something worth a look, its note
/// says the worst in net's words and its mark warns, so the place says
/// how the network stands as a row does by its mark, the words carrying
/// it rather than the colour alone; the foot says it whole, where the
/// note runs out of room (VKCF3Z, 2026-11-15). While net has gone quiet
/// the note, mark and foot say so the same way, since a net that
/// stopped, or can't write its record, would otherwise read as one that
/// finds nothing wrong, and nobody knows how the network stands.
fn map_row(map: &Map, words: &Words) -> Value {
    let note = match map.worst {
        Some(worst) => Some(worst),
        None if map.quiet => Some(words.say(MAP, "quiet")),
        None => None,
    };
    let mut row = json!({
        "key": key("map"), "thing": MAP, "place": PLACE, "kind": "act", "depth": 0,
        "name": words.name(MAP), "glyph": words.glyph(MAP), "hue": "action",
        "side": [], "note": items([item(note.unwrap_or_else(|| words.say(MAP, "note")))]),
        "acts": [{"key": MAP, "open": map.page}],
    });
    if let Some(warning) = note {
        row["hue"] = json!("warning");
        row["state"] = json!(warning);
    }
    row
}

/// The map opened on a device, inside its row. net names a device eero
/// counts by its mac (modules/net's sources/eero.rs), which the page
/// takes as its address's `#device=`, encoded as a link writes it, and
/// reads back as the device's name (One Home's form, SKILL.md). Its
/// thing is the device's own, so each device's is told apart.
fn on_the_map(device: &Device, page: &str, words: &Words) -> Value {
    let fragment = format!("device=mac:{}", device.mac).replace(':', "%3A");
    json!({
        "key": key(&format!("device:{}:map", device.mac)),
        "thing": format!("{DEVICE_ON_MAP}:{}", device.mac), "place": PLACE,
        "parent": key(&format!("device:{}", device.mac)), "kind": "act", "depth": 2,
        "name": words.name(DEVICE_ON_MAP), "glyph": words.glyph(DEVICE_ON_MAP),
        "hue": "action", "side": [], "note": [],
        "acts": [{"key": DEVICE_ON_MAP, "open": format!("{page}#{fragment}")}],
    })
}

/// The speed test, saying "testing" while one this daemon asked runs,
/// until eero has its figures, without its act.
fn speed_test_row(testing: bool, words: &Words) -> Value {
    let side = if testing {
        words.say(SPEED_TEST, "testing")
    } else {
        ""
    };
    json!({
        "key": key("speedtest"), "thing": SPEED_TEST, "place": PLACE,
        "parent": key("internet"), "kind": "act", "depth": 1,
        "name": words.name(SPEED_TEST), "glyph": words.glyph(SPEED_TEST), "hue": "action",
        "side": items([item(side)]), "note": items([item(words.say(SPEED_TEST, "note"))]),
    })
}

/// Conferencing and gaming's switch, saying how it stands, without its
/// act, which is what it becomes once turned.
fn switch_row(on: bool, words: &Words) -> Value {
    let side = words.say("eero:internet", if on { "on" } else { "off" });
    json!({
        "key": key("sqm"), "thing": SQM, "place": PLACE, "parent": key("internet"),
        "kind": "switch", "depth": 1, "name": words.name(SQM), "glyph": words.glyph(SQM),
        "hue": "machine", "side": items([item(side)]),
        "note": items([item(words.say(SQM, "note"))]), "held": {"on": on},
    })
}

/// How the internet stands, in eero's word lowered, or why nothing's
/// known while eero isn't answering.
pub(crate) fn state_said(model: &HomeNetwork, words: &Words) -> String {
    match model.cloud.state {
        CloudState::SignedOut => words.say("eero:internet", "signedOut").to_owned(),
        CloudState::Unreachable => words.say("eero:internet", "unreachable").to_owned(),
        CloudState::Answering => model.internet.state.as_deref().unwrap_or("").to_lowercase(),
    }
}

/// The outages the last 30 days held: "1 outage in 30 days".
pub(crate) fn outages_said(model: &HomeNetwork, words: &Words) -> String {
    let outages = match model.internet.history.outages.len() {
        0 => words.say("eero:internet", "noOutages").to_owned(),
        count => words.counted(count, "eero:internet", "outage", "outages"),
    };
    fill(
        words.say("eero:internet", "inDays"),
        &[("outages", &outages)],
    )
}

/// The nodes by state, as one item: "3 nodes online", with any offline or
/// pending after.
pub(crate) fn nodes_said(model: &HomeNetwork, words: &Words) -> String {
    let counts = &model.internet.nodes;
    let Some(online) = counts.online else {
        return String::new();
    };
    let each = |count: Option<u32>, word| {
        count.filter(|count| *count > 0).map(|count| {
            fill(
                words.say("eero:internet", word),
                &[("count", &count.to_string())],
            )
        })
    };
    let online = usize::try_from(online).unwrap_or(usize::MAX);
    std::iter::once(words.counted(online, "eero:internet", "node", "nodes"))
        .chain(each(counts.offline, "offline"))
        .chain(each(counts.pending, "pending"))
        .collect::<Vec<_>>()
        .join(DOT)
}

/// How a node reaches the one before it, with its bars over Wi-Fi:
/// "Ethernet", or "Wi-Fi from Hall over 5 GHz high · 5 of 5 bars".
pub(crate) fn backhaul_said(node: &Node, words: &Words) -> String {
    let way = &node.backhaul;
    if way.kind == BackhaulKind::Ethernet {
        return words.say("eero:node", "ethernet").to_owned();
    }
    let radio = way.radio.as_deref().map(|radio| {
        RADIOS.iter().find(|named| **named == radio).map_or_else(
            || {
                let ghz = radio.trim_end_matches("GHz").trim_end_matches("ghz").trim();
                fill(words.say("eero:node", "ghz"), &[("n", ghz)])
            },
            |named| words.say("eero:node", named).to_owned(),
        )
    });
    let upstream = way.upstream.as_deref();
    let said = match (upstream, &radio) {
        (Some(from), Some(radio)) => fill(
            words.say("eero:node", "fromOver"),
            &[("node", from), ("radio", radio)],
        ),
        (Some(from), None) => fill(words.say("eero:node", "from"), &[("node", from)]),
        (None, Some(radio)) => fill(words.say("eero:node", "over"), &[("radio", radio)]),
        (None, None) => words.say("eero:node", "wifi").to_owned(),
    };
    match way.bars {
        Some(bars) => format!(
            "{said}{DOT}{}",
            fill(words.say("eero:node", "bars"), &[("n", &bars.to_string())])
        ),
        None => said,
    }
}

/// A node's row: how many devices are on it at its side, and after its
/// name how it's doing where that isn't online, whether it's the gateway
/// node, its backhaul, its model and its firmware, the firmware giving way
/// first as the row narrows.
fn node_row(node: &Node, words: &Words) -> Value {
    let state = node.state.as_deref().unwrap_or("").to_lowercase();
    let devices = node
        .devices
        .all
        .map(|all| words.devices(usize::try_from(all).unwrap_or(usize::MAX)));
    let glyph = if node.gateway {
        words.glyph("eero:gateway")
    } else {
        words.glyph("eero:node")
    };
    let keywords: Vec<&str> = [&node.model, &node.serial]
        .into_iter()
        .filter_map(|one| one.as_deref())
        .collect();
    json!({
        "key": key(&format!("node:{}", node.id)), "thing": format!("eero:node:{}", node.id),
        "place": PLACE, "kind": "node", "name": node_name(node), "glyph": glyph,
        "hue": "machine", "depth": 0, "drawer": drawers::node_key(&node.id),
        "side": items(devices.map(item)),
        "note": items([
            item(if state == "online" { String::new() } else { state }),
            item(if node.gateway { words.say("eero:node", "gateway") } else { "" }),
            item(backhaul_said(node, words)),
            item(node.model.clone().unwrap_or_default()),
            item(node.firmware.clone().unwrap_or_default()),
        ]),
        "keywords": keywords,
        "held": {"id": node.id, "gateway": node.gateway},
    })
}

/// A device's row: this machine and its signal at its side, and after its
/// name its band and channel, its rate each way, its speed now, its
/// address and the profile it's in. A device net reads over its own
/// interface wears its own mark and says what net tells first, its
/// temperature or its power in its signal's place at its side and the
/// rest ahead of its note, where its signal follows, so what it is for
/// is what's left when the row is short.
fn device_row(
    device: &Device,
    profiles: &[Profile],
    told: Option<&told::Row>,
    words: &Words,
    numbers: &Numbers,
) -> Value {
    let signal = if device.ethernet {
        words.say("eero:device", "ethernet").to_owned()
    } else {
        device.signal_dbm.map_or_else(String::new, |dbm| {
            fill(
                words.say("eero:device", "dbm"),
                &[("n", &numbers.whole(f64::from(dbm)))],
            )
        })
    };
    let band = if device.ethernet {
        words.say("eero:device", "ethernet").to_owned()
    } else {
        let channel = device.channel.map(|channel| {
            fill(
                words.say("eero:device", "channel"),
                &[("n", &channel.to_string())],
            )
        });
        device
            .band
            .clone()
            .into_iter()
            .chain(channel)
            .collect::<Vec<_>>()
            .join(DOT)
    };
    let rate = |one: &Option<crate::model::Rate>| one.as_ref().and_then(|rate| rate.mbps);
    let rates = words.each_way(rate(&device.rx), rate(&device.tx), numbers);
    let speed = &device.speed;
    let speed = if speed.down_mbps == Some(0.0) && speed.up_mbps == Some(0.0) {
        words.say("eero:device", "idle").to_owned()
    } else {
        words.each_way(speed.down_mbps, speed.up_mbps, numbers)
    };
    let profile = device
        .profile
        .as_deref()
        .and_then(|id| profiles.iter().find(|profile| profile.id == id))
        .and_then(|profile| profile.name.clone())
        .unwrap_or_default();
    let kind = device.kind.as_deref().unwrap_or("");
    let marked = if a_game_console(device.kind.as_deref(), device.hostname.as_deref()) {
        GAME_CONSOLE
    } else {
        kind
    };
    let glyph = told.map_or_else(
        || {
            MARKS.iter().find(|(named, _)| *named == marked).map_or(
                if device.ethernet { "wired" } else { "wireless" },
                |(_, mark)| mark,
            )
        },
        |told| told.glyph,
    );
    let this_machine = item(if device.this_machine {
        words.say("eero:device", "thisMachine")
    } else {
        ""
    });
    let link = [
        item(band),
        item(rates),
        item(speed),
        item(device.address.clone().unwrap_or_default()),
        item(profile),
    ];
    let (side, note) = match told {
        Some(told) => (
            items([this_machine].into_iter().chain(told.side.iter().cloned())),
            items(told.note.iter().cloned().chain([item(signal)]).chain(link)),
        ),
        None => (items([this_machine, item(signal)]), items(link)),
    };
    // Found by what it's marked as, so a Deck eero calls generic is found
    // as a game console on, as it is away.
    let mut keywords: Vec<String> = [
        Some(device.mac.clone()),
        device.hostname.clone(),
        device.address.clone(),
        Some(worded(marked)),
    ]
    .into_iter()
    .flatten()
    .filter(|word| !word.is_empty())
    .collect();
    // What net reads it as finds it too, said once where eero's kind
    // already says it.
    if let Some(told) = told
        && !keywords.iter().any(|word| word == told.keyword)
    {
        keywords.push(told.keyword.to_owned());
    }
    json!({
        "key": key(&format!("device:{}", device.mac)),
        "thing": format!("eero:device:{}", device.mac), "place": PLACE, "kind": "device",
        "name": called::device(device, words.say("eero:device", "made")), "glyph": glyph, "hue": "machine", "depth": 1,
        "drawer": drawers::device_key(&device.mac),
        "side": side,
        "note": note,
        "keywords": keywords,
        "held": {"mac": device.mac, "node": device.node},
    })
}

/// eero's word for a kind as a person types it: "game console".
fn worded(kind: &str) -> String {
    kind.replace('_', " ").trim().to_owned()
}

/// The game consoles away that were last on `node`, or on no node eero
/// lists where it's none, the last on first, as eero lists them.
fn away(model: &HomeNetwork, node: Option<&Node>, words: &Words) -> Vec<Value> {
    let on = |device: &DeviceOff, one: &Node| device.node.as_deref() == Some(one.id.as_str());
    consoles_away(model)
        .filter(|device| match node {
            Some(node) => on(device, node),
            None => !model.nodes.iter().any(|listed| on(device, listed)),
        })
        .map(|device| away_row(device, words))
        .collect()
}

/// A game console's row while it's off the network: away at its side,
/// and after its name when it was last on and its model, so one put away
/// reads as away rather than gone. Its drawer says what eero still knows
/// of it (drawers/away.rs); it holds no map, since the map draws only
/// what's on. No other device gone out is a row, since a phone's coming
/// and going is no news.
fn away_row(device: &DeviceOff, words: &Words) -> Value {
    let last_on = device
        .last_active
        .as_deref()
        .and_then(to_unix)
        .map(|seconds| {
            time::said(
                seconds * 1000,
                Form::Moment,
                words.say("eero:device", "lastOn"),
            )
        });
    let keywords: Vec<String> = [
        Some(device.mac.clone()),
        device.hostname.clone(),
        Some(worded(GAME_CONSOLE)),
    ]
    .into_iter()
    .flatten()
    .filter(|word| !word.is_empty())
    .collect();
    json!({
        "key": key(&format!("device:{}", device.mac)),
        "thing": format!("eero:device:{}", device.mac), "place": PLACE, "kind": "device",
        "name": called::off(device, words.say("eero:device", "made")), "glyph": "gamepad",
        "hue": "machine", "depth": 1,
        "drawer": drawers::away_key(&device.mac),
        "side": items([item(words.say("eero:device", "away"))]),
        "note": items(
            last_on
                .into_iter()
                .chain([item(device.model.clone().unwrap_or_default())]),
        ),
        "keywords": keywords,
        "held": {"mac": device.mac, "node": device.node},
    })
}

/// A profile's row: how it stands at its side, and how many devices it
/// holds and how many of them are on now.
fn profile_row(model: &HomeNetwork, profile: &Profile, words: &Words) -> Value {
    let state = if profile.paused == Some(true) {
        words.say("eero:profile", "paused").to_owned()
    } else {
        profile.state.as_deref().unwrap_or("").to_lowercase()
    };
    let on_now = profile
        .devices
        .iter()
        .filter(|mac| model.devices.iter().any(|device| &device.mac == *mac))
        .count();
    let on_now = if on_now == 0 {
        words.say("eero:profile", "noneOnNow").to_owned()
    } else {
        fill(
            words.say("eero:profile", "onNow"),
            &[("count", &on_now.to_string())],
        )
    };
    json!({
        "key": key(&format!("profile:{}", profile.id)),
        "thing": format!("eero:profile:{}", profile.id), "place": PLACE, "kind": "profile",
        "name": profile.name.as_deref().unwrap_or(&profile.id),
        "glyph": words.glyph("eero:profile"), "hue": "machine", "depth": 0,
        "side": items([item(state)]),
        "note": items([item(words.devices(profile.devices.len())), item(on_now)]),
        "drawer": drawers::profile_key(&profile.id),
        "held": {"id": profile.id},
    })
}

#[cfg(test)]
#[path = "rows_tests/mod.rs"]
pub(crate) mod tests;
