//! eero as a source: the record the eero daemon keeps of the home network
//! (modules/eero/home-network.json), read from its file so eero's cloud
//! keeps one reader. Each node is one device, a router and an access point
//! when it's the gateway and an access point otherwise; each device on
//! them is a client, or a game console where eero says so; each backhaul
//! and each client's join is a link. A game console eero lists as off is
//! kept apart, with when it was last on. The whole of what eero says of
//! each device on the network stays under `detail.eero`.

use std::cmp::Reverse;

use serde_json::{Map, Value};

use crate::model::{
    Carried, Device, End, Hour, Internet, Link, LinkState, Medium, Offline, Port, PortKind, Radio,
    Role, Source, SourceState, Speed,
};
use crate::time;

/// The source's name, as devices, links and `sources` name it.
pub const NAME: &str = "eero";

/// What the record says of the home network: its nodes and the devices on
/// them, and the links between them, including the gateway's cable to the
/// modem when the record says it has one; and the game consoles it lists
/// as off the network.
pub struct Read {
    pub source: Source,
    pub devices: Vec<Device>,
    pub links: Vec<Link>,
    pub internet: Option<Internet>,
    pub offline: Vec<Offline>,
}

/// How long a record that says eero is answering may go unwritten before
/// net stops taking it for live, in seconds: three of the daemon's slowest
/// network reads, five minutes apart while nothing listens. The daemon
/// rewrites the record at each read eero answers, so an older one means
/// it stopped writing, as it does through a full disk, or stopped. It's
/// held against how long the read has stood while the machine was awake
/// (src/awake.rs), since the daemon's pace stops in a suspend too.
const UNWRITTEN: u64 = 3 * 5 * 60;

/// When eero last read the network, as its record says.
pub fn stamp(record: &Value) -> Option<u64> {
    record
        .get("read")
        .and_then(Value::as_str)
        .and_then(time::parse)
}

/// The record as the source says it, or why it isn't there, with `age`
/// how long its read has stood.
pub fn read(record: Result<Value, String>, now: u64, age: Option<u64>) -> Read {
    let record = match record {
        Ok(record) => record,
        Err(why) => {
            return Read {
                source: Source {
                    name: NAME.into(),
                    what: WHAT.into(),
                    state: SourceState::Unreachable,
                    read_at: None,
                    since: Some(now),
                    reason: Some(why),
                    carrying: false,
                },
                devices: Vec::new(),
                links: Vec::new(),
                internet: None,
                offline: Vec::new(),
            };
        }
    };
    let read_at = stamp(&record);
    let mut source = source(&record, read_at);
    if source.state == SourceState::Answering
        && let Some(at) = read_at
        && age.is_some_and(|age| age > UNWRITTEN)
    {
        source.state = SourceState::Unreachable;
        source.since = Some(at);
        source.reason = Some(
            "eero's record stopped being written at its last read; \
             see systemctl --user status eero-daemon"
                .into(),
        );
    }
    let nodes = list(&record, "nodes");
    let mut devices: Vec<Device> = nodes
        .iter()
        .map(|node| node_device(node, read_at))
        .collect();
    let mut links: Vec<Link> = nodes
        .iter()
        .filter_map(|node| backhaul(node, &nodes))
        .collect();
    links.extend(nodes.iter().filter_map(|node| wan(node)));
    for client in list(&record, "devices") {
        devices.push(client_device(client, read_at));
        links.extend(join(client, &nodes));
    }
    let off = folded(&mut devices, offline(&record));
    Read {
        source,
        devices,
        links,
        internet: internet(&record),
        offline: off,
    }
}

/// The consoles `off`, each with whether eero last saw it by a wire, less
/// those that are one of `devices` or of each other.
///
/// One on the network isn't also off it. eero's reader splits one answer
/// in two, so its address can't be in both; but a console docked on a
/// wire joins by the dock's address while eero keeps its Wi-Fi one off,
/// or the other way about, and one put away from both leaves both off.
/// A console has one Wi-Fi radio but may sit in more than one dock, or on
/// an adapter, each with an address of its own. So a console of a name,
/// on or off, takes every wired address off of that name, and one Wi-Fi
/// address besides its own radio: one on Wi-Fi takes none, so two of one
/// name on Wi-Fi are two consoles. A console on takes only an address
/// last on before it joined, by eero's `first_active`, give or take
/// `OVERLAP`, since one last on later was on beside it and is another
/// console's; so one docked takes the Wi-Fi address it left when it
/// docked, the latest before it joined. So the rows are taken last on
/// first, those with no time last, and a console off is said by its
/// address last on latest, with that time, and listed last on first.
fn folded(devices: &mut [Device], mut off: Vec<(Offline, bool)>) -> Vec<Offline> {
    off.sort_by_key(|(off, _)| Reverse(off.since));
    let mut docked: Vec<usize> = Vec::new();
    let mut kept: Vec<Off> = Vec::new();
    for (off, wired) in off {
        if devices.iter().any(|device| device.id == off.id) {
            continue;
        }
        let on = devices
            .iter()
            .enumerate()
            .find(|(at, device)| {
                (wired || (device.radios.is_empty() && !docked.contains(at)))
                    && same_console(&device.roles, &device.name, &off)
                    && joined_after(device, off.since)
            })
            .map(|(at, _)| at);
        if let Some(at) = on {
            devices[at].macs.extend(off.macs);
            if !wired {
                docked.push(at);
            }
            continue;
        }
        let twin = kept.iter_mut().find(|each| {
            (wired || !each.wifi) && same_console(&each.off.roles, &each.off.name, &off)
        });
        match twin {
            Some(each) => each.take(off, wired),
            None => kept.push(Off { off, wifi: !wired }),
        }
    }
    kept.sort_by_key(|each| Reverse(each.off.since));
    kept.into_iter().map(|each| each.off).collect()
}

/// A console off as `folded` gathers it, and whether it holds a Wi-Fi
/// address yet.
struct Off {
    off: Offline,
    wifi: bool,
}

impl Off {
    /// Takes `other`'s addresses as this console's, by a wire where
    /// `wired`. One last on later than this is said by: its id, address
    /// and time lead.
    fn take(&mut self, other: Offline, wired: bool) {
        self.wifi |= !wired;
        if other.since > self.off.since {
            let earlier = std::mem::replace(&mut self.off, other);
            self.off.macs.extend(earlier.macs);
        } else {
            self.off.macs.extend(other.macs);
        }
    }
}

/// How long a console's address may be heard after it joined by another
/// and still be its own: a Wi-Fi radio eero heard a moment after the
/// console docked.
const OVERLAP: u64 = 600;

/// Whether `device` joined after an address of it was last on at
/// `last`, give or take `OVERLAP`: so where eero gave either no time.
fn joined_after(device: &Device, last: Option<u64>) -> bool {
    let said = device.detail.get(NAME);
    let joined = said
        .and_then(|said| text(said, "first_active"))
        .and_then(time::parse);
    last.zip(joined)
        .is_none_or(|(last, joined)| last <= joined.saturating_add(OVERLAP))
}

/// Whether a device of `roles` and `name` is the console `off` by them:
/// the same roles, and the same name in any case.
fn same_console(roles: &[Role], name: &str, off: &Offline) -> bool {
    roles == off.roles.as_slice() && name.eq_ignore_ascii_case(&off.name)
}

/// The game consoles eero lists as off the network, each with when eero
/// last saw it on and whether that was by a wire; a device off that only
/// joins, as a phone gone out, is left out.
fn offline(record: &Value) -> Vec<(Offline, bool)> {
    list(record, "devices_off")
        .into_iter()
        .filter_map(|device| {
            let roles = client_roles(device);
            if roles == [Role::Client] {
                return None;
            }
            let mac = text(device, "mac")?;
            let off = Offline {
                id: format!("mac:{mac}"),
                name: client_name(device, mac).into(),
                roles,
                source: NAME.into(),
                vendor: client_vendor(device),
                model: text(device, "model").map(Into::into),
                macs: vec![mac.into()],
                since: text(device, "last_active").and_then(time::parse),
            };
            Some((
                off,
                device.get("ethernet").and_then(Value::as_bool) == Some(true),
            ))
        })
        .collect()
}

/// What a client does, by eero's word for its kind: a game console where
/// eero says so, or where eero, not knowing the Deck, gives no kind, an
/// empty one, or calls it generic or an unknown computer, and it goes by the name a
/// Deck gives itself, `steamdeck`; otherwise it only joins. A host name
/// is the device's own choice, so it never outranks a kind eero knows.
fn client_roles(client: &Value) -> Vec<Role> {
    let kind = text(client, "kind");
    let steam_os = matches!(kind, None | Some("" | "generic" | "unknown_computer"))
        && text(client, "hostname")
            .and_then(|name| name.get(..STEAM_OS.len()))
            .is_some_and(|start| start.eq_ignore_ascii_case(STEAM_OS));
    if kind == Some("game_console") || steam_os {
        vec![Role::GameConsole]
    } else {
        vec![Role::Client]
    }
}

/// The name a Steam Deck gives itself, before any suffix it's given.
const STEAM_OS: &str = "steamdeck";

/// A client's name: the one Joel gave it in eero's app, else its own,
/// else its host name, else its address.
fn client_name<'a>(client: &'a Value, mac: &'a str) -> &'a str {
    ["nickname", "name", "hostname"]
        .into_iter()
        .find_map(|key| text(client, key))
        .unwrap_or(mac)
}

/// A client's maker, as its address's registry names it, else as eero
/// knows the device.
fn client_vendor(client: &Value) -> Option<String> {
    ["manufacturer", "make"]
        .into_iter()
        .find_map(|key| text(client, key))
        .map(Into::into)
}

/// The internet, from the record's block of that name: the provider eero
/// names and its last speed test, which eero runs from the gateway, so it
/// measures the internet rather than any Wi-Fi.
fn internet(record: &Value) -> Option<Internet> {
    let block = record.get("internet")?;
    let test = block.get("speed_test");
    let rate = |key| test.and_then(|test| test.get(key)).and_then(Value::as_f64);
    let internet = Internet {
        provider: text(block, "isp").map(Into::into),
        down_mbps: rate("down_mbps"),
        up_mbps: rate("up_mbps"),
        measured_at: test.and_then(|test| text(test, "at")).and_then(time::parse),
        source: NAME.into(),
        carried: carried(block),
    };
    (internet.provider.is_some() || internet.down_mbps.is_some() || internet.up_mbps.is_some())
        .then_some(internet)
}

/// What the line carried over the last day, from eero's hourly counts of
/// bytes each way, each hour said as its average speed. The hours pair up
/// by their start, since eero counts each way apart.
fn carried(block: &Value) -> Option<Carried> {
    let usage = block.get("usage")?;
    let down = usage.get("download")?;
    let up = usage.get("upload")?;
    let hours = |way: &Value| -> Vec<(u64, u64)> {
        list(way, "hours")
            .into_iter()
            .filter_map(|hour| Some((time::parse(text(hour, "at")?)?, number(hour, "bytes")?)))
            .collect()
    };
    let ups = hours(up);
    let hours = hours(down)
        .into_iter()
        .filter_map(|(at, down)| {
            let (_, up) = ups.iter().find(|(other, _)| *other == at)?;
            Some(Hour {
                at,
                down_mbps: average_mbps(down),
                up_mbps: average_mbps(*up),
            })
        })
        .collect();
    Some(Carried {
        down_bytes: number(down, "total_bytes")?,
        up_bytes: number(up, "total_bytes")?,
        hours,
    })
}

/// An hour's bytes as the average speed that carries them, in Mb/s to
/// the hundredth, so the record stays readable.
#[expect(
    clippy::cast_precision_loss,
    reason = "an hour's bytes stay far below 2^52"
)]
fn average_mbps(bytes: u64) -> f64 {
    // An hour's bytes stay far below 2^52, where f64 starts to round.
    (bytes as f64 * 8.0 / 3600.0 / 1e4).round() / 100.0
}

/// What the source reads, in words.
const WHAT: &str = "eero's own account of the network, from its cloud";

/// Whether eero's cloud is answering the daemon, as the record says.
fn source(record: &Value, read_at: Option<u64>) -> Source {
    let cloud = record.get("cloud");
    let said = |key| {
        cloud
            .and_then(|cloud| cloud.get(key))
            .and_then(Value::as_str)
    };
    let state = match said("state") {
        Some("answering") => SourceState::Answering,
        Some("signed-out") => SourceState::SignedOut,
        _ => SourceState::Unreachable,
    };
    let since = (state != SourceState::Answering)
        .then(|| said("since").and_then(time::parse))
        .flatten();
    let reason = (state != SourceState::Answering).then(|| {
        said("reason").map_or_else(
            || format!("eero's cloud is {}", said("state").unwrap_or("unknown")),
            str::to_owned,
        )
    });
    Source {
        name: NAME.into(),
        what: WHAT.into(),
        state,
        read_at,
        since,
        reason,
        carrying: false,
    }
}

/// A node's id as a device's.
fn node_id(node: &Value) -> Option<String> {
    text(node, "id").map(|id| format!("eero:{id}"))
}

fn node_device(node: &Value, read_at: Option<u64>) -> Device {
    let gateway = node.get("gateway").and_then(Value::as_bool) == Some(true);
    Device {
        id: node_id(node).unwrap_or_else(|| "eero:unknown".into()),
        name: text(node, "location").unwrap_or("eero").into(),
        roles: if gateway {
            vec![Role::Router, Role::AccessPoint]
        } else {
            vec![Role::AccessPoint]
        },
        source: NAME.into(),
        read_at,
        vendor: Some("eero".into()),
        model: text(node, "model").map(Into::into),
        hardware: text(node, "model_number").map(Into::into),
        firmware: text(node, "firmware").map(Into::into),
        serial: text(node, "serial").map(Into::into),
        macs: text(node, "mac").map(Into::into).into_iter().collect(),
        addresses: text(node, "address").map(Into::into).into_iter().collect(),
        up_s: node.get("up_s").and_then(Value::as_u64),
        ports: list(node, "ports").into_iter().map(port).collect(),
        radios: list(node, "radios").into_iter().map(radio).collect(),
        modem: None,
        receiver: None,
        printer: None,
        television: None,
        thermostat: None,
        speed: None,
        path: None,
        detail: detail(node),
    }
}

fn port(port: &Value) -> Port {
    let linked = port.get("linked").and_then(Value::as_bool);
    Port {
        name: text(port, "name").unwrap_or("?").into(),
        kind: PortKind::Ethernet,
        link: linked.map(|up| if up { LinkState::Up } else { LinkState::Down }),
        speed_mbps: number(port, "mbps"),
        duplex: None,
    }
}

fn radio(radio: &Value) -> Radio {
    Radio {
        name: text(radio, "band").unwrap_or("?").into(),
        band: text(radio, "band").map(Into::into),
        channel: number(radio, "channel"),
        width_mhz: number(radio, "width_mhz"),
        busy_pct: number(radio, "busy_pct"),
        power_dbm: radio
            .get("power_dbm")
            .and_then(Value::as_i64)
            .and_then(|power| i32::try_from(power).ok()),
        busiest_pct: None,
        busiest_at: None,
    }
}

/// How a node reaches the one before it: a cable from its upstream port,
/// or its radio on the band eero names.
fn backhaul(node: &Value, nodes: &[&Value]) -> Option<Link> {
    let backhaul = node.get("backhaul")?;
    let upstream = text(backhaul, "upstream")?;
    let before = nodes
        .iter()
        .find(|other| text(other, "location") == Some(upstream))?;
    let (a, b) = (node_id(node)?, node_id(before)?);
    if text(backhaul, "kind") == Some("ethernet") {
        let port = list(node, "ports")
            .into_iter()
            .find(|port| port.get("upstream").and_then(Value::as_bool) == Some(true));
        return Some(Link {
            a: End {
                device: a,
                port: port.and_then(|port| text(port, "name")).map(Into::into),
                radio: None,
            },
            b: End {
                device: b,
                port: None,
                radio: None,
            },
            medium: Medium::Ethernet,
            speed_mbps: port.and_then(|port| number(port, "mbps")),
            channel: None,
            signal_dbm: None,
            source: NAME.into(),
        });
    }
    let band = text(backhaul, "radio");
    let ours = band.and_then(|band| on_band(node, band));
    let theirs = band.and_then(|band| on_band(before, band));
    Some(Link {
        a: End {
            device: a,
            port: None,
            radio: ours.and_then(|radio| text(radio, "band")).map(Into::into),
        },
        b: End {
            device: b,
            port: None,
            radio: theirs.and_then(|radio| text(radio, "band")).map(Into::into),
        },
        medium: Medium::Wifi,
        speed_mbps: None,
        channel: ours.and_then(|radio| number(radio, "channel")),
        signal_dbm: None,
        source: NAME.into(),
    })
}

/// The node's radio on the band a backhaul names, as `5.8GHz`: eero's
/// radios are named `2.4 GHz`, `5 GHz low` and `5 GHz high`.
fn on_band<'a>(node: &'a Value, band: &str) -> Option<&'a Value> {
    let named = match band {
        "2.4GHz" => "2.4 GHz",
        "5.2GHz" => "5 GHz low",
        "5.8GHz" => "5 GHz high",
        _ => return None,
    };
    list(node, "radios")
        .into_iter()
        .find(|radio| text(radio, "band") == Some(named))
}

/// Whether the home's cables behind the gateway hold at their best speed:
/// the gateway has a cable in on a port other than its WAN port, every
/// such cable is linked as fast as its port goes, and every node wired
/// back to the one before it is linked as fast on its upstream port. A
/// switch sits on those cables, so while they hold it's carrying what it
/// carried, whether or not its own pages answer; one cable dropped or
/// slowed says it may not be.
pub fn wired_holds(record: &Value) -> bool {
    let nodes = list(record, "nodes");
    let at_best = |port: &&Value| {
        port.get("linked").and_then(Value::as_bool) == Some(true)
            && number::<u32>(port, "mbps").is_some()
            && number::<u32>(port, "mbps") >= number::<u32>(port, "best_mbps")
    };
    let Some(gateway) = nodes
        .iter()
        .find(|node| node.get("gateway").and_then(Value::as_bool) == Some(true))
    else {
        return false;
    };
    let inward: Vec<&Value> = list(gateway, "ports")
        .into_iter()
        .filter(|port| port.get("wan").and_then(Value::as_bool) != Some(true))
        .filter(|port| port.get("linked").and_then(Value::as_bool) == Some(true))
        .collect();
    let wired_back = nodes
        .iter()
        .filter(|node| node.get("gateway").and_then(Value::as_bool) != Some(true))
        .filter(|node| {
            node.get("backhaul")
                .is_some_and(|backhaul| text(backhaul, "kind") == Some("ethernet"))
        });
    !inward.is_empty()
        && inward.iter().all(at_best)
        && wired_back.into_iter().all(|node| {
            list(node, "ports")
                .iter()
                .find(|port| port.get("upstream").and_then(Value::as_bool) == Some(true))
                .is_some_and(at_best)
        })
}

/// The gateway's cable out to the modem, from its WAN port. Only the
/// gateway's: a node wired back calls its own cable in WAN too, though
/// it runs to a switch or the gateway, never the modem.
fn wan(node: &Value) -> Option<Link> {
    if node.get("gateway").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    let port = list(node, "ports").into_iter().find(|port| {
        port.get("wan").and_then(Value::as_bool) == Some(true)
            && port.get("linked").and_then(Value::as_bool) == Some(true)
    })?;
    Some(Link {
        a: End {
            device: crate::sources::modem::ID.into(),
            port: Some("ethernet".into()),
            radio: None,
        },
        b: End {
            device: node_id(node)?,
            port: text(port, "name").map(Into::into),
            radio: None,
        },
        medium: Medium::Ethernet,
        speed_mbps: number(port, "mbps"),
        channel: None,
        signal_dbm: None,
        source: NAME.into(),
    })
}

fn client_device(client: &Value, read_at: Option<u64>) -> Device {
    let mac = text(client, "mac").unwrap_or("?");
    let name = client_name(client, mac);
    let wifi = client.get("ethernet").and_then(Value::as_bool) != Some(true);
    Device {
        id: format!("mac:{mac}"),
        name: name.into(),
        roles: client_roles(client),
        source: NAME.into(),
        read_at,
        vendor: client_vendor(client),
        model: text(client, "model").map(Into::into),
        hardware: None,
        firmware: None,
        serial: None,
        macs: vec![mac.into()],
        addresses: client_addresses(client),
        up_s: None,
        ports: Vec::new(),
        radios: if wifi {
            vec![Radio {
                name: client_radio(client),
                band: text(client, "band").map(Into::into),
                channel: number(client, "channel"),
                width_mhz: client.get("rx").and_then(|rx| number(rx, "width_mhz")),
                busy_pct: None,
                power_dbm: None,
                busiest_pct: None,
                busiest_at: None,
            }]
        } else {
            Vec::new()
        },
        modem: None,
        receiver: None,
        printer: None,
        television: None,
        thermostat: None,
        speed: speed(client),
        path: None,
        detail: detail(client),
    }
}

/// How fast a client carries data, from eero's speed now and its history:
/// readings five minutes apart over the last hour, as times beside each
/// way's figures. The busiest is the earliest of equal readings, and none
/// is said where eero gave neither way.
fn speed(client: &Value) -> Option<Speed> {
    let now = client.get("speed");
    let now = |way| now.and_then(|now| now.get(way)).and_then(Value::as_f64);
    let history = client.get("history");
    let at: Vec<Option<u64>> = history
        .map(|history| list(history, "at"))
        .unwrap_or_default()
        .into_iter()
        .map(|at| at.as_str().and_then(time::parse))
        .collect();
    let busiest = |way| {
        history
            .map(|history| list(history, way))
            .unwrap_or_default()
            .into_iter()
            .zip(&at)
            .filter_map(|(mbps, at)| Some((mbps.as_f64()?, (*at)?)))
            .fold(None, |most: Option<(f64, u64)>, (mbps, at)| match most {
                Some((top, _)) if top >= mbps => most,
                _ => Some((mbps, at)),
            })
    };
    let (down, up) = (busiest("down_mbps"), busiest("up_mbps"));
    let speed = Speed {
        down_mbps: now("down_mbps"),
        up_mbps: now("up_mbps"),
        busiest_down_mbps: down.map(|(mbps, _)| mbps),
        busiest_down_at: down.map(|(_, at)| at),
        busiest_up_mbps: up.map(|(mbps, _)| mbps),
        busiest_up_at: up.map(|(_, at)| at),
    };
    (speed.down_mbps.is_some() || speed.up_mbps.is_some() || down.is_some() || up.is_some())
        .then_some(speed)
}

/// A client's addresses, the one eero reaches it by first, since eero's
/// list can lead with another of its links, such as a virtual machine's
/// bridge, which nothing else on the home network reaches.
fn client_addresses(client: &Value) -> Vec<String> {
    let mut addresses: Vec<String> = text(client, "address")
        .map(Into::into)
        .into_iter()
        .collect();
    for address in list(client, "addresses")
        .into_iter()
        .filter_map(Value::as_str)
    {
        if !addresses.iter().any(|known| known == address) {
            addresses.push(address.into());
        }
    }
    addresses
}

/// A client's radio, named by the band it joins on, as eero names it
/// (`5 GHz`), so a link reads band to band.
fn client_radio(client: &Value) -> String {
    text(client, "band").unwrap_or("Wi-Fi").into()
}

/// A client's way onto its node: its radio to the node's radio on the
/// same channel, or a cable.
fn join(client: &Value, nodes: &[&Value]) -> Option<Link> {
    let mac = text(client, "mac")?;
    let node = nodes
        .iter()
        .find(|node| text(node, "id") == text(client, "node"))?;
    let speed = |way: &str| {
        client
            .get(way)
            .and_then(|way| way.get("mbps"))
            .and_then(Value::as_f64)
            .and_then(whole)
    };
    if client.get("ethernet").and_then(Value::as_bool) == Some(true) {
        return Some(Link {
            a: End {
                device: format!("mac:{mac}"),
                port: None,
                radio: None,
            },
            b: End {
                device: node_id(node)?,
                port: text(client, "port").map(Into::into),
                radio: None,
            },
            medium: Medium::Ethernet,
            speed_mbps: None,
            channel: None,
            signal_dbm: None,
            source: NAME.into(),
        });
    }
    let channel = number(client, "channel");
    let radio = list(node, "radios")
        .into_iter()
        .find(|radio| channel.is_some() && number(radio, "channel") == channel);
    Some(Link {
        a: End {
            device: format!("mac:{mac}"),
            port: None,
            radio: Some(client_radio(client)),
        },
        b: End {
            device: node_id(node)?,
            port: None,
            radio: radio.and_then(|radio| text(radio, "band")).map(Into::into),
        },
        medium: Medium::Wifi,
        speed_mbps: speed("rx"),
        channel,
        signal_dbm: client
            .get("signal_dbm")
            .and_then(Value::as_i64)
            .and_then(|dbm| i32::try_from(dbm).ok()),
        source: NAME.into(),
    })
}

/// Everything eero says of a node or a device, under the source's name.
fn detail(said: &Value) -> Map<String, Value> {
    let mut detail = Map::new();
    detail.insert(NAME.into(), said.clone());
    detail
}

fn list<'a>(value: &'a Value, key: &str) -> Vec<&'a Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|all| all.iter().collect())
        .unwrap_or_default()
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn number<T: TryFrom<u64>>(value: &Value, key: &str) -> Option<T> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|n| T::try_from(n).ok())
}

/// A rate in whole megabits, as links keep it.
fn whole(mbps: f64) -> Option<u32> {
    (mbps.is_finite() && mbps >= 0.0 && mbps < f64::from(u32::MAX))
        .then(|| format!("{mbps:.0}").parse().ok())
        .flatten()
}

#[cfg(test)]
#[path = "eero_tests.rs"]
mod tests;
