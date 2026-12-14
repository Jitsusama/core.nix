//! The Home Network's rows made from the model the contract draws
//! (home-network.json), in the launcher's own words for them
//! (tests/words.json, a slice of launcher/words.json that
//! `the-daemons-test-the-launchers-words` holds to the vocabulary), held to
//! what the shell's own rows said before the place drew these.

use super::*;

/// The contract's network, which the place's drawer is tested on too.
pub(crate) fn model() -> HomeNetwork {
    serde_json::from_str(include_str!("../home-network.json")).expect("the model parses")
}

/// The launcher's words for the Home Network, which its drawer says too.
pub(crate) fn words() -> Words {
    let vocabulary: Value =
        serde_json::from_str(include_str!("../tests/words.json")).expect("the words parse");
    Words::read(&vocabulary).expect("the vocabulary has the Home Network's words")
}

fn made(model: &HomeNetwork) -> Vec<Value> {
    rows(
        model,
        &words(),
        &Numbers::default(),
        None,
        &net::Said::NOTHING,
    )
}

/// What net tells of the contract's network, as Joel's machine does: the
/// thermostat its golden record reads (modules/net/tests/network.json),
/// and a TV it calls by the name the TV gives itself, rather than eero's.
pub(crate) fn told() -> net::Said {
    net::Said::read(&serde_json::json!({"devices": [
        {"name": "thermostat 1", "macs": ["02:00:00:00:00:0d"], "television": null,
         "thermostat": {
            "answering": true, "read_at": 1_794_702_033_i64, "temperature_c": 21.9,
            "humidity": 47.0, "running": "heating", "mode": "heat", "target_c": 22.0,
            "heat_below_c": 20.0, "cool_above_c": 25.0,
            "sensors": [{"name": "Bedroom", "temperature_c": 20.5, "occupied": false}],
        }},
        {"name": "Living Room", "macs": ["02:00:00:00:00:15"], "thermostat": null,
         "television": {"power": "on", "answering": true}},
    ]}))
}

/// The map's page, as home.nix gives the daemon it.
const PAGE: &str = "http://sites.localhost:8484/network/";

/// Items as the shell joins them, a time said by its form in brackets.
pub(crate) fn joined(items: &Value) -> String {
    items
        .as_array()
        .expect("items are a list")
        .iter()
        .map(|item| match item["as"].as_str() {
            Some(form) => format!("<{form}>"),
            None => item["said"].as_str().unwrap_or("").to_owned(),
        })
        .collect::<Vec<_>>()
        .join(DOT)
}

fn named<'a>(rows: &'a [Value], name: &str) -> &'a Value {
    rows.iter()
        .find(|row| row["name"] == name)
        .unwrap_or_else(|| panic!("no row is named {name}"))
}

fn side_and_note(row: &Value) -> (String, String) {
    (joined(&row["side"]), joined(&row["note"]))
}

#[test]
fn the_internet_comes_first_then_each_node_with_its_devices_then_the_profiles() {
    let rows = made(&model());
    let names: Vec<&str> = rows.iter().filter_map(|row| row["name"].as_str()).collect();
    let at = |name: &str| names.iter().position(|one| *one == name).expect(name);
    assert_eq!(names[0], "Internet", "the internet heads the place");
    assert_eq!(
        &names[at("Hall")..at("Den")],
        ["Hall", "generic 3", "phone 1"],
        "the gateway node first, its devices under it"
    );
    assert_eq!(
        &names[at("Den")..at("Study")],
        [
            "Den",
            "generic 2",
            "laptop computer 2",
            "printer 1",
            "tablet 1"
        ],
        "then the nodes hanging from it, by location"
    );
    assert_eq!(
        &names[at("Study") + 1..at("Study") + 3],
        ["laptop computer 1", "generic 4"],
        "this machine first under its node"
    );
    assert_eq!(
        &names[names.len() - 3..],
        ["profile 1", "profile 2", "profile 3"],
        "the profiles last"
    );
    let devices = rows
        .iter()
        .filter(|row| row["kind"] == "device" && row["depth"] == 1)
        .count();
    assert_eq!(
        devices, 16,
        "every device on now, and the game console away, is a row inside its node"
    );
}

/// The map at `PAGE`, with net finding nothing worth a look.
const CALM: Map = Map {
    page: PAGE,
    worst: None,
    quiet: false,
};

#[test]
fn the_map_of_the_network_comes_first_and_opens_its_page() {
    let rows = rows(
        &model(),
        &words(),
        &Numbers::default(),
        Some(&CALM),
        &net::Said::NOTHING,
    );
    let names: Vec<&str> = rows
        .iter()
        .filter(|row| row["depth"] == 0)
        .filter_map(|row| row["name"].as_str())
        .collect();
    assert_eq!(
        &names[..3],
        ["Map", "Internet", "Hall"],
        "the map heads the place (VKCF3Z, 2026-11-15)"
    );
    let map = named(&rows, "Map");
    assert_eq!(
        (&map["key"], &map["thing"], &map["glyph"], &map["acts"]),
        (
            &json!("row:eero:map"),
            &json!("verb:eero:map"),
            &json!("web"),
            &json!([{"key": "verb:eero:map", "open": PAGE}])
        ),
        "Return opens the map's page"
    );
    assert_eq!(
        (joined(&map["note"]), &map["hue"], map.get("state")),
        (
            "every device on the home network, drawn".to_owned(),
            &json!("action"),
            None
        ),
        "with nothing worth a look, the map says what it is in its own ink"
    );
}

#[test]
fn the_map_says_the_worst_net_finds_and_marks_itself_until_it_goes() {
    let says = "The modem's downstream channel 16 has lost 878 pieces of data";
    let worried = Map {
        page: PAGE,
        worst: Some(says),
        quiet: false,
    };
    let rows = rows(
        &model(),
        &words(),
        &Numbers::default(),
        Some(&worried),
        &net::Said::NOTHING,
    );
    let map = named(&rows, "Map");
    assert_eq!(
        (joined(&map["note"]), &map["hue"], &map["state"]),
        (says.to_owned(), &json!("warning"), &json!(says)),
        "the note says it in net's words, the mark warns, and the foot says it whole \
         (VKCF3Z, 2026-11-15)"
    );
}

#[test]
fn a_quiet_net_reads_on_the_map_as_quiet_not_as_all_clear() {
    let quiet = Map {
        page: PAGE,
        worst: None,
        quiet: true,
    };
    let rows = rows(
        &model(),
        &words(),
        &Numbers::default(),
        Some(&quiet),
        &net::Said::NOTHING,
    );
    let map = named(&rows, "Map");
    let quiet = "net has gone quiet, so what it finds isn't shown";
    assert_eq!(
        (joined(&map["note"]), &map["hue"], &map["state"]),
        (quiet.to_owned(), &json!("warning"), &json!(quiet)),
        "a net that stopped, or can't write its record, isn't one finding nothing wrong"
    );
}

#[test]
fn each_device_holds_on_the_map_opening_the_page_on_it() {
    let model = model();
    let mac = model.devices[0].mac.clone();
    let rows = rows(
        &model,
        &words(),
        &Numbers::default(),
        Some(&CALM),
        &net::Said::NOTHING,
    );
    let device = key(&format!("device:{mac}"));
    let inside: Vec<&Value> = rows.iter().filter(|row| row["parent"] == device).collect();
    // net names a device eero counts by its mac, which the page takes
    // as its address's device=, its colons written as a link writes them.
    let fragment = format!("device=mac:{mac}").replace(':', "%3A");
    assert_eq!(
        inside
            .iter()
            .map(|row| (&row["name"], &row["kind"], &row["glyph"], &row["acts"]))
            .collect::<Vec<_>>(),
        [(
            &json!("Show It on the Map"),
            &json!("act"),
            &json!("web"),
            &json!([{"key": DEVICE_ON_MAP, "open": format!("{PAGE}#{fragment}")}])
        )],
        "its step in opens the map on it, as the internet's holds its speed test \
         (VKCF3Z, 2026-11-15)"
    );
    let things: std::collections::HashSet<&Value> = rows.iter().map(|row| &row["thing"]).collect();
    assert_eq!(
        things.len(),
        rows.len(),
        "each device's is a thing of its own"
    );
}

#[test]
fn a_device_holds_no_map_where_there_is_none() {
    assert!(
        made(&model()).iter().all(|row| {
            row["thing"]
                .as_str()
                .is_none_or(|thing| !thing.starts_with(DEVICE_ON_MAP))
        }),
        "with no page, nothing opens one"
    );
}

#[test]
fn no_map_is_offered_where_the_daemon_is_given_no_page() {
    assert!(
        made(&model()).iter().all(|row| row["thing"] != MAP),
        "with no page to open, there's no row to open it"
    );
}

#[test]
fn each_row_is_keyed_in_the_place_and_by_the_thing_it_is() {
    let rows = made(&model());
    let hall = named(&rows, "Hall");
    assert_eq!(hall["key"], "row:eero:node:2003");
    assert_eq!(hall["thing"], "eero:node:2003");
    assert_eq!(
        hall["glyph"], "accessPoint",
        "the gateway node wears eero:gateway's glyph"
    );
    assert_eq!(
        hall["keywords"][0], "eero Pro 6",
        "a node is found by its model"
    );
    assert_eq!(rows[0]["key"], "row:eero:internet");
    assert_eq!(rows[0]["glyph"], "web");
    let phone = named(&rows, "phone 1");
    assert_eq!(phone["glyph"], "phone", "a device wears its kind's mark");
    assert_eq!(phone["depth"], 1);
    assert!(
        rows.iter()
            .all(|row| row["place"] == PLACE && row.get("order").is_none()),
        "every row is the place's, its order Kept's to give"
    );
}

#[test]
fn the_internet_holds_what_can_be_done_to_the_home_network() {
    let rows = made(&model());
    let inside: Vec<&Value> = rows
        .iter()
        .filter(|row| row["parent"] == "row:eero:internet")
        .collect();
    let names: Vec<&str> = inside
        .iter()
        .filter_map(|row| row["name"].as_str())
        .collect();
    assert_eq!(
        names,
        ["Run a Speed Test", "Optimize for Conferencing and Gaming"],
        "a step into the internet, its speed test then its switch"
    );
    let test = inside[0];
    assert_eq!(
        (
            &test["thing"],
            &test["acts"][0]["key"],
            &test["acts"][0]["ask"]
        ),
        (
            &json!("verb:eero:speedtest"),
            &json!("verb:eero:speedtest"),
            &json!({"ask": "act", "act": "speedtest"})
        ),
        "the speed test is asked of this daemon, by the verb's words"
    );
    assert_eq!(
        joined(&test["note"]),
        "eero measures the internet from the gateway node"
    );
}

#[test]
fn a_speed_test_says_it_runs_from_its_asking_until_eero_has_its_figures() {
    let rows = made(&model());
    let test = named(&rows, "Run a Speed Test");
    assert_eq!(
        joined(&test["side"]),
        "",
        "no test runs, so its row says nothing of one"
    );
    let becomes = &test["acts"][0]["becomes"];
    assert_eq!(
        (joined(&becomes["side"]), &becomes["key"], &becomes["acts"]),
        (
            "testing".to_owned(),
            &json!("row:eero:speedtest"),
            &Value::Null
        ),
        "asked, it's drawn testing at once, until this daemon says so"
    );

    let mut model = model();
    model.internet.testing_since = Some("2026-11-07T22:54:00Z".into());
    let rows = made(&model);
    assert_eq!(
        joined(&named(&rows, "Run a Speed Test")["side"]),
        "testing",
        "while eero runs it, its row says so"
    );
}

#[test]
fn the_switch_says_how_it_stands_and_what_it_becomes() {
    let rows = made(&model());
    let switch = named(&rows, "Optimize for Conferencing and Gaming");
    assert_eq!(
        (&switch["key"], &switch["thing"], joined(&switch["side"])),
        (&json!("row:eero:sqm"), &json!("eero:sqm"), "on".to_owned()),
        "the switch is on, as eero says"
    );
    let act = &switch["acts"][0];
    assert_eq!(
        (&act["key"], &act["ask"]),
        (
            &json!("verb:eero:sqm-off"),
            &json!({"ask": "act", "act": "sqm", "on": false})
        ),
        "on, its act turns it off"
    );
    assert_eq!(
        (joined(&act["becomes"]["side"]), &act["becomes"]["acts"]),
        ("off".to_owned(), &Value::Null),
        "it becomes the switch off, drawn at once until eero says so"
    );

    let mut model = model();
    model.internet.sqm = None;
    assert!(
        made(&model).iter().all(|row| row["key"] != "row:eero:sqm"),
        "no switch is offered while eero hasn't said how it stands"
    );
}

#[test]
fn the_internet_says_how_it_stands_and_its_last_speed_test() {
    let rows = made(&model());
    assert_eq!(
        side_and_note(&rows[0]),
        (
            "connected \u{b7} tested 370 Mb/s down".to_owned(),
            "11.9 Mb/s up \u{b7} <on> \u{b7} conferencing and gaming on \u{b7} 1 outage in 30 days \
             \u{b7} 3 nodes online \u{b7} 15 devices on now"
                .to_owned()
        )
    );
    assert_eq!(
        rows[0]["note"][1],
        json!({"at": 1_793_875_935_000_i64, "as": "on"}),
        "the test's day travels as a time, so the row never changes as the day does"
    );
}

#[test]
fn the_internet_says_why_nothing_is_known_while_eero_is_out_of_reach() {
    let mut model = model();
    model.cloud.state = CloudState::Unreachable;
    assert_eq!(joined(&made(&model)[0]["side"]), "eero unreachable");
    model.cloud.state = CloudState::SignedOut;
    assert_eq!(joined(&made(&model)[0]["side"]), "signed out of eero");
}

#[test]
fn the_internet_says_the_home_network_and_the_provider_only_when_they_ail() {
    let mut model = model();
    model.internet.mesh = Some("degraded".into());
    model.internet.isp_up = Some(false);
    model.internet.history.outages.clear();
    let note = joined(&made(&model)[0]["note"]);
    assert!(
        note.starts_with("home network degraded \u{b7} provider down \u{b7} 11.9 Mb/s up"),
        "{note}"
    );
    assert!(note.contains("no outages in 30 days"), "{note}");
}

#[test]
fn a_node_says_its_devices_and_how_it_reaches_the_one_before() {
    let rows = made(&model());
    assert_eq!(
        side_and_note(named(&rows, "Hall")),
        (
            "2 devices".to_owned(),
            "gateway node \u{b7} Ethernet \u{b7} eero Pro 6 \u{b7} v7.17.4-5".to_owned()
        )
    );
    assert_eq!(
        side_and_note(named(&rows, "Study")),
        (
            "9 devices".to_owned(),
            "Wi-Fi from Hall over 5 GHz high \u{b7} 5 of 5 bars \u{b7} eero Pro 6 \u{b7} v7.17.4-5"
                .to_owned()
        )
    );
}

#[test]
fn a_node_off_line_says_so_first() {
    let mut model = model();
    model.nodes[1].state = Some("OFFLINE".into());
    let note = joined(&named(&made(&model), "Study")["note"]);
    assert!(
        note.starts_with("offline \u{b7} Wi-Fi"),
        "an offline node says so first: {note}"
    );
}

#[test]
fn a_device_says_its_signal_band_rates_speed_and_address() {
    let rows = made(&model());
    assert_eq!(
        joined(&named(&rows, "laptop computer 1")["side"]),
        "this machine \u{b7} \u{2212}75 dBm"
    );
    let generic = named(&rows, "generic 2");
    assert_eq!(
        side_and_note(generic),
        (
            "\u{2212}37 dBm".to_owned(),
            "5 GHz \u{b7} channel 52 \u{b7} 1.20 Gb/s down \u{b7} 1.08 Gb/s up \u{b7} idle \
             \u{b7} 10.0.0.45"
                .to_owned()
        )
    );
    assert_eq!(
        generic["glyph"], "wireless",
        "a device of no kind it knows wears Wi-Fi's"
    );
    assert_eq!(
        joined(&named(&rows, "unknown computer 1")["note"]),
        "5 GHz \u{b7} channel 149 \u{b7} 1.20 Gb/s down \u{b7} 1.20 Gb/s up \u{b7} 11.5 Mb/s \
         down \u{b7} 9.86 Mb/s up \u{b7} 10.0.0.20"
    );
    assert_eq!(
        joined(&named(&rows, "printer 1")["note"]),
        "2.4 GHz \u{b7} channel 6 \u{b7} 72.2 Mb/s down \u{b7} idle \u{b7} 10.0.0.31"
    );
    assert_eq!(
        joined(&named(&rows, "generic 3")["note"]),
        "2.4 GHz \u{b7} channel 6 \u{b7} 72.2 Mb/s down \u{b7} 98.2 b/s down \u{b7} 154 b/s up \
         \u{b7} 10.0.0.99"
    );
}

#[test]
fn a_device_says_the_profile_its_in_and_ethernet_where_its_cabled() {
    let mut model = model();
    let printer = model
        .devices
        .iter_mut()
        .find(|device| device.name.as_deref() == Some("printer 1"))
        .expect("the printer is on");
    printer.profile = Some("3002".into());
    let generic = model
        .devices
        .iter_mut()
        .find(|device| device.name.as_deref() == Some("generic 3"))
        .expect("generic 3 is on");
    generic.ethernet = true;
    let rows = made(&model);
    let note = joined(&named(&rows, "printer 1")["note"]);
    assert!(
        note.ends_with("10.0.0.31 \u{b7} profile 2"),
        "a device ends with where it is: {note}"
    );
    let cabled = named(&rows, "generic 3");
    assert_eq!(
        side_and_note(cabled),
        (
            "Ethernet".to_owned(),
            "Ethernet \u{b7} 72.2 Mb/s down \u{b7} 98.2 b/s down \u{b7} 154 b/s up \u{b7} \
             10.0.0.99"
                .to_owned()
        )
    );
    assert_eq!(cabled["glyph"], "wired");
}

#[test]
fn a_device_nothing_names_is_called_by_its_maker_in_the_launchers_words() {
    let mut model = model();
    let device = &mut model.devices[0];
    device.name = None;
    device.nickname = None;
    device.hostname = None;
    device.make = None;
    device.manufacturer = Some("Intel Corporate".to_owned());
    let mac = device.mac.clone();

    let rows = made(&model);

    let row = rows
        .iter()
        .find(|row| row["thing"] == format!("eero:device:{mac}"))
        .expect("the device has a row");
    assert_eq!(row["name"], "Intel device");
}

#[test]
fn a_device_is_found_by_its_address_hostname_and_kind() {
    let rows = made(&model());
    let keywords = &named(&rows, "laptop computer 1")["keywords"];
    assert!(
        keywords
            .as_array()
            .is_some_and(|words| words.iter().any(|word| word == "laptop computer")),
        "its kind is worded: {keywords}"
    );
}

#[test]
fn a_game_console_away_is_a_row_after_the_devices_on_its_last_node() {
    let rows = made(&model());
    let names: Vec<&str> = rows.iter().filter_map(|row| row["name"].as_str()).collect();
    let at = |name: &str| names.iter().position(|one| *one == name).expect(name);
    assert_eq!(
        at("game console 2") + 1,
        at("profile 1"),
        "the Deck, last on the Study, isn't after the Study's devices: {names:?}"
    );
    assert!(at("game console 2") > at("Study"), "{names:?}");
    let deck = named(&rows, "game console 2");
    assert_eq!(
        side_and_note(deck),
        ("away".into(), "<came> · Steam Deck".into()),
        "it doesn't say it's away, since when and what it is"
    );
    assert_eq!(
        (&deck["glyph"], &deck["depth"], &deck["held"]["node"]),
        (&json!("gamepad"), &json!(1), &json!("2002")),
        "it doesn't wear a console's mark inside its node"
    );
    assert_eq!(
        deck["note"][0]["at"], 1_794_087_507_000_i64,
        "its last on isn't eero's last active"
    );
    assert!(
        deck.get("drawer").is_none(),
        "eero says nothing more of it to open"
    );
    for gone in ["unknown computer 2", "phone 2"] {
        assert!(
            !names.contains(&gone),
            "{gone}, off and no console, is a row"
        );
    }
}

#[test]
fn a_console_listed_both_on_and_off_is_on_alone() {
    let mut model = model();
    let on = model
        .devices
        .iter()
        .find(|device| device.kind.as_deref() == Some("game_console"))
        .expect("the contract has a console on")
        .mac
        .clone();
    model.devices_off[0].mac.clone_from(&on);
    let rows = made(&model);
    let thing = format!("eero:device:{on}");
    let away: Vec<&Value> = rows.iter().filter(|row| row["thing"] == thing).collect();
    assert_eq!(away.len(), 1, "the console on is two rows");
    assert_ne!(
        away[0]["side"],
        json!([{"said": "away"}]),
        "it reads as away"
    );
}

#[test]
fn a_steam_deck_eero_calls_generic_is_a_console_on_or_away() {
    let mut model = model();
    let deck = &mut model.devices[0];
    deck.kind = Some("generic".into());
    deck.hostname = Some("SteamDeck-hall".into());
    let on = deck.mac.clone();
    let off = &mut model.devices_off[0];
    off.kind = Some("generic".into());
    off.hostname = Some("steamdeck".into());
    let rows = made(&model);
    let row = |mac: &str| {
        rows.iter()
            .find(|row| row["thing"] == format!("eero:device:{mac}"))
            .unwrap_or_else(|| panic!("{mac} has no row"))
    };
    assert_eq!(
        row(&on)["glyph"],
        "gamepad",
        "the Deck on wears no console's mark"
    );
    assert_eq!(
        row(&model.devices_off[0].mac)["side"],
        json!([{"said": "away"}]),
        "the Deck off isn't away"
    );
}

#[test]
fn a_console_away_from_no_node_eero_lists_comes_after_every_node() {
    let mut model = model();
    model.devices_off[0].node = Some("gone".into());
    let rows = made(&model);
    let names: Vec<&str> = rows.iter().filter_map(|row| row["name"].as_str()).collect();
    let at = |name: &str| names.iter().position(|one| *one == name).expect(name);
    assert_eq!(
        at("game console 2") + 1,
        at("profile 1"),
        "the console away from a node gone isn't last of the devices: {names:?}"
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row["name"] == "game console 2")
            .count(),
        1,
        "it's a row once"
    );
}

#[test]
fn a_profile_says_how_it_stands_and_how_many_of_its_devices_are_on() {
    let mut model = model();
    assert_eq!(
        side_and_note(named(&made(&model), "profile 1")),
        (
            "active".to_owned(),
            "10 devices \u{b7} none on now".to_owned()
        )
    );
    let on = model.devices[0].mac.clone();
    model.profiles[1].paused = Some(true);
    model.profiles[1].devices = vec![on, "02:00:00:00:00:35".into()];
    assert_eq!(
        side_and_note(named(&made(&model), "profile 2")),
        ("paused".to_owned(), "2 devices \u{b7} 1 on now".to_owned())
    );
}

#[test]
fn a_rate_is_said_in_whichever_unit_reads_it_in_three_digits() {
    let words = words();
    let numbers = Numbers::default();
    let said: Vec<String> = [1200.9, 369.86, 48.0, 999.96, 0.023_960_4, 0.000_098_2]
        .map(|mbps| words.rate(mbps, &numbers))
        .into();
    assert_eq!(
        said,
        [
            "1.20 Gb/s",
            "370 Mb/s",
            "48.0 Mb/s",
            "1.00 Gb/s",
            "24.0 kb/s",
            "98.2 b/s"
        ]
    );
}

#[test]
fn a_vocabulary_without_a_word_says_which() {
    let mut vocabulary: Value =
        serde_json::from_str(include_str!("../tests/words.json")).expect("the words parse");
    vocabulary["things"]
        .as_array_mut()
        .and_then(|things| {
            things
                .iter_mut()
                .find(|thing| thing["id"] == "eero:internet")
        })
        .and_then(|internet| internet["said"].as_object_mut())
        .expect("the internet says words")
        .remove("sqmOn");
    assert_eq!(
        Words::read(&vocabulary),
        Err("the vocabulary's eero:internet has no said.sqmOn".into())
    );
}

/// The rows the desktop's tests serve as the daemon would
/// (tests/desktop/stand-ins/stand-in-eero.py), held to the records the
/// daemon serves of the contract's network, each ordered as Kept orders
/// it and the place's own drawer and each profile's beside them, so the
/// stand-in never says what the daemon wouldn't.
/// They offer the map, with net's golden record's worst concern
/// (modules/net/tests/network.json), as Joel's machine does, so the
/// desktop's tests and shots see the map warn and each device open on it.
/// `EERO_GOLDEN=write cargo test` writes them afresh, to be read before
/// they're committed. They're compared as JSON, so `nix fmt` may lay the
/// file out as it likes.
#[test]
fn the_rows_the_desktops_tests_serve_are_the_daemons() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/rows.json");
    let mut kept = ready_rows::kept::Kept::default();
    let model = model();
    let numbers = Numbers::default();
    let beside = std::iter::once(crate::place::record(&model, &words(), &numbers))
        .chain(crate::drawers::records(&model, &told(), &words(), &numbers))
        .collect();
    let map = Map {
        page: PAGE,
        worst: Some(
            "The modem's downstream channel 16 has lost 878 pieces of data it couldn't repair \
             since the modem started, against at most 18 on any other; if that keeps climbing, \
             Example ISP can check the line",
        ),
        quiet: false,
    };
    kept.take(
        rows(&model, &words(), &numbers, Some(&map), &told()),
        beside,
    );
    let rows: Value = kept.all().cloned().collect();
    if std::env::var("EERO_GOLDEN").as_deref() == Ok("write") {
        let text = serde_json::to_string_pretty(&rows).expect("rows are JSON");
        std::fs::write(&file, text + "\n").expect("tests/rows.json can be written");
        return;
    }
    let golden: Value = std::fs::read_to_string(&file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_else(|| {
            panic!(
                "no rows at {}; write them with EERO_GOLDEN=write",
                file.display()
            )
        });
    // Read back as the file holds them, since a share such as 0.38 may not
    // read back as the very float it was written from.
    let rows: Value = serde_json::to_string(&rows)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .expect("rows are JSON");
    assert!(
        golden == rows,
        "tests/rows.json isn't what the daemon makes of home-network.json; write it afresh with \
         EERO_GOLDEN=write"
    );
}
