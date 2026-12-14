//! The tests of eero.rs: what eero's record says of its nodes, devices,
//! links and internet, and when the cables behind its gateway hold.

use super::*;

use serde_json::json;

/// One node and one laptop on its 5 GHz low radio, as the eero
/// daemon writes them; the laptop also runs a virtual machine bridge,
/// whose address eero happens to list first.
fn laptop_at_home() -> Read {
    read(Ok(laptop_record()), 1_794_092_100, Some(0))
}

/// When the laptop's record says eero last answered.
const LAPTOP_READ: u64 = 1_794_092_083;

fn laptop_record() -> Value {
    json!({
        "cloud": {"state": "answering"},
        "read": "2026-11-07T22:54:43Z",
        "nodes": [{
            "id": "2003", "location": "Hall", "gateway": true,
            "radios": [{"band": "5 GHz low", "channel": 52}]
        }],
        "devices": [{
            "mac": "02:00:00:00:00:01", "name": "laptop", "node": "2003",
            "address": "10.0.0.20",
            "addresses": ["10.0.122.1", "10.0.0.20", "fe80::1"],
            "band": "5 GHz", "channel": 52, "signal_dbm": -55,
            "rx": {"mbps": 1080.6},
            "speed": {"down_mbps": 1.5, "up_mbps": 0.25},
            "history": {
                "at": ["2026-11-07T22:44:43Z", "2026-11-07T22:49:43Z",
                       "2026-11-07T22:54:43Z"],
                "down_mbps": [20.5, 20.5, 1.5],
                "up_mbps": [null, 0.5, 0.25]
            }
        }]
    })
}

#[test]
fn a_record_long_unwritten_says_eero_unheard_and_keeps_its_devices() {
    let fresh = read(
        Ok(laptop_record()),
        LAPTOP_READ + UNWRITTEN,
        Some(UNWRITTEN),
    );
    assert_eq!(
        fresh.source.state,
        SourceState::Answering,
        "a record as old as eero's slowest reads allow wasn't taken as live"
    );
    let woken = read(Ok(laptop_record()), LAPTOP_READ + 8 * 3600, Some(60));
    assert_eq!(
        woken.source.state,
        SourceState::Answering,
        "a record a night's sleep made old by the wall clock was taken as stopped"
    );
    let stale = read(
        Ok(laptop_record()),
        LAPTOP_READ + UNWRITTEN + 1,
        Some(UNWRITTEN + 1),
    );
    assert_eq!(
        (stale.source.state, stale.source.since),
        (SourceState::Unreachable, Some(LAPTOP_READ)),
        "a record eero stopped writing was taken as live"
    );
    assert!(
        stale
            .source
            .reason
            .as_deref()
            .is_some_and(|why| why.contains("eero-daemon")),
        "the stale record's reason doesn't point at the daemon: {:?}",
        stale.source.reason
    );
    assert_eq!(
        stale.devices.len(),
        2,
        "the stale record's devices were dropped rather than kept as last read"
    );
    let mut unreachable = laptop_record();
    unreachable["cloud"] = json!({
        "state": "unreachable", "since": "2026-11-07T22:50:00Z", "reason": "timed out"
    });
    let said = read(
        Ok(unreachable),
        LAPTOP_READ + 10 * UNWRITTEN,
        Some(10 * UNWRITTEN),
    );
    assert_eq!(
        said.source.reason.as_deref(),
        Some("timed out"),
        "an outage eero wrote was told as an unwritten record"
    );
}

#[test]
fn a_clients_speed_is_eeros_now_and_its_busiest_in_the_hour() {
    let laptop = &laptop_at_home().devices[1];
    assert_eq!(
        laptop.speed,
        Some(Speed {
            down_mbps: Some(1.5),
            up_mbps: Some(0.25),
            busiest_down_mbps: Some(20.5),
            busiest_down_at: Some(1_794_091_483),
            busiest_up_mbps: Some(0.5),
            busiest_up_at: Some(1_794_091_783),
        }),
        "the earliest of equal readings is the busiest, and a gap is skipped"
    );
}

#[test]
fn a_node_has_no_speed_of_its_own() {
    assert_eq!(
        laptop_at_home().devices[0].speed,
        None,
        "eero counts no speed for a node"
    );
}

#[test]
fn a_clients_own_address_comes_first() {
    let laptop = &laptop_at_home().devices[1];
    assert_eq!(
        laptop.addresses,
        ["10.0.0.20", "10.0.122.1", "fe80::1"],
        "eero's own address for it leads, each once"
    );
}

#[test]
fn a_clients_radio_is_named_by_its_band() {
    let read = laptop_at_home();
    assert_eq!(read.devices[1].radios[0].name, "5 GHz");
    assert_eq!(read.links[0].a.radio.as_deref(), Some("5 GHz"));
    assert_eq!(read.links[0].b.radio.as_deref(), Some("5 GHz low"));
}

#[test]
fn a_clients_link_carries_its_signal() {
    assert_eq!(laptop_at_home().links[0].signal_dbm, Some(-55));
}

#[test]
fn the_internet_is_eeros_last_speed_test_and_the_provider_it_names() {
    let read = read(
        Ok(json!({
            "cloud": {"state": "answering"},
            "internet": {
                "isp": "Example ISP",
                "speed_test": {
                    "down_mbps": 369.86, "up_mbps": 11.93, "at": "2026-11-05T10:52:15Z"
                }
            }
        })),
        1_794_092_100,
        None,
    );
    assert_eq!(
        read.internet,
        Some(Internet {
            provider: Some("Example ISP".into()),
            down_mbps: Some(369.86),
            up_mbps: Some(11.93),
            measured_at: Some(1_793_875_935),
            source: NAME.into(),
            carried: None,
        })
    );
}

#[test]
fn the_internet_says_what_it_carried_each_hour_of_the_day() {
    let read = read(
        Ok(json!({
            "internet": {
                "isp": "Example ISP",
                "usage": {
                    "download": {"total_bytes": 13_500_000_000_u64, "hours": [
                        {"at": "2026-11-05T10:00:00Z", "bytes": 4_500_000_000_u64},
                        {"at": "2026-11-05T11:00:00Z", "bytes": 9_000_000_000_u64}
                    ]},
                    "upload": {"total_bytes": 7_200_000_000_u64, "hours": [
                        {"at": "2026-11-05T10:00:00Z", "bytes": 3_600_000_000_u64},
                        {"at": "2026-11-05T11:00:00Z", "bytes": 3_600_000_000_u64}
                    ]}
                }
            }
        })),
        1_794_092_100,
        None,
    );

    let carried = read.internet.and_then(|internet| internet.carried);

    assert_eq!(
        carried,
        Some(Carried {
            down_bytes: 13_500_000_000,
            up_bytes: 7_200_000_000,
            hours: vec![
                Hour {
                    at: 1_793_872_800,
                    down_mbps: 10.0,
                    up_mbps: 8.0
                },
                Hour {
                    at: 1_793_876_400,
                    down_mbps: 20.0,
                    up_mbps: 8.0
                },
            ],
        })
    );
}

#[test]
fn a_record_with_no_internet_block_says_no_internet() {
    assert_eq!(laptop_at_home().internet, None);
}

/// A gateway with its WAN cable and one cable in to a switch, and a
/// node wired back through that switch, each port's speed given as
/// linked mbps, or null for no link.
fn wired(gateway_in: Option<u64>, node_up: Option<u64>) -> Value {
    let port = |name: &str, wan: bool, upstream: bool, mbps: Option<u64>| {
        json!({
            "name": name, "linked": mbps.is_some(), "mbps": mbps,
            "best_mbps": 1000, "wan": wan, "upstream": upstream
        })
    };
    json!({"nodes": [
        {"id": "1", "location": "Hall", "gateway": true,
         "ports": [port("1", true, true, Some(1000)), port("2", false, false, gateway_in)]},
        {"id": "2", "location": "Den", "gateway": false,
         "backhaul": {"kind": "ethernet", "upstream": "Hall"},
         "ports": [port("1", true, true, node_up), port("2", false, false, None)]},
        {"id": "3", "location": "Loft", "gateway": false,
         "backhaul": {"kind": "wi-fi", "upstream": "Hall"},
         "ports": [port("1", false, false, None)]}
    ]})
}

#[test]
fn only_the_gateway_is_cabled_to_the_modem() {
    let mut record = wired(Some(1000), Some(1000));
    record["cloud"] = json!({"state": "answering"});
    let read = read(Ok(record), 1_794_092_100, Some(0));
    let cabled: Vec<&str> = read
        .links
        .iter()
        .filter(|link| link.a.device == crate::sources::modem::ID)
        .map(|link| link.b.device.as_str())
        .collect();
    assert_eq!(
        cabled,
        ["eero:1"],
        "a node wired back through a switch was cabled to the modem"
    );
}

#[test]
fn cables_at_their_best_hold() {
    assert!(
        wired_holds(&wired(Some(1000), Some(1000))),
        "every cable is at 1000 of 1000"
    );
}

#[test]
fn a_slowed_cable_in_doesnt_hold() {
    assert!(
        !wired_holds(&wired(Some(100), Some(1000))),
        "the switch's cable runs at 100 of 1000"
    );
}

#[test]
fn a_dropped_backhaul_doesnt_hold() {
    assert!(
        !wired_holds(&wired(Some(1000), None)),
        "the wired node lost its cable"
    );
}

#[test]
fn no_cable_in_doesnt_hold() {
    assert!(
        !wired_holds(&wired(None, Some(1000))),
        "nothing is wired in behind the gateway"
    );
}

#[test]
fn a_gateway_saying_no_ports_doesnt_hold() {
    assert!(
        !wired_holds(&laptop_record()),
        "a gateway with no ports says nothing of its cables"
    );
}

#[test]
fn a_game_console_is_one_by_eeros_word_or_a_deck_name_eero_has_no_kind_for() {
    let rows = [
        (json!({"kind": "game_console"}), Role::GameConsole),
        // An eero not knowing the Deck calls it generic, by SteamOS's name.
        (
            json!({"kind": "generic", "hostname": "steamdeck"}),
            Role::GameConsole,
        ),
        (json!({"hostname": "SteamDeck-hall"}), Role::GameConsole),
        // eero's daemon writes a kind it doesn't know as null, and a
        // computer it can't place as an unknown one.
        (
            json!({"kind": null, "hostname": "steamdeck"}),
            Role::GameConsole,
        ),
        (
            json!({"kind": "unknown_computer", "hostname": "steamdeck"}),
            Role::GameConsole,
        ),
        // eero's daemon keeps an empty kind as eero sends it, which is none.
        (
            json!({"kind": "", "hostname": "steamdeck"}),
            Role::GameConsole,
        ),
        (json!({"kind": "unknown_computer"}), Role::Client),
        (json!({"hostname": "steam"}), Role::Client),
        (json!({"hostname": "my-steamdeck"}), Role::Client),
        (json!({"kind": "phone", "hostname": "pixel"}), Role::Client),
        // A name is the device's own choice: it never outranks a kind
        // eero knows.
        (
            json!({"kind": "phone", "hostname": "steamdeck-x"}),
            Role::Client,
        ),
        (
            json!({"kind": "laptop_computer", "hostname": "SteamDeck"}),
            Role::Client,
        ),
        // A name whose ninth byte falls inside a character is no Deck's,
        // and is read without slicing through it.
        (json!({"hostname": "steamdec\u{e9}"}), Role::Client),
        (json!({}), Role::Client),
    ];
    for (client, role) in rows {
        assert_eq!(client_roles(&client), [role], "{client} does otherwise");
    }
}

#[test]
fn only_game_consoles_off_the_network_are_kept_with_when_they_were_last_on() {
    let mut record = laptop_record();
    record["devices_off"] = json!([
        {
            "mac": "02:00:00:00:00:18", "name": "deck", "kind": "game_console",
            "make": "Valve", "model": "Steam Deck",
            "last_active": "2026-11-07T21:38:27.775Z"
        },
        {"mac": "02:00:00:00:00:19", "name": "phone", "kind": "phone"},
        // eero's reader can't list one address on and off, but a guard
        // holds it on should it.
        {"mac": "02:00:00:00:00:01", "name": "laptop", "hostname": "steamdeck"},
        // eero gave no time it was last on.
        {"mac": "02:00:00:00:00:1a", "name": "switch", "kind": "game_console",
         "last_active": null},
        // No address, no device.
        {"name": "nameless", "kind": "game_console"},
    ]);
    let heard = read(Ok(record), 1_794_092_100, Some(0));
    let console = |mac: &str, name: &str| Offline {
        id: format!("mac:{mac}"),
        name: name.into(),
        roles: vec![Role::GameConsole],
        source: NAME.into(),
        vendor: None,
        model: None,
        macs: vec![mac.into()],
        since: None,
    };
    assert_eq!(
        heard.offline,
        [
            Offline {
                vendor: Some("Valve".into()),
                model: Some("Steam Deck".into()),
                since: Some(1_794_087_507),
                ..console("02:00:00:00:00:18", "deck")
            },
            console("02:00:00:00:00:1a", "switch"),
        ],
        "what's kept off the network isn't the console alone, as eero last saw it"
    );
    assert!(
        heard
            .devices
            .iter()
            .all(|device| device.roles != [Role::GameConsole]),
        "a device off the network was put on it"
    );
}

/// The laptop's record with its one device on made a console named
/// `name` of eero's `kind`, by a wire where `wired`, beside a console off
/// named `switch` last on Wi-Fi.
fn beside_a_switch_off(name: &str, kind: &str, wired: bool) -> Value {
    let mut record = laptop_record();
    record["devices"][0]["name"] = json!(name);
    record["devices"][0]["kind"] = json!(kind);
    record["devices"][0]["ethernet"] = json!(wired);
    record["devices_off"] = json!([{
        "mac": "02:00:00:00:00:1b", "name": "switch", "kind": "game_console",
        "ethernet": false
    }]);
    record
}

#[test]
fn a_console_docked_on_a_wire_is_on_with_the_wifi_address_eero_keeps_off() {
    let heard = read(
        Ok(beside_a_switch_off("Switch", "game_console", true)),
        1_794_092_100,
        Some(0),
    );
    let docked = heard.devices.iter().find(|device| device.name == "Switch");
    assert_eq!(
        (
            heard.offline.len(),
            docked.map(|device| device.macs.clone())
        ),
        (
            0,
            Some(vec![
                "02:00:00:00:00:01".to_owned(),
                "02:00:00:00:00:1b".to_owned()
            ])
        ),
        "a console on by the dock's address was said off, or lost its Wi-Fi one"
    );
}

#[test]
fn a_console_off_stays_off_unless_one_on_is_it_by_the_other_of_a_wire_and_wifi() {
    for (case, name, kind, wired) in [
        (
            "a second console of its name on Wi-Fi",
            "switch",
            "game_console",
            false,
        ),
        ("a phone of its name on a wire", "Switch", "phone", true),
        (
            "a console of another name on a wire",
            "Switch 2",
            "game_console",
            true,
        ),
    ] {
        let heard = read(
            Ok(beside_a_switch_off(name, kind, wired)),
            1_794_092_100,
            Some(0),
        );
        let off: Vec<&str> = heard.offline.iter().map(|off| off.id.as_str()).collect();
        assert_eq!(off, ["mac:02:00:00:00:00:1b"], "{case} hid the console off");
    }
}

#[test]
fn a_console_put_away_from_its_dock_is_one_off_by_both_addresses_last_on_first() {
    let mut record = laptop_record();
    record["devices_off"] = json!([
        {
            "mac": "02:00:00:00:00:1d", "name": "steamdeck", "kind": "game_console",
            "ethernet": true, "last_active": "2026-11-07T21:38:27.775Z"
        },
        {
            "mac": "02:00:00:00:00:1e", "name": "SteamDeck", "kind": "game_console",
            "ethernet": false, "last_active": "2026-11-05T21:38:27.775Z"
        },
    ]);
    let heard = read(Ok(record), 1_794_092_100, Some(0));
    let off: Vec<(&[String], Option<u64>)> = heard
        .offline
        .iter()
        .map(|off| (off.macs.as_slice(), off.since))
        .collect();
    assert_eq!(
        off,
        [(
            &[
                "02:00:00:00:00:1d".to_owned(),
                "02:00:00:00:00:1e".to_owned()
            ][..],
            Some(1_794_087_507)
        )],
        "one console off by its dock's and its Wi-Fi address was listed twice"
    );
}

/// The hardware address `02:00:00:00:00:<last>`.
fn switch_mac(last: &str) -> String {
    format!("02:00:00:00:00:{last}")
}

/// What eero's record reads as with a console of the maker's name on by
/// `on` (a wire where true, none on where `None`) and each of `off` a
/// console of that name off by its address's last part and a wire.
fn switches(on: Option<bool>, off: &[(&str, bool)]) -> (Vec<Vec<String>>, Option<Vec<String>>) {
    let mut record = match on {
        Some(wired) => beside_a_switch_off("Switch", "game_console", wired),
        None => laptop_record(),
    };
    let rows: Vec<Value> = off
        .iter()
        .map(|(last, wired)| {
            json!({
                "mac": switch_mac(last), "name": "switch", "kind": "game_console",
                "ethernet": wired
            })
        })
        .collect();
    record["devices_off"] = json!(rows);
    let heard = read(Ok(record), 1_794_092_100, Some(0));
    let on = heard
        .devices
        .iter()
        .find(|device| device.name == "Switch")
        .map(|device| device.macs.clone());
    (heard.offline.into_iter().map(|off| off.macs).collect(), on)
}

#[test]
fn a_console_takes_every_dock_and_one_wifi_address_so_a_second_stays_off() {
    let macs = |lasts: &[&str]| -> Vec<String> { lasts.iter().copied().map(switch_mac).collect() };
    for (case, on, off, listed, docked) in [
        (
            "two off on Wi-Fi beside one docked",
            Some(true),
            vec![("1b", false), ("1c", false)],
            vec![macs(&["1c"])],
            Some(macs(&["01", "1b"])),
        ),
        (
            "the dock's address off beside one on Wi-Fi",
            Some(false),
            vec![("1b", true)],
            vec![],
            Some(macs(&["01", "1b"])),
        ),
        (
            "two docks' addresses off beside one on Wi-Fi",
            Some(false),
            vec![("1b", true), ("1c", true)],
            vec![],
            Some(macs(&["01", "1b", "1c"])),
        ),
        (
            "a second dock's address off beside one docked",
            Some(true),
            vec![("1b", true)],
            vec![],
            Some(macs(&["01", "1b"])),
        ),
        (
            "a dock's and two Wi-Fi off beside one docked",
            Some(true),
            vec![("1b", true), ("1c", false), ("1d", false)],
            vec![macs(&["1d"])],
            Some(macs(&["01", "1b", "1c"])),
        ),
        (
            "two docks', then a Wi-Fi, all off",
            None,
            vec![("1d", true), ("1e", true), ("1f", false)],
            vec![macs(&["1d", "1e", "1f"])],
            None,
        ),
        (
            "a dock's, a Wi-Fi, then a dock's, all off",
            None,
            vec![("1d", true), ("1e", false), ("1f", true)],
            vec![macs(&["1d", "1e", "1f"])],
            None,
        ),
        (
            "a dock's, then two Wi-Fi, all off",
            None,
            vec![("1d", true), ("1e", false), ("1f", false)],
            vec![macs(&["1d", "1e"]), macs(&["1f"])],
            None,
        ),
        (
            "Wi-Fi last on first, then a dock's, all off",
            None,
            vec![("1e", false), ("1d", true)],
            vec![macs(&["1e", "1d"])],
            None,
        ),
        (
            "two off both on Wi-Fi",
            None,
            vec![("1e", false), ("1f", false)],
            vec![macs(&["1e"]), macs(&["1f"])],
            None,
        ),
    ] {
        assert_eq!(
            switches(on, &off),
            (listed, docked),
            "{case} was listed or folded otherwise"
        );
    }
}

/// A Wi-Fi row off of a console named `switch`, by its address's last
/// part, last on at `at`.
fn switch_off_at(last: &str, at: &str) -> Value {
    json!({
        "mac": switch_mac(last), "name": "switch", "kind": "game_console",
        "ethernet": false, "last_active": at
    })
}

/// When 1c and 1b, of `switch_off_at`, were last on: 7 and 2 November.
const LATER: u64 = 1_794_087_507;
const EARLIER: u64 = LATER - 5 * 86_400;

/// What eero's record reads as with a console named `Switch` docked
/// since `joined`, where eero says, and `off` its rows off: the ids and
/// times of the consoles listed off, and the docked console's addresses.
fn docked_since(joined: Option<&str>, off: Value) -> (Vec<(String, Option<u64>)>, Vec<String>) {
    let mut record = beside_a_switch_off("Switch", "game_console", true);
    record["devices"][0]["first_active"] = json!(joined);
    record["devices_off"] = off;
    let heard = read(Ok(record), 1_794_092_100, Some(0));
    let docked = heard.devices.iter().find(|device| device.name == "Switch");
    (
        heard
            .offline
            .iter()
            .map(|off| (off.id.clone(), off.since))
            .collect(),
        docked.map(|device| device.macs.clone()).unwrap_or_default(),
    )
}

#[test]
fn a_docked_console_takes_the_wifi_address_last_on_latest_before_it_joined() {
    let off = |last: &str, since| (format!("mac:{}", switch_mac(last)), since);
    let docked = |last: &str| vec![switch_mac("01"), switch_mac(last)];
    let both = || {
        json!([
            switch_off_at("1c", "2026-11-07T21:38:27.775Z"),
            switch_off_at("1b", "2026-11-02T21:38:27.775Z"),
        ])
    };
    for (case, joined, rows, want) in [
        (
            "docked five days ago, a second put away since",
            Some("2026-11-02T21:40:00Z"),
            both(),
            (vec![off("1c", Some(LATER))], docked("1b")),
        ),
        (
            "a second put away five days ago, docked since",
            Some("2026-11-07T21:40:00Z"),
            both(),
            (vec![off("1b", Some(EARLIER))], docked("1c")),
        ),
        (
            "its Wi-Fi heard a moment after it docked",
            Some("2026-11-07T21:35:00Z"),
            both(),
            (vec![off("1b", Some(EARLIER))], docked("1c")),
        ),
        (
            "no time it joined, so the latest",
            None,
            both(),
            (vec![off("1b", Some(EARLIER))], docked("1c")),
        ),
        (
            "a row with no time beside one timed",
            Some("2026-11-07T21:40:00Z"),
            json!([
                {"mac": switch_mac("1d"), "name": "switch", "kind": "game_console"},
                switch_off_at("1c", "2026-11-07T21:38:27.775Z"),
            ]),
            (vec![off("1d", None)], docked("1c")),
        ),
        (
            "a second's dock unplugged while it was on",
            Some("2026-11-02T21:40:00Z"),
            json!([{
                "mac": switch_mac("1e"), "name": "switch", "kind": "game_console",
                "ethernet": true, "last_active": "2026-11-07T21:38:27.775Z"
            }]),
            (vec![off("1e", Some(LATER))], vec![switch_mac("01")]),
        ),
    ] {
        assert_eq!(
            docked_since(joined, rows),
            want,
            "{case}: the docked console took another's address, or the one off was said \
             by another's time"
        );
    }
}

#[test]
fn a_dock_off_joins_the_console_off_last_on_nearest_it_which_then_lists_first() {
    // Two consoles left Wi-Fi, on 2 and 7 November; a dock was last on
    // later the 7th, so it's taken for the second, which then leads.
    let mut record = laptop_record();
    record["devices_off"] = json!([
        switch_off_at("1d", "2026-11-02T21:38:27.775Z"),
        switch_off_at("1e", "2026-11-07T21:38:27.775Z"),
        {
            "mac": switch_mac("1f"), "name": "switch", "kind": "game_console",
            "ethernet": true, "last_active": "2026-11-07T22:38:27.775Z"
        },
    ]);
    let heard = read(Ok(record), 1_794_092_100, Some(0));
    let off: Vec<(Vec<String>, Option<u64>)> = heard
        .offline
        .into_iter()
        .map(|off| (off.macs, off.since))
        .collect();
    assert_eq!(
        off,
        [
            (vec![switch_mac("1f"), switch_mac("1e")], Some(LATER + 3600)),
            (vec![switch_mac("1d")], Some(EARLIER)),
        ],
        "a dock off joined a console off other than the one last on nearest it, or the \
         two weren't listed last on first"
    );
}

#[test]
fn two_consoles_docked_of_one_name_each_take_a_wifi_address() {
    // Neither says when it joined, so each takes the latest left in
    // eero's order: the first the 7th's, the second the 2nd's.
    let mut record = beside_a_switch_off("Switch", "game_console", true);
    let mut second = record["devices"][0].clone();
    second["mac"] = json!(switch_mac("02"));
    if let Some(devices) = record["devices"].as_array_mut() {
        devices.push(second);
    }
    record["devices_off"] = json!([
        switch_off_at("1c", "2026-11-07T21:38:27.775Z"),
        switch_off_at("1b", "2026-11-02T21:38:27.775Z"),
    ]);
    let heard = read(Ok(record), 1_794_092_100, Some(0));
    let docked: Vec<&[String]> = heard
        .devices
        .iter()
        .filter(|device| device.name == "Switch")
        .map(|device| device.macs.as_slice())
        .collect();
    assert_eq!(
        (heard.offline.len(), docked),
        (
            0,
            vec![
                &[switch_mac("01"), switch_mac("1c")][..],
                &[switch_mac("02"), switch_mac("1b")][..]
            ]
        ),
        "two consoles docked didn't each take one Wi-Fi address off"
    );
}
